//! 🧱️ Ui_quick of the tools-gateway crate: Artifact, ui, context resource and prompt tools.

use semio_framework_test_fixtures::fixture_text;
use std::sync::Arc;
use std::sync::OnceLock;
use std::time::Duration;
use std::time::Instant;
use crate::ui::{conversation_reply_handler, open_dialog_shell_command, read_ui_resource as read_owned_ui_resource, register_ui_tools as register_owned_ui_tools, ui_resource_templates, ui_resources, JobAccess};
use semio_os_mcp_bridge::session::{AgentConversation, BridgeHandle};
use semio_os_mcp_bridge::shell_command_dispatch::{BridgeSlot, dispatch_shell_command_with_timeout};
use semio_os_mcp_bridge_codec::bridge::{AGENT_CONVERSATION_MAX_TEXT, GatewayToShell, SELF_PUBLISHING_CONVERSATION_TOOLS, ShellToGateway, truncate_conversation_text};
use semio_os_mcp_capabilities::capability_declarations::ui_capabilities;
use semio_os_mcp_catalog::catalog::{CapabilityKind, ToolExposure};
use semio_os_mcp_foundation::errors::GatewayErrorCode;
use semio_os_mcp_foundation::handles::{HandleTable, IdempotencyStore, SessionHandle};
use semio_os_mcp_foundation::audit::{AuditSinks, ClientInfo, InMemoryAuditSink};
use semio_os_mcp_dispatch::actions::ActionAdapter;
use semio_os_mcp_port::channel_port::UnboundArtifactChannel;
use semio_os_mcp_routing::routing_and_shell_routed::ArtifactChannels;
use semio_os_mcp_port::policy::{AgentPrincipal, AutoApprovePolicy, PolicyEngine};
use semio_os_mcp_wire::job_registry::{JobRegistry, JobStatus, job_registry};
use semio_os_mcp_wire::notify::{NotificationSink, NotificationSlot, RecordingSink, ResourceSubscriptions, notification_slot};
use semio_os_mcp_wire::protocol::{InMemoryToolRegistry, ToolRegistry, is_valid_tool_name};

/// 🧪️ Reads a committed fixture from the package directory at run time instead of embedding it in the test binary.


fn ui_principal(scopes: &[&str]) -> AgentPrincipal {
    AgentPrincipal::from_scope_names("agent:test", "test", &scopes.iter().map(|scope| scope.to_string()).collect::<Vec<_>>(), None)
}

#[test]
fn ui_focus_and_ui_reveal_refuse_a_principal_without_ui_control_before_any_argument_or_bridge_check() {
    let mut registry = InMemoryToolRegistry::new();
    register_ui_tools(&mut registry, Some(filled_slot()), None, ui_principal(&["workspace.read"]));
    for (tool, arguments) in [("ui_focus", serde_json::json!({ "windowId": 7 })), ("ui_reveal", serde_json::json!({}))] {
        let answer = registry.call(tool, arguments).expect("tool registered");
        assert!(answer.is_error);
        assert_eq!(answer.structured_content.as_ref().expect("typed error")["code"], "PERMISSION_DENIED", "{tool}: {:?}", answer.structured_content);
    }
}

fn register_ui_tools(registry: &mut InMemoryToolRegistry, bridge: Option<BridgeSlot>, workspace: Option<Arc<semio_os_mcp_workspace::headless_workspace_state::HeadlessWorkspace>>, principal: AgentPrincipal) {
    let actions = test_actions();
    register_owned_ui_tools(registry, bridge, workspace, principal, JobAccess::new(actions.handles().clone(), test_session()), actions, test_session());
}

fn test_session() -> SessionHandle {
    SessionHandle::new("test-session")
}

/// 🎭️ An action adapter with no artifact channel: `ui_command` uses only its approval path.
fn test_actions() -> Arc<ActionAdapter> {
    Arc::new(ActionAdapter::new(Box::new(ArtifactChannels::Unbound(UnboundArtifactChannel)), Arc::new(HandleTable::new()), Arc::new(IdempotencyStore::new()), Arc::new(AuditSinks::InMemory(InMemoryAuditSink::new())), AutoApprovePolicy::Never, ClientInfo { name: "test".into(), version: "0".into() }))
}

fn read_ui_resource(uri: &str, bridge: Option<&BridgeSlot>, workspace: Option<&Arc<semio_os_mcp_workspace::headless_workspace_state::HeadlessWorkspace>>) -> Option<Result<Vec<semio_os_mcp_wire::protocol::ResourceContent>, semio_os_mcp_foundation::errors::GatewayError>> {
    read_owned_ui_resource(uri, bridge, workspace, None)
}

/// 🔒️ The one gateway-held headless shell state is process-wide: tests that write it and read it back take turns.
fn headless_chrome() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    LOCK.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn full_registry() -> InMemoryToolRegistry {
    let mut registry = InMemoryToolRegistry::new();
    register_ui_tools(&mut registry, None, None, ui_principal(&["ui.control", "ui.observe"]));
    registry
}

/// 🔌️ A `BridgeSlot` already filled with a live handle — the "bridge exists, no shell attached"
/// tier, which every `Option<BridgeSlot>` entry point now takes instead of a bare handle.
fn filled_slot() -> BridgeSlot {
    let slot: BridgeSlot = Arc::new(OnceLock::new());
    assert!(slot.set(Arc::new(BridgeHandle::new())).is_ok(), "a fresh slot is empty");
    slot
}

#[test]
fn all_ui_tools_register_under_valid_mcp_names_with_object_top_level_schemas() {
    let registry = full_registry();
    let tools = registry.list();
    let names = ["ui_focus", "ui_reveal", "ui_dialog_open", "ui_state", "ui_command", "job_get", "job_cancel"];
    for name in names {
        let tool = tools.iter().find(|tool| tool.name == name).unwrap_or_else(|| panic!("missing tool {name}"));
        assert!(is_valid_tool_name(&tool.name));
        assert_eq!(tool.input_schema["type"], "object", "{name} input_schema");
        let output_schema = tool.output_schema.as_ref().unwrap_or_else(|| panic!("{name} has no output_schema"));
        assert_eq!(output_schema["type"], "object", "{name} output_schema");
    }
    assert_eq!(tools.len(), names.len());
}

#[test]
fn ui_capabilities_expose_the_tool_names_with_the_right_kinds() {
    let capabilities = ui_capabilities();
    assert_eq!(capabilities.len(), 7);
    let expectations = [
        ("ui.focus", "ui_focus", CapabilityKind::Ui),
        ("ui.reveal", "ui_reveal", CapabilityKind::Ui),
        ("ui.state", "ui_state", CapabilityKind::Ui),
        ("ui.command.run", "ui_command", CapabilityKind::Ui),
        ("conversation.reply", "conversation_reply", CapabilityKind::Ui),
        ("job.get", "job_get", CapabilityKind::Job),
        ("job.cancel", "job_cancel", CapabilityKind::Job),
    ];
    for (id, tool_name, kind) in expectations {
        let capability = capabilities.iter().find(|capability| capability.id.as_str() == id).unwrap_or_else(|| panic!("missing capability {id}"));
        assert_eq!(capability.kind, kind);
        assert_eq!(capability.exposure, ToolExposure::Direct { tool_name: tool_name.to_string() });
        assert_eq!(capability.input_schema["type"], "object");
        assert_eq!(capability.output_schema["type"], "object");
    }
}

fn open_dialog_cases_text() -> &'static str {
    fixture_text!("../../../../📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗨️agent-dialog-open/🧪️tests/🧫️cases/🔣️.json")
}

fn open_dialog_cases() -> Vec<serde_json::Value> {
    serde_json::from_str::<serde_json::Value>(open_dialog_cases_text()).expect("open-dialog cases are JSON")["cases"].as_array().expect("cases array").clone()
}

#[test]
fn the_dialog_capability_is_the_direct_ui_dialog_open_tool_under_the_dialog_scope() {
    let capability = semio_os_mcp_catalog::catalog::ui_dialog_open_capability(&["createArtifact".to_string()]);
    assert_eq!(capability.exposure, ToolExposure::Direct { tool_name: "ui_dialog_open".to_string() });
    assert_eq!(capability.kind, CapabilityKind::Ui);
    assert_eq!(capability.policy.scopes.iter().map(|scope| scope.0.as_str()).collect::<Vec<_>>(), ["ui.dialog"]);
    assert!(full_registry().list().iter().any(|tool| tool.name == "ui_dialog_open"));
}

#[test]
fn ui_dialog_open_builds_exactly_the_open_dialog_shell_command_the_renderer_plans_against() {
    for case in open_dialog_cases().iter().filter(|case| case["gatewayBuilds"] != serde_json::json!(false)) {
        assert_eq!(open_dialog_shell_command(&case["arguments"]).expect("valid arguments"), case["shellCommand"], "{}", case["name"]);
    }
}

#[test]
fn ui_dialog_open_refuses_a_missing_or_malformed_argument_before_any_shell_is_asked() {
    for arguments in [serde_json::json!({}), serde_json::json!({ "dialogId": "" }), serde_json::json!({ "dialogId": 7 }), serde_json::json!({ "dialogId": "a", "args": ["x"] })] {
        let error = open_dialog_shell_command(&arguments).expect_err("invalid");
        assert_eq!(error.code, GatewayErrorCode::InputInvalid, "{arguments}");
    }
    let mut registry = InMemoryToolRegistry::new();
    register_ui_tools(&mut registry, Some(filled_slot()), None, ui_principal(&["ui.control", "ui.observe"]));
    let result = registry.call("ui_dialog_open", serde_json::json!({})).expect("tool registered");
    assert_eq!(result.structured_content.expect("typed error")["code"], "INPUT_INVALID");
}

#[test]
fn ui_dialog_open_refuses_a_principal_without_ui_control() {
    let mut registry = InMemoryToolRegistry::new();
    register_ui_tools(&mut registry, Some(filled_slot()), None, ui_principal(&["workspace.read"]));
    let denied = registry.call("ui_dialog_open", serde_json::json!({ "dialogId": "a" })).expect("tool registered");
    assert_eq!(denied.structured_content.expect("typed error")["code"], "PERMISSION_DENIED");
}

/// 🗨️ A stand-in shell answers each `openDialog` it receives with the fault the real renderer's plan gives for it
/// (the same cases the TypeScript tests run), and the tool turns it into the ok answer or the typed refusal.
#[test]
fn ui_dialog_open_relays_the_shells_answer_as_success_or_a_typed_refusal() {
    let slot = filled_slot();
    let bridge = slot.get().expect("filled").clone();
    let (connection_id, mut outbox) = bridge.register();
    let cases: Vec<serde_json::Value> = open_dialog_cases().into_iter().filter(|case| case["gatewayBuilds"] != serde_json::json!(false)).collect();
    let replies = cases.clone();
    let reply_bridge = bridge.clone();
    let replier = std::thread::spawn(move || {
        for case in replies {
            let deadline = Instant::now() + Duration::from_millis(5_000);
            let (seq, command) = loop {
                match outbox.try_recv() {
                    Some(GatewayToShell::ShellCommand { seq, command, .. }) => break (seq, command),
                    Some(other) => panic!("the gateway queued {other:?} instead of a ShellCommand"),
                    None => {
                        assert!(Instant::now() < deadline, "no ShellCommand was queued");
                        std::thread::sleep(Duration::from_millis(1));
                    }
                }
            };
            assert_eq!(serde_json::from_slice::<serde_json::Value>(&command).expect("JSON command"), case["shellCommand"]);
            let fault = case["plan"]["fault"].as_str().map(str::to_string);
            reply_bridge.record(connection_id, ShellToGateway::ShellCommandResult { in_reply_to: seq, ok: fault.is_none(), fault });
        }
    });
    let mut registry = InMemoryToolRegistry::new();
    register_ui_tools(&mut registry, Some(slot), None, ui_principal(&["ui.control", "ui.observe"]));
    for case in &cases {
        let result = registry.call("ui_dialog_open", case["arguments"].clone()).expect("tool registered");
        let structured = result.structured_content.clone().expect("structured content");
        match case["plan"]["fault"].as_str() {
            None => assert!(!result.is_error && structured["ok"] == true && structured["dialogId"] == case["arguments"]["dialogId"], "{}: {structured}", case["name"]),
            Some("dialog.no-session") => assert!(result.is_error && structured["code"] == "PLUGIN_UNAVAILABLE" && structured["retryable"] == true, "{}: {structured}", case["name"]),
            Some(_) => assert!(result.is_error && structured["code"] == "INPUT_INVALID" && structured["details"]["remedy"]["de"].is_string(), "{}: {structured}", case["name"]),
        }
    }
    replier.join().expect("reply thread");
}

#[test]
fn ui_focus_reveal_and_dialog_open_drive_the_headless_chrome_with_or_without_a_bridge() {
    let _chrome = headless_chrome();
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../🖥️ui/🧪️tests/🧫️fixtures/🪟️headless-chrome/🔣️.json")).expect("headless chrome cases are JSON");
    for bridge in [None, Some(filled_slot())] {
        let mut registry = InMemoryToolRegistry::new();
        register_ui_tools(&mut registry, bridge, None, ui_principal(&["ui.control", "ui.observe"]));
        for case in fixture["cases"].as_array().expect("cases array") {
            let name = case["name"].as_str().expect("case name");
            let answer = registry.call(case["tool"].as_str().expect("tool"), case["arguments"].clone()).expect("tool registered");
            let structured = answer.structured_content.expect("structured answer");
            assert!(!answer.is_error && structured["shell"] == "headless", "{name}: {structured}");
            let state = registry.call("ui_state", serde_json::json!({})).expect("tool registered").structured_content.expect("state");
            for (pointer, expected) in case["expect"].as_object().expect("expectations") {
                assert_eq!(state["untrusted"]["content"].pointer(pointer).unwrap_or(&serde_json::Value::Null), expected, "{name} {pointer}");
            }
            if let Some(dialog_id) = case["topDialog"].as_str() {
                assert_eq!(state["untrusted"]["content"]["dialogStack"].as_array().and_then(|stack| stack.last()).map(|dialog| &dialog["dialogId"]), Some(&serde_json::json!(dialog_id)), "{name}");
            }
        }
    }
}

#[test]
fn ui_reveal_rejects_a_bad_anchor_as_input_invalid() {
    let registry = full_registry();
    let result = registry.call("ui_reveal", serde_json::json!({ "anchor": "middle", "path": [] })).expect("known tool name resolves");
    assert!(result.is_error);
    assert_eq!(result.structured_content.unwrap()["code"], "INPUT_INVALID");
}

#[test]
fn ui_resources_and_templates_never_depend_on_bridge_presence() {
    assert_eq!(ui_resources(None).len(), 4);
    assert_eq!(ui_resources(Some(&filled_slot())).len(), 4);
    for resources in [ui_resources(None), ui_resources(Some(&filled_slot()))] {
        assert!(resources.iter().any(|resource| resource.uri == "semio://ui/agent-messages"), "the agent's own inbox is listed at every tier, like every other UI resource");
    }
    let templates = ui_resource_templates();
    assert!(templates.iter().any(|template| template.uri_template == "semio://window/{windowId}"));
    assert!(templates.iter().any(|template| template.uri_template == "semio://job/{jobHandle}"));
}

#[test]
fn read_ui_resource_returns_none_for_a_non_ui_uri() {
    assert!(read_ui_resource("semio://not-a-resource", None, None).is_none());
    assert!(read_ui_resource("semio://capability", None, None).is_none());
}

fn resource_value(uri: &str) -> serde_json::Value {
    let contents = read_ui_resource(uri, None, None).expect("ours").expect("answered headless");
    serde_json::from_str(contents[0].text.as_ref().expect("text content")).expect("resource JSON")
}

#[test]
fn ui_resources_answer_from_the_headless_state_without_a_shell() {
    for uri in ["semio://window", "semio://ui/active-context", "semio://ui/selection"] {
        assert_eq!(resource_value(uri)["shell"], "headless", "{uri}");
    }
}

#[test]
fn ui_command_runs_the_shared_fixture_on_the_headless_state_and_ui_state_reads_it() {
    let _chrome = headless_chrome();
    let mut registry = InMemoryToolRegistry::new();
    register_ui_tools(&mut registry, None, None, ui_principal(&["shell.control", "shell.observe"]));
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../🖥️ui/🧪️tests/🧫️fixtures/🎮️ui-command/🔣️.json")).expect("ui_command cases are JSON");
    for case in fixture["cases"].as_array().expect("cases array") {
        let name = case["name"].as_str().expect("case name");
        let answer = registry.call("ui_command", serde_json::json!({ "command": case["id"], "arguments": case["arguments"] })).expect("tool registered");
        let structured = answer.structured_content.expect("structured answer");
        if let Some(code) = case["code"].as_str() {
            assert_eq!(structured["code"], code, "{name}: {structured}");
            assert!(structured["details"]["remedy"]["en"].is_string() && structured["details"]["remedy"]["de"].is_string(), "{name}: {structured}");
            continue;
        }
        assert!(!answer.is_error, "{name}: {structured}");
        assert_eq!(structured["shell"], "headless", "{name}");
        assert_eq!(serde_json::to_value(crate::ui::shell_state::decode_shell_command(case["id"].as_str().expect("id"), &case["arguments"]).expect(name)).expect("command encodes"), case["command"], "{name}");
        let state = registry.call("ui_state", serde_json::json!({})).expect("tool registered").structured_content.expect("state");
        for (pointer, expected) in case["expect"].as_object().expect("expectations") {
            assert_eq!(state["untrusted"]["content"].pointer(pointer), Some(expected), "{name} {pointer}");
        }
    }
}

#[test]
fn every_shell_capability_decodes_to_its_own_command_variant() {
    let catalog = crate::ui::shell_state::command_catalog();
    let commands = catalog["commands"].as_array().expect("commands");
    assert_eq!(commands.len(), semio_os_shell::shell_capabilities().len());
    for (command, capability) in commands.iter().zip(semio_os_shell::shell_capabilities()) {
        assert_eq!(command["id"], capability.id);
        assert_eq!(command["arguments"]["type"], "object", "{}", capability.id);
    }
}

/// 🧩️ The smallest value one published argument schema admits.
fn minimal_instance(schema: &serde_json::Value, definitions: &serde_json::Value) -> serde_json::Value {
    if let Some(name) = schema["$ref"].as_str().and_then(|reference| reference.strip_prefix("#/$defs/")) {
        return minimal_instance(&definitions[name], definitions);
    }
    if let Some(value) = schema.get("const").or_else(|| schema["enum"].get(0)) {
        return value.clone();
    }
    if let Some(variants) = schema["oneOf"].as_array().or_else(|| schema["anyOf"].as_array()) {
        let chosen = variants.iter().find(|variant| variant["type"] == "null").unwrap_or(&variants[0]);
        return minimal_instance(chosen, definitions);
    }
    let kind = match &schema["type"] {
        serde_json::Value::Array(kinds) if kinds.iter().any(|kind| kind == "null") => "null",
        serde_json::Value::Array(kinds) => kinds[0].as_str().unwrap_or_default(),
        other => other.as_str().unwrap_or_default(),
    };
    match kind {
        "object" => serde_json::Value::Object(schema["required"].as_array().into_iter().flatten().filter_map(serde_json::Value::as_str).map(|name| (name.to_string(), minimal_instance(&schema["properties"][name], definitions))).collect()),
        "array" => serde_json::Value::Array((0..schema["minItems"].as_u64().unwrap_or(0)).map(|_| minimal_instance(&schema["items"], definitions)).collect()),
        "string" => serde_json::json!("a"),
        "integer" | "number" => schema.get("minimum").cloned().unwrap_or_else(|| serde_json::json!(0)),
        "boolean" => serde_json::json!(false),
        _ => serde_json::Value::Null,
    }
}

#[test]
fn every_listed_argument_contract_is_exactly_what_ui_command_admits() {
    let catalog = crate::ui::shell_state::command_catalog();
    for command in catalog["commands"].as_array().expect("commands") {
        let id = command["id"].as_str().expect("id");
        let minimal = minimal_instance(&command["arguments"], &catalog["$defs"]);
        crate::ui::shell_state::decode_shell_command(id, &minimal).unwrap_or_else(|error| panic!("{id} refuses its own listed arguments {minimal}: {}", error.message));
        for name in command["arguments"]["required"].as_array().into_iter().flatten().filter_map(serde_json::Value::as_str) {
            let mut without = minimal.clone();
            without.as_object_mut().expect("arguments object").remove(name);
            let refusal = crate::ui::shell_state::decode_shell_command(id, &without).expect_err(&format!("{id} admits a call without its listed required `{name}`"));
            assert!(refusal.message.contains(name), "{id}: {}", refusal.message);
        }
        let mut extra = minimal.clone();
        extra.as_object_mut().expect("arguments object").insert("unlisted".into(), serde_json::Value::Null);
        assert!(crate::ui::shell_state::decode_shell_command(id, &extra).is_err(), "{id} admits an unlisted argument");
    }
}

#[test]
fn window_resource_prefers_observed_windows_and_falls_back_to_extra_windows() {
    let slot = filled_slot();
    let bridge = slot.get().unwrap();
    let (connection, _) = bridge.register();
    for (state, expected) in [
        (serde_json::json!({"activeWindowId": "main", "observedWindows": [{"windowId": "main", "kind": "world"}], "extraWindows": [{"windowId": "old", "kind": "plan"}]}), "main"),
        (serde_json::json!({"extraWindows": [{"windowId": "extra", "kind": "plan"}]}), "extra"),
    ] {
        bridge.record(connection, ShellToGateway::ShellState { revision: 1, state: serde_json::to_vec(&state).unwrap() });
        let contents = read_ui_resource("semio://window", Some(&slot), None).unwrap().unwrap();
        let value: serde_json::Value = serde_json::from_str(contents[0].text.as_ref().unwrap()).unwrap();
        assert_eq!(value["windows"].as_array().unwrap().len(), 1);
        assert_eq!(value["windows"][0]["windowId"], expected);
    }
}

#[test]
fn selection_resource_reads_the_focused_instance_and_envelops_its_ids() {
    use semio_os_mcp_bridge_codec::bridge::BridgeInstanceRef;
    let slot = filled_slot();
    let bridge = slot.get().unwrap().clone();
    let (connection, mut outbox) = bridge.register();
    bridge.record(connection, ShellToGateway::ShellState { revision: 1, state: serde_json::to_vec(&serde_json::json!({"revision": 1, "activeWindowId": "w2"})).unwrap() });
    bridge.record(connection, ShellToGateway::Instances { entries: vec![BridgeInstanceRef { plugin_id: "p".into(), app_id: "a".into(), instance_id: "2".into(), artifact_ref: "artifact".into(), window_ids: vec!["w2".into()] }] });
    let responder = bridge.clone();
    let worker = std::thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(3);
        loop {
            if let Some(GatewayToShell::AppCommand { seq, instance_id, command }) = outbox.try_recv() {
                assert_eq!(instance_id, "2");
                assert_eq!(serde_json::from_slice::<serde_json::Value>(&command).unwrap()["kind"], "readLocalInteraction");
                let frame = serde_json::json!({"version": 1, "kind": "localInteraction", "capture": {"identity": {"appInstanceId": 2}, "state": {"selection": {"nodes": {"ids": ["node-1"], "granularity": "object"}}}}});
                responder.record(connection, ShellToGateway::AppFrames { in_reply_to: seq, instance_id, frames: vec![serde_json::to_vec(&frame).unwrap()] });
                break;
            }
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(1));
        }
    });
    let contents = read_ui_resource("semio://ui/selection", Some(&slot), None).unwrap().unwrap();
    let value: serde_json::Value = serde_json::from_str(contents[0].text.as_ref().unwrap()).unwrap();
    assert_eq!(value["untrusted"]["schema"], "semio.mcp.untrusted-content/v1");
    assert_eq!(value["untrusted"]["content"]["capture"]["state"]["selection"]["nodes"]["ids"][0], "node-1");
    assert!(value.get("selection").is_none());
    worker.join().unwrap();
}

#[test]
fn selection_resource_distinguishes_unavailable_from_no_focused_window() {
    let slot = filled_slot();
    let bridge = slot.get().unwrap();
    let (connection, _) = bridge.register();
    for (state, expected) in [(serde_json::json!({"activeWindowId": null}), "no-active-window"), (serde_json::json!({"activeWindowId": "missing"}), "unavailable")] {
        bridge.record(connection, ShellToGateway::ShellState { revision: 1, state: serde_json::to_vec(&state).unwrap() });
        let contents = read_ui_resource("semio://ui/selection", Some(&slot), None).unwrap().unwrap();
        let value: serde_json::Value = serde_json::from_str(contents[0].text.as_ref().unwrap()).unwrap();
        assert_eq!(value["selectionStatus"], expected);
        assert!(value["untrusted"].is_null());
    }
}

#[test]
fn selection_template_reads_the_requested_window_without_changing_focus() {
    use semio_os_mcp_bridge_codec::bridge::BridgeInstanceRef;
    assert!(ui_resource_templates().iter().any(|entry| entry.uri_template == "semio://ui/selection/{windowId}"));
    let slot = filled_slot();
    let bridge = slot.get().unwrap().clone();
    let (connection, mut outbox) = bridge.register();
    bridge.record(connection, ShellToGateway::ShellState { revision: 1, state: serde_json::to_vec(&serde_json::json!({"activeWindowId": "w1"})).unwrap() });
    let entry = |id: &str, window: &str| BridgeInstanceRef { plugin_id: "p".into(), app_id: "a".into(), instance_id: id.into(), artifact_ref: format!("artifact-{id}"), window_ids: vec![window.into()] };
    bridge.record(connection, ShellToGateway::Instances { entries: vec![entry("1", "w1"), entry("2", "w2")] });
    let responder = bridge.clone();
    let worker = std::thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(3);
        loop {
            if let Some(GatewayToShell::AppCommand { seq, instance_id, .. }) = outbox.try_recv() {
                assert_eq!(instance_id, "2");
                let frame = serde_json::json!({"version": 1, "kind": "localInteraction", "capture": {"identity": {"appInstanceId": 2}, "state": {"selection": {}}}});
                responder.record(connection, ShellToGateway::AppFrames { in_reply_to: seq, instance_id, frames: vec![serde_json::to_vec(&frame).unwrap()] });
                break;
            }
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(1));
        }
    });
    let contents = read_ui_resource("semio://ui/selection/w2", Some(&slot), None).unwrap().unwrap();
    let value: serde_json::Value = serde_json::from_str(contents[0].text.as_ref().unwrap()).unwrap();
    assert_eq!(contents[0].uri, "semio://ui/selection/w2");
    assert_eq!(value["activeWindowId"], "w1");
    assert_eq!(value["windowId"], "w2");
    assert_eq!(value["untrusted"]["content"]["instanceId"], "2");
    assert_eq!(value["untrusted"]["content"]["capture"]["state"]["selection"], serde_json::json!({}));
    worker.join().unwrap();
}

#[test]
fn a_ui_command_the_shell_refuses_as_a_replacement_reruns_approved_after_a_human_approval() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../🖥️ui/🧪️tests/🧫️fixtures/📄️ui-command-replacement/🔣️.json")).expect("replacement cases are JSON");
    for case in fixture["cases"].as_array().expect("cases array") {
        let name = case["name"].as_str().expect("case name");
        let slot = filled_slot();
        let bridge = slot.get().expect("filled").clone();
        let (connection, mut outbox) = bridge.register();
        bridge.record(connection, ShellToGateway::ShellState { revision: 1, state: b"{\"revision\":1}".to_vec() });
        let actions = test_actions();
        let mut registry = InMemoryToolRegistry::new();
        register_owned_ui_tools(&mut registry, Some(slot), None, ui_principal(&["shell.control", "shell.observe"]), JobAccess::new(actions.handles().clone(), test_session()), actions.clone(), test_session());
        let expected: Vec<bool> = case["frames"].as_array().expect("frames").iter().map(|frame| frame["approved"].as_bool().expect("approved")).collect();
        let fault = case["shellFault"].as_str().expect("fault").to_string();
        let frames = expected.len();
        let shell = std::thread::spawn(move || {
            let mut observed = Vec::new();
            let deadline = Instant::now() + Duration::from_secs(5);
            while observed.len() < frames {
                if let Some(GatewayToShell::ShellCommand { seq, approved, .. }) = outbox.try_recv() {
                    observed.push(approved);
                    bridge.record(connection, ShellToGateway::ShellCommandResult { in_reply_to: seq, ok: approved, fault: (!approved).then(|| fault.clone()) });
                } else {
                    assert!(Instant::now() < deadline, "the gateway dispatches every expected frame");
                    std::thread::sleep(Duration::from_millis(1));
                }
            }
            observed
        });
        let call = |arguments: serde_json::Value| registry.call("ui_command", arguments).expect("tool registered").structured_content.expect("structured answer");
        let request = serde_json::json!({ "command": case["id"], "arguments": case["arguments"] });
        let held = call(request.clone());
        assert_eq!(held["code"], case["refusal"]["code"], "{name}: {held}");
        let handle = held["details"]["approvalHandle"].as_str().expect("approval handle");
        let approved = actions.resolve_approval(&test_session(), handle, true, u64::try_from(std::time::UNIX_EPOCH.elapsed().expect("clock").as_millis()).expect("fits")).expect("approval resolves");
        let other = call(serde_json::json!({ "command": case["id"], "arguments": case["otherArguments"], "approvalHandle": approved }));
        assert_eq!(other["code"], case["refusal"]["code"], "{name}: {other}");
        let mut with_approval = request;
        with_approval["approvalHandle"] = serde_json::Value::String(approved);
        let ran = call(with_approval);
        assert_eq!(ran["ok"], true, "{name}: {ran}");
        assert_eq!(shell.join().expect("shell thread"), expected, "{name}");
    }
}

#[test]
fn dispatch_shell_command_times_out_when_the_shell_never_replies() {
    let bridge = BridgeHandle::new();
    let (_connection_id, _outbox) = bridge.register();
    let result = dispatch_shell_command_with_timeout(&bridge, serde_json::json!({ "type": "focusWindow", "windowId": null }), Duration::from_millis(60));
    let error = result.expect_err("no reply was ever recorded");
    assert_eq!(error.code, GatewayErrorCode::PluginUnavailable);
    assert!(error.retryable);
}

/// 🔁️ Repeating a command the shell has not answered waits for that command instead of sending it twice.
#[test]
fn a_repeated_unanswered_shell_command_is_not_sent_twice() {
    let bridge = BridgeHandle::new();
    let (connection, mut outbox) = bridge.register();
    let command = serde_json::json!({ "type": "openDialog", "dialogId": "slow" });
    let error = dispatch_shell_command_with_timeout(&bridge, command.clone(), Duration::from_millis(30)).expect_err("silent shell");
    assert_eq!(error.details["outcome"], "unknown");
    let Some(GatewayToShell::ShellCommand { seq, .. }) = outbox.try_recv() else { panic!("the command was not sent") };
    assert_eq!(error.details["commandId"], seq);
    bridge.record(connection, ShellToGateway::ShellCommandResult { in_reply_to: seq, ok: true, fault: None });
    dispatch_shell_command_with_timeout(&bridge, command, Duration::from_millis(30)).expect("the late answer settles the repeat");
    assert!(outbox.try_recv().is_none(), "no second frame");
}

#[test]
fn concurrent_shell_commands_receive_their_own_out_of_order_results() {
    let bridge = Arc::new(BridgeHandle::new());
    let (connection, mut outbox) = bridge.register();
    let focus_bridge = bridge.clone();
    let focus = std::thread::spawn(move || dispatch_shell_command_with_timeout(&focus_bridge, serde_json::json!({"type": "focusWindow", "windowId": "w"}), Duration::from_secs(2)));
    let dialog_bridge = bridge.clone();
    let dialog = std::thread::spawn(move || dispatch_shell_command_with_timeout(&dialog_bridge, serde_json::json!({"type": "openDialog", "dialogId": "d"}), Duration::from_secs(2)));
    let deadline = Instant::now() + Duration::from_secs(2);
    let mut commands = Vec::new();
    while commands.len() < 2 {
        if let Some(GatewayToShell::ShellCommand { seq, command, .. }) = outbox.try_recv() {
            commands.push((seq, serde_json::from_slice::<serde_json::Value>(&command).unwrap()));
        } else {
            assert!(Instant::now() < deadline, "both commands must be dispatched");
            std::thread::sleep(Duration::from_millis(1));
        }
    }
    for (seq, command) in commands.into_iter().rev() {
        let ok = command["type"] == "focusWindow";
        bridge.record(connection, ShellToGateway::ShellCommandResult { in_reply_to: seq, ok, fault: (!ok).then(|| "denied".to_owned()) });
    }
    assert!(focus.join().unwrap().is_ok());
    let error = dialog.join().unwrap().unwrap_err();
    assert_eq!(error.code, GatewayErrorCode::SideEffectRejected);
}

/// 🔁️ Both reply paths in ONE test, driven by a stand-in shell that answers the `seq` the command
/// ACTUALLY carried — read off this connection's own outbox — instead of predicting it from the
/// process-global `SHELL_COMMAND_SEQ`. Any other `#[test]` in this binary that dispatches a shell
/// command bumps that counter concurrently, so a predicted seq is only ever right by luck and the
/// unlucky run times out with `PLUGIN_UNAVAILABLE` instead of asserting what it meant to.
#[test]
fn dispatch_shell_command_resolves_a_matching_ok_reply_and_surfaces_a_shell_fault() {
    let bridge = Arc::new(BridgeHandle::new());
    let (connection_id, mut outbox) = bridge.register();

    let reply_bridge = bridge.clone();
    let replier = std::thread::spawn(move || {
        for (ok, fault) in [(true, None), (false, Some("unknown window".to_string()))] {
            let deadline = Instant::now() + Duration::from_millis(2_000);
            let seq = loop {
                match outbox.try_recv() {
                    Some(GatewayToShell::ShellCommand { seq, .. }) => break seq,
                    Some(other) => panic!("the gateway queued {other:?} instead of a ShellCommand"),
                    None => {
                        assert!(Instant::now() < deadline, "no ShellCommand was queued on the outbox");
                        std::thread::sleep(Duration::from_millis(1));
                    }
                }
            };
            reply_bridge.record(connection_id, ShellToGateway::ShellCommandResult { in_reply_to: seq, ok, fault });
        }
    });

    let result = dispatch_shell_command_with_timeout(&bridge, serde_json::json!({ "type": "focusWindow", "windowId": null }), Duration::from_millis(2_000));
    assert!(result.is_ok(), "{result:?}");

    let result = dispatch_shell_command_with_timeout(&bridge, serde_json::json!({ "type": "focusWindow", "windowId": "nope" }), Duration::from_millis(2_000));
    replier.join().expect("reply thread");
    let error = result.expect_err("the shell rejected the command");
    assert_eq!(error.code, GatewayErrorCode::SideEffectRejected);
}

#[test]
fn job_registry_round_trips_pending_running_succeeded() {
    let registry = JobRegistry::new();
    let job_id = registry.begin("inference.demo");
    let pending = registry.snapshot(&job_id).expect("just began");
    assert_eq!(pending.status, JobStatus::Pending);
    assert!(registry.report_progress(&job_id, 0.5, Some("halfway".to_string())));
    let running = registry.snapshot(&job_id).expect("still tracked");
    assert_eq!(running.status, JobStatus::Running);
    assert_eq!(running.progress, Some(0.5));
    assert!(registry.succeed(&job_id, serde_json::json!({ "answer": 42 })));
    let done = registry.snapshot(&job_id).expect("still tracked");
    assert_eq!(done.status, JobStatus::Succeeded);
    assert_eq!(done.progress, Some(1.0));
    assert!(!registry.report_progress(&job_id, 0.1, None), "a terminal job never regresses");
}

#[test]
fn begin_with_id_lets_a_producer_reuse_an_id_it_minted_elsewhere() {
    let registry = JobRegistry::new();
    let returned = registry.begin_with_id("job_from_elsewhere", "inference.demo");
    assert_eq!(returned, "job_from_elsewhere");
    assert_eq!(registry.snapshot("job_from_elsewhere").unwrap().status, JobStatus::Pending);
}

#[test]
fn cancelling_a_pending_job_finishes_it_immediately() {
    let registry = JobRegistry::new();
    let job_id = registry.begin("inference.demo");
    let snapshot = registry.request_cancel(&job_id).expect("pending job is cancellable");
    assert_eq!(snapshot.status, JobStatus::Cancelled);
}

#[test]
fn cancelling_a_running_job_only_sets_the_cooperative_flag_until_the_producer_acknowledges() {
    let registry = JobRegistry::new();
    let job_id = registry.begin("inference.demo");
    registry.report_progress(&job_id, 0.1, None);
    let snapshot = registry.request_cancel(&job_id).expect("running job is cancellable");
    assert_eq!(snapshot.status, JobStatus::Running);
    assert!(registry.is_cancel_requested(&job_id));
    assert!(registry.mark_cancelled(&job_id));
    assert_eq!(registry.snapshot(&job_id).unwrap().status, JobStatus::Cancelled);
}

/// 🛑️ Replays `🧫️fixtures/🛑️job-cancel-hook-law.json`: the hook `inference_run` binds to reach a
/// guest blocked in a solve fires once per cancel, late binds fire immediately, terminal jobs never.
#[test]
fn a_bound_cancel_hook_obeys_the_language_agnostic_law() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../🖥️ui/🧪️tests/🧫️fixtures/🛑️job-cancel-hook-law.json")).expect("law fixture is JSON");
    for case in fixture["cases"].as_array().expect("cases") {
        let name = case["name"].as_str().expect("name");
        let registry = JobRegistry::new();
        let fired = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let mut job_id = String::new();
        let mut cancel_errors = Vec::new();
        for step in case["steps"].as_array().expect("steps") {
            match step.as_str().expect("step") {
                "begin" => job_id = registry.begin("inference.law"),
                "progress" => assert!(registry.report_progress(&job_id, 0.5, None), "{name}"),
                "succeed" => assert!(registry.succeed(&job_id, serde_json::Value::Null), "{name}"),
                "bind" => {
                    let fired = std::sync::Arc::clone(&fired);
                    registry.bind_cancel(&job_id, move || {
                        fired.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    });
                }
                "cancel" => {
                    if let Err(error) = registry.request_cancel(&job_id) {
                        cancel_errors.push(serde_json::to_value(error.code).expect("code"));
                    }
                }
                other => panic!("{name}: unknown step {other}"),
            }
        }
        assert_eq!(fired.load(std::sync::atomic::Ordering::SeqCst) as u64, case["fired"].as_u64().expect("fired"), "{name}: hook firings");
        assert_eq!(serde_json::to_value(registry.snapshot(&job_id).expect("job").status).expect("status"), case["status"], "{name}: status");
        assert_eq!(serde_json::Value::Array(cancel_errors), case["cancelErrors"], "{name}: cancel errors");
    }
}

#[test]
fn cancelling_an_unknown_or_already_terminal_job_is_a_typed_error_not_a_silent_no_op() {
    let registry = JobRegistry::new();
    assert_eq!(registry.request_cancel("job_missing").unwrap_err().code, GatewayErrorCode::NotFound);
    let job_id = registry.begin("inference.demo");
    registry.succeed(&job_id, serde_json::Value::Null);
    assert_eq!(registry.request_cancel(&job_id).unwrap_err().code, GatewayErrorCode::PreconditionFailed);
}

#[test]
fn job_get_tool_reports_not_found_for_an_unknown_id() {
    let registry = full_registry();
    let result = registry.call("job_get", serde_json::json!({ "jobHandle": "job_missing_entirely" })).expect("known tool name resolves");
    assert!(result.is_error);
    assert_eq!(result.structured_content.unwrap()["code"], "NOT_FOUND");
}

#[test]
fn job_get_and_job_cancel_tools_round_trip_through_the_owned_registry() {
    use semio_os_mcp_foundation::handles::{Attachment, HandleKind, SessionHandle};
    let handles = Arc::new(HandleTable::new());
    let session = SessionHandle::new("owner");
    let access = JobAccess::new(handles.clone(), session.clone());
    let mut registry = InMemoryToolRegistry::new();
    register_owned_ui_tools(&mut registry, None, None, ui_principal(&[]), access.clone(), test_actions(), session.clone());
    let job_id = job_registry().begin("ui.quick.test");
    let handle = handles.mint(HandleKind::Job, session, Attachment::Artifact { artifact_id: "a".into() }, serde_json::json!({"version":1,"kind":"artifact","jobId":job_id,"artifactId":"a"}), crate::ui::job_now_ms());
    let called = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let hook = called.clone(); job_registry().bind_cancel(&job_id, move || hook.store(true, std::sync::atomic::Ordering::SeqCst));
    let got = registry.call("job_get", serde_json::json!({ "jobHandle": handle })).unwrap();
    assert!(!got.is_error, "{got:?}");
    assert_eq!(got.structured_content.as_ref().unwrap()["status"], "PENDING");
    let uri = format!("semio://job/{handle}");
    let resource = read_owned_ui_resource(&uri, None, None, Some(&access)).unwrap().unwrap();
    assert_eq!(resource[0].uri, uri);
    let cancelled = registry.call("job_cancel", serde_json::json!({ "jobHandle": handle })).unwrap();
    assert!(!cancelled.is_error, "{cancelled:?}");
    assert_eq!(cancelled.structured_content.unwrap()["status"], "CANCELLED");
    assert!(called.load(std::sync::atomic::Ordering::SeqCst));
    assert!(registry.call("job_cancel", serde_json::json!({ "jobHandle": handle })).unwrap().is_error);
    assert!(registry.call("job_get", serde_json::json!({ "jobHandle": job_id })).unwrap().is_error);
    let foreign = JobAccess::new(handles, SessionHandle::new("foreign"));
    assert_eq!(read_owned_ui_resource(&uri, None, None, Some(&foreign)).unwrap().unwrap_err().code, GatewayErrorCode::PermissionDenied);
}

#[test]
fn public_job_handles_enforce_owner_attachment_and_remote_route() {
    use semio_os_mcp_foundation::handles::{Attachment, HandleKind, SessionHandle};
    let rows: serde_json::Value = serde_json::from_str(include_str!("🧾️public-job-owner.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let table = Arc::new(HandleTable::new());
        let owner = SessionHandle::new("owner");
        let caller = if row["owner"] == true { owner.clone() } else { SessionHandle::new("foreign") };
        let job = job_registry().begin("public.job.fixture");
        let payload = if row["kind"] == "artifact" || row["kind"] == "wrong-kind" { serde_json::json!({"version":1,"kind":"artifact","jobId":job,"artifactId":"a"}) } else if row["kind"] == "conversation" { serde_json::json!({"version":1,"kind":"conversation","jobId":job}) } else { serde_json::json!({"site":row["kind"],"serviceId":"solve","artifactKind":"fixture","pluginId":"plugin","documentId":"a","jobId":job}) };
        let attachment = if row["kind"] == "conversation" { Attachment::Other { label: "conversation".into() } } else { Attachment::Artifact { artifact_id: if row["attachment"] == true { "a" } else { "foreign" }.into() } };
        let at = if row["expired"] == true { 0 } else { crate::ui::job_now_ms() };
        let handle_kind = if row["kind"] == "wrong-kind" { HandleKind::Prepared } else { HandleKind::Job };
        let handle = table.mint(handle_kind, owner, attachment, payload, at);
        let requested = if row["raw"] == true { &job } else { &handle };
        let access = JobAccess::new(table, caller);
        let result = read_owned_ui_resource(&format!("semio://job/{requested}"), None, None, Some(&access)).unwrap();
        if row["expected"] == "ok" { assert!(result.is_ok(), "{}", row["id"]); }
        else { assert_eq!(result.unwrap_err().code.wire_name(), row["expected"].as_str().unwrap(), "{}", row["id"]); }
    }
}

#[test]
fn active_owned_job_cancel_fires_the_real_hook_and_waits_for_worker_settlement() {
    use semio_os_mcp_foundation::handles::{Attachment, HandleKind, SessionHandle};
    let table = Arc::new(HandleTable::new()); let owner = SessionHandle::new("owner");
    let access = JobAccess::new(table.clone(), owner.clone());
    let mut registry = InMemoryToolRegistry::new(); register_owned_ui_tools(&mut registry, None, None, ui_principal(&[]), access, test_actions(), owner.clone());
    let job = job_registry().begin_worker_owned("fixture.active");
    let called = Arc::new(std::sync::atomic::AtomicBool::new(false)); let hook = called.clone();
    job_registry().bind_cancel(&job, move || hook.store(true, std::sync::atomic::Ordering::SeqCst));
    job_registry().report_progress(&job, 0.4, None);
    let handle = table.mint(HandleKind::Job, owner, Attachment::Artifact { artifact_id: "a".into() }, serde_json::json!({"version":1,"kind":"artifact","jobId":job,"artifactId":"a"}), crate::ui::job_now_ms());
    let before = registry.call("job_get", serde_json::json!({"jobHandle":handle.clone()})).unwrap();
    assert_eq!(before.structured_content.as_ref().unwrap()["progress"], 0.4);
    let response = registry.call("job_cancel", serde_json::json!({"jobHandle":handle.clone()})).unwrap();
    assert!(!response.is_error); assert!(called.load(std::sync::atomic::Ordering::SeqCst));
    assert_eq!(job_registry().snapshot(&job).unwrap().status, JobStatus::Running);
    job_registry().mark_cancelled(&job);
    let after = registry.call("job_get", serde_json::json!({"jobHandle":handle})).unwrap();
    assert_eq!(after.structured_content.unwrap()["status"], "CANCELLED");
}

//#region 💬️AgentConversation

/// 💬️ The receiving half of the in-shell agent panel: a human turn recorded on a live `/bridge` connection stays readable
/// for every reader of `semio://ui/agent-messages`; a reader skips what it has seen with the `after/{messageId}` form.
#[test]
fn reading_the_agent_messages_never_takes_them_from_another_reader() {
    let slot: BridgeSlot = Arc::new(OnceLock::new());
    let handle = Arc::new(BridgeHandle::new());
    assert!(slot.set(handle.clone()).is_ok());
    let (connection, _outbox) = handle.register();
    handle.record(connection, ShellToGateway::AgentMessage { message_id: "msg_1".into(), text: "translate the selection".into() });
    handle.record(connection, ShellToGateway::AgentMessage { message_id: "msg_2".into(), text: "now undo it".into() });
    let read = |uri: &str| {
        let contents = read_ui_resource(uri, Some(&slot), None).expect("ours").expect("a live shell is attached");
        let body: serde_json::Value = serde_json::from_str(contents[0].text.as_deref().expect("a json body")).expect("valid json");
        body["messages"].as_array().expect("an array").iter().map(|message| message["messageId"].as_str().expect("id").to_string()).collect::<Vec<_>>()
    };
    for _reader in 0..2 {
        assert_eq!(read("semio://ui/agent-messages"), ["msg_1", "msg_2"], "oldest first, for every reader");
    }
    assert_eq!(read("semio://ui/agent-messages/after/msg_1"), ["msg_2"]);
    assert!(read("semio://ui/agent-messages/after/msg_2").is_empty());
    assert_eq!(read("semio://ui/agent-messages/after/gone"), ["msg_1", "msg_2"], "an unknown cursor hides nothing");
    assert_eq!(handle.pending_agent_message_count(connection), 2);
}

#[test]
fn a_replacement_held_after_the_answer_reaches_the_agent_once() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../../../🧵️bridge/🧪️tests/🧫️fixtures/📣️late-replacement.json")).expect("valid fixture");
    let slot: BridgeSlot = Arc::new(OnceLock::new());
    let handle = Arc::new(BridgeHandle::new());
    assert!(slot.set(handle.clone()).is_ok());
    let (connection, _outbox) = handle.register();
    let instance_id = law["instanceId"].as_str().expect("an instance").to_string();
    for frame in [&law["ignored"], &law["frame"]] {
        handle.record(connection, ShellToGateway::AppFrames { in_reply_to: 0, instance_id: instance_id.clone(), frames: vec![frame.to_string().into_bytes()] });
    }
    let read = || {
        let contents = read_ui_resource("semio://ui/agent-messages", Some(&slot), None).expect("ours").expect("a live shell is attached");
        serde_json::from_str::<serde_json::Value>(contents[0].text.as_deref().expect("a json body")).expect("valid json")
    };
    assert_eq!(read()["notices"], law["notices"]);
    assert_eq!(read()["notices"], serde_json::json!([]));
}

/// 🕳️ Bare and headless tiers answer the SAME typed, retryable gap every other UI resource answers —
/// never an empty list that a caller could mistake for "the human said nothing".
#[test]
fn agent_messages_resource_is_retryable_plugin_unavailable_without_a_shell() {
    for slot in [None, Some(filled_slot())] {
        let error = read_ui_resource("semio://ui/agent-messages", slot.as_ref(), None).expect("ours").expect_err("no shell attached");
        assert_eq!(error.code, GatewayErrorCode::PluginUnavailable);
        assert!(error.retryable);
    }
}

/// 💬️ The emitting half: one tool call becomes a `AgentToolCall` + busy `AgentPresence` before the
/// handler runs, and a `AgentToolResult` + idle `AgentPresence` after — in that exact order, on the
/// live connection, with the arguments the agent really sent.
///
/// 📬️ `broadcast` admits onto the bridge's own worker pool, so the frames land asynchronously —
/// awaited (never polled in a spin loop) with a real deadline so a regression fails loudly instead
/// of hanging the suite.
#[tokio::test]
async fn agent_conversation_publishes_the_real_tool_call_and_its_result() {
    let slot: BridgeSlot = Arc::new(OnceLock::new());
    let handle = Arc::new(BridgeHandle::new());
    assert!(slot.set(handle.clone()).is_ok());
    let (_connection, mut outbox) = handle.register();
    let handles = Arc::new(semio_os_mcp_foundation::handles::HandleTable::new());
    let session = semio_os_mcp_foundation::handles::SessionHandle::new("test-session");
    let conversation = AgentConversation::new(slot, "claude-code", handles.clone(), session.clone());

    let invocation = conversation.begin_tool_call("action_invoke", &serde_json::json!({ "capabilityId": "cad.viewport.translateSelection" }));
    conversation.finish_tool_call(&invocation, "action_invoke", true, "moved 1 object");

    let mut frames = Vec::new();
    for _ in 0..4 {
        let frame = tokio::time::timeout(Duration::from_secs(5), outbox.recv()).await.expect("the bridge delivers every admitted conversation frame").expect("the outbox stays open");
        frames.push(frame);
    }
    assert_eq!(
        frames,
        vec![
            GatewayToShell::AgentToolCall { invocation_id: invocation.clone(), tool_name: "action_invoke".into(), arguments: "{\"capabilityId\":\"cad.viewport.translateSelection\"}".into() },
            GatewayToShell::AgentPresence { active: true, label: "claude-code".into(), invocation_id: Some(invocation.clone()) },
            GatewayToShell::AgentToolResult { invocation_id: invocation.clone(), tool_name: "action_invoke".into(), ok: true, summary: "moved 1 object".into() },
            GatewayToShell::AgentPresence { active: false, label: "claude-code".into(), invocation_id: None },
        ]
    );
}

/// 🛑️ Ticket `26/09/18/OS-HUB-COLLABORATION-AI-END-TO-END` slice U1 (audit ranked item 2): the shell's
/// cancel control reaches the REAL cooperative cancellation, not a second mechanism. Every tool call
/// is a job in the one process-wide registry keyed by the invocation id the panel renders, an inbound
/// `ShellToGateway::AgentCancel` flips that job's flag, and the call then settles `Cancelled` rather
/// than as whatever the handler happened to return.
#[test]
fn an_agent_cancel_frame_flips_the_tool_calls_own_job_and_settles_it_cancelled() {
    let slot: BridgeSlot = Arc::new(OnceLock::new());
    let handle = Arc::new(BridgeHandle::new());
    assert!(slot.set(handle.clone()).is_ok());
    let (connection, _outbox) = handle.register();
    let handles = Arc::new(semio_os_mcp_foundation::handles::HandleTable::new());
    let session = semio_os_mcp_foundation::handles::SessionHandle::new("test-session");
    let conversation = AgentConversation::new(slot, "claude-code", handles.clone(), session.clone());

    let invocation = conversation.begin_tool_call("inference_run", &serde_json::json!({ "artifactId": "cad-1" }));
    let job_id = handles.resolve_job(&invocation, &session, 1).unwrap().payload["jobId"].as_str().unwrap().to_string();
    let opened = job_registry().snapshot(&job_id).expect("a tool call is a real job keyed by its invocation id");
    assert_eq!(opened.kind, "toolCall");
    assert!(!opened.cancel_requested, "nothing has asked it to stop yet");
    assert!(!job_registry().is_cancel_requested(&job_id));

    handle.record(connection, ShellToGateway::AgentCancel { invocation_id: invocation.clone() });
    assert!(job_registry().is_cancel_requested(&job_id), "the frame must reach the same flag `job_cancel` flips");

    conversation.finish_tool_call(&invocation, "inference_run", true, "done");
    let settled = job_registry().snapshot(&job_id).expect("the job outlives the call");
    assert_eq!(settled.status, JobStatus::Cancelled, "a cancelled call settles cancelled, not succeeded");
}

/// 🛑️ A cancel that arrives after its call already finished is the honest outcome of a late click,
/// never an error the gateway reports or a panic — and it must not resurrect a settled job.
#[test]
fn a_late_agent_cancel_frame_is_absorbed_without_disturbing_the_settled_job() {
    let slot: BridgeSlot = Arc::new(OnceLock::new());
    let handle = Arc::new(BridgeHandle::new());
    assert!(slot.set(handle.clone()).is_ok());
    let (connection, _outbox) = handle.register();
    let handles = Arc::new(semio_os_mcp_foundation::handles::HandleTable::new());
    let session = semio_os_mcp_foundation::handles::SessionHandle::new("test-session");
    let conversation = AgentConversation::new(slot, "claude-code", handles.clone(), session.clone());

    let invocation = conversation.begin_tool_call("action_invoke", &serde_json::Value::Null);
    let job_id = handles.resolve_job(&invocation, &session, 1).unwrap().payload["jobId"].as_str().unwrap().to_string();
    conversation.finish_tool_call(&invocation, "action_invoke", true, "moved 1 object");
    assert_eq!(job_registry().snapshot(&job_id).expect("job").status, JobStatus::Succeeded);

    handle.record(connection, ShellToGateway::AgentCancel { invocation_id: invocation.clone() });
    let after = job_registry().snapshot(&job_id).expect("job");
    assert_eq!(after.status, JobStatus::Succeeded, "a late cancel must not rewrite a settled outcome");
    assert!(!after.cancel_requested);

    handle.record(connection, ShellToGateway::AgentCancel { invocation_id: "inv_never_existed".into() });
}

/// ✂️ An agent calling a tool with an enormous argument blob must not be able to starve the bounded
/// bridge outbox: the rendered text is cut on a char boundary and marked, never sent whole.
#[test]
fn conversation_text_is_truncated_on_a_char_boundary() {
    let short = "ä".repeat(4);
    assert_eq!(truncate_conversation_text(&short), short, "anything inside the cap is untouched");
    let long = "ä".repeat(AGENT_CONVERSATION_MAX_TEXT);
    let truncated = truncate_conversation_text(&long);
    assert!(truncated.len() <= AGENT_CONVERSATION_MAX_TEXT + '…'.len_utf8());
    assert!(truncated.ends_with('…'));
    assert!(std::str::from_utf8(truncated.as_bytes()).is_ok(), "a cut inside a multi-byte char would not be utf-8");
}

//#endregion 💬️AgentConversation

//#region 💬️ConversationReply

/// ⚖️ AC1's local laws for `conversation_reply` — the frame the agent's own words travel on.
/// `PolicyEngine`/`AgentPrincipal` are built here rather than through a whole `ActionAdapter`,
/// because the only thing the handler asks the engine is the scope subset check.
fn reply_policy() -> PolicyEngine {
    PolicyEngine::new(Arc::new(HandleTable::new()), AutoApprovePolicy::Never)
}

fn reply_principal(scopes: &[&str]) -> AgentPrincipal {
    AgentPrincipal::from_scope_names("agent:test", "claude-code", &scopes.iter().map(|scope| scope.to_string()).collect::<Vec<_>>(), None)
}

/// 🔐️ `conversation.write` is the scope that decides it, and nothing else is a substitute: an agent
/// granted every window-moving grant `ui.control` expands to still may not put text in front of a
/// human, and the refusal is the typed `PERMISSION_DENIED` naming the missing scope.
#[test]
fn conversation_reply_is_refused_without_the_conversation_write_scope() {
    let (policy, slot) = (reply_policy(), filled_slot());
    let bridge = slot.get().cloned().expect("filled");
    let refused = conversation_reply_handler(&policy, &reply_principal(&["ui.control", "artifact.write"]), Some(&bridge), serde_json::json!({ "text": "hello" }));
    assert!(refused.is_error, "an unscoped principal must not reach the human's screen");
    let structured = refused.structured_content.as_ref().expect("a typed refusal");
    assert_eq!(structured["code"], "PERMISSION_DENIED");
    assert!(structured["message"].as_str().unwrap_or_default().contains("shell.converse"), "{structured}");

    let granted = conversation_reply_handler(&policy, &reply_principal(&["conversation.write"]), Some(&bridge), serde_json::json!({ "text": "hello" }));
    assert!(!granted.is_error, "the granted principal is admitted: {:?}", granted.structured_content);
}

/// 📭️ No shell attached is a tier, not a failure — but it is never a silent success either: with no
/// bridge at all the call is the same typed `PLUGIN_UNAVAILABLE` every other shell-dependent tool
/// answers, and with a bridge nobody dialed it answers honestly that it reached `0` shells.
#[test]
fn conversation_reply_reports_how_many_shells_it_reached() {
    let policy = reply_policy();
    let principal = reply_principal(&["conversation.write"]);
    let unbound = conversation_reply_handler(&policy, &principal, None, serde_json::json!({ "text": "hello" }));
    assert!(unbound.is_error);
    assert_eq!(unbound.structured_content.as_ref().expect("typed")["code"], "PLUGIN_UNAVAILABLE");

    let slot = filled_slot();
    let bridge = slot.get().cloned().expect("filled");
    let empty_room = conversation_reply_handler(&policy, &principal, Some(&bridge), serde_json::json!({ "text": "hello" }));
    assert!(!empty_room.is_error);
    assert_eq!(empty_room.structured_content.as_ref().expect("typed")["shells"], 0);
}

/// 🚫️ Every input the schema admits is checked, and an empty turn is refused rather than published:
/// a blank row in the transcript tells the human less than nothing.
#[test]
fn conversation_reply_refuses_malformed_input() {
    let (policy, slot) = (reply_policy(), filled_slot());
    let bridge = slot.get().cloned().expect("filled");
    let principal = reply_principal(&["conversation.write"]);
    for arguments in [
        serde_json::json!({}),
        serde_json::json!({ "text": "" }),
        serde_json::json!({ "text": "hi", "replyId": 7 }),
        serde_json::json!({ "text": "hi", "replyId": "" }),
        serde_json::json!({ "text": "hi", "inReplyTo": 7 }),
        serde_json::json!({ "text": "hi", "complete": "yes" }),
    ] {
        let refused = conversation_reply_handler(&policy, &principal, Some(&bridge), arguments.clone());
        assert!(refused.is_error, "{arguments} must be refused");
        assert_eq!(refused.structured_content.as_ref().expect("typed")["code"], "INPUT_INVALID", "{arguments}");
    }
}

/// 💬️ The streaming contract, on a real connection: two chunks of ONE turn carry the same
/// `reply_id`, only the last one is `complete`, and `in_reply_to` correlates the turn to the human
/// message that asked for it. A turn longer than the bridge's bounded text cap is cut, never
/// dropped.
#[tokio::test]
async fn conversation_reply_streams_chunks_of_one_turn_over_the_real_bridge() {
    let policy = reply_policy();
    let principal = reply_principal(&["conversation.write"]);
    let slot: BridgeSlot = Arc::new(OnceLock::new());
    let handle = Arc::new(BridgeHandle::new());
    assert!(slot.set(handle.clone()).is_ok());
    let (_connection, mut outbox) = handle.register();

    let first = conversation_reply_handler(&policy, &principal, Some(&handle), serde_json::json!({ "text": "Widening that wall means", "replyId": "rep_stream", "inReplyTo": "msg_1", "complete": false }));
    assert!(!first.is_error);
    assert_eq!(first.structured_content.as_ref().expect("typed")["shells"], 1);
    let second = conversation_reply_handler(&policy, &principal, Some(&handle), serde_json::json!({ "text": " the 300 mm variant.", "replyId": "rep_stream" }));
    assert!(!second.is_error);

    let mut frames = Vec::new();
    for _ in 0..2 {
        frames.push(tokio::time::timeout(Duration::from_secs(5), outbox.recv()).await.expect("the bridge delivers every admitted reply frame").expect("the outbox stays open"));
    }
    assert_eq!(
        frames,
        vec![
            GatewayToShell::AgentReply { reply_id: "rep_stream".into(), in_reply_to: Some("msg_1".into()), text: "Widening that wall means".into(), complete: false },
            GatewayToShell::AgentReply { reply_id: "rep_stream".into(), in_reply_to: None, text: " the 300 mm variant.".into(), complete: true },
        ]
    );

    let huge = "ä".repeat(AGENT_CONVERSATION_MAX_TEXT);
    assert!(!conversation_reply_handler(&policy, &principal, Some(&handle), serde_json::json!({ "text": huge })).is_error);
    let cut = tokio::time::timeout(Duration::from_secs(5), outbox.recv()).await.expect("delivered").expect("open");
    let GatewayToShell::AgentReply { text, reply_id, .. } = cut else { panic!("the third frame is a reply") };
    assert!(text.ends_with('…'), "an oversized turn is cut and marked, never dropped");
    assert!(reply_id.starts_with("rep_"), "a client that mints no id gets one: {reply_id}");
}

/// 💬️ A `conversation_reply` call must NOT also appear as a tool-call row: the frame it publishes
/// is already the row, and `SELF_PUBLISHING_CONVERSATION_TOOLS` is the declared list that says so.
#[test]
fn conversation_reply_is_declared_self_publishing() {
    assert!(SELF_PUBLISHING_CONVERSATION_TOOLS.contains(&"conversation_reply"));
    assert!(!SELF_PUBLISHING_CONVERSATION_TOOLS.contains(&"action_invoke"));
}

//#endregion 💬️ConversationReply

//#region 💬️AgentMessagePush

/// 🔔️ The reverse direction: a turn the HUMAN types reaches the agent as a push, not only as a
/// poll. The inbox already existed (read-once through `semio://ui/agent-messages`); AC1 adds the
/// `notifications/resources/updated` that tells a subscribed client the question was asked, so the
/// channel `conversation_reply` answers on has no poll-interval latency floor of its own.
#[test]
fn a_typed_human_turn_pushes_a_resource_update_for_the_agent_inbox() {
    let handle = Arc::new(BridgeHandle::new());
    let (connection, _outbox) = handle.register();
    let subscriptions = ResourceSubscriptions::registered();
    let sink: NotificationSlot = notification_slot();
    let recorder = Arc::new(RecordingSink::new());
    assert!(sink.set(recorder.clone() as Arc<dyn NotificationSink>).is_ok());
    subscriptions.bind_sink(sink);
    assert!(subscriptions.subscribe("semio://ui/agent-messages"));

    handle.record(connection, ShellToGateway::AgentMessage { message_id: "msg_push".into(), text: "widen that wall to 300".into() });

    let pushed = recorder.taken();
    assert!(
        pushed.iter().any(|notification| notification.method == "notifications/resources/updated" && notification.params.as_ref().map(|params| params["uri"] == "semio://ui/agent-messages").unwrap_or(false)),
        "a subscribed client is told at once: {pushed:?}"
    );
    assert_eq!(handle.pending_agent_message_count(connection), 1, "and the turn is still there to be read");
}

//#endregion 💬️AgentMessagePush


#[test]
fn conversation_cancel_requires_issued_handle_and_original_bridge_recipient() {
    use semio_os_mcp_foundation::handles::{HandleTable, SessionHandle};
    use semio_os_mcp_bridge::session::ShellConnectionId;
    let rows: serde_json::Value = serde_json::from_str(include_str!("🧾️conversation-owner.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let slot: BridgeSlot = Arc::new(OnceLock::new());
        let bridge = Arc::new(BridgeHandle::new());
        assert!(slot.set(bridge.clone()).is_ok());
        let (recipient, _outbox) = bridge.register();
        let handles = Arc::new(HandleTable::new());
        let session = SessionHandle::new("owner");
        let conversation = AgentConversation::new(slot, "client", handles.clone(), session.clone());
        let id = conversation.begin_tool_call("fixture", &serde_json::Value::Null);
        let job = handles.resolve_job(&id, &session, 1).unwrap().payload["jobId"].as_str().unwrap().to_string();
        let foreign = Arc::new(BridgeHandle::new());
        let (foreign_connection, _foreign_outbox) = foreign.register();
        let connection = match row["connection"].as_str().unwrap() { "recipient" => recipient, "late" => bridge.register().0, "foreign-bridge" => foreign_connection, _ => ShellConnectionId(u64::MAX) };
        let reference = if row["reference"] == "raw" { job.clone() } else { id.clone() };
        let selected = if row["connection"] == "foreign-bridge" { &foreign } else { &bridge };
        selected.record(connection, ShellToGateway::AgentCancel { invocation_id: reference });
        assert_eq!(job_registry().is_cancel_requested(&job), row["cancelled"] == true, "{}", row["id"]);
        conversation.finish_tool_call(&id, "fixture", true, "done");
    }
}


#[test]
fn separate_conversations_never_overwrite_or_cancel_each_other() {
    use semio_os_mcp_foundation::handles::{HandleTable, SessionHandle};
    let slot: BridgeSlot = Arc::new(OnceLock::new());
    let bridge = Arc::new(BridgeHandle::new());
    assert!(slot.set(bridge.clone()).is_ok());
    let (connection, _outbox) = bridge.register();
    let left_table = Arc::new(HandleTable::new());
    let right_table = Arc::new(HandleTable::new());
    let session = SessionHandle::new("session");
    let left = AgentConversation::new(slot.clone(), "left", left_table.clone(), session.clone());
    let right = AgentConversation::new(slot, "right", right_table.clone(), session.clone());
    let left_handle = left.begin_tool_call("left", &serde_json::Value::Null);
    let right_handle = right.begin_tool_call("right", &serde_json::Value::Null);
    let left_job = left_table.resolve_job(&left_handle, &session, 1).unwrap().payload["jobId"].as_str().unwrap().to_string();
    let right_job = right_table.resolve_job(&right_handle, &session, 1).unwrap().payload["jobId"].as_str().unwrap().to_string();
    assert_ne!(left_handle, right_handle);
    assert_ne!(left_job, right_job);
    bridge.record(connection, ShellToGateway::AgentCancel { invocation_id: left_handle.clone() });
    assert!(job_registry().is_cancel_requested(&left_job));
    assert!(!job_registry().is_cancel_requested(&right_job));
    left.finish_tool_call(&left_handle, "left", true, "done");
    right.finish_tool_call(&right_handle, "right", true, "done");
}

#[test]
fn a_destructive_ui_command_runs_only_with_an_approval_of_exactly_its_arguments() {
    let actions = test_actions();
    let mut registry = InMemoryToolRegistry::new();
    register_owned_ui_tools(&mut registry, None, None, ui_principal(&["shell.control", "shell.observe"]), JobAccess::new(actions.handles().clone(), test_session()), actions.clone(), test_session());
    let call = |arguments: serde_json::Value| registry.call("ui_command", arguments).expect("tool registered").structured_content.expect("structured answer");
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../🖥️ui/🧪️tests/🧫️fixtures/⛩️ui-command-approval/🔣️.json")).expect("approval cases are JSON");
    let cases = fixture["cases"].as_array().expect("cases array");
    let listed: Vec<&str> = cases.iter().filter_map(|case| case["id"].as_str()).collect();
    let marked: Vec<String> = semio_os_shell::shell_capabilities().into_iter().filter(|capability| capability.destructive).map(|capability| capability.id).collect();
    assert_eq!(listed, marked, "every destructive command has an approval case");
    for case in cases {
        let name = case["name"].as_str().expect("case name");
        for setup in case["setup"].as_array().expect("setup") {
            let request = serde_json::json!({ "command": setup["id"], "arguments": setup["arguments"] });
            let mut answer = call(request.clone());
            if answer["code"] == "APPROVAL_REQUIRED" {
                let handle = answer["details"]["approvalHandle"].as_str().expect("approval handle");
                let mut approved = request;
                approved["approvalHandle"] = actions.resolve_approval(&test_session(), handle, true, u64::try_from(std::time::UNIX_EPOCH.elapsed().expect("clock").as_millis()).expect("fits")).expect("approval resolves").into();
                answer = call(approved);
            }
            assert_eq!(answer["ok"], true, "{name}: {answer}");
        }
        let request = serde_json::json!({ "command": case["id"], "arguments": case["arguments"] });
        let refused = call(request.clone());
        assert_eq!(refused["code"], "APPROVAL_REQUIRED", "{name}: {refused}");
        let handle = refused["details"]["approvalHandle"].as_str().expect("approval handle");
        let approved = actions.resolve_approval(&test_session(), handle, true, u64::try_from(std::time::UNIX_EPOCH.elapsed().expect("clock").as_millis()).expect("fits")).expect("approval resolves");
        let other = call(serde_json::json!({ "command": case["id"], "arguments": case["otherArguments"], "approvalHandle": approved }));
        assert_eq!(other["code"], "APPROVAL_REQUIRED", "{name}: {other}");
        let mut with_approval = request.clone();
        with_approval["approvalHandle"] = serde_json::Value::String(approved.clone());
        let ran = call(with_approval.clone());
        assert_eq!(ran["ok"], true, "{name}: {ran}");
        for (pointer, expected) in case["expect"].as_object().expect("expectations") {
            assert_eq!(ran["untrusted"]["content"].pointer(pointer), Some(expected), "{name} {pointer}");
        }
        for pointer in case["absent"].as_array().expect("absent").iter().filter_map(serde_json::Value::as_str) {
            assert_eq!(ran["untrusted"]["content"].pointer(pointer), None, "{name} {pointer}");
        }
        assert_eq!(call(with_approval)["code"], "APPROVAL_REQUIRED", "{name}: an approval is spent by one run");
    }
}
