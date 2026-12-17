struct RevocableFixtureActivation(std::sync::atomic::AtomicBool);
impl semio_plugin_actor_host::requests::ActivationOwner for RevocableFixtureActivation {
    fn activation_is_live(&self) -> bool { self.0.load(std::sync::atomic::Ordering::Acquire) }
}

#[test]
fn revoked_snapshot_retires_its_original_request_without_waiting_for_a_host_that_is_gone() {
    use preparation::SnapshotRasterRevision;
    let proof: serde_json::Value = serde_json::from_slice(&std::fs::read(env!("DRAW_FLOW_EVIDENCE")).unwrap()).unwrap();
    let mut caller = fixture::OriginalFixtureCaller::admit().unwrap();
    let registry = RequestRegistry::new().for_instance(7);
    let host = Host::new(registry.clone());
    let (read, read_registry) = fixture_two_page_snapshot(proof["root"].as_str().unwrap());
    let (issuer, _, _) = read.lease_identity().unwrap();
    let authority = Arc::new(RevocableFixtureActivation(std::sync::atomic::AtomicBool::new(true)));
    let lease = ActivationLease::from_owner(&authority);
    let revision = SnapshotRasterRevision { issuer, generation: 1, canonical: [7;32], base: None };
    let mut session = caller.host_turn(|cx| snapshot_raster_session::SnapshotRasterSession::new(
        read, revision, 7, 17, lease, cx).map_err(|(error, _)| error.into())).unwrap();
    let pending = (0..20_000).find_map(|_| {
        assert!(!caller.host_turn(|cx| session.step(&host, None, cx)).unwrap());
        registry.drain().into_iter().next()
    }).expect("snapshot plan request");
    let Effect::InvokeExtension { req, .. } = pending else { panic!("expected an exact plan effect") };
    authority.0.store(false, std::sync::atomic::Ordering::Release);
    let read = (0..20_000).find_map(|_| {
        let returned = caller.host_turn(|cx| cx.with_original_retirement(|cx| {
            let demand = session.close_demand(&host, cx.retained_grant().maximum_copy_bytes)?;
            let grant = semio_framework_value::RetainedCloneGrant {
                maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes,
                maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth.max(1),
            };
            let mut returned = None;
            cx.with_retained_loan(grant, |cx| {
                returned = session.close(&host, cx)?;
                Ok(())
            })?;
            Ok(returned)
        })).unwrap();
        assert!(registry.drain().is_empty(), "revoked actor tried to start another host request");
        returned
    }).expect("original snapshot read returned");
    let mut late = Some(Ok(Vec::new()));
    assert!(!registry.resolve_original(req, &mut late));
    assert!(late.is_some());
    drop(session);
    let (_, index, generation) = read.lease_identity().unwrap();
    assert!(read.return_to_registry());
    drop(read_registry.try_take(index, generation).unwrap());
    drop(read_registry);
    drop(authority);
    caller.retire_host().unwrap();
}
