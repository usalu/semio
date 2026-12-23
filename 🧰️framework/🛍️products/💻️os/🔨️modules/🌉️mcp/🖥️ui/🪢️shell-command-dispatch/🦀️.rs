//! 🪢️ Shell command dispatch of the bridge crate: Shell bridge connection handle, outbox and agent conversation.

use std::sync::Arc;
use std::sync::OnceLock;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use std::time::Duration;
use std::time::Instant;
use crate::session::{BridgeHandle, ShellCommandResultWaiter, ShellConnectionId};
use semio_os_mcp_bridge_codec::bridge::GatewayToShell;
use semio_os_mcp_foundation::errors::{GatewayError, GatewayErrorCode};
use semio_os_mcp_foundation::rendezvous::{live_os_sessions, sessions_dir};

/// 🔌️ The late-bound `/bridge` handle. `McpServer` is built BEFORE the HTTP transport creates its
/// `BridgeHandle` (the handle is minted from the transport's own worker pool, so hoisting its
/// construction would mean a second pool), and `stdio` never serves `/bridge` at all — so the tool
/// registry captures this slot at build time and the transport fills it in once, on `start`. An
/// unfilled slot is exactly the "no bridge at all" tier, not an error.
pub type BridgeSlot = Arc<OnceLock<Arc<BridgeHandle>>>;

/// 🔎️ Resolves the slot to the live handle, if one was ever published into it.
pub fn resolve_bridge(slot: Option<&BridgeSlot>) -> Option<&Arc<BridgeHandle>> {
    slot.and_then(|slot| slot.get())
}

//#region 🔖️ShellCommandDispatch

/// ⏱️ How long `ui_focus`/`ui_reveal` block waiting for the attached shell's `ShellCommandResult`
/// before giving up — a shell that never replies must never hang a tool call forever.
const SHELL_COMMAND_TIMEOUT_MS: u64 = 4_000;

const SHELL_COMMAND_POLL_INTERVAL_MS: u64 = 20;

static SHELL_COMMAND_SEQ: AtomicU64 = AtomicU64::new(1);

fn next_shell_command_seq() -> u64 {
    SHELL_COMMAND_SEQ.fetch_add(1, Ordering::Relaxed)
}

/// 🕳️ No `BridgeHandle` at all — this gateway serves no `/bridge`, so no shell can ever attach to
/// it: it was started with `--no-bridge`, or its loopback listener could not be bound or offered
/// (the gateway's stderr names which). The details name the rendezvous a shell would have dialled.
pub fn bridge_not_running_error() -> GatewayError {
    GatewayError::new(
        GatewayErrorCode::PluginUnavailable,
        "this gateway serves no `/bridge`, so no shell can attach to it — it was started with `--no-bridge` or its loopback listener could not be offered; restart this MCP server without `--no-bridge`",
    )
    .with_details(serde_json::json!({
        "liveOsSessionsNow": live_os_sessions().len(),
        "sessionsDirectory": sessions_dir().to_string_lossy(),
        "bindWith": ["stdio (without --no-bridge)", "http"],
    }))
    .retryable()
}

/// 🌐️ Remedy for a gateway nobody has dialled yet, tool-neutral: the shell is started through `repo`.
pub const NO_SHELL_REMEDY: (&str, &str) = (
    "Start a Semio shell through `repo`; it dials this gateway on its own. Then retry.",
    "Starte eine Semio-Shell über `repo`; sie verbindet sich selbstständig mit diesem Gateway. Dann erneut versuchen.",
);

/// 🕳️ A `BridgeHandle` exists but no shell connection is live — the normal headless state, not a
/// bug. The gateway's offer is already published, so a shell started now dials it on its own.
pub fn no_shell_attached_error() -> GatewayError {
    GatewayError::new(GatewayErrorCode::PluginUnavailable, "no shell is attached to `/bridge` yet — start a Semio shell through `repo` (it dials this gateway on its own) and retry")
        .with_details(serde_json::json!({ "remedy": { "en": NO_SHELL_REMEDY.0, "de": NO_SHELL_REMEDY.1 } }))
        .retryable()
}

/// 🧭️ The connection this facet routes `ShellCommand`/`semio://window…` reads through — the
/// highest (most recently registered) `ShellConnectionId`, i.e. the most-recently-connected shell.
/// `🧵️bridge` carries no notion of "the" primary shell yet; a later packet that needs explicit
/// multi-shell targeting adds a `shellId` argument to these tools without touching this fallback.
pub fn active_shell_connection(bridge: &BridgeHandle) -> Option<ShellConnectionId> {
    bridge.connections().into_iter().max()
}

/// 📤️ Encodes `command_json` the same way `AgentBridge`'s renderer-side hook does (opaque JSON [Design notes](README.md#source-notes-70).
pub fn dispatch_shell_command_with_timeout(bridge: &BridgeHandle, command_json: serde_json::Value, timeout: Duration) -> Result<(), GatewayError> {
    dispatch_frame(bridge, command_json, false, timeout)
}

/// ⌛️ How long a command the shell has not answered is remembered, so the same command waits for it again.
const UNANSWERED_RETENTION: Duration = Duration::from_secs(10 * 60);

/// 📏️ The most unanswered commands remembered at once; the oldest leaves first.
const UNANSWERED_CAPACITY: usize = 16;

/// 📮️ A command that was sent and not yet answered.
struct Unanswered {
    bridge: usize,
    connection: ShellConnectionId,
    command: Vec<u8>,
    approved: bool,
    seq: u64,
    sent: Instant,
    waiter: ShellCommandResultWaiter,
}

static UNANSWERED: std::sync::Mutex<Vec<Unanswered>> = std::sync::Mutex::new(Vec::new());

/// ⛓️ The typed answer of a command the shell has not answered yet: it may still run.
fn outcome_unknown(seq: u64, timeout: Duration) -> GatewayError {
    GatewayError::new(GatewayErrorCode::PluginUnavailable, format!("the attached shell did not reply to this command within {}ms; it may still run", timeout.as_millis()))
        .with_details(serde_json::json!({
            "outcome": "unknown",
            "commandId": seq,
            "remedy": {
                "en": "Repeating the identical call waits for this command instead of sending it again.",
                "de": "Derselbe Aufruf erneut wartet auf diesen Befehl, statt ihn noch einmal zu senden.",
            },
        }))
        .retryable()
}

fn dispatch_frame(bridge: &BridgeHandle, command_json: serde_json::Value, approved: bool, timeout: Duration) -> Result<(), GatewayError> {
    let connection_id = active_shell_connection(bridge).ok_or_else(no_shell_attached_error)?;
    let command = serde_json::to_vec(&command_json).map_err(|error| GatewayError::new(GatewayErrorCode::Internal, format!("failed to encode ShellCommand payload: {error}")))?;
    let owner = std::ptr::from_ref(bridge) as usize;
    let earlier = {
        let mut unanswered = UNANSWERED.lock().expect("unanswered shell commands lock poisoned");
        unanswered.retain(|entry| entry.sent.elapsed() < UNANSWERED_RETENTION);
        unanswered.iter().position(|entry| entry.bridge == owner && entry.connection == connection_id && entry.approved == approved && entry.command == command).map(|at| unanswered.remove(at))
    };
    let mut pending = match earlier {
        Some(pending) => pending,
        None => {
            let seq = next_shell_command_seq();
            let waiter = bridge.register_shell_command_result(connection_id, seq).ok_or_else(|| GatewayError::new(GatewayErrorCode::PluginUnavailable, "the attached shell has no free reply capacity for this command").retryable())?;
            if !bridge.send_to(connection_id, GatewayToShell::ShellCommand { seq, command: command.clone(), approved }) {
                return Err(GatewayError::new(GatewayErrorCode::PluginUnavailable, "the attached shell's connection closed while dispatching this command").retryable());
            }
            Unanswered { bridge: owner, connection: connection_id, command, approved, seq, sent: Instant::now(), waiter }
        }
    };
    let deadline = Instant::now() + timeout;
    loop {
        if let Some((ok, fault)) = pending.waiter.take() {
            return if ok { Ok(()) } else { Err(GatewayError::new(GatewayErrorCode::SideEffectRejected, fault.unwrap_or_else(|| "the shell rejected this command".to_string()))) };
        }
        if Instant::now() >= deadline {
            let error = outcome_unknown(pending.seq, timeout);
            let mut unanswered = UNANSWERED.lock().expect("unanswered shell commands lock poisoned");
            if unanswered.len() == UNANSWERED_CAPACITY {
                unanswered.remove(0);
            }
            unanswered.push(pending);
            return Err(error);
        }
        std::thread::sleep(Duration::from_millis(SHELL_COMMAND_POLL_INTERVAL_MS));
    }
}

pub fn dispatch_shell_command(bridge: &BridgeHandle, command_json: serde_json::Value) -> Result<(), GatewayError> {
    dispatch_shell_command_with_timeout(bridge, command_json, Duration::from_millis(SHELL_COMMAND_TIMEOUT_MS))
}

/// ⛩️ [`dispatch_shell_command`] for a command a human approved at the gateway, so the shell may let it replace the
/// document. Only the gateway's approval gate decides this — never an argument of the caller.
pub fn dispatch_approved_shell_command(bridge: &BridgeHandle, command_json: serde_json::Value) -> Result<(), GatewayError> {
    dispatch_frame(bridge, command_json, true, Duration::from_millis(SHELL_COMMAND_TIMEOUT_MS))
}

//#endregion 🔖️ShellCommandDispatch
