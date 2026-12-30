// Ticket-only test splice for the existing reactor patch-owner unit module.
// It composes a real mounted producer terminal with a separately held donor; it does not test paired admission.
#[test]
fn mounted_cancel_or_fault_and_opaque_donor_close_on_original_turns() {
    use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
    use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress};
    fn clock() -> Option<u64> { Some(1000) }
    let _guard = semio_ui_runtime::surface_reconcile_registry_test_guard();
    let stock = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 1 << 28, maximum_capacity_bytes: 1 << 28, maximum_release_bytes: 1 << 28, maximum_depth: 256 };
    for cancelled in [true, false] {
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(941), Generation(17), stock, clock, 1_000_000, 1_000_000);
        let tracker = PatchTracker::new();
        let key = NativeCloseKey::fixture(941, 1);
        let surface = "941:original-pair";
        let mut grant = tracker.reserve_mounted(ui_contract::SurfaceId::try_from(surface).unwrap(), key).unwrap();
        let mut root = leaf("root", "root").root;
        root.children.try_push(leaf("same", "one").root).unwrap();
        root.children.try_push(leaf("same", "two").root).unwrap();
        let mut source = Some(ComponentTree::new(root));
        let mut donor = Some(vec![7u8; 1020]);
        let donor_ptr = donor.as_ref().unwrap().as_ptr();
        let generation = grant.generation;
        let capacity = ComponentTreeProducer::required_capacity_bytes();
        let denied = RetainedCloneGrant { maximum_capacity_bytes: capacity - 1, ..stock };
        assert!(!caller.turn(denied, |cx| grant.commit_source(&mut source, cx)).unwrap());
        assert!(source.is_some());
        assert_eq!(donor.as_ref().unwrap().as_ptr(), donor_ptr);
        assert_eq!(caller.receipt(), RetainedCloneProgress::default());
        assert!(caller.turn(stock, |cx| grant.commit_source(&mut source, cx)).unwrap());
        assert!(source.is_none());
        drop(grant);
        let mut producer = tracker.state.borrow_mut().slots.iter_mut().flatten().find(|slot| slot.key == key).unwrap().producer.take().unwrap();
        let mut failed = false;
        for _ in 0..4096 {
            let step = caller.turn(stock, |cx| producer.authority.step_on_original(generation, cancelled, cx)).unwrap();
            if matches!(step, ComponentTreeProducerStep::Fault(_)) {
                assert_eq!(format!("{step:?}"), if cancelled { "Fault(Cancelled)" } else { "Fault(DuplicateSiblingKey)" });
                failed = true; break;
            }
        }
        assert!(failed);
        let reconciler = producer.reconciler.take();
        let reservation = producer.reservation.take();
        let rejected_index = producer.rejected_index;
        let mut tree = MountedTreeTerminal { key, instance: Some(941), surface_index: None, generation, surface: ui_contract::SurfaceId::try_from(surface).unwrap(), reconciler: None, reservation: None, authority: Some(producer.authority), close: true };
        let denied_donor = RetainedCloneGrant { maximum_copy_bytes: 0, ..stock };
        assert!(caller.turn(denied_donor, |cx| OpaqueDonorTerminal::new(&mut donor, cx)).unwrap().is_none());
        assert_eq!(caller.receipt(), RetainedCloneProgress::default());
        assert_eq!(donor.as_ref().unwrap().as_ptr(), donor_ptr);
        let mut opaque = caller.turn(stock, |cx| OpaqueDonorTerminal::new(&mut donor, cx)).unwrap().unwrap();
        assert!(donor.is_none());
        for _ in 0..65_536 {
            if tree.terminal_is_empty() { break; }
            caller.retirement_turn(stock, |cx| close_paired_terminal(&mut tree, &mut opaque, cx)).unwrap();
        }
        assert!(tree.terminal_is_empty());
        assert_eq!(opaque.donor.as_ref().unwrap().as_ptr(), donor_ptr);
        let zero = RetainedCloneGrant { maximum_items: 0, ..stock };
        assert!(!caller.retirement_turn(zero, |cx| close_paired_terminal(&mut tree, &mut opaque, cx)).unwrap());
        assert_eq!(caller.receipt(), RetainedCloneProgress::default());
        assert_eq!(opaque.donor.as_ref().unwrap().as_ptr(), donor_ptr);
        for _ in 0..65_536 {
            if (tree.terminal_is_empty() && opaque.terminal_is_empty()) { break; }
            let (result, heap) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| caller.retirement_turn(stock, |cx| close_paired_terminal(&mut tree, &mut opaque, cx)));
            result.unwrap();
            assert_eq!(heap.requested_bytes, caller.receipt().retained_capacity_bytes);
            assert_eq!(heap.released_bytes, caller.receipt().released_bytes);
        }
        assert!((tree.terminal_is_empty() && opaque.terminal_is_empty()));
        {
            let mut state = tracker.state.borrow_mut();
            assert_eq!(state.rejected_reserved[rejected_index].take(), Some(generation));
            state.slots.iter_mut().flatten().find(|slot| slot.key == key).unwrap().reconciler = reconciler;
        }
        drop(reservation);
        caller.retirement_turn(stock, |cx| { close_instance_to_empty(&tracker, 941, cx); Ok(()) }).unwrap();
        caller.retire(stock);
    }
}

#[test]
fn oversized_opaque_donor_refusal_preserves_original_allocation() {
    use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
    use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress};
    fn clock() -> Option<u64> { Some(1000) }
    let stock = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 1 << 28, maximum_capacity_bytes: 1 << 28, maximum_release_bytes: 1 << 28, maximum_depth: 256 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(942), Generation(18), stock, clock, 1_000_000, 1_000_000);
    for mut bytes in [vec![1u8; 1021], Vec::with_capacity(1021)] {
        let address = bytes.as_ptr();
        if bytes.is_empty() { bytes.push(1); }
        let mut donor = Some(bytes);
        assert!(caller.turn(stock, |cx| OpaqueDonorTerminal::new(&mut donor, cx)).unwrap().is_none());
        assert_eq!(caller.receipt(), RetainedCloneProgress::default());
        assert_eq!(donor.as_ref().unwrap().as_ptr(), address);
    }
    caller.retire(stock);
}
