use ownership_challenges::q4_overlapping_windows::WindowsMut;

#[test]
fn later_windows_see_edits_to_the_shared_character() {
    let mut text = String::from("abcd");
    let mut windows = WindowsMut::new(&mut text);

    let first = windows.next_window().unwrap();
    assert_eq!(first, "ab");
    first.make_ascii_uppercase();

    let second = windows.next_window().unwrap();
    assert_eq!(second, "Bc");
    second.make_ascii_lowercase();

    let third = windows.next_window().unwrap();
    assert_eq!(third, "cd");
    third.make_ascii_uppercase();
    assert!(windows.next_window().is_none());
    assert!(windows.next_window().is_none());
    assert_eq!(text, "AbCD");
}

#[test]
fn steps_by_unicode_scalar_values() {
    let mut text = String::from("éa🦀b");
    let mut windows = WindowsMut::new(&mut text);
    assert_eq!(windows.next_window().unwrap(), "éa");
    windows.next_window().unwrap().make_ascii_uppercase();
    assert_eq!(windows.next_window().unwrap(), "🦀b");
    assert!(windows.next_window().is_none());
    assert_eq!(text, "éA🦀b");
}

#[test]
fn exposes_combining_marks_as_separate_scalar_values() {
    let mut text = String::from("e\u{301}x");
    let mut windows = WindowsMut::new(&mut text);
    assert_eq!(windows.next_window().unwrap(), "e\u{301}");
    assert_eq!(windows.next_window().unwrap(), "\u{301}x");
    assert!(windows.next_window().is_none());
}

#[test]
fn empty_text_and_single_scalars_never_yield_a_window() {
    for input in ["", "x", "🦀"] {
        let mut text = String::from(input);
        let mut windows = WindowsMut::new(&mut text);
        assert!(windows.next_window().is_none());
        assert!(windows.next_window().is_none());
    }
}
