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
    let slots_size = _slots.len();

    // validate transfer index
    if _from < 0 || _from >= slots_size || _to < 0 || _to >= slots_size {
        return Err(TransferError::OutOfBounds);
    }

    // check if the source and destination are one
    if _from == _to {
        return Err(TransferError::SameSlot);
    }

    // check if source is empty
    if _slots[_from].is_none() {
        return Err(TransferError::SourceEmpty);
    }

    // check if the destination is occupied
    if !_slots[_to].is_none() {
        return Err(TransferError::DestinationOccupied);
    }

    _slots[_to] = _slots[_from].take();

    Ok(())
}
