use ownership_challenges::q2_borrow_pair::borrow_pair;

#[test]
fn both_references_stay_live_across_interleaved_writes() {
    let mut labels = ["aa", "untouched", "cc"].map(String::from);
    let (first, second) = borrow_pair(&mut labels, 2, 0).unwrap();
    first.push_str(second);
    second.clear();
    second.push_str(first);
    first.make_ascii_uppercase();
    assert_eq!(labels, ["ccaa", "untouched", "CCAA"]);
}

#[test]
fn adjacent_references_target_the_original_elements() {
    let mut labels = ["x", "y", "z"].map(String::from);
    let (first, second) = borrow_pair(&mut labels, 1, 2).unwrap();
    std::mem::swap(first, second);
    assert_eq!(labels, ["x", "z", "y"]);
}

#[test]
fn rejects_aliases_and_out_of_bounds_indexes() {
    let mut labels = ["first", "second"].map(String::from);
    for (first, second) in [(0, 0), (1, 1), (0, 2), (2, 0), (usize::MAX, 1)] {
        assert!(borrow_pair(&mut labels, first, second).is_none());
    }
    assert_eq!(labels, ["first", "second"]);
    assert!(borrow_pair(&mut [], 0, 1).is_none());
}
