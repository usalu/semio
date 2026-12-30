#[test]
fn actual_published_ack_distinguishes_advance_duplicate_and_obsolete() {
    let mut caller = semio_plugin_testing_caller::OriginalFixtureCaller::admit().unwrap();
    let mut context = caller.context();
    let cx = &mut context;
    let result = (|| {
        let _guard = semio_ui_runtime::surface_reconcile_registry_test_guard();
        let tracker = PatchTracker::new();
        let surface = "71:ack";
        let mut published = Some(published(&tracker, surface, cx));
        let revision = published.as_ref().unwrap().revision().0;
        let mut ack = None;
        assert!(semio_ui_runtime::SurfaceReconcilePublishedPatch::acknowledge_into(&mut published, &mut ack, surface, revision, semio_ui_runtime::SurfaceReconcilePublishedPatch::required_acknowledge_bytes()).unwrap());
        let ack_ref = ack.as_ref().unwrap();
        assert_eq!(tracker.classify_published_ack(ack_ref).unwrap(), PublishedAckVerdict::Advanced);
        assert_eq!(tracker.classify_published_ack(ack_ref).unwrap(), PublishedAckVerdict::Pending);
        {
            let mut state = tracker.state.borrow_mut();
            let slot = state.slots.iter_mut().flatten().find(|slot| slot.surface.as_ref() == surface).unwrap();
            slot.generation = ack_ref.generation().checked_add(1).unwrap();
        }
        assert_eq!(tracker.classify_published_ack(ack_ref).unwrap(), PublishedAckVerdict::Obsolete);
        assert!(tracker.mark_published_ack(ack_ref).unwrap());
        close_ack(ack.take().unwrap());
        close_instance_to_empty(&tracker, 71, cx);
    })();
    let fuel = context.fuel_remaining();
    drop(context);
    caller.retire(fuel).unwrap();
    result
}
