/// 🚪️ Saves a pair of `count` edits and opens it under the law's grant, printing the units and time of every phase.
async fn open_saved_pair(law: &serde_json::Value, turn: &str, count: u64) -> std::collections::BTreeMap<String, (u64, std::time::Duration)> {
    let dialect = semio_framework_artifact_reference::ArtifactDialect { artifact_kind: "s.test.member".into(), standard: "1".into(), subset: "*".into() };
    let mut envelope = create_document_envelope::<DemoSnapshot, DemoMutation>("demo/v1", "load-units", DemoSnapshot { n: Some(0) }, None, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    envelope.dialect = Some(dialect.clone());
    let mut store = ArtifactStore::new(envelope, &semio_os_store_testing_doubles::DemoMemberStoreProducer::<_>::new()).await;
    for _ in 0..count {
        apply(&mut store, vec![add(1)]).await;
    }
    let files = print_document_pack(store.envelope()).await.expect("pair prints");
    let history = semio_os_spr::decode_history(&files.spr, &semio_os_spr::DecodeOptions::default()).await.expect("history decodes");
    let (operation, generation) = (semio_framework_job::OperationId(3), semio_framework_job::Generation(5));
    let mut hydration = RetainedPersistedDocumentHydration::<DemoSnapshot, DemoMutation>::from_pack(files.pack.clone(), history, PersistedDocumentHydrationIdentity { id: "load-units".into(), dialect: Some(dialect) }, None, "demo/v1".into(), fixture_demo_owners(), operation, generation, u64::MAX, PersistedDocumentHydrationTarget::Store { generation: 0 }, store.local_actor_id().clone());
    let bytes = |key: &str| usize::try_from(law["grants"][turn][key].as_u64().unwrap()).unwrap();
    let grant = RetainedCloneGrant { maximum_items: bytes("items"), maximum_copy_bytes: bytes("copyBytes"), maximum_capacity_bytes: bytes("capacityBytes"), maximum_release_bytes: bytes("releaseBytes"), maximum_depth: bytes("depth") };
    let stock = RetainedCloneGrant { maximum_items: 1 << 40, maximum_copy_bytes: 1 << 50, maximum_capacity_bytes: 1 << 50, maximum_release_bytes: 1 << 50, maximum_depth: bytes("depth") };
    let mut caller = semio_framework_job::OriginalJobFixtureCaller::admit(operation, generation, stock, || Some(1), u64::MAX, 1 << 50);
    let mut phases = std::collections::BTreeMap::<String, (u64, std::time::Duration)>::new();
    let mut units = 0u64;
    let mut hydrated = None;
    let started = std::time::Instant::now();
    let mut idle = 0u64;
    while units < 50_000_000 {
        let phase = format!("{:?}", hydration.phase);
        let before = std::time::Instant::now();
        let step = caller.turn(grant, |cx| Ok(hydration.step(cx, grant))).expect("one original hydration turn");
        units += 1;
        idle = if caller.receipt() == semio_framework_value::retained_clone::RetainedCloneProgress::default() { idle + 1 } else { 0 };
        assert!(idle < 10_000, "{count} edits: phase {phase} stopped progressing after {units} units; retained owner {:?}", hydration.remaining_owner());
        let row = phases.entry(phase.clone()).or_default();
        row.0 += 1;
        row.1 += before.elapsed();
        match step {
            PersistedDocumentHydrationStep::Pending(_) => {}
            PersistedDocumentHydrationStep::Ready(PersistedDocumentHydrationOutput::Store(store)) => {
                hydrated = Some(*store);
                break;
            }
            PersistedDocumentHydrationStep::Ready(PersistedDocumentHydrationOutput::Envelope(_)) => panic!("a store hydration hands out a store"),
            PersistedDocumentHydrationStep::Rejected(diagnostic) => panic!("hydration refused {count} edits after {units} units: {diagnostic:?}; original failure {:?}; original context failure {:?}; phases {phases:?}", hydration.original_failure.as_ref(), hydration.original_context_failure.as_ref()),
        }
    }
    caller.retire(grant);
    eprintln!("{turn}: edits {count}: pack {} bytes, spr {} bytes, {units} units in {:?}", files.pack.len(), files.spr.len(), started.elapsed());
    for (phase, (steps, spent)) in &phases {
        eprintln!("    {phase}: {steps} units, {spent:?}");
    }
    let hydrated = ArtifactStore(hydrated.expect("hydration converges"), Some(close_test_store::<DemoSnapshot, DemoMutation>));
    assert_eq!(hydrated.snapshot_ref().n, Some(i32::try_from(count).unwrap()));
    assert_eq!(hydrated.0.content_revision(), store.0.content_revision());
    phases
}

/// 📈️ What opening a saved pair costs: the hydration steps of every phase for histories of growing length.
#[semio_framework_async_macros::async_test]
async fn load_units_per_phase_of_a_saved_pair() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for turn in law["grants"].as_object().unwrap().keys() {
        let mut folds = Vec::<(u64, u64)>::new();
        for count in law["edits"].as_array().unwrap().iter().map(|count| count.as_u64().unwrap()) {
            folds.push((count, open_saved_pair(&law, turn, count).await.get("Fold").map_or(0, |row| row.0)));
        }
        let per_edit = folds.windows(2).map(|pair| (pair[1].1 as f64 - pair[0].1 as f64) / (pair[1].0 - pair[0].0) as f64).collect::<Vec<_>>();
        let bound = law["foldPerEditGrowthBound"].as_f64().unwrap();
        for pair in per_edit.windows(2).skip(1) {
            assert!(pair[1] <= pair[0] * bound, "{turn}: fold cost per edit grows with the history: {folds:?} give {per_edit:?} units per edit");
        }
    }
}

/// 📇️ A saved pair carries its head: opening a long history costs about what opening a short one costs.
#[semio_framework_async_macros::async_test]
async fn opening_a_saved_pair_costs_nearly_the_same_for_any_history_length() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let mut totals = Vec::new();
    for count in law["headOpening"]["edits"].as_array().unwrap().iter().map(|count| count.as_u64().unwrap()) {
        totals.push(open_saved_pair(&law, "production", count).await.values().map(|row| row.0).sum::<u64>());
    }
    let bound = law["headOpening"]["growthBound"].as_f64().unwrap();
    assert!((totals[1] as f64) <= totals[0] as f64 * bound, "opening grows with the history: {totals:?} units");
}
