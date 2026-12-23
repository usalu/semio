//! 🤖️ An agent session's presence on a hub document: its socket reactor, beat moments and identity-only peer.

#[cfg(not(target_arch = "wasm32"))]
use semio_os_mcp_foundation::errors::{GatewayError, GatewayErrorCode};

/// 🌐️ The process's document-socket I/O reactor, for the hub DOCUMENT SOCKET and nothing else: the one [`store::sync::DocumentSocketReactor`] the native artifact actors poll their own socket against, so this gateway owns no runtime of its own.
///
/// 🐛️ A hub document opened here dials its socket on a `WorkerPool` thread that no Tokio runtime owns (`semio_os_services::TokioHostRuntime` carries no reactor despite the name), so the first dial panicked with "there is no reactor running" until the caller entered a reactor around `ArtifactHost::open` and the guest codec calls (measured live on hub 7681, 2026-09-22). The same reactor drives the event pump of [`store::sync::ArtifactHost::pump_events_key`].
#[cfg(not(target_arch = "wasm32"))]
pub fn hub_socket_reactor() -> Result<&'static store::sync::DocumentSocketReactor, GatewayError> {
    store::sync::DocumentSocketReactor::shared().map_err(|error| GatewayError::new(GatewayErrorCode::Internal, format!("starting the hub document-socket reactor: {error}")))
}

/// 💓️ Whether a hub document event is a moment an agent session owes the hub a presence beat: a
/// new connection (`Session`) or a live status on it. Everything else leaves the roster as it is.
#[cfg(not(target_arch = "wasm32"))]
pub fn agent_presence_moment(event: &store::sync::ArtifactEvent) -> bool {
    matches!(event, store::sync::ArtifactEvent::Session { .. } | store::sync::ArtifactEvent::Status(store::sync::ArtifactSyncStatus { remote: store::sync::RemoteState::Live { .. }, .. }))
}

/// 🤖️ The identity-only peer an agent session beats: every app-owned ephemeral absent, and no
/// admitted field claimed, since the hub overwrites label, user, role, color, surface and principal
/// kind with what it authenticated for the socket.
#[cfg(not(target_arch = "wasm32"))]
pub fn agent_presence_peer(actor: &str) -> store::os_spr::PresencePeer {
    store::os_spr::PresencePeer {
        actor: actor.to_string(),
        connected_at_ms: 0,
        label: None,
        presence_pack: None,
        user_id: None,
        role: None,
        drag_ghost_json: None,
        interaction: None,
        color: None,
        surface: None,
        views: Vec::new(),
        ui: None,
        tool_run: None,
        principal_kind: None,
        active_tool: None,
        history_edit: None,
        typing: Vec::new(),
    }
}
