/// Borrows two distinct labels from the same slice.
///
/// The caller has exclusive access through the returned references while they are live.
///
/// ```compile_fail,E0502
/// use ownership_challenges::q2_borrow_pair::borrow_pair;
///
/// let mut labels = [String::from("left"), String::from("right")];
/// let (left, right) = borrow_pair(&mut labels, 0, 1).unwrap();
/// println!("{}", labels[0]);
/// println!("{left} {right}");
/// ```
pub fn borrow_pair(
    _labels: &mut [String],
    _first: usize,
    _second: usize,
) -> Option<(&mut String, &mut String)> {
    todo!()
}
