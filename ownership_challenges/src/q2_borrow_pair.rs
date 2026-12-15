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
    labels: &mut [String],
    first: usize,
    second: usize,
) -> Option<(&mut String, &mut String)> {
    
    if first == second {
        return None;
    }

    let labels_size = labels.len();
    if first >= labels_size || second >= labels_size {
        return None;
    }

    if second > first {
        let (left, right) = labels.split_at_mut(second);
        return Some((&mut left[first], &mut right[0]));
    } else {
        let (left, right) = labels.split_at_mut(first);
        return Some((&mut right[0], &mut left[second]));
    }

}
