//! 🪞️ The one shell state the gateway reads and drives: the attached shell's published `ShellState`, or — with no shell attached — a gateway-held one advanced by the shell schema's own pure `reduce`.
//!
//! `ui_state`, `ui_command` and the `semio://window…`/`semio://ui/…` resources all go through [`current_shell_state`].

use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use semio_os_mcp_bridge::session::{BridgeHandle, ShellConnectionId};
use semio_os_mcp_bridge::shell_command_dispatch::{active_shell_connection, dispatch_approved_shell_command, dispatch_shell_command};
use semio_os_mcp_bridge_codec::bridge::ShellToGateway;
use semio_os_mcp_foundation::errors::{GatewayError, GatewayErrorCode};
use semio_os_mcp_schema::schema::{compile_validator, validate};
use semio_os_shell::{ShellCommand, ShellError, ShellEvent, ShellState, reduce, shell_capabilities};
use semio_os_shell::schema_registry::OWNED_JSON_SCHEMA;

/// 🧭️ Which shell answered: an attached renderer, or the gateway's own reducer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShellOrigin {
    Attached,
    Headless,
}

impl ShellOrigin {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Attached => "attached",
            Self::Headless => "headless",
        }
    }
}

fn headless_state() -> &'static Mutex<ShellState> {
    static STATE: OnceLock<Mutex<ShellState>> = OnceLock::new();
    STATE.get_or_init(Mutex::default)
}

fn attached(bridge: Option<&Arc<BridgeHandle>>) -> Option<(&Arc<BridgeHandle>, ShellConnectionId)> {
    bridge.and_then(|bridge| active_shell_connection(bridge).map(|connection| (bridge, connection)))
}

/// 📸️ The last full `ShellState` one connection published.
pub fn published_shell_state(bridge: &BridgeHandle, connection_id: ShellConnectionId) -> Result<serde_json::Value, GatewayError> {
    match bridge.last_shell_state(connection_id) {
        Some(ShellToGateway::ShellState { state, .. }) => serde_json::from_slice(&state).map_err(|error| GatewayError::new(GatewayErrorCode::Internal, format!("failed to decode the attached shell's ShellState JSON: {error}"))),
        Some(ShellToGateway::ShellStatePatch { .. }) => Err(GatewayError::new(GatewayErrorCode::PluginUnavailable, "the attached shell has only sent incremental ShellStatePatch frames so far — no full ShellState snapshot to project yet; this resolves once the shell publishes its next full snapshot").retryable()),
        _ => Err(GatewayError::new(GatewayErrorCode::PluginUnavailable, "the attached shell has not published a ShellState snapshot yet").retryable()),
    }
}

/// 🔭️ The state to answer from: the attached shell's, else the gateway-held headless one.
pub fn current_shell_state(bridge: Option<&Arc<BridgeHandle>>) -> Result<(serde_json::Value, ShellOrigin), GatewayError> {
    match attached(bridge) {
        Some((bridge, connection)) => Ok((published_shell_state(bridge, connection)?, ShellOrigin::Attached)),
        None => {
            let state = headless_state().lock().unwrap_or_else(PoisonError::into_inner);
            Ok((serde_json::to_value(&*state).map_err(encode_error)?, ShellOrigin::Headless))
        }
    }
}

fn encode_error(error: serde_json::Error) -> GatewayError {
    GatewayError::new(GatewayErrorCode::Internal, format!("failed to encode shell data: {error}"))
}

fn owned_document() -> &'static serde_json::Value {
    static DOCUMENT: OnceLock<serde_json::Value> = OnceLock::new();
    DOCUMENT.get_or_init(|| serde_json::from_str(OWNED_JSON_SCHEMA).expect("the owned shell schema is JSON"))
}

fn command_variant(command_type: &str) -> Option<&'static serde_json::Value> {
    owned_document()["$defs"]["ShellCommand"]["oneOf"].as_array()?.iter().find(|variant| variant["properties"]["type"]["const"] == command_type)
}

/// 🏷️ The `ShellCommand` wire tag of one capability id: the `shell_capabilities()` list and the owned schema's `oneOf` share declaration order.
fn command_type(capability_id: &str) -> Option<&'static str> {
    let index = shell_capabilities().iter().position(|capability| capability.id == capability_id)?;
    owned_document()["$defs"]["ShellCommand"]["oneOf"].as_array()?.get(index)?["properties"]["type"]["const"].as_str()
}

fn collect_references(node: &serde_json::Value, found: &mut serde_json::Map<String, serde_json::Value>) {
    match node {
        serde_json::Value::Object(object) => {
            if let Some(name) = object.get("$ref").and_then(serde_json::Value::as_str).and_then(|reference| reference.strip_prefix("#/$defs/")) {
                if !found.contains_key(name) {
                    let definition = owned_document()["$defs"][name].clone();
                    found.insert(name.to_string(), definition.clone());
                    collect_references(&definition, found);
                }
            }
            object.values().for_each(|value| collect_references(value, found));
        }
        serde_json::Value::Array(items) => items.iter().for_each(|value| collect_references(value, found)),
        _ => {}
    }
}

/// 📜️ The one argument contract of a shell command: its owned schema variant without the `type` tag, the referenced
/// `$defs` collected into `definitions`. `ui_state` lists exactly this and [`decode_shell_command`] admits exactly this.
fn argument_contract(command_type: &str, definitions: &mut serde_json::Map<String, serde_json::Value>) -> serde_json::Value {
    let mut arguments = command_variant(command_type).cloned().unwrap_or_default();
    if let Some(properties) = arguments.get_mut("properties").and_then(serde_json::Value::as_object_mut) {
        properties.remove("type");
    }
    if let Some(required) = arguments.get_mut("required").and_then(serde_json::Value::as_array_mut) {
        required.retain(|name| name != "type");
    }
    collect_references(&arguments, definitions);
    arguments
}

/// ⚖️ Judges one call's arguments by [`argument_contract`].
fn admit_arguments(command_type: &str, arguments: &serde_json::Value) -> Result<(), String> {
    let mut definitions = serde_json::Map::new();
    let mut contract = argument_contract(command_type, &mut definitions);
    contract["$defs"] = serde_json::Value::Object(definitions);
    validate(&compile_validator(&contract)?, arguments).map(drop)
}

/// 📇️ Every `ui_command` id with its title, description and argument schema, plus the `$defs` those schemas reference.
pub fn command_catalog() -> serde_json::Value {
    let mut definitions = serde_json::Map::new();
    let commands: Vec<serde_json::Value> = shell_capabilities()
        .into_iter()
        .map(|capability| {
            let arguments = command_type(&capability.id).map(|command_type| argument_contract(command_type, &mut definitions)).unwrap_or_default();
            serde_json::json!({ "id": capability.id, "title": capability.title, "description": capability.description, "destructive": capability.destructive, "arguments": arguments })
        })
        .collect();
    serde_json::json!({ "commands": commands, "$defs": definitions })
}

/// 🧱️ Decodes one `ui_command` call into the typed `ShellCommand`, refusing an unknown id and every argument set the
/// published contract of that command does not admit.
pub fn decode_shell_command(capability_id: &str, arguments: &serde_json::Value) -> Result<ShellCommand, GatewayError> {
    let invalid = |message: String| {
        let (_, code, en, de) = SHELL_FAULTS[3];
        GatewayError::new(code, message).with_details(serde_json::json!({ "command": capability_id, "fault": "shell.invalid-value", "remedy": { "en": en, "de": de } }))
    };
    let command_type = command_type(capability_id).ok_or_else(|| invalid(format!("unknown shell command `{capability_id}` — read ui_state with includeCommands for the list")))?;
    let mut object = match arguments {
        serde_json::Value::Null => serde_json::Map::new(),
        serde_json::Value::Object(object) => object.clone(),
        _ => return Err(invalid("arguments must be an object".to_string())),
    };
    admit_arguments(command_type, &serde_json::Value::Object(object.clone())).map_err(|error| invalid(format!("`{capability_id}` arguments are invalid: {error}")))?;
    object.insert("type".to_string(), serde_json::Value::String(command_type.to_string()));
    serde_json::from_value(serde_json::Value::Object(object)).map_err(|error| invalid(format!("`{capability_id}` arguments are invalid: {error}")))
}

/// 🚨️ The shell's fault vocabulary: each fault's gateway code and its remedy in English and German.
const SHELL_FAULTS: [(&str, GatewayErrorCode, &str, &str); 7] = [
    ("shell.host-owned", GatewayErrorCode::PreconditionFailed, "Only the shell's host observes this fact; read it with ui_state and change what causes it.", "Nur der Host der Oberfläche beobachtet diese Angabe; mit ui_state lesen und die Ursache ändern."),
    ("shell.unsupported", GatewayErrorCode::PreconditionFailed, "This shell has no surface for the command; attach a shell that has it.", "Diese Oberfläche hat keine Stelle für den Befehl; eine Oberfläche anbinden, die sie hat."),
    ("shell.unknown-target", GatewayErrorCode::NotFound, "Read ui_state for the ids that exist now and pass one of them.", "Mit ui_state die vorhandenen Kennungen lesen und eine davon übergeben."),
    ("shell.invalid-value", GatewayErrorCode::InputInvalid, "Read ui_state with includeCommands and match the command's argument schema.", "ui_state mit includeCommands lesen und das Argumentschema des Befehls einhalten."),
    ("shell.failed", GatewayErrorCode::SideEffectRejected, "Read ui_state, check what the command needs, then retry.", "ui_state lesen, die Voraussetzungen des Befehls prüfen und erneut versuchen."),
    ("approval.required", GatewayErrorCode::ApprovalRequired, "This command replaces the document, so a human is asked during the call. If nobody could be asked, attach a shell or a client with elicitation and repeat the call.", "Dieser Befehl ersetzt das Dokument, daher wird während des Aufrufs ein Mensch gefragt. Konnte niemand gefragt werden, eine Shell oder einen Client mit elicitation anbinden und den Aufruf wiederholen."),
    ("shell.keybinding-conflict", GatewayErrorCode::PreconditionFailed, "Another control owns these keys; pick other keys or reset that control first.", "Eine andere Steuerung belegt diese Tasten; andere Tasten wählen oder diese Steuerung zuerst zurücksetzen."),
];

/// 🚨️ Types one shell fault; `dialog.*` faults pass through for the dialog tools to type.
fn shell_refusal(command: &str, fault: &str) -> GatewayError {
    if fault.starts_with("dialog.") {
        return GatewayError::new(GatewayErrorCode::SideEffectRejected, fault);
    }
    let (name, code, en, de) = SHELL_FAULTS.iter().find(|(name, ..)| fault.split(':').next() == Some(*name)).unwrap_or(&SHELL_FAULTS[4]);
    GatewayError::new(*code, format!("`{command}` was refused: {fault}")).with_details(serde_json::json!({ "command": command, "fault": name, "remedy": { "en": en, "de": de } }))
}

fn reduce_fault(error: &ShellError) -> &'static str {
    match error {
        ShellError::UnknownPlugin { .. } | ShellError::UnknownDialog { .. } | ShellError::UnknownConflict { .. } => "shell.unknown-target",
        ShellError::EmptyIdentifier { .. } | ShellError::InvalidPanelSize { .. } => "shell.invalid-value",
        ShellError::KeybindingConflict { .. } => "shell.keybinding-conflict",
    }
}

/// 📤️ What one executed command produced.
#[derive(Debug)]
pub struct ShellCommandOutcome {
    pub origin: ShellOrigin,
    pub state: serde_json::Value,
    pub events: Vec<ShellEvent>,
}

fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis() as u64
}

/// ⚙️ Runs one command on the attached shell's real chrome, or through `reduce` on the headless state. A command the
/// attached shell acknowledged has run, so it succeeds with a `null` state while that shell has published none.
pub fn execute_shell_command(bridge: Option<&Arc<BridgeHandle>>, command: &ShellCommand) -> Result<ShellCommandOutcome, GatewayError> {
    run_shell_command(bridge, command, dispatch_shell_command)
}

/// ⛩️ [`execute_shell_command`] for a command a human approved; the headless reducer holds no document to replace.
pub fn execute_approved_shell_command(bridge: Option<&Arc<BridgeHandle>>, command: &ShellCommand) -> Result<ShellCommandOutcome, GatewayError> {
    run_shell_command(bridge, command, dispatch_approved_shell_command)
}

fn run_shell_command(bridge: Option<&Arc<BridgeHandle>>, command: &ShellCommand, dispatch: fn(&BridgeHandle, serde_json::Value) -> Result<(), GatewayError>) -> Result<ShellCommandOutcome, GatewayError> {
    match attached(bridge) {
        Some((bridge, connection)) => {
            let wire = serde_json::to_value(command).map_err(encode_error)?;
            let tag = wire["type"].as_str().unwrap_or_default().to_string();
            dispatch(bridge, wire).map_err(|error| if error.code == GatewayErrorCode::SideEffectRejected { shell_refusal(&tag, &error.message) } else { error.with_context(serde_json::json!({ "command": tag, "remedy": { "en": "Keep the shell open and connected, then retry.", "de": "Die Oberfläche geöffnet und verbunden halten, dann erneut versuchen." } })) })?;
            let state = published_shell_state(bridge, connection).unwrap_or(serde_json::Value::Null);
            Ok(ShellCommandOutcome { origin: ShellOrigin::Attached, state, events: Vec::new() })
        }
        None => {
            let mut state = headless_state().lock().unwrap_or_else(PoisonError::into_inner);
            let (next, events) = reduce(&state, command, now_ms()).map_err(|error| {
                let tag = serde_json::to_value(command).ok().and_then(|wire| wire["type"].as_str().map(str::to_string)).unwrap_or_default();
                shell_refusal(&tag, &format!("{}: {error}", reduce_fault(&error)))
            })?;
            *state = next;
            Ok(ShellCommandOutcome { origin: ShellOrigin::Headless, state: serde_json::to_value(&*state).map_err(encode_error)?, events })
        }
    }
}
