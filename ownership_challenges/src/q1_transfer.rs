#[derive(Debug, PartialEq, Eq)]
pub struct Job {
    pub id: u32,
    pub payload: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum TransferError {
    OutOfBounds,
    SameSlot,
    SourceEmpty,
    DestinationOccupied,
}

pub fn transfer(_slots: &mut [Option<Job>], _from: usize, _to: usize) -> Result<(), TransferError> {
    todo!()
}
