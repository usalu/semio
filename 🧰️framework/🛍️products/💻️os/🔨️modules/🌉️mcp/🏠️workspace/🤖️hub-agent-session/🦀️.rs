//! 🤖️ An agent session's presence on a hub document: beat moments and identity-only peer.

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
