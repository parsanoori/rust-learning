pub fn mark_in_place(_label: &mut String) {
    _label.push('!');
}

#[cfg(test)]
mod tests {
    use super::mark_in_place;

    #[test]
    fn changes_callers_string() {
        let mut label = String::from("rust");
        mark_in_place(&mut label);
        assert_eq!(label, "rust!");
    }

    #[test]
    fn appends_one_mark_on_each_call() {
        let mut label = String::new();
        mark_in_place(&mut label);
        assert_eq!(label, "!");
        mark_in_place(&mut label);
        assert_eq!(label, "!!");
    }
}
