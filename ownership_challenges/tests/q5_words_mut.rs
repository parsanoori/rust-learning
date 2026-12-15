use ownership_challenges::q5_words_mut::WordsMut;

#[test]
fn keeps_all_yielded_words_live_across_calls_at_both_ends() {
    let mut text = String::from("  one\u{2003}café\nthree\tfour  ");
    let mut words = WordsMut::new(&mut text);
    let one = words.next().unwrap();
    let four = words.next_back().unwrap();
    let three = words.next_back().unwrap();
    let cafe = words.next().unwrap();
    assert!(words.next().is_none());
    assert!(words.next_back().is_none());

    one.make_ascii_uppercase();
    cafe.make_ascii_uppercase();
    three.make_ascii_uppercase();
    four.make_ascii_uppercase();
    assert_eq!(text, "  ONE\u{2003}CAFé\nTHREE\tFOUR  ");
}

#[test]
fn last_word_is_returned_exactly_once_when_the_ends_meet() {
    let mut text = String::from("first middle last");
    let mut words = WordsMut::new(&mut text);
    assert_eq!(words.next_back().unwrap(), "last");
    assert_eq!(words.next().unwrap(), "first");
    let middle = words.next_back().unwrap();
    assert!(words.next().is_none());
    assert!(words.next_back().is_none());
    assert_eq!(middle, "middle");
}

#[test]
fn one_word_can_be_borrowed_from_either_end() {
    for from_back in [false, true] {
        let mut text = String::from(" \t🦀\u{2003}");
        let mut words = WordsMut::new(&mut text);
        let word = if from_back {
            words.next_back()
        } else {
            words.next()
        };
        assert_eq!(word.unwrap(), "🦀");
        assert!(words.next().is_none());
        assert!(words.next_back().is_none());
    }
}

#[test]
fn empty_and_whitespace_only_inputs_are_exhausted_in_both_directions() {
    for input in ["", " \n\t\u{2003}"] {
        let mut text = String::from(input);
        let mut words = WordsMut::new(&mut text);
        assert!(words.next_back().is_none());
        assert!(words.next().is_none());
        assert!(words.next_back().is_none());
    }
}
