pub fn measure_and_clear(_label: &mut String) -> usize {
    let legnth = _label.as_str().len();
    _label.clear();
    legnth
}

#[cfg(test)]
mod tests {
    use super::measure_and_clear;

    #[test]
    fn returns_length_before_clearing_callers_string() {
        let mut label = String::from("  rust");
        assert_eq!(measure_and_clear(&mut label), 6);
        assert!(label.is_empty());
    }

    #[test]
    fn handles_empty_string() {
        let mut label = String::new();
        assert_eq!(measure_and_clear(&mut label), 0);
        assert!(label.is_empty());
    }
}
