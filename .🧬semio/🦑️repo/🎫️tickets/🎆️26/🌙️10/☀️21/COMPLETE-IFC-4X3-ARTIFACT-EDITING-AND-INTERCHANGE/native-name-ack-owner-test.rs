#[test]
fn name_receipt_requires_the_exact_owned_published_ack() {
    let _guard = crate::surface_reconcile_registry_test_guard();
    let mut source = ready();
    let mut payload = ui_contract::UiPendingPatch::default();
    let mut published = None;
    let mut ack = None;
    assert!(source.publish_into(&mut payload, &mut published, 32768).unwrap() > 0);
    let generation = fixture()["generation"].as_u64().unwrap();
    assert!(!SurfaceReconcilePublishedPatch::acknowledge_into(&mut published, &mut ack, "éé", 6, 32768).unwrap());
    assert!(published.is_some() && ack.is_none());
    assert!(SurfaceReconcilePublishedPatch::acknowledge_into(&mut published, &mut ack, "éé", 7, 32768).unwrap());
    let owned = ack.as_ref().unwrap();
    assert_eq!(owned.generation(), generation);
    assert_eq!(owned.surface().unwrap().0.as_str(), "éé");
    assert_eq!(owned.revision().0, 7);
    assert!(!SurfaceReconcilePublishedPatch::acknowledge_into(&mut published, &mut ack, "éé", 7, 32768).unwrap());
    while !payload.close_step(1, 1).unwrap().complete {}
    let mut ack = ack.unwrap();
    for _ in 0..100_000 {
        if ack.close_step_with_grant(1, 1).unwrap().complete { break; }
    }
    assert!(ack.terminal_is_empty());
}
