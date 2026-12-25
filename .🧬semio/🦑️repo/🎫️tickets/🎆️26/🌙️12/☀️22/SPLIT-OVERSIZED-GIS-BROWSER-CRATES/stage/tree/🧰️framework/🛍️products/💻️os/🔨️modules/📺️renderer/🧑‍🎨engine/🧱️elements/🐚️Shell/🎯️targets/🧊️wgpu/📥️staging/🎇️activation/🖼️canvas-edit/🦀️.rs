//! 🖼️ The canvas edit gate shared by the pointer routes and the tree drop. See [`super`].

use super::*;

/// 🖼️ Whether the window's kind takes canvas pointer edits.
pub fn canvas_edit_allowed(docs: &DocumentState, dock: &ShellDockState, window_id: &str) -> bool {
    let Some(session) = docs.session.as_ref() else { return false };
    let Some(kind_id) = dock.live_window_kind_id(session, window_id) else { return false };
    let Some(kind) = session.app.window_kinds.iter().find(|kind| kind.id == kind_id) else { return false };
    semio_framework::resolve_window_actions(&session.app, kind).iter().any(|action| action.id == "canvasPointerDown")
}

/// 🎯️ Whether the canvas under the point belongs to a window that takes pointer edits.
pub fn canvas_edit_allowed_at(docs: &DocumentState, dock: &ShellDockState, shell_input: &ShellInputState, x: f32, y: f32, input: &InputState<ActionDescriptor>) -> bool {
    input.hit_at(x, y).and_then(|hit| shell_input.retained_canvas2d_hit_window(hit, x, y)).is_some_and(|(window_id, _)| canvas_edit_allowed(docs, dock, &window_id))
}
