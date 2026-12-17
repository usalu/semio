/** 🧪 Cancels a real mounted raster session and returns its original snapshot read. */
#[semio_framework_async_macros::async_test]
async fn mounted_activation_hydration_cancels_and_returns_original_read() {
    struct Active;
    impl semio_plugin_actor_host::requests::ActivationOwner for Active {
        fn activation_is_live(&self) -> bool { true }
    }
    let active = std::sync::Arc::new(Active);
    let lease = semio_plugin::ActivationLease::from_owner(&active);
    let row = rows().into_iter().find(|row| row["name"] == "affine image selection").unwrap();
    let mut source = source(&row).await;
    let render = render(&source, 790013, 11);
    let read = source.snapshot_read().unwrap();
    assert!(!read.get().assets.is_empty());
    assert!(prepare(render, read.get()));
    let effects = reconcile(Some(render), || Ok((read, Some(lease))));
    let (slot, job) = match effects.last().unwrap() {
        Effect::SpawnJob { job, input, .. } => (usize::from(u16::from_le_bytes(input[1..3].try_into().unwrap())), *job),
        _ => panic!("expected a mounted job"),
    };
    let mut worker = factory(job, &input(slot, identity(render), job), None).unwrap();
    let mut acquired = false;
    for _ in 0..100_000 {
        match step_bounded(&mut worker) {
            JobStep::Running(_) => {},
            JobStep::Done(_) => panic!("session must be observed before publication"),
            JobStep::Failed(error) => panic!("hydration failed: {}", String::from_utf8_lossy(&error)),
        }
        acquired = MOUNTED.with(|registry| registry.borrow().shells[slot].borrow().as_ref().is_some_and(|state| state.hydration.is_some()));
        if acquired { break; }
    }
    assert!(acquired, "the real activation-bound hydration session must acquire the read");
    worker.cancel();
    worker.finish();
    finish(render.app_instance_id, &mut source);
}

/** 🧪 Publishes an authenticated empty visible raster cache and closes its real owner. */
#[semio_framework_async_macros::async_test]
async fn mounted_activation_hydration_publishes_hidden_raster_scope_and_closes() {
    struct Active;
    impl semio_plugin_actor_host::requests::ActivationOwner for Active {
        fn activation_is_live(&self) -> bool { true }
    }
    let active = std::sync::Arc::new(Active);
    let lease = semio_plugin::ActivationLease::from_owner(&active);
    let mut row = rows().into_iter().find(|row| row["name"] == "affine image selection").unwrap();
    row["document"]["layers"][0]["visible"] = false.into();
    let mut source = source(&row).await;
    let render = render(&source, 790014, 12);
    let read = source.snapshot_read().unwrap();
    let issuer = read.lease_identity().unwrap().0;
    assert!(!read.get().assets.is_empty());
    assert!(prepare(render, read.get()));
    let effects = reconcile(Some(render), || Ok((read, Some(lease))));
    let (slot, job) = match effects.last().unwrap() {
        Effect::SpawnJob { job, input, .. } => (usize::from(u16::from_le_bytes(input[1..3].try_into().unwrap())), *job),
        _ => panic!("expected a mounted job"),
    };
    let mut worker = factory(job, &input(slot, identity(render), job), None).unwrap();
    let fuel: u64 = std::env::var("DRAW_HYDRATION_FUEL").ok().and_then(|value|value.parse().ok()).unwrap_or(4096);
    worker.caller.renew_each_turn(fuel, 1 << 24);
    println!("fuel {} work_stock {} grant items {} copy {} capacity {} release {} depth {}", fuel,1<<24,TEST_GRANT.maximum_items,TEST_GRANT.maximum_copy_bytes,TEST_GRANT.maximum_capacity_bytes,TEST_GRANT.maximum_release_bytes,TEST_GRANT.maximum_depth);
    let mut published = false;
    for _ in 0..100_000 {
        match step_bounded(&mut worker) {
            JobStep::Running(_) => {},
            JobStep::Done(_) => panic!("cache must be observed before job completion"),
            JobStep::Failed(error) => panic!("hydration failed: {}", String::from_utf8_lossy(&error)),
        }
        published = MOUNTED.with(|registry| registry.borrow().shells[slot].borrow().as_ref().is_some_and(|state| state.hydration_done && state.raster_cache.is_some()));
        if published { break; }
    }
    let observed = MOUNTED.with(|registry| { let registry=registry.borrow(); let owner=registry.shells[slot].borrow(); let state=owner.as_ref().unwrap(); (state.hydration.as_ref().map(|session| session.test_detail()),state.hydration_done,state.scope_scan,state.hydration_read.is_some(),state.hydration_candidate.is_some()) });
    let bound = with_snapshot_raster_lookup(issuer, render.generation.0, render.canonical_base_revision, |cache| cache.is_some());
    println!("hydration observed {:?}, published {}, lookup {}",observed,published,bound);
    worker.cancel();
    worker.finish();
    finish(render.app_instance_id, &mut source);
    assert!(published && bound, "real activation-bound cache did not publish");
}

/** 🧪 Publishes a real visible inline raster through the mounted editor scene. */
#[semio_framework_async_macros::async_test]
async fn mounted_activation_hydration_publishes_visible_inline_raster() {
    struct Active;
    impl semio_plugin_actor_host::requests::ActivationOwner for Active {
        fn activation_is_live(&self) -> bool { true }
    }
    let active = std::sync::Arc::new(Active);
    let lease = semio_plugin::ActivationLease::from_owner(&active);
    let row = rows().into_iter().find(|row| row["name"] == "affine image selection").unwrap();
    let mut source = source(&row).await;
    let render = render(&source, 790023, 14);
    let read = source.snapshot_read().unwrap();
    assert!(!read.get().assets.is_empty());
    assert!(prepare(render, read.get()));
    let effects = reconcile(Some(render), || Ok((read, Some(lease))));
    let (slot, job) = match effects.last().unwrap() {
        Effect::SpawnJob { job, input, .. } => (usize::from(u16::from_le_bytes(input[1..3].try_into().unwrap())), *job),
        _ => panic!("expected a mounted job"),
    };
    let mut worker = factory(job, &input(slot, identity(render), job), None).unwrap();
    let fuel: u64 = std::env::var("DRAW_VISIBLE_FUEL").ok().and_then(|value|value.parse().ok()).unwrap_or(4096);
    worker.caller.renew_each_turn(fuel, 1 << 24);
    let mut completed = false;
    let mut failure = None;
    for _ in 0..100_000 {
        match step_bounded(&mut worker) {
            JobStep::Running(_) => {},
            JobStep::Done(_) => { completed = true; break; },
            JobStep::Failed(error) => { failure = Some(String::from_utf8_lossy(&error).to_string()); break; },
        }
    }
    let state_report = MOUNTED.with(|registry| {let registry=registry.borrow();let owner=registry.shells[slot].borrow();owner.as_ref().map(|state|(state.hydration.as_ref().map(|session|session.test_detail()),state.hydration_done,state.raster_cache.is_some(),state.cache.is_some(),state.raster.is_some(),state.assets.is_some(),state.frame.is_some(),state.artboard_work.is_some(),state.lane.is_some()))});
    println!("visible state {:?}",state_report);
    let visual = with_visual(Some(render), |scene, _, fresh, lane, _| {
        let image = scene.is_some_and(|scene| scene.plan.nodes.iter().any(|node| matches!(&node.content, DocumentSceneContent::Image { .. })));
        (fresh, image, lane.is_some_and(|lane| !lane.lane.is_empty() && !lane.segments.is_empty()))
    });
    if !completed { worker.cancel(); }
    worker.finish();
    finish(render.app_instance_id, &mut source);
    assert!(completed && failure.is_none() && visual == (true, true, true), "completed={completed} failure={failure:?} visual={visual:?}");
}
