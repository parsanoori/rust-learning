use ownership_challenges::q1_transfer::{Job, TransferError, transfer};

fn job(id: u32, payload: &str) -> Job {
    Job {
        id,
        payload: String::from(payload),
    }
}

#[test]
fn transfers_in_both_directions_without_rebuilding_the_payload() {
    let original = job(7, "ship the package");
    let original_buffer = original.payload.as_ptr();
    let mut slots = [None, Some(job(2, "leave me here")), Some(original)];

    transfer(&mut slots, 2, 0).unwrap();
    assert!(slots[2].is_none());
    let moved = slots[0].as_ref().unwrap();
    assert_eq!(moved.id, 7);
    assert_eq!(moved.payload, "ship the package");
    assert_eq!(moved.payload.as_ptr(), original_buffer);

    transfer(&mut slots, 0, 2).unwrap();
    assert!(slots[0].is_none());
    assert_eq!(slots[2].as_ref().unwrap().payload.as_ptr(), original_buffer);
    assert_eq!(slots[1], Some(job(2, "leave me here")));
}

#[test]
fn occupied_destination_keeps_both_original_allocations() {
    let mut slots = [Some(job(1, "source")), Some(job(2, "destination"))];
    let source = slots[0].as_ref().unwrap().payload.as_ptr();
    let destination = slots[1].as_ref().unwrap().payload.as_ptr();

    assert_eq!(
        transfer(&mut slots, 0, 1),
        Err(TransferError::DestinationOccupied)
    );
    assert_eq!(slots, [Some(job(1, "source")), Some(job(2, "destination"))]);
    assert_eq!(slots[0].as_ref().unwrap().payload.as_ptr(), source);
    assert_eq!(slots[1].as_ref().unwrap().payload.as_ptr(), destination);
}

#[test]
fn empty_source_takes_precedence_over_occupied_destination() {
    let mut slots = [None, Some(job(2, "destination"))];
    assert_eq!(transfer(&mut slots, 0, 1), Err(TransferError::SourceEmpty));
    assert_eq!(slots, [None, Some(job(2, "destination"))]);
}

#[test]
fn bounds_and_equality_checks_take_precedence_over_occupancy() {
    let mut slots = [None, Some(job(2, "destination"))];
    for (from, to) in [(2, 2), (0, 2), (usize::MAX, 1), (1, usize::MAX)] {
        assert_eq!(
            transfer(&mut slots, from, to),
            Err(TransferError::OutOfBounds)
        );
    }
    assert_eq!(transfer(&mut slots, 0, 0), Err(TransferError::SameSlot));
    assert_eq!(transfer(&mut slots, 1, 1), Err(TransferError::SameSlot));
    assert_eq!(slots, [None, Some(job(2, "destination"))]);
    assert_eq!(transfer(&mut [], 0, 0), Err(TransferError::OutOfBounds));
}
