/// 🎬️ Fixture scenarios, sessions and drafts: every fixture scenario status, the open session that freezes document verbs and the draft kept across cancel and a remote edit.

/// ⚖️ LAW: every fixture scenario ends in its status and renders its body; accepted verbs never error, the committed
/// document only changes through a commit, and pending/superseded/withdrawn rows are exactly the fixture's.
#[semio_framework_async_macros::async_test]
async fn every_fixture_scenario_reaches_its_status_body_and_rows() {
    let mut original_caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original external fixture caller admission");let mut original_context=original_caller.context();let cx=&mut original_context;let result=async{

    let (mounted_policy,maximum_identity_bytes)=original_time_travel_fixture_caller();
    let mut observer=|_|true;
    let mut identity=semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(maximum_identity_bytes,&mut observer as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).unwrap();
    let fixture = fixture();
    for scenario in fixture["scenarios"].as_array().expect("scenarios") {
        let id = text(&scenario["id"]);
        let mut app = seeded_app(&fixture, mounted_policy, &mut identity).await;
        let generation = app.stores.store.generation();
        let mut commits = false;
        for step in scenario["steps"].as_array().expect("steps") {
            commits |= step.get("commit").is_some();
            if let Some(result) = run_step(&mut app, &fixture, step, mounted_policy, &mut identity,cx).await {
                assert_eq!(rejected(&result), None, "{id}: step {step} was refused: {:?}", result.output);
            }
        }
        if commits { pump_until(&mut app, "the finalize retires", |app| !app.time_travel.has_pending_work(), mounted_policy, &mut identity,cx).await; }
        let status = app.time_travel.status();
        match scenario["status"].as_object() {
            None => assert!(status.is_none(), "{id}: the session closed"),
            Some(expected) => {
                let status = status.unwrap_or_else(|| panic!("{id}: a session is open"));
                assert_eq!(serde_json::to_value(status.stage).expect("stage"), expected["stage"], "{id}: stage");
                assert_eq!(status.blocking, expected["blocking"].as_bool().expect("blocking"), "{id}: blocking");
                assert_eq!(u64::from(status.accepted_count), expected["acceptedCount"].as_u64().expect("accepted"), "{id}: accepted drafts");
                let problem = expected.get("nextProblem").and_then(Value::as_u64).map(|index| seeded_mutation(&app, index as usize));
                assert_eq!(status.next_problem.as_ref().map(|problem| (problem.mutation_id.clone(), problem.store.clone())), problem.map(|mutation| (mutation, None)), "{id}: the next problem");
                assert_eq!(status.next_problem.is_some(), status.blocking, "{id}: a review names its next problem exactly while it blocks");
            }
        }
        if let Some(refusal) = scenario.get("finalizeRefusal") {
            assert_eq!(app.time_travel.session().finalize_refusal().map(|refusal| refusal.code()), refusal.as_str(), "{id}: finalize refusal");
        }
        assert_eq!(render_body(&mut app,cx).await.contains(text(&scenario["body"])), true, "{id}: body {}", render_body(&mut app,cx).await);
        if !commits {
            assert_eq!(app.stores.store.generation(), generation, "{id}: no commit, no store change");
        }
        let patch = app.render_ctx().history_patch(true).await.expect("history patch");
        let rows: Vec<&semio_framework::kernel::HistoryMutationEntry> = patch.upserts.iter().rev().flat_map(|entry| entry.mutations.iter()).collect();
        let mutations: Vec<String> = (0..fixture["seed"].as_array().expect("seed").len()).map(|index| seeded_mutation(&app, index)).collect();
        for (key, flag) in [("pending", 0usize), ("superseded", 1), ("withdrawn", 2)] {
            let Some(expected) = scenario.get(key).and_then(Value::as_array) else { continue };
            let expected: Vec<&str> = expected.iter().map(|index| mutations[index.as_u64().expect("index") as usize].as_str()).collect();
            let actual: Vec<&str> = rows.iter().filter(|row| [row.pending, row.superseded, row.withdrawn][flag]).map(|row| row.mutation_id.as_str()).collect();
            assert_eq!(actual, expected, "{id}: {key} rows");
        }
        if let Some(name) = scenario["alternative"].as_str() {
            let envelope = app.stores.store.envelope();
            let alternative = envelope.vcs.alternatives.iter().find(|alternative| alternative.name == name).unwrap_or_else(|| panic!("{id}: alternative {name} exists"));
            assert_eq!(envelope.active_alternative_id.as_deref(), Some(alternative.id.as_str()), "{id}: the new alternative is active");
            assert!(app.stores.store.supersessions().values().all(|supersession| supersession.scope.as_deref() == Some(alternative.id.as_str())), "{id}: the supersession is scoped to the new alternative");
        }
        if scenario["superseded"].as_array().is_some_and(|superseded| !superseded.is_empty()) && scenario["alternative"].is_null() {
            assert!(app.stores.store.supersessions().values().all(|supersession| supersession.scope.is_none()), "{id}: overwrite is unscoped");
        }
        pump_until(&mut app, "retirement settles", |app| !app.time_travel.has_pending_work(), mounted_policy, &mut identity,cx).await;
        close(&mut app,cx);
    }

    }.await;let fuel=cx.fuel_remaining();drop(original_context);original_caller.retire(fuel).expect("original external fixture paid terminal retirement");result
}

/// ⚖️ LAW: while a history edit is open, artifact emits, child emits and history-lane verbs are refused with
/// `timeTravel.frozen`; view verbs keep working; a stale generation and an invalid input value are silent refusals
/// that leave the draft untouched.
#[semio_framework_async_macros::async_test]
async fn an_open_session_freezes_document_verbs_and_refuses_stale_or_invalid_drafts() {
    let mut original_caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original external fixture caller admission");let mut original_context=original_caller.context();let cx=&mut original_context;let result=async{

    let (mounted_policy,maximum_identity_bytes)=original_time_travel_fixture_caller();
    let mut observer=|_|true;
    let mut identity=semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(maximum_identity_bytes,&mut observer as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).unwrap();
    let fixture = fixture();
    let refusals = &fixture["refusals"];
    let mut app = seeded_app(&fixture, mounted_policy, &mut identity).await;
    run_step(&mut app, &fixture, &serde_json::json!({ "begin": 0 }), mounted_policy, &mut identity,cx).await;
    let emitted = app.dispatch_ctx().dispatch_emit("setCount", Emit::<TestMutation, TestConfigMutation, NoDraftMutation> { artifact_mutations: vec![SetCount { value: 3 }.into()], ..Default::default() }, &meta(&fixture), &mut semio_plugin_testing_laws::artifact_app_laws::fixture_identity()).await;
    assert_eq!(emitted.err().map(|fault| fault.code), Some(FaultCode::new(text(&refusals["frozen"]))), "an artifact emit is frozen");
    for action in refusals["frozenVerbs"].as_array().expect("frozen verbs") {
        let refused = dispatch(&mut app, text(action), None, &meta(&fixture), mounted_policy, &mut identity, cx).await;
        assert_eq!(refused.err().map(|fault| fault.code), Some(FaultCode::new(text(&refusals["frozen"]))), "{action} is frozen");
    }
    let filtered = dispatch(&mut app, SET_HISTORY_COMMAND_FILTER_ACTION_ID, Some(DslValue::object([("value".to_string(), DslValue::String("all".into()))])), &meta(&fixture), mounted_policy, &mut identity, cx).await;
    assert!(filtered.is_ok(), "a view verb keeps working: {filtered:?}");
    let generation = app.time_travel.session().generation;
    let stale = verb(&mut app, &fixture, "historyEditInput", vec![("path".into(), DslValue::String("/value".into())), ("value".into(), DslValue::uint(9)), ("generation".into(), DslValue::uint(u64::from(generation) + 1))], mounted_policy, &mut identity, cx).await;
    assert_eq!(rejected(&stale), Some(text(&refusals["stale"])));
    let invalid = verb(&mut app, &fixture, "historyEditInput", vec![("path".into(), DslValue::String("/value".into())), ("value".into(), dsl(&refusals["invalidInputValue"]))], mounted_policy, &mut identity, cx).await;
    assert_eq!(rejected(&invalid), Some(text(&refusals["invalidInput"])));
    assert!(app.time_travel.editor().is_some_and(|editor| editor.refused.is_some()), "the refused value names its reason on the editor");
    assert_eq!(app.time_travel.session().generation, generation, "refusals leave the session untouched");
    let history = render_history(&mut app, Locale::De,cx).await;
    assert!(find_node(&history, "framework.history.timeTravel").is_some(), "the band leads the history body");
    assert!(find_node(&history, "framework.history.editor").is_some(), "the draft editor is shown while editing");
    assert!(find_node(&history, "framework.history.editor.input.value").is_some(), "the input's control is derived from its descriptor");
    assert!(history.to_string().contains("Verlaufsbearbeitung"), "German copy in a German shell");
    verb(&mut app, &fixture, "historyEditExit", Vec::new(), mounted_policy, &mut identity, cx).await;
    assert!(dispatch(&mut app, "undo", None, &meta(&fixture), mounted_policy, &mut identity, cx).await.is_ok(), "exit lifts the freeze");
    pump_until(&mut app, "retirement settles", |app| !app.time_travel.has_pending_work(), mounted_policy, &mut identity,cx).await;
    close(&mut app,cx);

    }.await;let fuel=cx.fuel_remaining();drop(original_context);original_caller.retire(fuel).expect("original external fixture paid terminal retirement");result
}

/// 🌐️ Delivers one remote `SetCount` edit to `app` through its probe backbone and ingests it.
async fn ingest_remote_edit(app: &mut ToyApp, probe: &mut MemoryBackbone, mounted_policy: semio_plugin_mounted_owner::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, cx: &mut semio_framework_job::StepContext<'_>) {
    let mut remote = artifact_app_laws::new_registered_app::<ToyHistoryApp, _>(toy_manifest(), protocol::ActorId("remote".into()), mounted_policy, identity).await;
    let (remote_backbone, mut remote_probe) = MemoryBackbone::pair("time-travel-queued-peer", "time-travel-queued-peer").await;
    remote.attach_backbone(store::os_store::backbone::Backbones::Memory(remote_backbone)).await.expect("attach remote probe");
    remote.stores.store.dispatch(ArtifactCommand::Apply { mutations: vec![SetCount { value: 9 }.into()], transaction: None }, &mut semio_plugin_testing_laws::artifact_app_laws::fixture_identity()).await.expect("remote edit");
    for message in remote_probe.receive().await.expect("remote outbox").into_iter().filter(|message| matches!(message, BackboneMessage::Mutations { .. })) {
        probe.send(message).await.expect("forward remote edit");
    }
    let generation = app.stores.store.generation();
    app.tick_backbone(&mut semio_plugin_testing_laws::artifact_app_laws::fixture_identity(), cx).await.expect("ingest remote edit");
    assert!(app.stores.store.generation() > generation, "the remote edit is ingested");
    drop(remote_probe);
    close(&mut remote, cx);
}

/// ⚖️ LAW: a base move while the draft preview is still live never drops the preview of the new base: its effect stays
/// queued on the ledger (pending work, cancellation requested first) until the old owner closed, then shows.
#[semio_framework_async_macros::async_test]
async fn a_base_move_during_a_live_preview_queues_and_then_shows_the_preview_of_the_new_base() {
    let mut original_caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original external fixture caller admission");let mut original_context=original_caller.context();let cx=&mut original_context;let result=async{

    let (mounted_policy,maximum_identity_bytes)=original_time_travel_fixture_caller();
    let mut observer=|_|true;
    let mut identity=semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(maximum_identity_bytes,&mut observer as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).unwrap();
    let fixture = fixture();
    let mut app = seeded_app(&fixture, mounted_policy, &mut identity).await;
    let (backbone, mut probe) = MemoryBackbone::pair("time-travel-queued", "time-travel-queued").await;
    app.attach_backbone(store::os_store::backbone::Backbones::Memory(backbone)).await.expect("attach probe backbone");
    run_step(&mut app, &fixture, &serde_json::json!({ "begin": 1 }), mounted_policy, &mut identity, cx).await;
    let acting = ActionMeta { view_state: meta(&fixture).view_state, ..artifact_app_laws::meta(app.stores.store.local_actor_id().0.as_str()) };
    let args = DslValue::Object(vec![("path".into(), DslValue::String("/value".into())), ("value".into(), DslValue::String("b".into()))]);
    let input = dispatch(&mut app, "historyEditInput", Some(args), &acting, mounted_policy, &mut identity, cx).await.expect("the input is admitted");
    assert_eq!(rejected(&input), None);
    assert!(app.time_travel.preview_live(), "the draft preview is still running when the base moves");
    ingest_remote_edit(&mut app, &mut probe, mounted_policy, &mut identity, cx).await;
    let queued = std::cell::Cell::new(false);
    pump_until(&mut app, "the queued preview of the new base shows", |app| {
        queued.set(queued.get() | !app.time_travel.queued.is_empty());
        app.time_travel.queued.is_empty() && !app.time_travel.preview_live() && app.time_travel.preview_progress().is_none() && app.time_travel.session().base.content_revision == app.stores.store.content_revision()
    }, mounted_policy, &mut identity, cx).await;
    assert!(queued.get(), "the preview effect was queued, never dropped, while the old owner settled");
    assert_eq!(app.time_travel.session().stage, TimeTravelStage::Editing);
    assert!(render_body(&mut app, cx).await.contains("label=b"), "the preview of the new base shows the draft");
    verb(&mut app, &fixture, "historyEditExit", Vec::new(), mounted_policy, &mut identity, cx).await;
    pump_until(&mut app, "retirement settles", |app| !app.time_travel.has_pending_work(), mounted_policy, &mut identity, cx).await;
    drop(probe);
    close(&mut app, cx);

    }.await;let fuel=cx.fuel_remaining();drop(original_context);original_caller.retire(fuel).expect("original external fixture paid terminal retirement");result
}

/// ⚖️ LAW: a base move while the Report replay is still live never drops the replacement replay: it stays queued until
/// the old replay closed, then replays the kept drafts over the new base and the reviewed head keeps the draft.
#[semio_framework_async_macros::async_test]
async fn a_base_move_during_a_live_replay_queues_and_then_replays_the_new_base() {
    let mut original_caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original external fixture caller admission");let mut original_context=original_caller.context();let cx=&mut original_context;let result=async{

    let (mounted_policy,maximum_identity_bytes)=original_time_travel_fixture_caller();
    let mut observer=|_|true;
    let mut identity=semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(maximum_identity_bytes,&mut observer as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).unwrap();
    let fixture = fixture();
    let mut app = seeded_app(&fixture, mounted_policy, &mut identity).await;
    let (backbone, mut probe) = MemoryBackbone::pair("time-travel-queued-replay", "time-travel-queued-replay").await;
    app.attach_backbone(store::os_store::backbone::Backbones::Memory(backbone)).await.expect("attach probe backbone");
    for step in [serde_json::json!({ "begin": 1 }), serde_json::json!({ "input": { "path": "/value", "value": "b" } }), serde_json::json!({ "accept": null })] {
        run_step(&mut app, &fixture, &step, mounted_policy, &mut identity, cx).await;
    }
    assert!(app.time_travel.replaying() && app.time_travel.session().stage == TimeTravelStage::Replaying, "the replay is still running when the base moves");
    ingest_remote_edit(&mut app, &mut probe, mounted_policy, &mut identity, cx).await;
    let queued = std::cell::Cell::new(false);
    pump_until(&mut app, "the queued replay of the new base completes", |app| {
        queued.set(queued.get() | !app.time_travel.queued.is_empty());
        app.time_travel.queued.is_empty() && app.time_travel.session().stage == TimeTravelStage::Reviewing && app.time_travel.session().report.is_some() && app.time_travel.session().base.content_revision == app.stores.store.content_revision()
    }, mounted_policy, &mut identity, cx).await;
    assert!(queued.get(), "the replay effect was queued, never dropped, while the old replay closed");
    assert!(render_body(&mut app, cx).await.contains("label=b"), "the replayed head keeps the draft over the new base");
    verb(&mut app, &fixture, "historyEditExit", Vec::new(), mounted_policy, &mut identity, cx).await;
    pump_until(&mut app, "retirement settles", |app| !app.time_travel.has_pending_work(), mounted_policy, &mut identity, cx).await;
    drop(probe);
    close(&mut app, cx);

    }.await;let fuel=cx.fuel_remaining();drop(original_context);original_caller.retire(fuel).expect("original external fixture paid terminal retirement");result
}

/// ⚖️ LAW: cancelling a running replay keeps the drafts and reviews without a report; a remote edit arriving while
/// reviewing moves the base and replays again, and the reviewed head includes the remote edit.
#[semio_framework_async_macros::async_test]
async fn cancel_keeps_drafts_and_a_remote_edit_replays_again() {
    let mut original_caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original external fixture caller admission");let mut original_context=original_caller.context();let cx=&mut original_context;let result=async{

    let (mounted_policy,maximum_identity_bytes)=original_time_travel_fixture_caller();
    let mut observer=|_|true;
    let mut identity=semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(maximum_identity_bytes,&mut observer as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).unwrap();
    let fixture = fixture();
    let mut app = seeded_app(&fixture, mounted_policy, &mut identity).await;
    let (backbone, mut probe) = MemoryBackbone::pair("time-travel-remote", "time-travel-remote").await;
    app.attach_backbone(store::os_store::backbone::Backbones::Memory(backbone)).await.expect("attach probe backbone");
    for step in [serde_json::json!({ "begin": 1 }), serde_json::json!({ "input": { "path": "/value", "value": "b" } }), serde_json::json!({ "accept": null })] {
        run_step(&mut app, &fixture, &step, mounted_policy, &mut identity,cx).await;
    }
    let cancelled = verb(&mut app, &fixture, "historyEditCancelReplay", Vec::new(), mounted_policy, &mut identity, cx).await;
    assert_eq!(rejected(&cancelled), None);
    assert_eq!(app.time_travel.session().stage, TimeTravelStage::Reviewing);
    assert!(app.time_travel.session().report.is_none() && app.time_travel.session().accepted.len() == 1, "the draft stays, no report");
    let status = app.time_travel.status().expect("a reviewing session");
    assert_eq!(
        (status.review, status.rerunnable, status.fault.as_deref()),
        (Some(semio_framework::kernel::HistoryTimeTravelReview::NeedsReplay), true, Some(semio_framework_time_travel::TIME_TRAVEL_CANCELLED_CODE)),
        "a cancelled replay needs a rerun, never reads as no changes"
    );
    let history = render_history(&mut app, Locale::En,cx).await;
    assert!(find_node(&history, "framework.history.timeTravel.rerun").is_some_and(|rerun| rerun["disabled"] != Value::Bool(true)), "the band offers Replay again");
    let rerun = verb(&mut app, &fixture, "historyEditRerun", Vec::new(), mounted_policy, &mut identity, cx).await;
    assert_eq!(rejected(&rerun), None);
    assert_eq!(app.time_travel.session().stage, TimeTravelStage::Replaying, "rerun replays the kept drafts");
    run_step(&mut app, &fixture, &serde_json::json!({ "replay": "clean" }), mounted_policy, &mut identity,cx).await;
    assert_eq!(app.time_travel.status().and_then(|status| status.review), Some(semio_framework::kernel::HistoryTimeTravelReview::Ready));
    let mut remote = artifact_app_laws::new_registered_app::<ToyHistoryApp, _>(toy_manifest(), protocol::ActorId("remote".into()), mounted_policy, &mut identity).await;
    let (remote_backbone, mut remote_probe) = MemoryBackbone::pair("time-travel-remote-peer", "time-travel-remote-peer").await;
    remote.attach_backbone(store::os_store::backbone::Backbones::Memory(remote_backbone)).await.expect("attach remote probe");
    assert_eq!(remote.stores.store.local_actor_id(), &protocol::ActorId("remote".into()));
    remote.stores.store.dispatch(ArtifactCommand::Apply { mutations: vec![SetCount { value: 9 }.into()], transaction: None }, &mut semio_plugin_testing_laws::artifact_app_laws::fixture_identity()).await.expect("remote edit");
    for message in remote_probe.receive().await.expect("remote outbox").into_iter().filter(|message| matches!(message, BackboneMessage::Mutations { .. })) {
        probe.send(message).await.expect("forward remote edit");
    }
    let generation = app.stores.store.generation();
    app.tick_backbone(&mut semio_plugin_testing_laws::artifact_app_laws::fixture_identity(), cx).await.expect("ingest remote edit");
    assert!(app.stores.store.generation() > generation, "the remote edit is ingested while the session reviews");
    pump_until(&mut app, "the moved base replays again", |app| app.time_travel.session().stage == TimeTravelStage::Reviewing && app.time_travel.session().report.is_some() && app.time_travel.session().base.content_revision == app.stores.store.content_revision(), mounted_policy, &mut identity,cx)
        .await;
    assert!(render_body(&mut app,cx).await.contains("label=b"), "the replayed head keeps the draft");
    verb(&mut app, &fixture, "historyEditExit", Vec::new(), mounted_policy, &mut identity, cx).await;
    pump_until(&mut app, "retirement settles", |app| !app.time_travel.has_pending_work(), mounted_policy, &mut identity,cx).await;
    drop((probe, remote_probe));
    close(&mut app,cx);
    close(&mut remote,cx);

    }.await;let fuel=cx.fuel_remaining();drop(original_context);original_caller.retire(fuel).expect("original external fixture paid terminal retirement");result
}

/// 🔁️ Drives `turns` driver turns (all until idle when `None`) and answers whether the replay finished in them and whether a full body refresh followed that edge.
async fn drive_replay_turns(app: &mut ToyApp, what: &str, turns: Option<usize>, mounted_policy: semio_plugin_mounted_owner::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, cx: &mut semio_framework_job::StepContext<'_>) -> (bool, bool) {
    let (mut finished, mut refreshed, mut spent) = (false, false, 0usize);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while std::time::Instant::now() < deadline {
        let idle = !app.time_travel.has_pending_work() && !app.time_travel.is_ui_dirty();
        if turns.map_or(idle, |turns| spent >= turns || idle && app.time_travel.session().stage != TimeTravelStage::Replaying) {
            return (finished, refreshed);
        }
        let before = app.time_travel.session().stage;
        app.advance_typed_operation_publication(identity, cx).await.unwrap_or_else(|fault| panic!("{what}: driver turn faulted: {fault:?}"));
        collect_original_history_command_receipt(app);
        spent += 1;
        finished |= before == TimeTravelStage::Replaying && app.time_travel.session().stage == TimeTravelStage::Reviewing;
        while let Some(progress) = app.take_typed_operation_ui_progress() {
            refreshed |= finished && matches!(progress.ui_scope, UiDirtyScope::Full);
        }
    }
    panic!("{what} never settled; stage {:?}", app.time_travel.session().stage);
}

/// ⚖️ LAW: a replay cancelled after any number of turns, any number of times, and then replayed again never faults and projects the
/// edited preview exactly like an uninterrupted replay — its finished head refreshes every body, since the cancel dropped the draft preview
/// the window showed, so the head swap alone moves no shown document.
#[semio_framework_async_macros::async_test]
async fn a_replay_cancelled_at_every_step_and_run_again_projects_the_edit_like_an_uninterrupted_one() {
    let mut original_caller=semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original external fixture caller admission");let mut original_context=original_caller.context();let cx=&mut original_context;let result=async{

    let (mounted_policy,maximum_identity_bytes)=original_time_travel_fixture_caller();
    let mut observer=|_|true;
    let mut identity=semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority::new(maximum_identity_bytes,&mut observer as &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>).unwrap();
    let fixture = fixture();
    let steps = [serde_json::json!({ "begin": 1 }), serde_json::json!({ "input": { "path": "/value", "value": "b" } }), serde_json::json!({ "accept": null })];
    let mut baseline = seeded_app(&fixture, mounted_policy, &mut identity).await;
    for step in &steps {
        run_step(&mut baseline, &fixture, step, mounted_policy, &mut identity, cx).await;
    }
    let (finished, refreshed) = drive_replay_turns(&mut baseline, "the uninterrupted replay", None, mounted_policy, &mut identity, cx).await;
    assert!(finished && refreshed, "an uninterrupted replay refreshes every body when it finishes");
    let expected = render_body(&mut baseline, cx).await;
    assert!(expected.contains("label=b"), "the uninterrupted replay shows the edit");
    verb(&mut baseline, &fixture, "historyEditExit", Vec::new(), mounted_policy, &mut identity, cx).await;
    pump_until(&mut baseline, "retirement settles", |app| !app.time_travel.has_pending_work(), mounted_policy, &mut identity, cx).await;
    close(&mut baseline, cx);
    let mut cancelled = 0usize;
    for turns in 0..256usize {
        let mut app = seeded_app(&fixture, mounted_policy, &mut identity).await;
        for step in &steps {
            run_step(&mut app, &fixture, step, mounted_policy, &mut identity, cx).await;
        }
        let (finished, _) = drive_replay_turns(&mut app, "the turns before the cancel", Some(turns), mounted_policy, &mut identity, cx).await;
        if finished {
            verb(&mut app, &fixture, "historyEditExit", Vec::new(), mounted_policy, &mut identity, cx).await;
            pump_until(&mut app, "retirement settles", |app| !app.time_travel.has_pending_work(), mounted_policy, &mut identity, cx).await;
            close(&mut app, cx);
            assert!(cancelled > 0, "no cancel of the scan took effect");
            return;
        }
        let mut early = false;
        for cycle in 0..2usize {
            let result = verb(&mut app, &fixture, "historyEditCancelReplay", Vec::new(), mounted_policy, &mut identity, cx).await;
            assert_eq!(rejected(&result), None, "the cancel after {turns} turns (cycle {cycle}) was refused");
            cancelled += 1;
            drive_replay_turns(&mut app, "the cancelled replay retires", None, mounted_policy, &mut identity, cx).await;
            assert_eq!(app.time_travel.session().stage, TimeTravelStage::Reviewing, "the cancel after {turns} turns reviews");
            let rerun = verb(&mut app, &fixture, "historyEditRerun", Vec::new(), mounted_policy, &mut identity, cx).await;
            assert_eq!(rejected(&rerun), None, "Replay again after the cancel at {turns} turns (cycle {cycle}) was refused");
            if cycle == 0 {
                drive_replay_turns(&mut app, "the turns before the second cancel", Some(turns % 3), mounted_policy, &mut identity, cx).await;
                if app.time_travel.session().stage != TimeTravelStage::Replaying { early = true; break }
            }
        }
        let (_, refreshed) = drive_replay_turns(&mut app, "the resumed replay", None, mounted_policy, &mut identity, cx).await;
        assert!(app.time_travel.session().report.is_some(), "the resumed replay after {turns} turns left no report");
        assert!(early || refreshed, "the resumed replay after {turns} turns refreshed no body when its head arrived");
        assert_eq!(render_body(&mut app, cx).await, expected, "the resumed replay after {turns} turns projects another document");
        assert_eq!(app.time_travel.status().and_then(|status| status.review), Some(semio_framework::kernel::HistoryTimeTravelReview::Ready));
        verb(&mut app, &fixture, "historyEditExit", Vec::new(), mounted_policy, &mut identity, cx).await;
        pump_until(&mut app, "retirement settles", |app| !app.time_travel.has_pending_work(), mounted_policy, &mut identity, cx).await;
        close(&mut app, cx);
    }
    panic!("the replay never finished within 256 turns");

    }.await;let fuel=cx.fuel_remaining();drop(original_context);original_caller.retire(fuel).expect("original external fixture paid terminal retirement");result
}
