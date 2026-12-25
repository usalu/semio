//! 🧱️ Shell_channel_quick of the shell-channel crate: The live-shell artifact channel and context resolution.

use semio_framework_test_fixtures::fixture_text;
use std::time::Duration;
use std::time::Instant;
use crate::shell_channel::{ChannelKind, SHELL_CHANNEL_PAYLOAD_VERSION, SessionChannelBinding, ShellArtifactChannel, OwnerRefusal, OwnerWindows, resolve_owner_window, shell_window_owner, decode_app_frame, decode_base64, encode_app_command, encode_addressed_app_command};
use semio_os_mcp_bridge::session::BridgeHandle;
use semio_os_mcp_bridge::shell_command_dispatch::BridgeSlot;
use semio_os_mcp_bridge_codec::bridge::{BridgeFlags, BridgeInstanceRef, ShellToGateway};
use semio_os_mcp_catalog::catalog::Catalog;
use semio_os_mcp_foundation::base64_codec::encode_base64;
use semio_os_mcp_foundation::reports::RevisionStamp;
use semio_os_mcp_port::channel_port::{exchange_blocking, AppCommand, AppFrame, ArtifactChannel, Fault, InferCommand, InferenceCancel, MutationOrigin, PreparedOps};
use semio_os_mcp_port::policy::AgentPrincipal;

/// 🧪️ Reads a committed fixture from the package directory at run time instead of embedding it in the test binary.


fn fixtures() -> Vec<serde_json::Value> {
    serde_json::from_str(fixture_text!("../../../🐚️channel/🧪️tests/🧫️fixtures/🗿️app-payloads.json")).expect("the shared shell-channel payload fixture parses")
}

fn fixture(kind: &str) -> serde_json::Value {
    fixtures().into_iter().find(|entry| entry.get("kind").and_then(serde_json::Value::as_str) == Some(kind)).unwrap_or_else(|| panic!("fixture `{kind}` exists")).get("payload").cloned().expect("every fixture row carries a payload")
}

#[test]
fn command_result_payloads_preserve_guest_json_and_presence() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(fixture_text!("../../../🐚️channel/🧪️tests/🧫️fixtures/📦️command-results/🔣️.json")).expect("neutral result corpus");
    for row in rows {
        let payload = &row["payload"];
        let expected = payload.get("output").cloned();
        let actual = match decode_app_frame(payload).expect("real shell payload decoder") {
            AppFrame::Emit { output, .. } | AppFrame::TransactionCommitted { output, .. } => output,
            other => panic!("unexpected command result {other:?}"),
        };
        assert_eq!(actual, expected);
    }
}

fn empty_catalog() -> std::sync::Arc<Catalog> {
    std::sync::Arc::new(Catalog { hash: "empty".to_string(), entries: Vec::new() })
}

fn agent_origin() -> MutationOrigin {
    MutationOrigin::Agent { principal: "agent:local".to_string(), invocation_id: "inv_1".to_string() }
}

#[test]
fn base64_round_trips_every_length_class() {
    for length in 0..=64usize {
        let bytes: Vec<u8> = (0..length).map(|index| (index * 7 % 251) as u8).collect();
        let text = encode_base64(&bytes);
        assert_eq!(decode_base64(&text).as_deref(), Some(bytes.as_slice()), "round trip at length {length}");
    }
}

#[test]
fn base64_refuses_malformed_text_instead_of_guessing() {
    assert_eq!(decode_base64("AQI"), None, "a length that is not a multiple of four");
    assert_eq!(decode_base64("A==="), None, "padding that starts before the third symbol");
    assert_eq!(decode_base64("AQ=D"), None, "a symbol after padding");
    assert_eq!(decode_base64("AQ!D"), None, "a symbol outside the alphabet");
}

#[test]
fn every_gateway_to_shell_command_encodes_to_its_shared_fixture() {
    assert_eq!(encode_app_command(&AppCommand::ReadHistory), fixture("readHistory"));
    let action = semio_os_mcp_port::channel_port::FrameworkHistoryAction::CreateAlternative { name: "Study".into() };
    assert_eq!(encode_app_command(&AppCommand::FrameworkHistory { action }), fixture("frameworkHistory"));
    let action = semio_os_mcp_port::channel_port::FrameworkHistoryAction::CommitCheckpoint { message: Some("Review α".into()) };
    assert_eq!(encode_app_command(&AppCommand::FrameworkHistory { action }), fixture("frameworkCheckpoint"));
    assert_eq!(encode_app_command(&AppCommand::ReadArtifact), fixture("readArtifact"));
    assert_eq!(encode_app_command(&AppCommand::ReadConfigState), fixture("readConfigState"));
    assert_eq!(encode_app_command(&AppCommand::ReadDraftState), fixture("readDraftState"));
    assert_eq!(encode_app_command(&AppCommand::ReadWindowConfigState), fixture("readWindowConfigState"));
    assert_eq!(encode_app_command(&AppCommand::PureCommand {  capability_id: "note.note.appendParagraph".to_string(), input: serde_json::json!({ "text": "hello" }), view_state: None }), fixture("pureCommand"));
    assert_eq!(
        encode_app_command(&AppCommand::TransactionPrepare { txn_id: "txn_1".to_string(), ops: PreparedOps { document: vec![vec![1, 2, 3]], config: Vec::new(), draft: Vec::new(), children: Vec::new() }, origin: agent_origin() }),
        fixture("transactionPrepare")
    );
    assert_eq!(encode_app_command(&AppCommand::TransactionCommit { txn_id: "txn_1".to_string() }), fixture("transactionCommit"));
    assert_eq!(encode_app_command(&AppCommand::TransactionRollback { txn_id: "txn_1".to_string() }), fixture("transactionRollback"));
    assert_eq!(encode_app_command(&AppCommand::TransactionUndo { group_id: "edit_7".to_string() }), fixture("transactionUndo"));
    assert_eq!(encode_app_command(&AppCommand::TransactionRedo { group_id: "edit_7".to_string() }), fixture("transactionRedo"));
    assert_eq!(encode_app_command(&AppCommand::ExportMedia { port: "pdf".to_string(), document: vec![1, 2, 3, 4], document_spr: Vec::new() }), fixture("exportMedia"));
}

#[test]
fn every_shell_to_gateway_frame_decodes_from_its_shared_fixture() {
    assert_eq!(decode_app_frame(&fixture("historySnapshot")), Ok(AppFrame::HistorySnapshot(RevisionStamp { artifact_id: "note-1".to_string(), head_edit_id: "edit_7".to_string(), cursor: "7".to_string(), line: None })));
    assert_eq!(decode_app_frame(&fixture("state")), Ok(AppFrame::State(serde_json::json!({ "activeModeId": "edit" }))));
    assert_eq!(decode_app_frame(&fixture("state")), Ok(AppFrame::State(serde_json::json!({ "activeModeId": "edit" }))));
    assert_eq!(decode_app_frame(&fixture("emit")), Ok(AppFrame::Emit { ops: PreparedOps { document: vec![vec![1, 2, 3]], config: Vec::new(), draft: Vec::new(), children: Vec::new() }, warnings: Vec::new(), output: None }));
    assert_eq!(decode_app_frame(&fixture("transactionPrepared")), Ok(AppFrame::TransactionPrepared { txn_id: "txn_1".to_string() }));
    assert_eq!(decode_app_frame(&fixture("transactionCommitted")), Ok(AppFrame::TransactionCommitted { txn_id: "txn_1".to_string(), edit_id: "edit_8".to_string(), relay: None, output: None, follow_up: false }));
    assert_eq!(decode_app_frame(&fixture("transactionRolledBack")), Ok(AppFrame::TransactionRolledBack { txn_id: "txn_1".to_string() }));
    assert_eq!(decode_app_frame(&fixture("transactionUndone")), Ok(AppFrame::TransactionUndone { group_id: "edit_8".to_string() }));
    assert_eq!(decode_app_frame(&fixture("transactionRedone")), Ok(AppFrame::TransactionRedone { group_id: "edit_8".to_string() }));
    assert_eq!(decode_app_frame(&fixture("artifact")), Ok(AppFrame::Artifact { pack: vec![1, 2, 3, 4], spr: vec![5, 6] }));
    assert_eq!(decode_app_frame(&fixture("exported")), Ok(AppFrame::Exported { port: "pdf".to_string(), descriptor: vec![1], data: vec![2, 3] }));
    assert_eq!(decode_app_frame(&fixture("error")), Ok(AppFrame::Error(Fault { code: "app.command.rejected".to_string(), message: "the document is read-only for this actor".to_string() })));
}

#[test]
fn the_fixture_covers_every_variant_both_banks_must_speak() {
    let rows = fixtures();
    let kinds = |direction: &str| {
        rows.iter()
            .filter(|row| row["direction"] == direction)
            .map(|row| row["payload"]["kind"].as_str().expect("wire discriminant"))
            .collect::<std::collections::BTreeSet<_>>()
    };
    assert_eq!(kinds("gateway_to_shell"), [
        "readHistory", "frameworkHistory", "readArtifact", "pureCommand", "transactionPrepare",
        "transactionCommit", "transactionRollback", "transactionUndo", "transactionRedo", "exportMedia",
        "readViewState", "readConfigState", "readDraftState", "readWindowConfigState", "viewRun",
    ].into_iter().collect());
    assert_eq!(kinds("shell_to_gateway"), [
        "historySnapshot", "emit", "transactionPrepared", "transactionCommitted", "transactionRolledBack",
        "transactionUndone", "transactionRedone", "artifact", "exported", "error", "state",
    ].into_iter().collect());
    assert!(rows.iter().all(|row| row.get("payload").and_then(|payload| payload.get("version")).and_then(serde_json::Value::as_u64) == Some(u64::from(SHELL_CHANNEL_PAYLOAD_VERSION))), "every payload declares this codec's version");
}

#[test]
fn a_payload_from_another_codec_version_is_refused_not_guessed() {
    let mut payload = fixture("transactionCommitted");
    payload.as_object_mut().unwrap().insert("version".to_string(), serde_json::json!(99));
    let error = decode_app_frame(&payload).expect_err("a future codec version is refused");
    assert!(error.contains("99") && error.contains(&SHELL_CHANNEL_PAYLOAD_VERSION.to_string()), "the refusal names both versions: {error}");
}

#[test]
fn an_unknown_frame_kind_and_a_missing_field_both_answer_a_named_error() {
    let mut unknown = fixture("transactionCommitted");
    unknown.as_object_mut().unwrap().insert("kind".to_string(), serde_json::json!("teleport"));
    assert!(decode_app_frame(&unknown).expect_err("unknown kind").contains("teleport"));
    let mut missing = fixture("transactionCommitted");
    missing.as_object_mut().unwrap().remove("editId");
    assert!(decode_app_frame(&missing).expect_err("missing field").contains("editId"));
}

#[test]
fn a_session_with_no_bridge_resolves_headless_and_stays_headless() {
    let binding = SessionChannelBinding::new(None);
    assert_eq!(binding.decided(), None, "no decision is taken until one is asked for");
    assert_eq!(binding.resolve(), ChannelKind::Headless);
    assert_eq!(binding.decided(), Some(ChannelKind::Headless));
    assert_eq!(binding.resolve(), ChannelKind::Headless, "the decision is sticky");
    assert_eq!(ChannelKind::Headless.label(), "headless");
    assert_eq!(ChannelKind::Shell.label(), "shell");
}

#[test]
fn a_shell_that_does_not_declare_the_relay_is_not_a_shell_route() {
    let handle = std::sync::Arc::new(BridgeHandle::new());
    let (id, _receiver) = handle.register();
    handle.record_hello(id, BridgeFlags::NONE);
    let slot: BridgeSlot = std::sync::Arc::new(std::sync::OnceLock::new());
    slot.set(std::sync::Arc::clone(&handle)).ok();
    let binding = SessionChannelBinding::new(Some(slot));
    assert!(binding.relay_connection().is_none(), "a shell that never claimed relayAppCommands cannot answer an AppCommand");
    assert_eq!(binding.resolve(), ChannelKind::Headless);
}

#[test]
fn a_relaying_shell_is_selected_and_reported_as_the_shell_channel() {
    let handle = std::sync::Arc::new(BridgeHandle::new());
    let (id, _receiver) = handle.register();
    handle.record_hello(id, BridgeFlags { relay_app_commands: true, shared_backbone: false, elicit: false });
    assert!(handle.shell_flags(id).relay_app_commands);
    let slot: BridgeSlot = std::sync::Arc::new(std::sync::OnceLock::new());
    slot.set(std::sync::Arc::clone(&handle)).ok();
    let binding = SessionChannelBinding::new(Some(slot));
    assert_eq!(binding.resolve(), ChannelKind::Shell);
    assert_eq!(binding.resolve().label(), "shell");
}

#[test]
fn an_app_frames_reply_is_recorded_against_its_correlation_id() {
    let handle = BridgeHandle::new();
    let (id, _receiver) = handle.register();
    let mut waiter = handle.register_app_frames(id, 41, "inst-1").expect("registered reply");
    handle.record(id, ShellToGateway::AppFrames { in_reply_to: 41, instance_id: "other".to_string(), frames: vec![b"wrong".to_vec()] });
    assert_eq!(waiter.take(), None);
    handle.record(id, ShellToGateway::AppFrames { in_reply_to: 41, instance_id: "inst-1".to_string(), frames: vec![b"{}".to_vec()] });
    assert_eq!(waiter.take(), Some(vec![b"{}".to_vec()]));
}

/// 🤖️ A delegated agent's artifact verbs never take the attached shell's route, however willing the shell: the agent is
/// its own hub participant. The human's own gateway (no delegation) still takes it.
#[test]
fn a_delegated_agent_never_routes_artifact_verbs_through_the_attached_shell() {
    let handle = std::sync::Arc::new(BridgeHandle::new());
    let (id, _receiver) = handle.register();
    handle.record_hello(id, BridgeFlags { relay_app_commands: true, shared_backbone: false, elicit: false });
    let slot: BridgeSlot = std::sync::Arc::new(std::sync::OnceLock::new());
    slot.set(std::sync::Arc::clone(&handle)).ok();
    let agent = AgentPrincipal::from_scope_names("agent:delegation-1", "delegated agent", &["artifact.write".to_string()], Some("user:human-1".to_string()));
    assert_eq!(SessionChannelBinding::for_principal(&agent, Some(std::sync::Arc::clone(&slot))).resolve(), ChannelKind::Headless);
    let human = AgentPrincipal::from_scope_names("agent:local", "human's own gateway", &["artifact.write".to_string()], None);
    assert_eq!(SessionChannelBinding::for_principal(&human, Some(slot)).resolve(), ChannelKind::Shell);
}

#[test]
fn a_session_that_resolved_shell_refuses_rather_than_editing_a_different_document() {
    let handle = std::sync::Arc::new(BridgeHandle::new());
    let (id, _receiver) = handle.register();
    handle.record_hello(id, BridgeFlags { relay_app_commands: true, shared_backbone: false, elicit: false });
    let slot: BridgeSlot = std::sync::Arc::new(std::sync::OnceLock::new());
    slot.set(std::sync::Arc::clone(&handle)).ok();
    let binding = std::sync::Arc::new(SessionChannelBinding::new(Some(slot)));
    assert_eq!(binding.resolve(), ChannelKind::Shell);
    let mut channel = ShellArtifactChannel::new(std::sync::Arc::clone(&binding), empty_catalog());
    handle.unregister(id);
    let fault = exchange_blocking(&mut channel, 0, vec![AppCommand::ReadHistory]).expect_err("the shell is gone");
    assert_eq!(fault.code, "plugin.unavailable");
    assert!(fault.message.contains("no longer attached"), "{}", fault.message);
}

#[test]
fn a_shell_with_no_open_instances_names_what_the_human_must_do() {
    let handle = std::sync::Arc::new(BridgeHandle::new());
    let (id, _receiver) = handle.register();
    handle.record_hello(id, BridgeFlags { relay_app_commands: true, shared_backbone: false, elicit: false });
    let slot: BridgeSlot = std::sync::Arc::new(std::sync::OnceLock::new());
    slot.set(std::sync::Arc::clone(&handle)).ok();
    let binding = std::sync::Arc::new(SessionChannelBinding::new(Some(slot)));
    let mut channel = ShellArtifactChannel::new(binding, empty_catalog()).with_instance_wait(Duration::from_millis(80));
    let started = Instant::now();
    let fault = exchange_blocking(&mut channel, 0, vec![AppCommand::ReadHistory]).expect_err("no instances");
    assert_eq!(fault.code, "plugin.unavailable");
    assert!(fault.message.contains("open plugin instances within 80ms"), "{}", fault.message);
    assert!(started.elapsed() >= Duration::from_millis(80) && started.elapsed() < Duration::from_secs(5), "the refusal comes after the bounded wait, never before and never unbounded");
}

/// ⏳️ A shell that just landed in a space publishes its document's instance a moment after the agent's first
/// command arrives (live user path, de, G12 session 14c): the command waits for it and addresses it — nothing
/// answers here, so it times out having ADDRESSED the instance instead of refusing `plugin.unavailable`.
#[test]
fn a_command_waits_a_bounded_time_for_the_shell_to_publish_its_plugins_instance() {
    let handle = std::sync::Arc::new(BridgeHandle::new());
    let (id, _receiver) = handle.register();
    handle.record_hello(id, BridgeFlags { relay_app_commands: true, shared_backbone: false, elicit: false });
    handle.record(id, ShellToGateway::Instances { entries: vec![BridgeInstanceRef { plugin_id: "space".to_string(), app_id: "s.space.home".to_string(), instance_id: "1".to_string(), artifact_ref: "space:s.space.home:1".to_string(), window_ids: vec![] }] });
    let publisher = std::sync::Arc::clone(&handle);
    let late = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(150));
        publisher.record(
            id,
            ShellToGateway::Instances {
                entries: vec![
                    BridgeInstanceRef { plugin_id: "space".to_string(), app_id: "s.space.home".to_string(), instance_id: "1".to_string(), artifact_ref: "space:s.space.home:1".to_string(), window_ids: vec![] },
                    BridgeInstanceRef { plugin_id: "note".to_string(), app_id: "s.note.note".to_string(), instance_id: "2".to_string(), artifact_ref: "note:s.note.note:2".to_string(), window_ids: vec!["note-main".to_string()] },
                ],
            },
        );
    });
    let slot: BridgeSlot = std::sync::Arc::new(std::sync::OnceLock::new());
    slot.set(std::sync::Arc::clone(&handle)).ok();
    let binding = std::sync::Arc::new(SessionChannelBinding::new(Some(slot)));
    let mut channel = ShellArtifactChannel::new(binding, empty_catalog()).for_plugin("note").with_timeout(Duration::from_millis(60)).with_instance_wait(Duration::from_secs(5));
    let fault = exchange_blocking(&mut channel, 0, vec![AppCommand::ReadArtifact]).expect_err("nothing answers");
    late.join().expect("publisher thread");
    assert_eq!(fault.code, "budget.exceeded", "{}", fault.message);
}

#[test]
fn a_silent_shell_times_out_into_a_retryable_budget_fault_and_never_hangs() {
    let handle = std::sync::Arc::new(BridgeHandle::new());
    let (id, _receiver) = handle.register();
    handle.record_hello(id, BridgeFlags { relay_app_commands: true, shared_backbone: false, elicit: false });
    handle.record(id, ShellToGateway::Instances { entries: vec![BridgeInstanceRef { plugin_id: "note".to_string(), app_id: "note".to_string(), instance_id: "inst-1".to_string(), artifact_ref: "note-1".to_string(), window_ids: vec!["w1".to_string()] }] });
    let slot: BridgeSlot = std::sync::Arc::new(std::sync::OnceLock::new());
    slot.set(std::sync::Arc::clone(&handle)).ok();
    let binding = std::sync::Arc::new(SessionChannelBinding::new(Some(slot)));
    let mut channel = ShellArtifactChannel::new(binding, empty_catalog()).with_timeout(Duration::from_millis(60));
    let started = Instant::now();
    let fault = exchange_blocking(&mut channel, 0, vec![AppCommand::ReadHistory]).expect_err("nothing ever answers");
    assert_eq!(fault.code, "budget.exceeded");
    assert!(started.elapsed() < Duration::from_secs(5), "the wait is bounded, not forever");
}

/// 🎯️ An artifact handle names its own plugin, and that is what a capability-less command resolves
/// an instance from. Measured inside `s` before this rule existed: with a spawned `note` editor open
/// the shell reported 3 instances and `ReadArtifact` refused outright, cascading (f1)…(f8) of the
/// live agent gate (ticket 26/09/18, S6 §5.4).
///
/// 🎯️ Nothing answers, so the exchange still times out — but it times out having ADDRESSED an
/// instance, which is the whole statement: before the rule it refused `plugin.unavailable` here.
#[test]
fn a_capability_less_command_resolves_the_one_open_instance_of_its_own_plugin() {
    let handle = std::sync::Arc::new(BridgeHandle::new());
    let (id, _receiver) = handle.register();
    handle.record_hello(id, BridgeFlags { relay_app_commands: true, shared_backbone: false, elicit: false });
    handle.record(id, ShellToGateway::Instances {
        entries: vec![
            BridgeInstanceRef { plugin_id: "space".to_string(), app_id: "s.space.home".to_string(), instance_id: "2".to_string(), artifact_ref: "space:s.space.home:2".to_string(), window_ids: vec!["s-home-main".to_string()] },
            BridgeInstanceRef { plugin_id: "note".to_string(), app_id: "s.note.note".to_string(), instance_id: "4".to_string(), artifact_ref: "note:s.note.note:4".to_string(), window_ids: vec!["note-4::note-composite".to_string()] },
        ],
    });
    let slot: BridgeSlot = std::sync::Arc::new(std::sync::OnceLock::new());
    slot.set(std::sync::Arc::clone(&handle)).ok();
    let binding = std::sync::Arc::new(SessionChannelBinding::new(Some(slot)));
    let mut channel = ShellArtifactChannel::new(binding, empty_catalog()).for_plugin("note").with_timeout(Duration::from_millis(60));
    let fault = exchange_blocking(&mut channel, 0, vec![AppCommand::ReadArtifact]).expect_err("nothing answers");
    assert_eq!(fault.code, "budget.exceeded", "{}", fault.message);
}

/// 🎯️ Several open instances of the artifact's own plugin is genuinely ambiguous, and an ambiguous
/// handle is refused BY NAME rather than resolved silently — picking one would edit a document the
/// agent never named.
#[test]
fn an_ambiguous_artifact_handle_is_refused_by_name_with_its_candidates() {
    let handle = std::sync::Arc::new(BridgeHandle::new());
    let (id, _receiver) = handle.register();
    handle.record_hello(id, BridgeFlags { relay_app_commands: true, shared_backbone: false, elicit: false });
    handle.record(id, ShellToGateway::Instances {
        entries: vec![
            BridgeInstanceRef { plugin_id: "note".to_string(), app_id: "s.note.note".to_string(), instance_id: "4".to_string(), artifact_ref: "note:s.note.note:4".to_string(), window_ids: vec![] },
            BridgeInstanceRef { plugin_id: "note".to_string(), app_id: "s.note.note".to_string(), instance_id: "9".to_string(), artifact_ref: "note:s.note.note:9".to_string(), window_ids: vec![] },
        ],
    });
    let slot: BridgeSlot = std::sync::Arc::new(std::sync::OnceLock::new());
    slot.set(std::sync::Arc::clone(&handle)).ok();
    let binding = std::sync::Arc::new(SessionChannelBinding::new(Some(slot)));
    let mut channel = ShellArtifactChannel::new(binding, empty_catalog()).for_plugin("note");
    let fault = exchange_blocking(&mut channel, 0, vec![AppCommand::ReadArtifact]).expect_err("two candidates");
    assert_eq!(fault.code, "plugin.unavailable");
    assert!(fault.message.contains("note:s.note.note:4"), "{}", fault.message);
    assert!(fault.message.contains("note:s.note.note:9"), "{}", fault.message);
}

#[test]
fn inference_never_travels_the_shell_route() {
    let binding = std::sync::Arc::new(SessionChannelBinding::new(None));
    let mut channel = ShellArtifactChannel::new(binding, empty_catalog());
    let fault = exchange_blocking(&mut channel, 0, vec![AppCommand::Infer(InferCommand{plugin_id:"neutral".into(),artifact_kind:"test.neutral.record".into(),inference_schema:"test.neutral.record.compute".into(),document_generation:3,retained_policy:semio_framework_value::RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:3,maximum_capacity_bytes:129,maximum_release_bytes:4096,maximum_depth:2},revision:7,cancellation_id:"original shell refusal cancellation".into(),work_units:11,maximum_elapsed_milliseconds:13,canonical_payload:Vec::new(),artifact_id:String::new(),artifact_document:None,cancel:InferenceCancel::default()})]).expect_err("inference is refused");
    assert_eq!(fault.code, "plugin.unavailable");
    assert!(fault.message.contains("inference"), "{}", fault.message);
}

#[test]
fn the_port_contract_of_one_command_per_exchange_is_enforced_here_too() {
    let binding = std::sync::Arc::new(SessionChannelBinding::new(None));
    let mut channel = ShellArtifactChannel::new(binding, empty_catalog());
    let fault = exchange_blocking(&mut channel, 0, vec![AppCommand::ReadHistory, AppCommand::ReadArtifact]).expect_err("two commands");
    assert_eq!(fault.code, "channel.not-wired");
    assert!(fault.message.contains("exactly one command"), "{}", fault.message);
}

#[test]
fn explicit_targets_follow_the_neutral_owned_instance_corpus() {
    let cases: serde_json::Value = serde_json::from_str(fixture_text!("../../../🧪️tests/🎯️target/🔣️.json")).expect("neutral target corpus");
    let base = semio_os_mcp_capabilities::core_capabilities::gateway_only_catalog();
    let mut capability = base.entries[0].clone();
    capability.owner = semio_os_mcp_catalog::catalog::CapabilityOwner::Plugin { plugin_id: "test".into(), app_id: Some("editor".into()), window_kind_id: None, mode_id: None, label: None };
    let capability_id = capability.id.as_str().to_string();
    let catalog = std::sync::Arc::new(Catalog { hash: "target-corpus".into(), entries: vec![capability] });
    let handle = std::sync::Arc::new(BridgeHandle::new());
    let (connection, _receiver) = handle.register();
    handle.record_hello(connection, BridgeFlags { relay_app_commands: true, shared_backbone: false, elicit: false });
    let entries = cases["entries"].as_array().unwrap().iter().map(|entry| BridgeInstanceRef {
        plugin_id: entry["pluginId"].as_str().unwrap().into(), app_id: entry["appId"].as_str().unwrap().into(),
        instance_id: entry["instanceId"].as_str().unwrap().into(), artifact_ref: entry["artifactRef"].as_str().unwrap().into(),
        window_ids: entry["windowIds"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().into()).collect(),
    }).collect();
    handle.record(connection, ShellToGateway::Instances { entries });
    let slot: BridgeSlot = std::sync::Arc::new(std::sync::OnceLock::new());
    slot.set(std::sync::Arc::clone(&handle)).ok();
    let binding = std::sync::Arc::new(SessionChannelBinding::new(Some(slot)));
    let mut channel = ShellArtifactChannel::new(binding, catalog);
    for (index, row) in cases["selectionCases"].as_array().unwrap().iter().enumerate() {
        let instance = 0x8000_0000 + index as u32;
        let target = serde_json::from_value(row["target"].clone()).expect("typed target");
        let result = channel.select_target(instance, &capability_id, &target);
        match row["selected"].as_str() {
            Some(expected) => {
                let resolved = result.expect("owned unique target");
                let entry = cases["entries"].as_array().unwrap().iter().find(|entry| entry["instanceId"] == expected).unwrap();
                assert_eq!(resolved.instance_id.as_deref(), Some(expected));
                assert_eq!(resolved.artifact_ref.as_deref(), entry["artifactRef"].as_str());
                assert_eq!(resolved.plugin_id.as_deref(), entry["pluginId"].as_str());
                assert_eq!(resolved.app_id.as_deref(), entry["appId"].as_str());
                assert_eq!(channel.bound.lock().unwrap().get(&instance).map(String::as_str), Some(expected));
                let preview = AppCommand::PureCommand { capability_id: capability_id.clone(), input: serde_json::json!({}), view_state: None };
                for command in [preview, AppCommand::ReadHistory, AppCommand::ReadArtifact] {
                    let owner = channel.owner_of(&handle, connection, instance, expected, &command).expect("owned window");
                    let payload = encode_addressed_app_command(&command, owner.as_ref());
                    for field in ["ownerPluginId", "ownerWindowId", "ownerArtifactRef"] {
                        assert_eq!(payload.get(field), row["requestOwner"].get(field));
                    }
                }
            }
            None => assert!(result.is_err(), "ambiguous or foreign target must fail"),
        }
    }
}

/// 🪪️ The shared owner corpus: one rule picks the window, and both refusals speak English and German.
#[test]
fn the_shared_owner_corpus_picks_one_window_or_refuses_by_name() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../🧪️tests/🪪️owner/🔣️.json")).expect("owner corpus");
    for row in fixture["resolve"].as_array().expect("rows") {
        let windows = OwnerWindows {
            listed: row["listed"].as_array().unwrap().iter().filter_map(serde_json::Value::as_str).collect(),
            observed: row["observed"].as_array().unwrap().iter().filter_map(|pair| Some((pair[0].as_str()?, pair[1].as_str()?))).collect(),
            active: row["active"].as_str(),
            kind: row["kind"].as_str(),
            named: row["named"].as_str(),
        };
        let resolved = resolve_owner_window(&windows);
        match row["refusal"].as_str() {
            Some(refusal) => assert_eq!(resolved, Err(if refusal == "no-window" { OwnerRefusal::NoWindow } else { OwnerRefusal::ForeignWindow }), "{}", row["name"]),
            None => assert_eq!(resolved.ok(), row["window"].as_str(), "{}", row["name"]),
        }
    }
    for (refusal, words) in [(OwnerRefusal::NoWindow, ["no open window", "kein offenes Fenster"]), (OwnerRefusal::ForeignWindow, ["does not belong", "gehört nicht"])] {
        assert!(words.iter().all(|word| refusal.message("2").contains(word)));
    }
    let live = &fixture["live"];
    let handle = BridgeHandle::new();
    let (connection, _receiver) = handle.register();
    let text = |key: &str| live[key].as_str().unwrap().to_string();
    let window_ids = live["windowIds"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().into()).collect();
    handle.record(connection, ShellToGateway::Instances { entries: vec![BridgeInstanceRef { plugin_id: text("pluginId"), app_id: text("appId"), instance_id: text("instanceId"), artifact_ref: text("artifactRef"), window_ids }] });
    let owner = shell_window_owner(&handle, connection, live["instanceId"].as_str().unwrap(), None, None).expect("the only window");
    let expected = &fixture["owned"][0]["owner"];
    assert_eq!([owner.plugin_id.as_str(), owner.window_id.as_str(), owner.artifact_ref.as_str()], ["ownerPluginId", "ownerWindowId", "ownerArtifactRef"].map(|key| expected[key].as_str().unwrap()));
    assert!(shell_window_owner(&handle, connection, "9", None, None).is_err());
}

/// 🪆️ The shared member fixture: the command the gateway sends and the reply a shell answers decode to every owned member under its
/// `child:<slot>/<childId>` key.
#[test]
fn a_shells_owned_members_decode_to_inference_dependencies() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../🐚️channel/🧪️tests/🧫️fixtures/🪆️child-heads/🔣️.json")).expect("fixture");
    assert_eq!(encode_app_command(&semio_os_mcp_port::channel_port::AppCommand::ReadChildHeads), fixture["command"]);
    let expected: Vec<(String, Vec<u8>)> = fixture["reply"]["members"].as_array().expect("members").iter().zip(fixture["bytes"].as_array().expect("bytes")).map(|(member, bytes)| (member["key"].as_str().expect("key").to_string(), bytes.as_array().expect("row").iter().map(|byte| byte.as_u64().expect("byte") as u8).collect())).collect();
    assert_eq!(decode_app_frame(&fixture["reply"]).expect("decodes"), semio_os_mcp_port::channel_port::AppFrame::ChildHeads(expected));
}
