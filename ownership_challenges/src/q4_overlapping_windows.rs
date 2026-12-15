pub struct WindowsMut<'text> {
    _text: &'text mut str,
}

impl<'text> WindowsMut<'text> {
    pub fn new(text: &'text mut str) -> Self {
        Self { _text: text }
    }

    /// Lends the next two-character window.
    ///
    /// Two consecutive windows share a character, so only one can be used at a time.
    ///
    /// ```compile_fail,E0499
    /// use ownership_challenges::q4_overlapping_windows::WindowsMut;
    ///
    /// let mut text = String::from("abc");
    /// let mut windows = WindowsMut::new(&mut text);
    /// let first = windows.next_window().unwrap();
    /// let second = windows.next_window().unwrap();
    /// first.make_ascii_uppercase();
    /// second.make_ascii_lowercase();
    /// ```
    // The starter borrows the cursor for the lifetime of the backing text. Repair this signature.
    pub fn next_window(&'text mut self) -> Option<&'text mut str> {
        todo!()
    }
}
