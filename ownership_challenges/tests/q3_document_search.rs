use ownership_challenges::q3_document_search::{Match, first_match};

#[test]
fn hit_survives_the_query_and_points_into_the_document() {
    let document = String::from("notes\r\n  café noir \r\ncafé again");
    let expected = &document["notes\r\n".len()..][.."  café noir ".len()];

    let hit = {
        let query = String::from("café");
        first_match(&document, &query).unwrap()
    };
    assert_eq!(hit.line_number, 2);
    assert_eq!(hit.text, expected);
    assert_eq!(hit.text.as_ptr(), expected.as_ptr());
}

#[test]
fn uses_case_sensitive_substring_search_without_trimming() {
    assert_eq!(
        first_match("RUST\n trust \nrust", "rust"),
        Some(Match {
            line_number: 2,
            text: " trust ",
        })
    );
    assert_eq!(first_match("RUST", "rust"), None);
}

#[test]
fn handles_empty_documents_empty_queries_and_blank_lines() {
    assert_eq!(first_match("", ""), None);
    assert_eq!(
        first_match("\nbody\n", ""),
        Some(Match {
            line_number: 1,
            text: "",
        })
    );
    assert_eq!(first_match("body\n", "\n"), None);
}
