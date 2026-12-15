#[derive(Debug, PartialEq, Eq)]
pub struct Match<'doc> {
    pub line_number: usize,
    pub text: &'doc str,
}

/// Finds the first matching line in a document.
///
/// The match cannot outlive the document.
///
/// ```compile_fail,E0597
/// use ownership_challenges::q3_document_search::first_match;
///
/// let hit;
/// {
///     let document = String::from("borrowed text");
///     hit = first_match(&document, "text").unwrap();
/// }
/// println!("{}", hit.text);
/// ```
// The starter ties both inputs to the same lifetime. Repair the API as part of this exercise.
pub fn first_match<'a>(_document: &'a str, _query: &'a str) -> Option<Match<'a>> {
    todo!()
}
