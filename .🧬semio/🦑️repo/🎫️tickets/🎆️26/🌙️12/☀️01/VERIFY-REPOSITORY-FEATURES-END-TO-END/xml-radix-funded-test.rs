#[test]
fn radix_funds_allocation_and_closes_partial_owner() {
    use semio_framework_value_persistent::RetainedCloneGrant;
    fn grant(capacity: usize, release: usize) -> RetainedCloneGrant {
        RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: usize::MAX, maximum_capacity_bytes: capacity, maximum_release_bytes: release, maximum_depth: usize::MAX }
    }
    let mut set = RadixMembership::new(FundedPages::new());
    assert!(set.begin(7));
    let mut actual = None;
    let denied = effect::with_effect(grant(0, 0), 1024, &mut actual, |e| set.step(e)).unwrap();
    assert!(matches!(denied, Step::Pending));
    assert_eq!(actual, None);
    let mut allocated = 0;
    for _ in 0..10000 {
        let mut actual = None;
        let step = effect::with_effect(grant(usize::MAX, usize::MAX), 1024, &mut actual, |e| set.step(e)).unwrap();
        let receipt = set.storage.take_receipt();
        if let Some(bytes) = actual { assert_eq!(receipt.retained_capacity_bytes, bytes); allocated += bytes; }
        if matches!(step, Step::Inserted) { break; }
    }
    assert!(allocated > 0);
    set.begin_close();
    let mut release_blocked = false;
    for _ in 0..10000 {
        let mut actual = None;
        let step = effect::with_effect(grant(usize::MAX, 0), 1024, &mut actual, |e| set.step(e)).unwrap();
        set.storage.take_receipt();
        if matches!(step, Step::Pending) { release_blocked = true; break; }
    }
    assert!(release_blocked && !set.terminal_is_empty());
    let mut released = 0;
    for _ in 0..10000 {
        let mut actual = None;
        let step = effect::with_effect(grant(usize::MAX, usize::MAX), 1024, &mut actual, |e| set.step(e)).unwrap();
        released += set.storage.take_receipt().released_bytes;
        if matches!(step, Step::Closed) { break; }
    }
    assert!(set.terminal_is_empty());
    assert_eq!(released, allocated);
}
