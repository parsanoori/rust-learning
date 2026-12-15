use std::panic::{AssertUnwindSafe, catch_unwind, panic_any};

use ownership_challenges::q6_edit_transaction::Edit;

#[test]
fn commit_keeps_edits_and_returns_original_allocations_in_edit_order() {
    let mut board = ["one", "untouched", "three"].map(String::from);
    let first_buffer = board[0].as_ptr();
    let third_buffer = board[2].as_ptr();
    let intermediate = String::from("ONE");
    let intermediate_buffer = intermediate.as_ptr();
    let final_value = String::from("uno");
    let final_buffer = final_value.as_ptr();

    let mut edit = Edit::begin(&mut board);
    assert_eq!(edit.read(0), Some("one"));
    edit.replace(0, intermediate).unwrap();
    edit.replace(2, String::from("THREE")).unwrap();
    assert_eq!(edit.read(0), Some("ONE"));
    edit.replace(0, final_value).unwrap();
    let displaced = edit.commit();

    assert_eq!(displaced, ["one", "three", "ONE"]);
    assert_eq!(displaced[0].as_ptr(), first_buffer);
    assert_eq!(displaced[1].as_ptr(), third_buffer);
    assert_eq!(displaced[2].as_ptr(), intermediate_buffer);
    assert_eq!(board, ["uno", "untouched", "THREE"]);
    assert_eq!(board[0].as_ptr(), final_buffer);
}

#[test]
fn dropping_an_edit_reverses_repeated_replacements() {
    let mut board = ["a", "b"].map(String::from);
    let original_buffers = [board[0].as_ptr(), board[1].as_ptr()];

    {
        let mut edit = Edit::begin(&mut board);
        edit.replace(1, String::from("x")).unwrap();
        edit.replace(0, String::from("y")).unwrap();
        edit.replace(1, String::from("z")).unwrap();
        assert_eq!(edit.read(1), Some("z"));
    }

    assert_eq!(board, ["a", "b"]);
    assert_eq!([board[0].as_ptr(), board[1].as_ptr()], original_buffers);
}

#[test]
fn rejected_replacement_returns_ownership_and_leaves_the_edit_open() {
    let mut board = [String::from("old")];
    let replacement = String::from("new");
    let buffer = replacement.as_ptr();

    let mut edit = Edit::begin(&mut board);
    edit.replace(0, String::from("first")).unwrap();
    let error = edit.replace(usize::MAX, replacement).unwrap_err();
    assert_eq!(error.index, usize::MAX);
    assert_eq!(error.replacement, "new");
    assert_eq!(error.replacement.as_ptr(), buffer);
    assert_eq!(edit.read(usize::MAX), None);
    assert_eq!(edit.read(0), Some("first"));
    edit.replace(0, error.replacement).unwrap();
    assert_eq!(edit.commit(), ["old", "first"]);
    assert_eq!(board, ["new"]);
    assert_eq!(board[0].as_ptr(), buffer);
}

#[test]
fn rolls_back_during_unwinding() {
    struct Cancelled;

    let mut board = ["a", "b"].map(String::from);
    let failure = catch_unwind(AssertUnwindSafe(|| {
        let mut edit = Edit::begin(&mut board);
        edit.replace(0, String::from("x")).unwrap();
        edit.replace(0, String::from("y")).unwrap();
        edit.replace(1, String::from("z")).unwrap();
        panic_any(Cancelled);
    }));

    assert!(failure.unwrap_err().is::<Cancelled>());
    assert_eq!(board, ["a", "b"]);
}

#[test]
fn empty_boards_and_edits_are_valid() {
    let mut empty = [];
    let mut edit = Edit::begin(&mut empty);
    assert!(edit.read(0).is_none());
    assert_eq!(
        edit.replace(0, String::from("unused"))
            .unwrap_err()
            .replacement,
        "unused"
    );
    assert!(edit.commit().is_empty());

    let mut board = [String::from("untouched")];
    assert!(Edit::begin(&mut board).commit().is_empty());
    assert_eq!(board, ["untouched"]);
}
