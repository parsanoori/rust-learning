pub struct WordsMut<'text> {
    _text: &'text mut str,
}

impl<'text> WordsMut<'text> {
    pub fn new(text: &'text mut str) -> Self {
        Self { _text: text }
    }
}

impl<'text> Iterator for WordsMut<'text> {
    type Item = &'text mut str;

    fn next(&mut self) -> Option<Self::Item> {
        todo!()
    }
}

impl DoubleEndedIterator for WordsMut<'_> {
    fn next_back(&mut self) -> Option<Self::Item> {
        todo!()
    }
}
