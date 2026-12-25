//! 🙋️ Approval coordinator of the consent crate: Stdio lines, elicitation and the approval coordinator.

use crate::elicitation::{ElicitationAction, ElicitationSlot, ElicitationUnavailable};
use semio_os_mcp_bridge::session::{BridgeHandle, ShellConnectionId};
use semio_os_mcp_bridge::shell_command_dispatch::{BridgeSlot, active_shell_connection};
use semio_os_mcp_bridge_codec::bridge::{ApprovalDecision, ApprovalWithdrawal, GatewayToShell};
use semio_os_mcp_foundation::rendezvous::live_os_sessions;
use semio_os_mcp_wire::notify::{active_request_cancel_requested, await_human};

//#region 🔖️ApprovalCoordinator

/// ⏱️ How long the shell lane waits for a human to press a button in the OS approval dialog before
/// giving up. Long enough for a real decision, short enough that an agent is never wedged forever on
/// a shell whose human walked away; the agent may simply invoke again.
pub const SHELL_APPROVAL_TIMEOUT_MS: u64 = 120_000;

const SHELL_APPROVAL_POLL_INTERVAL_MS: u64 = 25;

/// 🛤️ Which lane produced (or failed to produce) a decision — carried into the audit row and into
/// the `ApprovalRequired` error's `details` so a caller learns WHY nobody could be asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApprovalChannel {
    Elicitation,
    Shell,
}

impl ApprovalChannel {
    pub fn as_str(self) -> &'static str {
        match self {
            ApprovalChannel::Elicitation => "elicitation",
            ApprovalChannel::Shell => "shell",
        }
    }
}

/// 🗳️ What [`ApprovalCoordinator::resolve`] concluded. `Unreachable` carries one `details` object
/// naming every lane it tried and why each was unusable — the shipped binary never answers
/// `APPROVAL_REQUIRED` without saying what would have to change. `Cancelled` is the call itself being
/// stopped while it waited ([`crate::notify::active_request_cancel_requested`]): nobody decided.
#[derive(Clone, Debug, PartialEq)]
pub enum ApprovalResolution {
    Approved { channel: ApprovalChannel },
    Denied { channel: ApprovalChannel, note: Option<String> },
    Unreachable { details: serde_json::Value },
    Cancelled,
}

/// 🧾️ Everything a human needs shown to decide one parked approval.
pub struct ApprovalRequest<'a> {
    pub approval_handle: &'a str,
    pub capability_id: &'a str,
    pub capability_title: &'a str,
    /// 📖️ The verb's own published description, in the session's locale — the sentence an agent
    /// found it by, so the human reads the same claim the agent acted on.
    pub capability_description: &'a str,
    /// 🗿️ The artifact kind the verb belongs to, when it declares one: "what is about to change".
    pub artifact_kind: Option<&'a str>,
    pub principal_id: &'a str,
    pub diff_summary: &'a serde_json::Value,
}

impl ApprovalRequest<'_> {
    /// 📨️ The bridge's single `ApprovalRequested.summary` string, JSON-encoded in the shape both [Design notes](README.md#source-notes-63).
    fn shell_summary(&self, timeout_ms: u64) -> String {
        serde_json::json!({
            "capabilityId": self.capability_id,
            "capabilityTitle": self.capability_title,
            "description": self.capability_description,
            "artifactKind": self.artifact_kind,
            "diffSummary": format!("{} — {}", self.capability_title, self.diff_summary),
            "risk": "high",
            "requestedBy": self.principal_id,
            "timeoutMs": timeout_ms,
        })
        .to_string()
    }

    fn elicitation_message(&self) -> String {
        format!(
            "{title} ({id}) is a destructive action requested by {principal}. — {title} ({id}) ist eine destruktive Aktion, angefordert von {principal}.\n{description}\nChange / Änderung: {summary}",
            title = self.capability_title,
            id = self.capability_id,
            principal = self.principal_id,
            description = self.capability_description,
            summary = self.diff_summary,
        )
    }
}

/// 🩹️ What has to change so that somebody can be asked, in English and German.
pub const APPROVAL_CHANNEL_REMEDY: (&str, &str) = (
    "Nobody could be asked. Connect an MCP client that advertises `elicitation`, attach a Semio shell to this gateway, or restart it with --auto-approve readonly|all, then repeat the call: the human is asked during that call.",
    "Niemand konnte gefragt werden. Einen MCP-Client mit `elicitation` verbinden, eine Semio-Shell an dieses Gateway anbinden oder es mit --auto-approve readonly|all neu starten und dann den Aufruf wiederholen: Der Mensch wird während dieses Aufrufs gefragt.",
);

/// ⛩️ The real resolution chain for a parked approval, in priority order: [Design notes](README.md#source-notes-91).
pub struct ApprovalCoordinator {
    pub elicitation: Option<ElicitationSlot>,
    pub bridge: Option<BridgeSlot>,
    shell_timeout_ms: u64,
    shell_attach_grace_ms: Option<u64>,
}

/// ⏳️ How long an approval waits for a live OS session to dial a bridge nobody has attached to yet: a
/// shell polls the rendezvous at most every `BRIDGE_DISCOVERY_MAX_INTERVAL_MS` (30 s,
/// `🔗️AgentBridge/🛰️offer`), plus the time to dial. Without it an agent that asked for approval right
/// after connecting was refused with "no OS shell is attached" while the human's shell was seconds
/// from attaching (measured 2026-09-26, 2 of 4 user-path runs on hub 7800).
pub const SHELL_ATTACH_GRACE_MS: u64 = 35_000;

impl ApprovalCoordinator {
    pub fn new(elicitation: Option<ElicitationSlot>, bridge: Option<BridgeSlot>) -> Self {
        Self { elicitation, bridge, shell_timeout_ms: SHELL_APPROVAL_TIMEOUT_MS, shell_attach_grace_ms: None }
    }

    /// ⏳️ Overrides [`SHELL_ATTACH_GRACE_MS`]; without it the grace applies only while the rendezvous
    /// names a live OS session that can be expected to dial.
    #[must_use]
    pub fn with_shell_attach_grace_ms(mut self, grace_ms: u64) -> Self {
        self.shell_attach_grace_ms = Some(grace_ms);
        self
    }

    /// 🐚️ The shell connection to ask: the one attached now, or the first a live OS session attaches
    /// within the grace. `None` once the grace is spent, or at once when no live session exists.
    fn await_shell_connection(&self, bridge: &BridgeHandle) -> Option<ShellConnectionId> {
        let grace_ms = self.shell_attach_grace_ms.unwrap_or_else(|| if live_os_sessions().is_empty() { 0 } else { SHELL_ATTACH_GRACE_MS });
        let deadline = std::time::Instant::now() + std::time::Duration::from_millis(grace_ms);
        loop {
            if let Some(connection) = active_shell_connection(bridge) {
                return Some(connection);
            }
            if std::time::Instant::now() >= deadline || active_request_cancel_requested() {
                return None;
            }
            std::thread::sleep(std::time::Duration::from_millis(SHELL_APPROVAL_POLL_INTERVAL_MS));
        }
    }

    #[must_use]
    pub fn with_shell_timeout_ms(mut self, timeout_ms: u64) -> Self {
        self.shell_timeout_ms = timeout_ms;
        self
    }

    pub fn resolve(&self, request: &ApprovalRequest<'_>) -> ApprovalResolution {
        let _human = await_human();
        let elicitation_state = match self.resolve_by_elicitation(request) {
            Ok(resolution) => return resolution,
            Err(state) => state,
        };
        let shell_state = match self.resolve_by_shell(request) {
            Ok(resolution) => return resolution,
            Err(state) => state,
        };
        ApprovalResolution::Unreachable {
            details: serde_json::json!({
                "approvalHandle": request.approval_handle,
                "channels": { "elicitation": elicitation_state, "shell": shell_state },
                "remedy": { "en": APPROVAL_CHANNEL_REMEDY.0, "de": APPROVAL_CHANNEL_REMEDY.1 },
            }),
        }
    }

    fn resolve_by_elicitation(&self, request: &ApprovalRequest<'_>) -> Result<ApprovalResolution, &'static str> {
        let Some(channel) = self.elicitation.as_ref().and_then(|slot| slot.get()) else { return Err("no server-initiated request channel on this transport") };
        match channel.request_boolean(&request.elicitation_message(), request.capability_title) {
            Ok(ElicitationAction::Accept) => Ok(ApprovalResolution::Approved { channel: ApprovalChannel::Elicitation }),
            Ok(ElicitationAction::Decline) => Ok(ApprovalResolution::Denied { channel: ApprovalChannel::Elicitation, note: Some("the client's human declined".to_string()) }),
            Ok(ElicitationAction::Cancel) => Ok(ApprovalResolution::Denied { channel: ApprovalChannel::Elicitation, note: Some("the client cancelled the elicitation".to_string()) }),
            Err(ElicitationUnavailable::ClientDoesNotSupportIt) => Err("the connected client did not advertise capabilities.elicitation"),
            Err(ElicitationUnavailable::NoChannel) => Err("no server-initiated request channel on this transport"),
            Err(ElicitationUnavailable::ClientClosed) => Err("the client closed the connection while the elicitation was pending"),
            Err(ElicitationUnavailable::Cancelled) => Ok(ApprovalResolution::Cancelled),
            Err(ElicitationUnavailable::TimedOut) => Err("the connected client did not answer the elicitation in time"),
            Err(ElicitationUnavailable::Malformed(_)) => Err("the elicitation round trip failed at the transport"),
        }
    }

    /// 🐚️ Asks the shell that is attached when the approval is raised (or, with none yet, the first to attach within the
    /// grace), and only that one: a connection that appears afterwards is neither asked nor listened to. Takes back what
    /// it published whenever the answer stops mattering there: `ApprovalWithdrawn{cancelled}` when the agent's call is
    /// cancelled, `{timed_out}` when the countdown runs out. A shell never keeps a decidable affordance for a request
    /// nobody is waiting on.
    fn resolve_by_shell(&self, request: &ApprovalRequest<'_>) -> Result<ApprovalResolution, &'static str> {
        let Some(bridge) = self.bridge.as_ref().and_then(|slot| slot.get()) else { return Err("this gateway is serving no /bridge — no OS shell can be asked") };
        let Some(connection) = self.await_shell_connection(bridge) else { return Err("a /bridge is running but no OS shell is attached to it") };
        let deadline = std::time::Instant::now() + std::time::Duration::from_millis(self.shell_timeout_ms);
        let publish = || {
            let remaining_ms = u64::try_from(deadline.saturating_duration_since(std::time::Instant::now()).as_micros().div_ceil(1_000)).unwrap_or(u64::MAX).max(1);
            bridge.send_to(connection, GatewayToShell::ApprovalRequested { approval_id: request.approval_handle.to_string(), summary: request.shell_summary(remaining_ms) })
        };
        let withdraw = |reason| {
            let _ = bridge.send_to(connection, GatewayToShell::ApprovalWithdrawn { approval_id: request.approval_handle.to_string(), reason });
        };
        if !publish() {
            return Err("the attached shell's connection closed while the approval was being published");
        }
        loop {
            if let Some((approval_id, decision, note)) = bridge.last_approval(connection) {
                if approval_id == request.approval_handle {
                    let resolved = GatewayToShell::ApprovalResolved { approval_id, decision };
                    let _ = bridge.send_to(connection, resolved);
                    return Ok(match decision {
                        ApprovalDecision::Deny => ApprovalResolution::Denied { channel: ApprovalChannel::Shell, note },
                        ApprovalDecision::Once | ApprovalDecision::Session => ApprovalResolution::Approved { channel: ApprovalChannel::Shell },
                    });
                }
            }
            if active_request_cancel_requested() {
                withdraw(ApprovalWithdrawal::Cancelled);
                return Ok(ApprovalResolution::Cancelled);
            }
            if std::time::Instant::now() >= deadline {
                withdraw(ApprovalWithdrawal::TimedOut);
                return Err("the attached OS shell did not answer the approval request in time");
            }
            if !bridge.connections().contains(&connection) {
                return Err("the shell that was asked disconnected before it answered");
            }
            std::thread::sleep(std::time::Duration::from_millis(SHELL_APPROVAL_POLL_INTERVAL_MS));
        }
    }
}

//#endregion 🔖️ApprovalCoordinator
