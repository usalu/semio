//! 🪪️ A real documentless app answers the binary identity command without a document revision read.
use semio_os_kernel as protocol;
use semio_plugin_reactor_app::{PluginApp, PluginAppDelegate};
use semio_plugin_instance_app::VcsArtifactApp;
use semio_plugin_plugin_program::AppInstance;
use semio_plugin_tests_05_4::plugin_runtime_plugin_builder_contract_support_1::{contract_app_raw, TestApp};
use semio_plugin_testing_laws::artifact_app_laws;
use std::sync::atomic::{AtomicUsize, Ordering};

struct DocumentlessApp {
    inner: VcsArtifactApp<TestApp>,
    revision_reads: AtomicUsize,
}

impl PluginAppDelegate for DocumentlessApp {
    type Target = VcsArtifactApp<TestApp>;
    fn delegate_ref(&self) -> &Self::Target { &self.inner }
    fn delegate_mut(&mut self) -> &mut Self::Target { &mut self.inner }
    fn document_identity(&self) -> Option<String> { None }
    fn document_base_revision(&self) -> Result<u64, semio_framework::Fault> {
        self.revision_reads.fetch_add(1, Ordering::Relaxed);
        Err(semio_framework::Fault::from("a documentless app has no document revision"))
    }
}

#[semio_framework_async_macros::async_test]
async fn documentless_app_identity_abi_returns_authoritative_null_without_revision_read() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../📡️spr/🧵️channel/🧪️tests/🧫️fixtures/🪪️document-identity-wire/🔣️.json")).unwrap();
    let row = law["cases"].as_array().unwrap().iter().find(|row| row["name"] == "unavailable").unwrap();
    let instance_id = row["identity"]["appInstanceId"].as_u64().unwrap() as u32;
    let seq = row["seq"].as_str().unwrap().parse::<u64>().unwrap();
    let policy = artifact_app_laws::fixture_mounted_policy();
    let mut identity = artifact_app_laws::fixture_identity();
    let mut caller = semio_plugin_testing_caller::OriginalFixtureCaller::admit().unwrap();
    let mut context = caller.context();
    let mut inner = contract_app_raw(policy, &mut identity).await;
    inner.bind_instance_id(instance_id).await;
    let app = DocumentlessApp { inner, revision_reads: AtomicUsize::new(0) };
    let runtime = semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime::new(policy).unwrap();
    assert!(runtime.instances.borrow_mut().can_insert(instance_id));
    runtime.instances.borrow_mut().insert_admitted(instance_id, std::sync::Arc::new(
        semio_plugin_reactor_lifecycle::life_app_cell::RuntimeAppCell::new(
            AppInstance { id: instance_id, app, surface_contexts: Default::default() }, policy)));
    let observed = std::cell::Cell::new(false);
    let capture = semio_plugin_runtime_ops::ops_wire_limits::capture_guest_document_observation(&runtime, instance_id, |_| {
        observed.set(true);
        Ok(())
    });
    assert!(capture.is_err());
    assert!(!observed.get(), "an instance without live lifecycle custody cannot issue a document observation");
    let encoded = protocol::encode_app_command(&protocol::AppCommand::ReadDocumentIdentity { seq }).await.unwrap();
    let expected_command: Vec<u8> = serde_json::from_value(row["commandBytes"].clone()).unwrap();
    assert_eq!(encoded.front_page().unwrap().as_slice(), expected_command);
    let mut command = Some((seq, semio_plugin_runtime_ops::ops_ingress::PluginCommandIngress::Encoded(encoded)));
    let mut frames = Vec::new();
    let mut state = semio_plugin_runtime_ops::ops_ingress::OriginalCommandExchangeState::empty();
    for turn in 0..128 {
        let mut output = semio_plugin_runtime_exchange::exch_plugin_exchange::plugin_exchange(
            &runtime, instance_id, &mut command, &mut state, &mut identity, &mut context).await.unwrap();
        frames.append(&mut output.frames);
        if command.is_none() && !frames.is_empty() { break; }
        assert!(turn < 127, "identity command must finish its bounded ingress");
    }
    let expected_frame: Vec<u8> = serde_json::from_value(row["frameBytes"].clone()).unwrap();
    assert!(frames.iter().any(|frame| frame == &expected_frame), "actual ABI must return the neutral documentless identity frame");
    let frame = protocol::decode_app_frame(&expected_frame).await.unwrap();
    let protocol::AppFrame::DocumentIdentity { in_reply_to, identity } = frame else { panic!("identity response"); };
    assert_eq!(in_reply_to, seq);
    assert_eq!(serde_json::to_value(identity).unwrap(), row["identity"]);
    let cell = runtime.instances.borrow_mut().take(instance_id).unwrap();
    let mut instance = cell.host_instance().unwrap();
    assert_eq!(instance.app.revision_reads.load(Ordering::Relaxed), 0);
    artifact_app_laws::close_registered_fixture_app(&mut instance.app, policy, &mut context).unwrap();
    drop(instance);
    drop(cell);
    drop(runtime);
    let fuel = context.fuel_remaining();
    drop(context);
    caller.retire(fuel).unwrap();
}


/// 📦️ A large command retains its paged parent through the real exchange and document admission.
#[semio_framework_async_macros::async_test]
async fn paged_archive_parent_reaches_real_exchange_admission() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../📡️spr/🧵️channel/🧩️command-decode/🎟️original/🧪️tests/🔣️.json")).unwrap();
    let case = fixture["largeArchiveParent"]["cases"].as_array().unwrap().iter().find(|row| row["packBytes"] == 1049216 && row["sprBytes"] == 260).unwrap();
    let pack = vec![1; case["packBytes"].as_u64().unwrap() as usize];
    let spr = vec![2; case["sprBytes"].as_u64().unwrap() as usize];
    let policy = artifact_app_laws::fixture_mounted_policy();
    let mut identity = artifact_app_laws::fixture_identity();
    let mut caller = semio_plugin_testing_caller::OriginalFixtureCaller::admit().unwrap();
    let mut context = caller.context();
    let mut app = contract_app_raw(policy, &mut identity).await;
    let instance_id = 1;
    app.bind_instance_id(instance_id).await;
    let runtime = semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime::new(policy).unwrap();
    runtime.instances.borrow_mut().insert_admitted(instance_id, std::sync::Arc::new(
        semio_plugin_reactor_lifecycle::life_app_cell::RuntimeAppCell::new(
            AppInstance { id: instance_id, app, surface_contexts: Default::default() }, policy)));
    let seq = 15;
    let archive = protocol::DocumentArchivePack { parent_pack: pack, parent_spr: spr, members: Vec::new() };
    let encoded = protocol::encode_app_command(&protocol::AppCommand::LoadDocumentArchive { seq, archive }).await.unwrap();
    let mut command = Some((seq, semio_plugin_runtime_ops::ops_ingress::PluginCommandIngress::Encoded(encoded)));
    let mut state = semio_plugin_runtime_ops::ops_ingress::OriginalCommandExchangeState::empty();
    let mut done = false;
    for _ in 0..100_000 {
        let output = semio_plugin_runtime_exchange::exch_plugin_exchange::plugin_exchange(
            &runtime, instance_id, &mut command, &mut state, &mut identity, &mut context).await.unwrap();
        for frame in output.frames {
            if matches!(protocol::decode_app_frame(&frame).await.unwrap(), protocol::AppFrame::Done { in_reply_to } if in_reply_to == seq) { done = true; }
        }
        if command.is_none() && done { break; }
    }
    assert!(done && command.is_none(), "paged parent must be admitted by the actual exchange");
    let cell = runtime.instances.borrow_mut().take(instance_id).unwrap();
    let mut instance = cell.host_instance().unwrap();
    artifact_app_laws::close_registered_fixture_app(&mut instance.app, policy, &mut context).unwrap();
    drop(instance);
    drop(cell);
    drop(runtime);
    let fuel = context.fuel_remaining();
    drop(context);
    caller.retire(fuel).unwrap();
}

/// 🎛️ The draft read and the view-lane apply of a committed verb answer through a real reactor turn: the draft comes back as
/// its store's envelope, the applied config operation is what the next config read holds, and an unknown held ticket is
/// refused by name.
#[semio_framework_async_macros::async_test]
async fn draft_read_and_view_lane_apply_answer_through_the_real_exchange() {
    use semio_plugin_testing_fixtures::test_app_mutation_fixture::config::mutations::change_test_config_selection::ChangeTestConfigSelection;
    use semio_plugin_testing_fixtures::test_app_mutation_fixture::config::mutations::TestConfigMutation;
    let policy = artifact_app_laws::fixture_mounted_policy();
    let mut identity = artifact_app_laws::fixture_identity();
    let mut caller = semio_plugin_testing_caller::OriginalFixtureCaller::admit().unwrap();
    let mut context = caller.context();
    let mut app = contract_app_raw(policy, &mut identity).await;
    let instance_id = 1;
    app.bind_instance_id(instance_id).await;
    let runtime = semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime::new(policy).unwrap();
    runtime.instances.borrow_mut().insert_admitted(instance_id, std::sync::Arc::new(
        semio_plugin_reactor_lifecycle::life_app_cell::RuntimeAppCell::new(
            AppInstance { id: instance_id, app, surface_contexts: Default::default() }, policy)));
    let operation = TestConfigMutation::ChangeTestConfigSelection(ChangeTestConfigSelection { selected: Some("held-view-lane".into()) });
    let config_ops = protocol::os_spr::encode_ops_vec(&[<TestConfigMutation as protocol::OpBinary>::encode_op(&operation).unwrap()]);
    let commands = [
        (31, protocol::AppCommand::ReadDraft { seq: 31 }),
        (32, protocol::AppCommand::ApplyViewOps { seq: 32, held: 0, config_ops, draft_ops: protocol::os_spr::encode_ops_vec(&[]) }),
        (33, protocol::AppCommand::ReadConfig { seq: 33 }),
        (34, protocol::AppCommand::ApplyViewOps { seq: 34, held: 7, config_ops: protocol::os_spr::encode_ops_vec(&[]), draft_ops: protocol::os_spr::encode_ops_vec(&[]) }),
    ];
    let mut answers = Vec::new();
    for (seq, sent) in commands {
        let encoded = protocol::encode_app_command(&sent).await.unwrap();
        let mut command = Some((seq, semio_plugin_runtime_ops::ops_ingress::PluginCommandIngress::Encoded(encoded)));
        let mut state = semio_plugin_runtime_ops::ops_ingress::OriginalCommandExchangeState::empty();
        let mut answer = None;
        for _ in 0..10_000 {
            let output = semio_plugin_runtime_exchange::exch_plugin_exchange::plugin_exchange(
                &runtime, instance_id, &mut command, &mut state, &mut identity, &mut context).await.unwrap();
            for frame in output.frames {
                match protocol::decode_app_frame(&frame).await.unwrap() {
                    frame @ (protocol::AppFrame::Draft { .. } | protocol::AppFrame::Config { .. } | protocol::AppFrame::Done { .. } | protocol::AppFrame::Error { .. }) => answer = Some(frame),
                    _ => {}
                }
            }
            if command.is_none() && answer.is_some() { break; }
        }
        answers.push(answer.expect("each command is answered by the real exchange"));
    }
    assert!(matches!(&answers[0], protocol::AppFrame::Draft { in_reply_to: 31, pack, .. } if !pack.is_empty()), "{:?}", answers[0]);
    assert!(matches!(answers[1], protocol::AppFrame::Done { in_reply_to: 32 }), "{:?}", answers[1]);
    assert!(matches!(&answers[2], protocol::AppFrame::Config { in_reply_to: 33, ops, .. } if ops.contains("held-view-lane")), "{:?}", answers[2]);
    assert!(matches!(answers[3], protocol::AppFrame::Error { .. }), "{:?}", answers[3]);
    let cell = runtime.instances.borrow_mut().take(instance_id).unwrap();
    let mut instance = cell.host_instance().unwrap();
    artifact_app_laws::close_registered_fixture_app(&mut instance.app, policy, &mut context).unwrap();
    drop(instance);
    drop(cell);
    drop(runtime);
    let fuel = context.fuel_remaining();
    drop(context);
    caller.retire(fuel).unwrap();
}
