/// 🔬️ Items of Part 4 of 7 of the plugin builder contract laws that came from included fixture files.


async fn test_restart_registry() -> AppActionRegistry {
    let manifest = App::from_builder(
        App::builder(TestApp::<true>::APP_ID, LocalizedLabel::data("Restart Fixture"))
            .await.document(["state"])
            .mode("edit", LocalizedLabel::data("Edit"), "pencil").await
            .window_kind("main", LocalizedLabel::data("Main"), "synthetic.main", SurfaceKind::Canvas2d, IconName::AppWindow).await
            .mutation(TEST_RESTART_TOOL, LocalizedLabel::data("Apply Count From Task")).await
            .interactive_jobs(InteractiveJobClassification::Migrated).await,
    ).await;
    AppActionRegistry::from_definition(&manifest.definition)
}

async fn test_restart_publish_and_close(command: TestCommand, meta: &ActionMeta, fixture: &Value) {
    let mut original_caller=semio_plugin_testing_laws::OriginalFixtureCaller::admit().expect("original restart full-body caller");let mut original_context=original_caller.context();let cx=&mut original_context;
    let law = &fixture["restartAuthority"];
    let mut app = VcsArtifactApp::<TestApp<true>>::with_registry(TestApp::<true>::default(), test_restart_registry().await, protocol::ActorId(protocol::LOCAL_ACTOR_ID.into()), semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy(), &mut semio_plugin_testing_laws::artifact_app_laws::fixture_identity()).await.expect("the reference snapshot births");
    semio_plugin_testing_laws::artifact_app_laws::settle_store_constructor(&mut app, semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy());
    let outcome: Result<(u64, u64, u64, u64, u64, i32), semio_framework_job::OriginalTurnFailure> = async {
        app.bind_instance_id(meta.instance_id).await;
        let contracts = app.tool_public_contracts().await;
        let exact = contracts.iter().filter(|contract| contract.tool_id == TEST_RESTART_TOOL && contract.owner == ToolOwnerWitness::of::<TestApp<true>>() && contract.controller_id == TestApp::<true>::APP_ID && contract.schema_id == TEST_RESTART_SCHEMA).count();
        if exact as u64 != law["retainedProofs"].as_u64().unwrap() { return Err(Fault::from("restart app lost its exact registered tool contract").into()); }
        let admitted = semio_plugin_testing_laws::artifact_app_laws::dispatch_original_fixture_command(&mut app, &command, meta, semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy(), &mut semio_plugin_testing_laws::artifact_app_laws::fixture_identity(), cx).await?;
        if !admitted.mutations.is_empty() { return Err(Fault::from("restart command bypassed retained publication").into()); }
        let policy = semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy();
        let (receipt, _) = artifact_app_laws::settle_registered_typed_operation_within(&mut app, meta.instance_id, policy, &mut semio_plugin_testing_laws::artifact_app_laws::fixture_identity(), cx, 100_000).await?;
        let count_lane = |lane: TypedOperationResultLane| receipt.lanes.iter().filter(|candidate| **candidate == lane).count() as u64;
        if let Some(fault) = receipt.lanes.iter().find(|lane| matches!(lane, TypedOperationResultLane::Fault)) { return Err(Fault::from(format!("restart publication fault lane: {fault:?}")).into()); }
        Ok((count_lane(TypedOperationResultLane::Artifact), count_lane(TypedOperationResultLane::Ui), receipt.ui_scopes.len() as u64, count_lane(TypedOperationResultLane::Terminal), receipt.completions as u64, app.snapshot()?.count))
    }.await;
    let close_fault = artifact_app_laws::close_registered_fixture_app(&mut app, semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy(), cx).err();
    let closed = app.close_terminal_is_empty();
    assert!(closed, "original restart app must retire before the collected publication result is asserted: outcome {outcome:?}, close fault {close_fault:?}");
    drop(app);
    let fuel=cx.fuel_remaining();drop(original_context);original_caller.retire(fuel).expect("original restart full-body source close");
    assert!(close_fault.is_none(), "{close_fault:?}");
    let (artifact, ui, scopes, terminal, completions, count) = outcome.expect("actual registered restart publication");
    assert_eq!(artifact, law["artifactPublications"].as_u64().unwrap());
    assert_eq!(ui, law["uiPublications"].as_u64().unwrap());
    assert_eq!(scopes, law["uiScopes"].as_u64().unwrap());
    assert_eq!(terminal, law["terminalReceipts"].as_u64().unwrap());
    assert_eq!(completions, law["operationCompletions"].as_u64().unwrap(), "one terminal typed operation publishes exactly one AppFrame::OperationCompleted witness");
    assert_eq!(i64::from(count), fixture["checkpoint"]["restartValue"].as_i64().unwrap());
}

/// 🧹️ Closes a source store built beside the app under its bounded owners.
fn close_bounded_source_store(source: &mut store::ArtifactStore<TestSnapshot, TestMutation>) {
    source.close_owned_unscheduled().expect("the source store closes under its own quoted demands");
    assert!(source.close_owned_terminal_is_empty());
}

/// ✏️ A whole-document archive whose history supersedes inputs — a replacement, a withdrawal and a garbage replacement a
/// remote replica authored — loads through parent hydration and the bounded retained initializer to exactly the state
/// the source store folds, except for the garbage input: the retained initializer cannot receive it, so the load ends in the
/// typed `Fault` refusal of its initializer leg and leaves the open document untouched (ticket 26/09/30/NON-DESTRUCTIVE-HISTORY-EDITING, audit F-C1 and F-M1).
#[semio_framework_async_macros::async_test]
async fn a_whole_document_archive_with_a_garbage_supersession_ends_in_a_typed_refusal() {
    let mut caller=semio_plugin_testing_laws::OriginalFixtureCaller::admit().expect("original composition caller input");let mut cx=caller.context();
    use semio_plugin_testing_fixtures::test_app_mutation_fixture::document::mutations::set_count::SetCount;
    use semio_plugin_testing_fixtures::test_app_mutation_fixture::document::mutations::set_label::SetLabel;
    let mut app = Box::pin(VcsArtifactApp::<SingleDocumentApp, TestMembers>::new(SingleDocumentApp, protocol::ActorId(protocol::LOCAL_ACTOR_ID.into()), semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy(), &mut semio_plugin_testing_laws::artifact_app_laws::fixture_identity())).await.expect("the reference snapshot births");
    let live_id = app.stores.store.envelope().id.clone();
    let genesis = store::os_store::document_materialize::create_document_envelope::<TestSnapshot, TestMutation>(SingleDocumentApp::DOCUMENT_SCHEMA, &live_id, TestSnapshot { count: 0, label: "initial".into(), slot: Vec::new() }, None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    let mut source = Box::pin(store::ArtifactStore::new::<::semio_os_kernel::os_store::ArtifactSnapshotPublication>(genesis, protocol::ActorId(protocol::LOCAL_ACTOR_ID.into()))).await.expect("source store");
    source.install_operation_wire(store::ArtifactOperationWire::canonical());
    store::install_unscheduled_catalog(&mut source, store::os_store::document_store_owners::funded_bounded_artifact_store_owners::<TestSnapshot, TestMutation>()).expect("source owners");
    for operation in [TestMutation::SetCount(SetCount { value: 1 }), TestMutation::SetLabel(SetLabel { value: "edited".into() }), TestMutation::SetCount(SetCount { value: 2 })] {
        semio_plugin_testing_laws::with_authoring_identity!(|identity| Box::pin(source.dispatch(store::os_store::store_schema::ArtifactCommand::Apply { mutations: vec![operation], transaction: None }, &mut identity)).await).expect("source edit");
    }
    let ids: Vec<protocol::MutationId> = source.mutation_ops().expect("source operations").into_iter().map(|operation| operation.mutation_id).collect();
    let inputs = vec![store::os_store::store_schema::SupersedeInput { target: ids[0].clone(), replacement: Some(TestMutation::SetCount(SetCount { value: 5 })) }, store::os_store::store_schema::SupersedeInput { target: ids[1].clone(), replacement: None }];
    semio_plugin_testing_laws::with_authoring_identity!(|identity| Box::pin(source.dispatch(store::os_store::store_schema::ArtifactCommand::Supersede { scope: None, inputs }, &mut identity)).await).expect("a clean supersession");
    let garbage = protocol::HistoryTransition::Supersede(protocol::TransitionSupersede {
        scope: None,
        inputs: vec![protocol::SupersededInput { target: ids[2].clone(), replacement: protocol::InputReplacement::Input { schema: SingleDocumentApp::DOCUMENT_SCHEMA.into(), payload: vec![0xff, 0x13, 0x37] } }],
    });
    let remote = protocol::history_transition_envelope(&garbage, &protocol::ArtifactId(live_id.clone()), &protocol::ActorId("remote-editor".into()), vec![ids[2].clone()], protocol::HybridLogicalTimestamp { actor: 9, physical_ms: u64::MAX / 2, logical: 0 });
    assert!(Box::pin(source.ingest_remote(remote)).await.expect("the garbage supersession ingests").accepted);
    let expected = source.snapshot().expect("source projection");
    assert_eq!((expected.count, expected.label.as_str()), (5, "initial"));
    let files = Box::pin(store::os_store::text_format::print_document_pack(source.envelope())).await.expect("source pair prints");
    let dialect: ArtifactDialect = SingleDocumentApp::DIALECT.into();
    let parent_spr = Box::pin(store::os_store::text_format::stamp_document_spr_identity(&files.spr, &live_id, SingleDocumentApp::DOCUMENT_SCHEMA, &dialect, app.stores.store.envelope().owner.as_ref())).await.expect("load-document identity stamp");
    let before = app.snapshot().expect("open document projection");
    semio_plugin_testing_laws::artifact_app_laws::admit_document_archive_load(&mut app, 95, protocol::DocumentArchivePack { parent_pack: files.pack, parent_spr, members: Vec::new() }, &mut cx).expect("superseded archive admission");
    let status = Box::pin(drive_single_document_archive(&mut app, 95, &mut cx)).await;
    assert_eq!(status.state, protocol::DocumentArchiveLoadState::Fault, "a garbage replacement a remote replica authored must end the load in a typed refusal: {}", archive_fault_text(&status));
    let refusal = archive_fault_text(&status);
    assert!(refusal.contains("original operation binary format is invalid") && refusal.contains("initializer"), "the refusal names the invalid operation format and the initializer leg that met it, never a format crash: {refusal}");
    PluginApp::acknowledge_document_archive_load(&mut app, 95).expect("refused archive acknowledgement");
    assert_eq!(app.snapshot().expect("untouched projection"), before, "a refused load leaves the open document as it was");
    close_bounded_source_store(&mut source);
    close_member_admission_app(&mut app, &mut cx);

    let fuel=cx.fuel_remaining();drop(cx);caller.retire(fuel).expect("original composition caller paid retirement");
}

/// 🗂️ One history row as a human reads it: what it names (the edit or the history transition) and its English label.
fn archive_history_rows(history: &semio_framework::kernel::HistoryPatch) -> Vec<(Option<String>, Option<String>, String)> {
    let mut rows: Vec<(Option<String>, Option<String>, String)> = history.upserts.iter().map(|entry| (entry.edit_id.clone(), entry.transition_id.clone(), label_in(&entry.label, Locale::En).to_string())).collect();
    rows.sort();
    rows
}

/// 🗂️ LAW (ticket 26/09/30 NON-DESTRUCTIVE-HISTORY-EDITING follow-up 3, e2e R2-2): a document archive carries its whole
/// history. The source's edits, its history edit (`Supersede`) and an undo and redo of it (`Revert`, `Reinstate`) print into
/// the archive, and so do two history edits finalized as new alternatives in a row with edits on the second; a fresh instance that loads
/// it — holding a document of its own first, as a reloaded playground holds its example — lists exactly the rows the source
/// lists, and none of the document it replaced.
#[semio_framework_async_macros::async_test]
async fn a_document_archive_round_trip_lists_every_history_row_of_its_source() {
    let mut caller=semio_plugin_testing_laws::OriginalFixtureCaller::admit().expect("original composition caller input");let mut cx=caller.context();
    use semio_plugin_testing_fixtures::test_app_mutation_fixture::document::mutations::set_count::SetCount;
    use semio_plugin_testing_fixtures::test_app_mutation_fixture::document::mutations::set_label::SetLabel;
    let mut source = Box::pin(VcsArtifactApp::<SingleDocumentApp, TestMembers>::new(SingleDocumentApp, protocol::ActorId(protocol::LOCAL_ACTOR_ID.into()), semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy(), &mut semio_plugin_testing_laws::artifact_app_laws::fixture_identity())).await.expect("the reference snapshot births");
    semio_plugin_testing_laws::artifact_app_laws::settle_store_constructor(&mut source, semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy());
    for operation in [TestMutation::SetCount(SetCount { value: 1 }), TestMutation::SetLabel(SetLabel { value: "edited".into() }), TestMutation::SetCount(SetCount { value: 2 })] {
        semio_plugin_testing_laws::with_authoring_identity!(|identity| Box::pin(source.stores.store.dispatch(store::os_store::store_schema::ArtifactCommand::Apply { mutations: vec![operation], transaction: None }, &mut identity)).await).expect("source edit");
    }
    let ids: Vec<protocol::MutationId> = source.stores.store.mutation_ops().expect("source operations").into_iter().map(|operation| operation.mutation_id).collect();
    semio_plugin_testing_laws::with_authoring_identity!(|identity| Box::pin(source.stores.store.dispatch(store::os_store::store_schema::ArtifactCommand::Supersede { scope: None, inputs: vec![store::os_store::store_schema::SupersedeInput { target: ids[0].clone(), replacement: Some(TestMutation::SetCount(SetCount { value: 5 })) }] }, &mut identity)).await).expect("history edit");
    semio_plugin_testing_laws::with_authoring_identity!(|identity| Box::pin(source.stores.store.dispatch(store::os_store::store_schema::ArtifactCommand::Undo, &mut identity)).await).expect("revert");
    semio_plugin_testing_laws::with_authoring_identity!(|identity| Box::pin(source.stores.store.dispatch(store::os_store::store_schema::ArtifactCommand::Redo, &mut identity)).await).expect("reinstate");
    semio_plugin_testing_laws::with_authoring_identity!(|identity| Box::pin(source.stores.store.dispatch(store::os_store::store_schema::ArtifactCommand::CreateAlternativeWithSupersede { name: "c".into(), inputs: vec![store::os_store::store_schema::SupersedeInput { target: ids[2].clone(), replacement: Some(TestMutation::SetCount(SetCount { value: 7 })) }] }, &mut identity)).await).expect("history edit as a new alternative");
    semio_plugin_testing_laws::with_authoring_identity!(|identity| Box::pin(source.stores.store.dispatch(store::os_store::store_schema::ArtifactCommand::CreateAlternativeWithSupersede { name: "b".into(), inputs: vec![store::os_store::store_schema::SupersedeInput { target: ids[1].clone(), replacement: Some(TestMutation::SetLabel(SetLabel { value: "alternative".into() })) }] }, &mut identity)).await).expect("a second history edit as a new alternative");
    semio_plugin_testing_laws::with_authoring_identity!(|identity| Box::pin(source.stores.store.dispatch(store::os_store::store_schema::ArtifactCommand::Apply { mutations: vec![TestMutation::SetLabel(SetLabel { value: "branched".into() })], transaction: None }, &mut identity)).await).expect("edit on the alternative");
    semio_plugin_testing_laws::with_authoring_identity!(|identity| Box::pin(source.stores.store.dispatch(store::os_store::store_schema::ArtifactCommand::Apply { mutations: vec![TestMutation::SetCount(SetCount { value: 9 })], transaction: None }, &mut identity)).await).expect("a second edit on the alternative");
    let expected = source.snapshot().expect("source projection");
    let before = archive_history_rows(&Box::pin(source.history_snapshot()).await.expect("source history"));
    let archive = Box::pin(PluginApp::document_archive(&source)).await.expect("source archive");
    let mut target = Box::pin(VcsArtifactApp::<SingleDocumentApp, TestMembers>::new(SingleDocumentApp, protocol::ActorId(protocol::LOCAL_ACTOR_ID.into()), semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy(), &mut semio_plugin_testing_laws::artifact_app_laws::fixture_identity())).await.expect("the reference snapshot births");
    semio_plugin_testing_laws::artifact_app_laws::settle_store_constructor(&mut target, semio_plugin_testing_laws::artifact_app_laws::fixture_mounted_policy());
    semio_plugin_testing_laws::with_authoring_identity!(|identity| Box::pin(target.stores.store.dispatch(store::os_store::store_schema::ArtifactCommand::Apply { mutations: vec![TestMutation::SetCount(SetCount { value: 42 })], transaction: None }, &mut identity)).await).expect("target example");
    let replaced = archive_history_rows(&Box::pin(target.history_snapshot()).await.expect("target history before the load"));
    let dialect: ArtifactDialect = SingleDocumentApp::DIALECT.into();
    let target_id = target.stores.store.envelope().id.clone();
    let parent_spr = Box::pin(store::os_store::text_format::stamp_document_spr_identity(&archive.parent_spr, &target_id, SingleDocumentApp::DOCUMENT_SCHEMA, &dialect, target.stores.store.envelope().owner.as_ref())).await.expect("archive identity stamp");
    semio_plugin_testing_laws::artifact_app_laws::admit_document_archive_load(&mut target, 96, protocol::DocumentArchivePack { parent_spr, ..archive }, &mut cx).expect("archive admission");
    let status = Box::pin(drive_single_document_archive(&mut target, 96, &mut cx)).await;
    assert_eq!(status.state, protocol::DocumentArchiveLoadState::Ready, "the archive failed to load: {}", archive_fault_text(&status));
    PluginApp::acknowledge_document_archive_load(&mut target, 96).expect("archive acknowledgement");
    assert_eq!(target.snapshot().expect("loaded projection"), expected);
    assert_eq!(target.stores.store.envelope().transitions.len(), source.stores.store.envelope().transitions.len(), "every history transition survives the round trip");
    let after = archive_history_rows(&Box::pin(target.history_snapshot()).await.expect("target history after the load"));
    for label in ["Set count to 1", "Set label to edited", "Set count to 2", "Set label to branched", "Set count to 9"] {
        assert!(before.iter().any(|(_, _, row)| row == label), "the source lists {label}: {before:?}");
    }
    assert_eq!(after, before, "the loaded instance lists exactly the source's rows (it listed {replaced:?} before the load)");
    close_member_admission_app(&mut source, &mut cx);
    close_member_admission_app(&mut target, &mut cx);

    let fuel=cx.fuel_remaining();drop(cx);caller.retire(fuel).expect("original composition caller paid retirement");
}