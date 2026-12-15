pub fn is_empty_label(_label: &str) -> bool {
    _label.is_empty()
}

#[cfg(test)]
mod tests {
    use super::is_empty_label;

    #[test]
    fn reads_string_literals() {
        assert!(is_empty_label(""));
        assert!(!is_empty_label(" "));
    }

    #[test]
    fn caller_can_read_owned_string_after_two_calls() {
        let label = String::from("rust");
        assert!(!is_empty_label(&label));
        assert!(!is_empty_label(&label));
        assert_eq!(label, "rust");
    }
}
