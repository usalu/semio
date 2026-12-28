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

/// 🔢️ The turns one command may take before its exchange has applied or its decoded owner has retired.
const EXCHANGE_TURNS: usize = 4_096;

/// 📬️ Drives one command through the real exchange as the reactor's ingress turn does: host turns until it applied, then its
/// decoded owner retires. Returns the frames it answered; a command that never applies fails here instead of spinning.
async fn exchanged<PA: PluginApp>(
    runtime: &semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<PA>, instance_id: u32, seq: u64, sent: &protocol::AppCommand,
    identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, cx: &mut semio_framework_job::StepContext<'_>,
) -> Vec<Vec<u8>> {
    let encoded = protocol::encode_app_command(sent).await.unwrap();
    let mut command = Some((seq, semio_plugin_runtime_ops::ops_ingress::PluginCommandIngress::Encoded(encoded)));
    let mut state = semio_plugin_runtime_ops::ops_ingress::OriginalCommandExchangeState::empty();
    let mut frames = Vec::new();
    for _ in 0..EXCHANGE_TURNS {
        artifact_app_laws::fixture_next_host_turn(cx).expect("the exchange turn renews its host turn");
        let output = semio_plugin_runtime_exchange::exch_plugin_exchange::plugin_exchange(runtime, instance_id, &mut command, &mut state, identity, cx).await.unwrap();
        frames.extend(output.frames);
        if state.applied { break; }
    }
    assert!(state.applied, "command seq {seq} was not applied within {EXCHANGE_TURNS} turns: {} {}", semio_framework_job::StepLedger::silent_gate_text(), semio_framework_job::StepLedger::silent_gate_detail_text());
    if let Some((_, semio_plugin_runtime_ops::ops_ingress::PluginCommandIngress::Decoded(owner))) = command.as_mut() {
        assert!((0..EXCHANGE_TURNS).any(|_| {
            artifact_app_laws::fixture_next_host_turn(cx).expect("the retirement turn renews its host turn");
            cx.with_original_retirement(|cx| owner.close_original_success_step(cx)).expect("the applied command retires its decoded owner")
        }), "command seq {seq} did not retire its decoded owner");
        assert!((0..EXCHANGE_TURNS).any(|_| {
            artifact_app_laws::fixture_next_host_turn(cx).expect("the handoff turn renews its host turn");
            cx.with_original_retirement(|cx| owner.publish_archive_abandon(cx)).expect("the applied command hands its archive lease over")
        }), "command seq {seq} did not hand over its archive lease");
    }
    command.take();
    frames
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
    let frames = exchanged(&runtime, instance_id, seq, &protocol::AppCommand::ReadDocumentIdentity { seq }, &mut identity, &mut context).await;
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
    for case in fixture["largeArchiveParent"]["cases"].as_array().unwrap() {
        expect_paged_archive_admission(case).await;
    }
}

async fn expect_paged_archive_admission(case: &serde_json::Value) {
    let intent = case["command"].as_str().unwrap();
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
    let command = match intent {
        "restore" => protocol::AppCommand::LoadDocumentArchive { seq, archive },
        "copy" => protocol::AppCommand::CopyDocumentArchive { seq, archive },
        _ => panic!("unknown archive fixture intent: {intent}"),
    };
    let mut done = false;
    for frame in exchanged(&runtime, instance_id, seq, &command, &mut identity, &mut context).await {
        if matches!(protocol::decode_app_frame(&frame).await.unwrap(), protocol::AppFrame::Done { in_reply_to } if in_reply_to == seq) { done = true; }
    }
    assert!(done, "paged parent {intent} must be admitted by the actual exchange");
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
    runtime.instance_actors.borrow_mut().insert_admitted(instance_id, semio_plugin_reactor_lifecycle::life_instance_registry::RuntimeActorAuthority::new(protocol::LOCAL_ACTOR_ID).expect("original fixture actor authority"));
    let operation = TestConfigMutation::ChangeTestConfigSelection(ChangeTestConfigSelection { selected: Some("held-view-lane".into()) });
    let config_ops = protocol::os_spr::encode_ops_vec(&[<TestConfigMutation as protocol::OpBinary>::encode_op(&operation).unwrap()]);
    let commands = [
        (31, protocol::AppCommand::ReadDraft { seq: 31 }),
        (32, protocol::AppCommand::ApplyViewOps { seq: 32, held: 0, config_ops, draft_ops: protocol::os_spr::encode_ops_vec(&[]) }),
        (33, protocol::AppCommand::ReadConfig { seq: 33 }),
        (35, protocol::AppCommand::ReadState { seq: 35, query: br#"{"part":"files"}"#.to_vec() }),
        (34, protocol::AppCommand::ApplyViewOps { seq: 34, held: 7, config_ops: protocol::os_spr::encode_ops_vec(&[]), draft_ops: protocol::os_spr::encode_ops_vec(&[]) }),
    ];
    let mut answers = Vec::new();
    for (seq, sent) in commands {
        let mut answer = None;
        for frame in exchanged(&runtime, instance_id, seq, &sent, &mut identity, &mut context).await {
            match protocol::decode_app_frame(&frame).await.unwrap() {
                reply @ (protocol::AppFrame::Draft { .. } | protocol::AppFrame::Config { .. } | protocol::AppFrame::State { .. } | protocol::AppFrame::Done { .. } | protocol::AppFrame::Error { .. }) => {
                    assert!(protocol::app_frame_reply_prefix(&frame).is_some_and(|prefix| prefix.answers(seq)), "the host must classify the answer to seq {seq}: tag {:?}", frame.first());
                    answer = Some(reply)
                }
                _ => {}
            }
        }
        answers.push(answer.expect("each command is answered by the real exchange"));
    }
    assert!(matches!(&answers[0], protocol::AppFrame::Draft { in_reply_to: 31, pack, .. } if !pack.is_empty()), "{:?}", answers[0]);
    assert!(matches!(answers[1], protocol::AppFrame::Done { in_reply_to: 32 }), "{:?}", answers[1]);
    assert!(matches!(&answers[2], protocol::AppFrame::Config { in_reply_to: 33, ops, .. } if ops.contains("held-view-lane")), "{:?}", answers[2]);
    assert!(matches!(answers[3], protocol::AppFrame::State { in_reply_to: 35, .. }), "{:?}", answers[3]);
    assert!(matches!(answers[4], protocol::AppFrame::Error { .. }), "{:?}", answers[4]);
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

/// 🚪️ LAW: a command the guest refuses at dispatch is answered by a typed error frame within the exchange's turns, and the instance still answers the next read.
#[semio_framework_async_macros::async_test]
async fn a_refused_command_answers_a_typed_error_and_keeps_the_instance() {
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
    runtime.instance_actors.borrow_mut().insert_admitted(instance_id, semio_plugin_reactor_lifecycle::life_instance_registry::RuntimeActorAuthority::new(protocol::LOCAL_ACTOR_ID).expect("original fixture actor authority"));
    let invocation = semio_framework::manifest::CommandInvocation {
        address: semio_framework::manifest::CommandAddress { owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: "absent".into(), app_id: "absent".into() }, command_id: "viewNoScope".into() },
        arguments: Default::default(),
    };
    let view = semio_framework::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let command = store::pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(&invocation));
    let view_state = store::pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(&view));
    let mut refused = false;
    for frame in exchanged(&runtime, instance_id, 41, &protocol::AppCommand::Command { seq: 41, command, view_state }, &mut identity, &mut context).await {
        if matches!(protocol::decode_app_frame(&frame).await.unwrap(), protocol::AppFrame::Error { in_reply_to: Some(41), .. }) { refused = true; }
    }
    assert!(refused, "a refused command is answered, not left to its wall budget");
    let mut answered = false;
    for frame in exchanged(&runtime, instance_id, 42, &protocol::AppCommand::ReadConfig { seq: 42 }, &mut identity, &mut context).await {
        if matches!(protocol::decode_app_frame(&frame).await.unwrap(), protocol::AppFrame::Config { in_reply_to: 42, .. }) { answered = true; }
    }
    assert!(answered, "the refusal costs neither the instance nor its view state");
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

/// ⌛️ LAW: a chunked read that nobody continues is dropped after `idleCommands` further commands of any kind, and a continued one starts its wait again.
#[semio_framework_async_macros::async_test]
async fn a_chunked_read_nobody_continues_ages_out_through_the_real_exchange() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/⌛️chunked-read-ageing/🔣️.json")).unwrap();
    assert_eq!(law["idleCommands"].as_u64().unwrap(), u64::from(protocol::CHUNKED_READ_IDLE_COMMANDS));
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
    runtime.instance_actors.borrow_mut().insert_admitted(instance_id, semio_plugin_reactor_lifecycle::life_instance_registry::RuntimeActorAuthority::new(protocol::LOCAL_ACTOR_ID).expect("original fixture actor authority"));
    let invocation = semio_framework::manifest::CommandInvocation {
        address: semio_framework::manifest::CommandAddress { owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: "absent".into(), app_id: "absent".into() }, command_id: "viewNoScope".into() },
        arguments: Default::default(),
    };
    let view = semio_framework::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let mut seq = 50;
    for case in law["cases"].as_array().unwrap() {
        for step in case["steps"].as_array().unwrap() {
            for _ in 0..step["times"].as_u64().unwrap() {
                seq += 1;
                let read = |offset: u64| {
                    let mut query = law["query"].clone();
                    query["offset"] = offset.into();
                    protocol::AppCommand::ReadState { seq, query: query.to_string().into_bytes() }
                };
                let sent = match step["command"].as_str().unwrap() {
                    "start" => read(0),
                    "continue" => read(1),
                    "other" => protocol::AppCommand::ReadDocumentIdentity { seq },
                    "refusedEditorCommand" => protocol::AppCommand::Command {
                        seq,
                        command: store::pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(&invocation)),
                        view_state: store::pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(&view)),
                    },
                    unknown => panic!("unknown step {unknown}"),
                };
                exchanged(&runtime, instance_id, seq, &sent, &mut identity, &mut context).await;
            }
            let instances = runtime.instances.borrow_mut();
            let instance = semio_plugin_runtime_ops::ops_wire_limits::find_instance(&instances, instance_id).unwrap();
            assert_eq!(instance.app.history.chunked_read.is_some(), step["held"].as_bool().unwrap(), "{}: after {step}", case["name"]);
        }
    }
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

/// 🗣️ LAW: every refusal kind of the fixture is an answer and every other kind ends the instance.
#[test]
fn every_refusal_kind_of_the_fixture_is_an_answer_or_ends_the_instance() {
    let law: serde_json::Value = serde_json::from_str(include_str!("refusal-kinds.json")).unwrap();
    for (rows, answered) in [(&law["answers"], true), (&law["ends"], false)] {
        for code in rows.as_array().unwrap() {
            let fault = semio_framework::Fault::new(semio_framework::FaultOrigin::Plugin, semio_framework::FaultCode::new(code.as_str().unwrap()), "refused");
            let answer = semio_plugin_runtime_ops::ops_ingress::original_manifest_receiving::refusal_answer(&fault.into());
            assert_eq!(answer.is_some(), answered, "{code}");
        }
    }
}

/// 🧾️ LAW: a hundred refused previews in a row on one instance are each answered by a typed error frame, and the instance still answers the next read.
#[semio_framework_async_macros::async_test]
async fn a_hundred_refused_previews_in_a_row_keep_one_instance() {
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
    runtime.instance_actors.borrow_mut().insert_admitted(instance_id, semio_plugin_reactor_lifecycle::life_instance_registry::RuntimeActorAuthority::new(protocol::LOCAL_ACTOR_ID).expect("original fixture actor authority"));
    let request = semio_framework::kernel::PureCommandRequest {
        invocation: semio_framework::kernel::PureInvocation::Command(semio_framework::manifest::CommandInvocation {
            address: semio_framework::manifest::CommandAddress { owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: "test".into(), app_id: <TestApp as semio_plugin_decl_app::ArtifactApp>::APP_ID.into() }, command_id: "absentCommand".into() },
            arguments: Default::default(),
        }),
        view_state: None,
        expected_document_witness: None,
    };
    let command = store::pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(&request));
    for round in 0..100_u64 {
        let seq = 1_000 + round;
        let mut refused = false;
        for frame in exchanged(&runtime, instance_id, seq, &protocol::AppCommand::PureCommand { seq, command: command.clone(), head: Vec::new() }, &mut identity, &mut context).await {
            if matches!(protocol::decode_app_frame(&frame).await.unwrap(), protocol::AppFrame::Error { in_reply_to: Some(answered), .. } if answered == seq) { refused = true; }
        }
        assert!(refused, "refusal {round} is answered");
    }
    let mut answered = false;
    for frame in exchanged(&runtime, instance_id, 2_000, &protocol::AppCommand::ReadConfig { seq: 2_000 }, &mut identity, &mut context).await {
        if matches!(protocol::decode_app_frame(&frame).await.unwrap(), protocol::AppFrame::Config { in_reply_to: 2_000, .. }) { answered = true; }
    }
    assert!(answered, "the refused previews cost neither the instance nor its configuration");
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


/// 📬️ The decoded frames one command answers through the real exchange.
async fn frames_of<PA: PluginApp>(runtime: &semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<PA>, sent: protocol::AppCommand, seq: u64, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, cx: &mut semio_framework_job::StepContext<'_>) -> Vec<protocol::AppFrame> {
    let mut decoded = Vec::new();
    for frame in exchanged(runtime, 1, seq, &sent, identity, cx).await {
        decoded.push(protocol::decode_app_frame(&frame).await.unwrap());
    }
    decoded
}

/// 🫙️ LAW: refusals of different kinds leave the document, its history and a prepared edit exactly as they were; the prepared edit still commits.
#[semio_framework_async_macros::async_test]
async fn refusals_leave_state_history_and_a_prepared_edit_as_they_were() {
    use semio_framework::manifest::{CommandAddress, CommandInvocation, CommandOwnerAddress};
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
    runtime.instance_actors.borrow_mut().insert_admitted(instance_id, semio_plugin_reactor_lifecycle::life_instance_registry::RuntimeActorAuthority::new(protocol::LOCAL_ACTOR_ID).expect("original fixture actor authority"));
    let app_id: String = <TestApp as semio_plugin_decl_app::ArtifactApp>::APP_ID.into();
    let request = |owner: CommandOwnerAddress, command_id: &str| store::pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(&semio_framework::kernel::PureCommandRequest {
        invocation: semio_framework::kernel::PureInvocation::Command(CommandInvocation { address: CommandAddress { owner, command_id: command_id.into() }, arguments: Default::default() }),
        view_state: None,
        expected_document_witness: None,
    }));
    let own = CommandOwnerAddress::App { plugin_id: "test".into(), app_id: app_id.clone() };
    let refusals = [
        ("not supported", request(own.clone(), "absentCommand")),
        ("precondition", request(CommandOwnerAddress::Mode { plugin_id: "test".into(), app_id: app_id.clone(), mode_id: "edit".into() }, "mode.increment")),
        ("foreign owner", request(CommandOwnerAddress::App { plugin_id: "test".into(), app_id: "absent".into() }, "incrementViaCommand")),
    ];
    let mut seq = 500_u64;
    let observed = |frames: Vec<protocol::AppFrame>, seq: u64| format!("{frames:?}").replace(&format!("in_reply_to: {seq}"), "in_reply_to");
    let files = br#"{"part":"files"}"#.to_vec();
    let prepared = frames_of(&runtime, protocol::AppCommand::PureCommand { seq: 1, command: request(own, "incrementViaCommand"), head: Vec::new() }, 1, &mut identity, &mut context).await;
    let (document_ops, child_ops) = prepared.into_iter().find_map(|frame| match frame { protocol::AppFrame::Emit { document_ops, child_ops, .. } => Some((document_ops, child_ops)), _ => None }).expect("the prepared edit answers its operations");
    let state = observed(frames_of(&runtime, protocol::AppCommand::ReadState { seq: 2, query: files.clone() }, 2, &mut identity, &mut context).await, 2);
    let history = observed(frames_of(&runtime, protocol::AppCommand::ReadHistory { seq: 3 }, 3, &mut identity, &mut context).await, 3);
    for (kind, command) in refusals {
        seq += 1;
        let answers = frames_of(&runtime, protocol::AppCommand::PureCommand { seq, command, head: Vec::new() }, seq, &mut identity, &mut context).await;
        assert!(answers.iter().any(|frame| matches!(frame, protocol::AppFrame::Error { in_reply_to: Some(answered), .. } if *answered == seq)), "{kind} is answered");
    }
    assert_eq!(observed(frames_of(&runtime, protocol::AppCommand::ReadState { seq: 600, query: files.clone() }, 600, &mut identity, &mut context).await, 600), state, "the refusals leave the document");
    assert_eq!(observed(frames_of(&runtime, protocol::AppCommand::ReadHistory { seq: 601 }, 601, &mut identity, &mut context).await, 601), history, "the refusals leave the history");
    let txn_id = "prepared-before-the-refusals".to_string();
    let staged = frames_of(&runtime, protocol::AppCommand::TransactionPrepare { seq: 602, txn_id: txn_id.clone(), mutation_id: String::new(), payload: Vec::new(), prepared_ops: protocol::decode_ops_vec(&document_ops).expect("the prepared edit operations are one pack"), origin: Vec::new(), prepared_child_ops: child_ops }, 602, &mut identity, &mut context).await;
    assert!(!staged.iter().any(|frame| matches!(frame, protocol::AppFrame::Error { .. })), "{staged:?}");
    let committed = frames_of(&runtime, protocol::AppCommand::TransactionCommit { seq: 603, txn_id }, 603, &mut identity, &mut context).await;
    assert!(committed.iter().any(|frame| matches!(frame, protocol::AppFrame::TransactionCommitted { .. })), "{committed:?}");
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
