/** 🧪 Drives an external raster through the actual mounted actor request registry. */
#[semio_framework_async_macros::async_test]
async fn mounted_external_blob_effect_witness() {
    struct Active;
    impl semio_plugin_actor_host::requests::ActivationOwner for Active {
        fn activation_is_live(&self) -> bool { true }
    }
    let mut page = b"SPB1".to_vec();
    page.extend_from_slice(&0u32.to_be_bytes());
    page.extend_from_slice(&1u32.to_be_bytes());
    page.extend_from_slice(&4u64.to_be_bytes());
    page.extend_from_slice(&4u32.to_be_bytes());
    page.extend_from_slice(&[0; 32]);
    page.extend_from_slice(&[255, 0, 0, 255]);
    let digest = semio_framework_hash::hash_bytes(&page);
    let mut row = rows().into_iter().find(|row| row["name"] == "affine image selection").unwrap();
    row["document"]["assets"]["shared"] = serde_json::json!({"width":1,"height":1,"samples":[],"blob":{"width":1,"height":1,"format":"rgba8","blob":{"version":1,"root":digest,"size":4,"pages":1}}});
    let mut source = source(&row).await;
    let render = render(&source, 790033, 15);
    let active = std::sync::Arc::new(Active);
    let lease = semio_plugin::ActivationLease::from_owner(&active);
    let read = source.snapshot_read().unwrap();
    let issuer = read.lease_identity().unwrap().0;
    assert!(read.get().assets.iter().all(|(_,asset)| asset.valid_storage()));
    assert!(prepare(render, read.get()));
    let effects = reconcile(Some(render), || Ok((read, Some(lease))));
    let (slot, job) = match effects.last().unwrap() {
        Effect::SpawnJob { job, input, .. } => (usize::from(u16::from_le_bytes(input[1..3].try_into().unwrap())), *job),
        _ => panic!("expected a mounted job"),
    };
    let mut worker = factory(job, &input(slot, identity(render), job), None).unwrap();
    worker.caller.renew_each_turn(65536, 1 << 30);
    let mut decoder = worker.caller.receipted_decoder(TEST_GRANT);
    worker.caller.renew_each_turn(65536, 1 << 30);
    let host = semio_plugin::reactor::host_for_instance(render.app_instance_id);
    let registry = host.registry().await;
    let mut plans: Vec<serde_json::Value> = Vec::new();
    let mut loads = 0;
    let mut page_request = None;
    let mut completed = false;
    let mut failure = None;
    for _ in 0..100_000 {
        let mut decode_available = |_| true;
        let mut encode_available = |_| true;
        let mut sqlite_available = |_| true;
        let mut decode = semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(TEST_GRANT.maximum_capacity_bytes, &mut decode_available);
        let mut encode = semio_framework_value::NativeEncodeControl::new(TEST_GRANT.maximum_capacity_bytes, &mut encode_available);
        let mut original = IoRunControl::new(&mut decode, &mut encode, TEST_GRANT);
        let mut snapshot = SqliteSnapshotControl::new(&mut sqlite_available, Default::default());
        let result = worker.caller.turn_with_decoder(TEST_GRANT, &mut decoder, |cx| worker.worker.step(&mut original, &mut snapshot, cx));
        let step = match result { Ok(step) => step, Err(error) => { failure = Some(format!("{error:?}")); break; } };
        match step {
            JobStep::Running(_) => {},
            JobStep::Done(_) => { completed = true; break; },
            JobStep::Failed(error) => { failure = Some(String::from_utf8_lossy(&error).to_string()); break; },
        }
        for effect in registry.drain() {
            match effect {
                semio_framework::kernel::Effect::InvokeExtension { req, extension_id, capability, request_json, .. } => {
                    assert_eq!(registry.instance_of(req), Some(render.app_instance_id));
                    let packet: serde_json::Value = serde_json::from_str(&request_json).unwrap();
                    assert_eq!(extension_id, "semio.framework");
                    assert_eq!(capability, "snapshot-raster.blob-plan");
                    let operation = packet["operation"].as_u64().unwrap();
                    assert!(operation > 0);
                    if let Some(first) = plans.first() { assert_eq!(packet["operation"], first["operation"]); }
                    match plans.len() {
                        0 => assert_eq!(packet, serde_json::json!({"kind":"root","operation":operation,"ordinal":0,"root":digest,"size":4,"pages":1})),
                        1 => assert_eq!(packet, serde_json::json!({"kind":"complete","operation":operation,"roots":1})),
                        2 => assert_eq!(packet, serde_json::json!({"kind":"close","operation":operation})),
                        _ => panic!("unexpected snapshot plan"),
                    }
                    println!("plan {extension_id} {capability} {packet}");
                    plans.push(packet);
                    registry.resolve(req, Ok(Vec::new()));
                },
                semio_framework::kernel::Effect::BlobLoad { req, hash } => {
                    assert_eq!(registry.instance_of(req), Some(render.app_instance_id));
                    println!("blob load instance={} hash={hash}", render.app_instance_id);
                    assert_eq!(hash, digest);
                    assert_eq!(plans.len(), 2);
                    loads += 1;
                    page_request = Some(req);
                    registry.resolve(req, Ok(page.clone()));
                },
                other => panic!("unexpected actor effect {other:?}"),
            }
        }
    }
    let bound = with_snapshot_raster_lookup(issuer, render.generation.0, render.canonical_base_revision, |cache| cache.is_some());
    let visual = with_visual(Some(render), |scene, _, fresh, lane, _| {
        let image = scene.is_some_and(|scene| scene.plan.nodes.iter().any(|node| matches!(&node.content, DocumentSceneContent::Image { .. })));
        (fresh, image, lane.is_some_and(|lane| !lane.lane.is_empty() && !lane.segments.is_empty()))
    });
    let state = MOUNTED.with(|registry| { let registry = registry.borrow(); let owner = registry.shells[slot].borrow(); owner.as_ref().map(|state| (state.hydration.as_ref().map(|session| session.test_detail()), state.hydration_done, state.raster_cache.is_some())) });
    println!("state={state:?} lifetime={:?}", worker.caller.lifetime_fuel_remaining());
    println!("before close completed={completed} failure={failure:?} bound={bound} plans={plans:?} loads={loads} visual={visual:?}");
    if !completed { worker.cancel(); }
    let mut closed = false;
    for _ in 0..1000 {
        if worker.caller.turn_with_decoder(TEST_GRANT, &mut decoder, |cx| worker.worker.close_step(cx)).expect("job close") { closed = true; break; }
    }
    assert!(closed, "mounted geometry job did not close");
    worker.caller.close_decoder(&mut decoder, TEST_GRANT);
    worker.caller.retire_exact();
    finish(render.app_instance_id, &mut source);
    if let Some(req) = page_request {
        let mut late = Some(Ok(page));
        assert!(!registry.resolve_original(req, &mut late));
        assert!(late.is_some());
    }
    assert!(completed && failure.is_none() && bound && loads == 1 && plans.len() == 3 && visual == (true, true, true), "completed={completed} failure={failure:?} bound={bound} loads={loads} plans={plans:?} visual={visual:?}");
}
