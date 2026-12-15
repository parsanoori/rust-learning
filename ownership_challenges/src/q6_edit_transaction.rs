#[derive(Debug, PartialEq, Eq)]
pub struct ReplaceError {
    pub index: usize,
    pub replacement: String,
}

pub struct Edit<'board> {
    _board: &'board mut [String],
}

impl<'board> Edit<'board> {
    pub fn begin(board: &'board mut [String]) -> Self {
        Self { _board: board }
    }

    /// Reads a cell through the current transaction.
    ///
    /// A view cannot be used after consuming the transaction.
    ///
    /// ```compile_fail,E0505
    /// use ownership_challenges::q6_edit_transaction::Edit;
    ///
    /// let mut board = [String::from("original")];
    /// let edit = Edit::begin(&mut board);
    /// let view = edit.read(0).unwrap();
    /// let _previous = edit.commit();
    /// println!("{view}");
    /// ```
    pub fn read(&self, _index: usize) -> Option<&str> {
        todo!()
    }

    pub fn replace(&mut self, _index: usize, _replacement: String) -> Result<(), ReplaceError> {
        todo!()
    }

    pub fn commit(self) -> Vec<String> {
        todo!()
    }
}

impl Drop for Edit<'_> {
    fn drop(&mut self) {
        // Add rollback here. Keep this method safe to call during unwinding.
    }
}
