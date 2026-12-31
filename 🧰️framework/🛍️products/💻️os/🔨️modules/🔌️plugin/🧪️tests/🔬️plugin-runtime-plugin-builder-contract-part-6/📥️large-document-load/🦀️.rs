/// 🧫️ A document of `edits` label edits of 60 kB each as an app archives it, and the label it ends on.
async fn large_document_of(edits: usize) -> (protocol::DocumentArchivePack, String) {
    let policy = artifact_app_laws::fixture_mounted_policy();
    let mut author = semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("donor fixture admission");
    let mut authoring = author.context();
    let mut identity = artifact_app_laws::fixture_identity();
    let mut donor = contract_app_raw(policy, &mut identity).await;
    let (fuel, grant) = (semio_plugin_testing_caller::OriginalFixtureCaller::turn_fuel(), authoring.original_turn_ceiling().0);
    let mut label = String::new();
    for edit in 0..edits {
        artifact_app_laws::fixture_renew_turn(&mut authoring, fuel, grant).expect("the authoring turn renews");
        label = char::from(b'a' + (edit % 26) as u8).to_string().repeat(60_000);
        artifact_app_laws::dispatch_original_fixture_command(&mut donor, &TestCommand::SetLabel { value: label.clone() }, &meta(), policy, &mut artifact_app_laws::fixture_identity(), &mut authoring).await.expect("the donor edit dispatches");
        artifact_app_laws::settle_registered_typed_operation(&mut donor, meta().instance_id, policy, &mut artifact_app_laws::fixture_identity(), &mut authoring).await.expect("the donor edit publishes");
    }
    let archive = PluginApp::document_archive(&donor).await.expect("the donor archives its document");
    artifact_app_laws::close_registered_fixture_app(&mut donor, policy, &mut authoring).expect("the donor closes");
    let remaining = authoring.fuel_remaining();
    drop(authoring);
    author.retire(remaining).expect("donor fixture retirement");
    assert!(!archive.parent_pack.is_empty() && archive.parent_spr.len() > 1_048_576, "the donor must exceed the inline limit: pack {} B, history {} B", archive.parent_pack.len(), archive.parent_spr.len());
    (archive, label)
}

/// 🧫️ Re-seals the same history with an invalid optional snapshot and a valid current head receipt.
async fn archive_with_malformed_head(archive: &protocol::DocumentArchivePack) -> protocol::DocumentArchivePack {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️malformed-head.json")).unwrap();
    let mut result = archive.clone();
    let current = store::os_store::text_format::current_history_head(&result.parent_spr).await.expect("fixture has a current head");
    let mut state = current.state;
    state.snapshot = law["snapshot"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect();
    let bytes = state.encode();
    let log = protocol::os_spr::decode_history(&result.parent_spr, &protocol::os_spr::DecodeOptions::default()).await.expect("fixture history decodes");
    let seal = protocol::os_spr::HistorySeal { state: &bytes, edits: log.edits.len(), transitions: log.transitions.len() };
    result.parent_spr = protocol::os_spr::encode_history_sealed(&log, Some(seal), &protocol::os_spr::EncodeOptions::default()).await.expect("malformed optional head is sealed");
    result
}

/// ⏱️ Sends one load through the paged command ingress, drives it to its end and prints where its time and turns went: the
/// pages' receipt, their admission and every phase of the load. The open document must stay as it was until the load swaps
/// the loaded one in, in its replacement's commit.
/// With `cancel`, the load is cancelled once its parent hydrates. Answers the settled status and whether that hydration opened
/// from the saved history head.
async fn timed_document_load(runtime: &semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<TestRuntimeApps>, turn_state: std::pin::Pin<&semio_plugin_reactor_turn::ReactorTurnState>, host: &mut semio_plugin_testing_caller::OriginalFixtureCaller, instance: u32, seq: u64, archive: &protocol::DocumentArchivePack, cancel: bool) -> (protocol::DocumentArchiveLoadStatus, bool) {
    let policy = artifact_app_laws::fixture_mounted_policy();
    let cell = runtime.instances.borrow().get(instance).expect("the opened instance").clone();
    let previous = { let mounted = cell.host_instance().expect("original exclusive receiver"); PluginApp::document_archive(&mounted.app).await.expect("the open document archives") };
    let mut pages = command_ingress_pages_of(instance, seq, &protocol::AppCommand::LoadDocumentArchive { seq, archive: archive.clone() }).await.into_iter();
    let declared = pages.len();
    let mut carried = pages.next();
    let (mut turns, mut received) = (0_usize, None);
    let started = std::time::Instant::now();
    loop {
        let result = reactor_native_command_poll(runtime, turn_state, &mut None, &mut carried, host).await;
        turns += 1;
        match result.command_ingress {
            semio_framework::kernel::CommandIngressStatus::CommandComplete(_) => break,
            semio_framework::kernel::CommandIngressStatus::Fault { fault, .. } => panic!("the large document command faulted: {}", String::from_utf8_lossy(&fault)),
            semio_framework::kernel::CommandIngressStatus::PageAccepted(_) => carried = pages.next(),
            _ => {}
        }
        if carried.is_none() && received.is_none() { received = Some((turns, started.elapsed())); }
        assert!(turns < 200_000, "the {declared} page command is still pending: {}", semio_framework_job::StepLedger::silent_gate_text());
    }
    let (received_turns, receive) = received.unwrap_or_else(|| (turns, started.elapsed()));
    eprintln!("load of {} B history, {declared} pages: receive {receive:?} in {received_turns} turns, admit {:?} in {} turns", archive.parent_spr.len(), started.elapsed() - receive, turns - received_turns);
    let mut mounted = cell.host_instance().expect("original exclusive receiver");
    let (mut phase, mut since, mut phase_turns, mut cancelled) = (String::new(), std::time::Instant::now(), 0_usize, false);
    let (mut settled, mut from_head) = (None, false);
    for _ in 0..semio_plugin_testing_caller::OriginalFixtureCaller::maximum_close_turns() {
        let status = host.host_turn(|cx| {
            PluginApp::maintenance_step(&mut mounted.app, cx, policy.maintenance).expect("the load maintenance step");
            Ok(::semio_framework_async::poll::resolve_ready(PluginApp::poll_document_archive_load(&mut mounted.app, seq, &mut artifact_app_laws::fixture_identity(), cx)))
        }).expect("one load turn").expect("the admitted load answers its status");
        phase_turns += 1;
        let running = matches!(status.state, protocol::DocumentArchiveLoadState::Pending | protocol::DocumentArchiveLoadState::Running);
        let TestRuntimeApps::Test(app) = &mounted.app;
        let now = app.ingest.document_archive_loads.get(seq).map_or_else(String::new, |load| format!("{:?}{}", load.phase, if load.replacement.is_some() { " (replay)" } else { "" }));
        from_head |= app.ingest.document_archive_loads.get(seq).is_some_and(|load| load.from_head);
        if now != phase || !running {
            if !phase.is_empty() { eprintln!("  {phase}: {:?} in {phase_turns} turns", since.elapsed()); }
            (phase, since, phase_turns) = (now, std::time::Instant::now(), 0);
            if running && !phase.starts_with("AwaitReplacement") {
                let open = PluginApp::document_archive(&mounted.app).await.expect("the open document archives while another loads");
                assert!(open.parent_pack == previous.parent_pack && open.parent_spr == previous.parent_spr, "the open document changed while a load was in {phase}");
            }
        }
        if !running {
            settled = Some(status);
            break;
        }
        if cancel && !cancelled && phase.starts_with("HydrateParent") {
            PluginApp::cancel_document_archive_load(&mut mounted.app, seq).expect("the running load accepts its cancellation");
            cancelled = true;
        }
    }
    let status = settled.expect("the large document load settles");
    eprintln!("  settled {:?} after {:?} in all", status.state, started.elapsed());
    PluginApp::acknowledge_document_archive_load(&mut mounted.app, seq).expect("the settled load is acknowledged");
    if cancel {
        let open = PluginApp::document_archive(&mounted.app).await.expect("the open document archives after the cancellation");
        assert!(open.parent_pack == previous.parent_pack && open.parent_spr == previous.parent_spr, "a cancelled load changed the open document");
    }
    (status, from_head)
}

/// 🐘️ LAW: a document above the decoder's inline limit, with its content and its history, loads through the reactor's paged
/// command ingress: the parent the command decoder keeps in pages reaches admission and hydration, hydration opens from the
/// saved history head, and the loaded document stands on the saved content and history. A load leaves the open document as it was until it ends, and a cancelled one for
/// good. Both sizes print their time split.
#[semio_framework_async_macros::async_test]
async fn a_large_document_with_history_loads_through_the_paged_command_ingress() {
    let (small, small_label) = large_document_of(20).await;
    let (large, large_label) = large_document_of(55).await;
    let malformed = archive_with_malformed_head(&small).await;
    let malformed_law: serde_json::Value = serde_json::from_str(include_str!("🧫️malformed-head.json")).unwrap();
    assert_eq!(malformed_law["expectedState"], "ready");
    let malformed_expected_head = malformed_law["expectedHead"].as_bool().unwrap();
    let mut host = semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original ingress fixture native host admission");
    let result = async {
        let runtime = semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime::<TestRuntimeApps>::new(semio_plugin_tests_05_4::plugin_runtime_plugin_builder_contract_support_1::reactor_native_lifecycle_policy()).expect("explicit test mounted owner policy");
        let turn_state = std::pin::pin!(semio_plugin_reactor_turn::ReactorTurnState::new());
        semio_plugin_runtime_instances::inst_descriptor::install_plugin_bundle(&runtime, __semio_plugin_bundle().await.unwrap());
        let instance = 4_043;
        let captured = reactor_native_lifecycle_open_poll(&runtime, turn_state.as_ref(), vec![reactor_native_lifecycle_open(instance, 8, "large-document".into())], &mut host).await.lifecycle_receipt.expect("Captured receipt");
        let semio_framework::kernel::ActorInstanceLifecycleReceipt::Captured { lifetime, .. } = captured else { panic!("open must emit Captured") };
        reactor_native_lifecycle_ack(&runtime, turn_state.as_ref(), captured, &mut host).await;
        for (seq, archive, label, cancel, expected_head) in [(8_192, &small, &small_label, false, true), (8_193, &large, &large_label, true, false), (8_194, &large, &large_label, false, true), (8_195, &malformed, &small_label, false, malformed_expected_head)] {
            let (status, from_head) = timed_document_load(&runtime, turn_state.as_ref(), &mut host, instance, seq, archive, cancel).await;
            let expected = if cancel { protocol::DocumentArchiveLoadState::Cancelled } else { protocol::DocumentArchiveLoadState::Ready };
            assert_eq!(status.state, expected, "{:?}", semio_framework_diagnostic::decode_fault_bytes(&status.fault));
            if !cancel {
                assert_eq!(from_head, expected_head, "the saved-head decision must match the verified snapshot outcome");
                let cell = runtime.instances.borrow().get(instance).expect("the opened instance").clone();
                let mounted = cell.host_instance().expect("original exclusive receiver");
                let TestRuntimeApps::Test(app) = &mounted.app;
                assert!(app.stores.test_snapshot().await.label == *label, "the loaded document stands on the saved edits");
                let loaded = PluginApp::document_archive(&mounted.app).await.expect("the loaded document archives");
                assert_eq!(loaded.parent_pack, archive.parent_pack, "the loaded genesis is the saved genesis");
                assert!(loaded.parent_spr.len() > 1_048_576, "the loaded history is the saved history: {} B of {} B", loaded.parent_spr.len(), archive.parent_spr.len());
            }
        }
        reactor_native_lifecycle_finish(&runtime, turn_state.as_ref(), lifetime, 9, &mut host).await;
    }
    .await;
    host.retire_host().expect("original ingress fixture paid native host retirement");
    result
}
