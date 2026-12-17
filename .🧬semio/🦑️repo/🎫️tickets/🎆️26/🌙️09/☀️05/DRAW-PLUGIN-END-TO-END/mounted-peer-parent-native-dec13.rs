/** 🔑 Exercises the peer geometry alias rule before accepting changed raster bytes. */
#[semio_framework_async_macros::async_test]
async fn mounted_peer_parent_keeps_asset_geometry_alias_only_for_unchanged_sources() {
    let row = rows().into_iter().find(|row| row["name"] == "affine image selection").unwrap();
    let mut changed = row.clone();
    changed["document"]["assets"]["shared"]["samples"][0] = serde_json::json!([0, 0, 255, 255]);
    let mut initial = source(&row).await;
    let mut replacement = source(&changed).await;
    let first = render(&initial, 881321, 99);
    let read = initial.snapshot_read().unwrap();
    assert!(prepare_query(identity(first), read.get()));
    let (slot, job) = install(first, read);
    let mut worker = factory(job, &input(slot, identity(first), job), None).unwrap();
    assert!(drive(&mut worker));
    worker.finish();

    let second = render(&initial, first.app_instance_id, 100);
    let read = initial.snapshot_read().unwrap();
    assert!(prepare_query(identity(second), read.get()));
    let (slot, job) = install(second, read);
    let mut worker = factory(job, &input(slot, identity(second), job), None).unwrap();
    let (mut reused, mut finished) = (false, false);
    for _ in 0..100_000 {
        let step = step_bounded(&mut worker);
        reused |= MOUNTED.with(|registry| {
            let registry = registry.borrow();
            let shell = registry.shells[slot].borrow();
            shell.as_ref().and_then(|state| state.delta.as_ref())
                .is_some_and(|delta| delta.roots.is_empty() && !delta.geometry)
        });
        match step {
            JobStep::Running(_) => {}
            JobStep::Done(_) => { finished = true; break; }
            JobStep::Failed(_) => break,
        }
    }
    if !finished { worker.cancel(); }
    worker.finish();

    let third = render(&replacement, first.app_instance_id, 101);
    let read = replacement.snapshot_read().unwrap();
    assert!(prepare_query(identity(third), read.get()));
    let (slot, job) = install(third, read);
    let mut worker = factory(job, &input(slot, identity(third), job), None).unwrap();
    let (mut aliased, mut completed) = (false, false);
    for _ in 0..100_000 {
        match step_bounded(&mut worker) {
            JobStep::Running(_) => {}
            JobStep::Done(_) => { completed = true; break; }
            JobStep::Failed(_) => break,
        }
        aliased |= with_query(identity(third), |_, plan| plan.is_some());
    }
    if !completed { worker.cancel(); }
    worker.finish();
    finish(third.app_instance_id, &mut replacement);
    return_reads(&mut initial);
    for _ in 0..100_000 {
        if store::SpaceMember::close_owned_terminal_is_empty(&initial) { break; }
        physical_turn(TEST_GRANT, |effect| store::SpaceMember::close_owned_step(&mut initial, effect));
    }
    assert!(store::SpaceMember::close_owned_terminal_is_empty(&initial));
    assert!(finished && reused, "unchanged asset geometry lost peer delta reuse");
    assert!(completed && !aliased, "changed raster pixels temporarily aliased the prior scene");
}

/** 🖼 Starts the stronger Viewer projection for a revision published by a geometry query. */
#[semio_framework_async_macros::async_test]
async fn mounted_peer_parent_upgrades_completed_geometry_without_a_revision_change() {
    struct Active;
    impl semio_plugin_actor_host::requests::ActivationOwner for Active {
        fn activation_is_live(&self) -> bool { true }
    }
    let active = std::sync::Arc::new(Active);
    let row = rows().into_iter().find(|row| row["name"] == "affine image selection").unwrap();
    let mut source = source(&row).await;
    let render = render(&source, 881322, 1);
    let read = source.snapshot_read().unwrap();
    assert!(prepare_query(identity(render), read.get()));
    let (slot, job) = install(render, read);
    let mut worker = factory(job, &input(slot, identity(render), job), None).unwrap();
    assert!(drive(&mut worker));
    worker.finish();

    let read = source.snapshot_read().unwrap();
    let requested = prepare_viewer(render, read.get());
    let mut pair = false;
    if requested {
        let activation = semio_plugin::ActivationLease::from_owner(&active);
        let effects = reconcile(Some(render), || Ok((read, Some(activation))));
        let Some(Effect::SpawnJob { job, input, .. }) = effects.last() else { panic!("expected projection job"); };
        let mut worker = factory(*job, input, None).unwrap();
        let finished = drive(&mut worker);
        if !finished { worker.cancel(); }
        worker.finish();
        pair = finished && with_viewer_lanes(render, |layers, sources, _| {
            !layers.lane.is_empty() && !sources.lane.is_empty()
        }) == Some(true);
        let read = source.snapshot_read().unwrap();
        assert!(!prepare_query(identity(render), read.get()), "geometry must not downgrade its published Viewer");
        drop(read);
    } else {
        drop(read);
    }
    finish(render.app_instance_id, &mut source);
    assert!(requested && pair, "same-revision projection upgrade must publish the Viewer pair");
}
