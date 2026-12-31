/// 🧮️ One measured opening of a saved pair: the hydration steps and time of every phase, and why it stopped short.
#[derive(Default)]
struct Opening {
    units: u64,
    spent: std::time::Duration,
    phases: std::collections::BTreeMap<String, (u64, std::time::Duration)>,
    stopped: Option<String>,
    decode_marks: std::collections::BTreeSet<Vec<u64>>,
}

/// 🎛️ The turn grants and history lengths to measure: the law's own, or those `SEMIO_LOAD_GRANT` (a grant name or `items,copy,capacity,release,depth`) and `SEMIO_LOAD_EDITS` (`3,50`) choose for a built test program.
fn load_cases(law: &serde_json::Value, edits: &serde_json::Value) -> (Vec<(String, RetainedCloneGrant)>, Vec<u64>) {
    let grant = |numbers: [usize; 5]| RetainedCloneGrant { maximum_items: numbers[0], maximum_copy_bytes: numbers[1], maximum_capacity_bytes: numbers[2], maximum_release_bytes: numbers[3], maximum_depth: numbers[4] };
    let named = |name: &str| grant(["items", "copyBytes", "capacityBytes", "releaseBytes", "depth"].map(|key| usize::try_from(law["grants"][name][key].as_u64().expect("the law names this grant")).unwrap()));
    let grants = match std::env::var("SEMIO_LOAD_GRANT") {
        Ok(chosen) if chosen.contains(',') => {
            let numbers = chosen.split(',').map(|number| number.trim().parse().expect("a grant number")).collect::<Vec<usize>>();
            vec![(chosen.clone(), grant(numbers.try_into().expect("five grant numbers")))]
        }
        Ok(chosen) => vec![(chosen.clone(), named(&chosen))],
        Err(_) => law["grants"].as_object().unwrap().keys().map(|name| (name.clone(), named(name))).collect(),
    };
    let edits = match std::env::var("SEMIO_LOAD_EDITS") {
        Ok(chosen) => chosen.split(',').map(|count| count.trim().parse().expect("an edit count")).collect(),
        Err(_) => edits.as_array().unwrap().iter().map(|count| count.as_u64().unwrap()).collect(),
    };
    (grants, edits)
}

/// 🚪️ Saves a pair of `count` edits and opens it under one turn grant, printing the units and time of every phase it reached.
async fn open_saved_pair(turn: &str, grant: RetainedCloneGrant, count: u64, batch: usize, by_head: bool) -> Opening {
    let dialect = semio_framework_artifact_reference::ArtifactDialect { artifact_kind: "s.test.member".into(), standard: "1".into(), subset: "*".into() };
    let mut envelope = create_document_envelope::<DemoSnapshot, DemoMutation>("demo/v1", "load-units", DemoSnapshot { n: Some(0) }, None, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    envelope.dialect = Some(dialect.clone());
    let mut store = ArtifactStore::new(envelope, &semio_os_store_testing_doubles::DemoMemberStoreProducer::<_>::new()).await;
    for _ in 0..count {
        apply(&mut store, (0..batch).map(|_| add(1)).collect()).await;
    }
    let files = if by_head { store.snapshot_pack().await } else { print_document_pack(store.envelope()).await }.expect("pair prints");
    let history = semio_os_spr::decode_history(&files.spr, &semio_os_spr::DecodeOptions::default()).await.expect("history decodes");
    let (operation, generation) = (semio_framework_job::OperationId(3), semio_framework_job::Generation(5));
    let mut hydration = RetainedPersistedDocumentHydration::<DemoSnapshot, DemoMutation>::from_pack(files.pack.clone(), history, PersistedDocumentHydrationIdentity { id: "load-units".into(), dialect: Some(dialect) }, None, "demo/v1".into(), fixture_demo_owners(), operation, generation, u64::MAX, PersistedDocumentHydrationTarget::Store { generation: 0 }, store.local_actor_id().clone());
    if by_head {
        let head = semio_os_store_text_io::text_format::current_history_head(&files.spr).await.expect("the saved pair carries its head");
        let snapshot = <DemoSnapshot as ArtifactPack>::decode_pack(&head.state.snapshot).expect("the head snapshot decodes");
        let mut head = Some(HydrationHead { state: head.state, edits: head.edits, snapshot: Some(snapshot) });
        let demand = RetainedPersistedDocumentHydration::<DemoSnapshot, DemoMutation>::head_offer_demand();
        let offer_grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
        assert_eq!(hydration.offer_history_head(&mut head, offer_grant).0, semio_os_store_document::persisted_document_hydration::HeadOfferV1::Accepted, "hydration takes the head");
        assert!(head.is_none());
    }
    let stock = RetainedCloneGrant { maximum_items: 1 << 40, maximum_copy_bytes: 1 << 50, maximum_capacity_bytes: 1 << 50, maximum_release_bytes: 1 << 50, maximum_depth: grant.maximum_depth };
    let mut caller = semio_framework_job::OriginalJobFixtureCaller::admit(operation, generation, stock, || Some(1), u64::MAX, 1 << 50);
    caller.retain_dispatch().expect("original load dispatch");
    let mut decoder = caller.admitted_decoder();
    let mut opening = Opening::default();
    let mut hydrated = None;
    let started = std::time::Instant::now();
    let mut idle = 0u64;
    while hydrated.is_none() && opening.stopped.is_none() {
        let phase = format!("{:?}", hydration.phase);
        let before = std::time::Instant::now();
        let step = caller.turn_with_decoder(grant, &mut decoder, |cx| Ok(hydration.step(cx, grant)));
        opening.units += 1;
        if phase.starts_with("DecodeForward") || phase.starts_with("DecodeInverse") {
            opening.decode_marks.insert(hydration.progress_mark().to_vec());
        }
        idle = if caller.receipt() == semio_framework_value::retained_clone::RetainedCloneProgress::default() { idle + 1 } else { 0 };
        let row = opening.phases.entry(phase.clone()).or_default();
        row.0 += 1;
        row.1 += before.elapsed();
        match step {
            Ok(PersistedDocumentHydrationStep::Pending(_)) if idle < 10_000 && opening.units < 50_000_000 => {}
            Ok(PersistedDocumentHydrationStep::Pending(_)) => {
                let capacity = std::mem::size_of::<<DemoMutation as protocol::io::OpBinaryReceiving>::Receiving>();
                let demand = semio_framework_job::OriginalConstructionDemand { items: 1, copy_bytes: capacity + 2 * std::mem::size_of::<Option<Box<<DemoMutation as protocol::io::OpBinaryReceiving>::Receiving>>>(), capacity_bytes: capacity, release_bytes: 0, depth: 2 };
                let floor = semio_framework_job::original_construction_step_floor::<Box<<DemoMutation as protocol::io::OpBinaryReceiving>::Receiving>>(demand);
                opening.stopped = Some(format!("{} in {phase}; retained owner {:?}; {}; one mutation admission needs at least {floor:?}", if idle < 10_000 { "unit limit" } else { "no progress" }, hydration.remaining_owner(), hydration.diagnostic()));
            }
            Ok(PersistedDocumentHydrationStep::Ready(PersistedDocumentHydrationOutput::Store(store))) => hydrated = Some(*store),
            Ok(PersistedDocumentHydrationStep::Ready(PersistedDocumentHydrationOutput::Envelope(_))) => panic!("a store hydration hands out a store"),
            Ok(PersistedDocumentHydrationStep::Rejected(diagnostic)) => opening.stopped = Some(format!("refused in {phase}: {diagnostic:?}; {:?}; {:?}; {}", hydration.original_failure.as_ref(), hydration.original_context_failure.as_ref(), hydration.diagnostic())),
            Err(failure) => opening.stopped = Some(format!("turn failed in {phase}: {failure:?}; {}", hydration.diagnostic())),
        }
    }
    opening.spent = started.elapsed();
    match hydrated {
        Some(hydrated) => {
            caller.close_decoder(&mut decoder, grant);
            caller.retire(grant);
            let hydrated = ArtifactStore(hydrated, Some(close_test_store::<DemoSnapshot, DemoMutation>));
            if hydrated.snapshot_ref().n != Some(i32::try_from(count).unwrap() * i32::try_from(batch).unwrap()) || hydrated.0.content_revision() != store.0.content_revision() {
                opening.stopped = Some("the opened document differs from the saved one".into());
            }
        }
        None => {
            std::mem::forget(hydration);
            std::mem::forget(decoder);
            std::mem::forget(caller);
        }
    }
    eprintln!("{turn}: edits {count}: pack {} bytes, spr {} bytes, {} units in {:?}, stopped: {}", files.pack.len(), files.spr.len(), opening.units, opening.spent, opening.stopped.as_deref().unwrap_or("no"));
    for (phase, (steps, spent)) in &opening.phases {
        eprintln!("    {phase}: {steps} units, {spent:?}");
    }
    opening
}

/// 📈️ What opening a saved pair costs: the hydration steps of every phase for histories of growing length.
#[semio_framework_async_macros::async_test]
async fn load_units_per_phase_of_a_saved_pair() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let (grants, edits) = load_cases(&law, &law["edits"]);
    let bound = law["foldPerEditGrowthBound"].as_f64().unwrap();
    let mut failures = Vec::new();
    for (turn, grant) in grants {
        let mut folds = Vec::<(u64, u64)>::new();
        for by_head in [false, true] {
            for &count in &edits {
                let label = if by_head { format!("{turn} by head") } else { format!("{turn} by replay") };
                let opening = open_saved_pair(&turn, grant, count, 1, by_head).await;
                eprintln!("{label}: edits {count}: {} units in {:?}", opening.units, opening.spent);
                match opening.stopped {
                    Some(reason) => failures.push(format!("{label}: {count} edits: {reason}")),
                    None if !by_head => folds.push((count, opening.phases.get("Fold").map_or(0, |row| row.0))),
                    None => {}
                }
            }
        }
        let per_edit = folds.windows(2).map(|pair| (pair[1].1 as f64 - pair[0].1 as f64) / (pair[1].0 as f64 - pair[0].0 as f64)).collect::<Vec<_>>();
        if per_edit.windows(2).skip(1).any(|pair| pair[1] > pair[0] * bound) {
            failures.push(format!("{turn}: fold cost per edit grows with the history: {folds:?} give {per_edit:?} units per edit"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// 📇️ A saved pair carries its head: opening a long history costs about what opening a short one costs.
#[semio_framework_async_macros::async_test]
async fn opening_a_saved_pair_costs_nearly_the_same_for_any_history_length() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let (grants, edits) = load_cases(&law, &law["headOpening"]["edits"]);
    let bound = law["headOpening"]["growthBound"].as_f64().unwrap();
    let (turn, grant) = grants.into_iter().find(|(turn, _)| turn != "minimum").expect("a production grant");
    let mut openings = Vec::new();
    for &count in &edits {
        openings.push(open_saved_pair(&turn, grant, count, 1, true).await);
    }
    assert!(openings.iter().all(|opening| opening.stopped.is_none()), "every length opens");
    let totals = openings.iter().map(|opening| opening.units).collect::<Vec<_>>();
    assert!((totals[totals.len() - 1] as f64) <= totals[0] as f64 * bound, "opening grows with the history: {totals:?} units");
}

/// 📇️ A hydration that opens a saved pair by its head hands out the store a replaying one does, in fewer units. Both
/// openings are checked against the saved document's state and revision.
#[semio_framework_async_macros::async_test]
async fn hydration_by_head_equals_hydration_by_replay_for_fewer_units() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let (grants, edits) = load_cases(&law, &law["headAgainstReplay"]);
    for (turn, grant) in grants {
        for &count in &edits {
            let replayed = open_saved_pair(&turn, grant, count, 1, false).await;
            let headed = open_saved_pair(&turn, grant, count, 1, true).await;
            assert_eq!((replayed.stopped.as_deref(), headed.stopped.as_deref()), (None, None), "{turn}: {count} edits");
            assert!(headed.units < replayed.units, "{turn}: {count} edits open in {} units by head and {} by replay", headed.units, replayed.units);
        }
    }
}

/// 🧍️ The progress witness moves while one mutation is received, so a long edit never reads as standing still.
#[semio_framework_async_macros::async_test]
async fn the_progress_mark_moves_while_one_mutation_is_received() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let (grants, _) = load_cases(&law, &law["edits"]);
    let minimum = usize::try_from(law["receivingMarksPerEdit"].as_u64().unwrap()).unwrap();
    for (turn, grant) in grants {
        let opening = open_saved_pair(&turn, grant, 1, 1, false).await;
        assert_eq!(opening.stopped, None, "{turn}");
        assert!(opening.decode_marks.len() >= minimum, "{turn}: one edit was received under {} progress marks", opening.decode_marks.len());
    }
}

/// 📚️ One edit of many mutations opens in units proportional to its mutations: a tenfold batch costs at most the bounded
/// multiple of the units per mutation of the small one.
#[semio_framework_async_macros::async_test]
async fn opening_one_batched_edit_costs_units_linear_in_its_mutations() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let (grants, _) = load_cases(&law, &law["edits"]);
    let batches = law["batches"]["mutations"].as_array().unwrap().iter().map(|batch| usize::try_from(batch.as_u64().unwrap()).unwrap()).collect::<Vec<_>>();
    let bound = law["batches"]["perMutationGrowthBound"].as_f64().unwrap();
    for (turn, grant) in grants {
        for by_head in [false, true] {
            let mut per_mutation = Vec::new();
            for &batch in &batches {
                let opening = open_saved_pair(&turn, grant, 1, batch, by_head).await;
                assert_eq!(opening.stopped, None, "{turn}: one edit of {batch} mutations");
                eprintln!("{turn} by_head={by_head}: batch {batch}: {:.1} units per mutation", opening.units as f64 / batch as f64);
                per_mutation.push(opening.units as f64 / batch as f64);
            }
            assert!(per_mutation.last() <= per_mutation.first().map(|first| first * bound).as_ref(), "{turn} by_head={by_head}: units per mutation {per_mutation:?}");
        }
    }
}
