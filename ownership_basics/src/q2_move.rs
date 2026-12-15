pub fn mark_owned(_label: String) -> String {
    let mut l = _label;
    String::push(&mut l, '!');
    l
}

#[cfg(test)]
mod tests {
    use super::mark_owned;

    #[test]
    fn returns_owned_string_with_mark() {
        let label = String::from("rust");
        let marked: String = mark_owned(label);
        assert_eq!(marked, "rust!");
    }

    #[test]
    fn appends_one_mark_even_if_empty_or_already_marked() {
        assert_eq!(mark_owned(String::new()), "!");
        assert_eq!(mark_owned(String::from("go!")), "go!!");
    }
}
