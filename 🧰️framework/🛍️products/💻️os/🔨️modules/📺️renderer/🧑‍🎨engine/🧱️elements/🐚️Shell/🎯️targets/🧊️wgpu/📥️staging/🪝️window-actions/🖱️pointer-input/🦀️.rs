//! 🪝️ `shell-window-actions` staging of `pointer-input`: RENDERER-WP4 steps S0 and T1, the part of the former chunk that plan Appendix B and C (re-homed by the call graph) assign to this crate.
//!
//! Members of tier-1 crates are methods of their component struct with the lower components as parameters; use-case members stay `impl ShellState` and address the components as `self.<component>.<field>`; a private item that crossed a module boundary was widened to `pub(super)`.

use super::*;

//#region ShellInput
//#region 🫥️HostWindowBlur
#[derive(Default)]
struct HostWindowBlur {
    pending: bool,
    generation: u64,
}

static HOST_WINDOW_BLUR: semio_renderer_wgpu_contracts::WorkerCell<HostWindowBlur> = semio_renderer_wgpu_contracts::WorkerCell::new(Default::default);

/// 🫥️ Reports the blur that the shell still owes to the active program.
pub fn host_window_blur_is_pending() -> bool {
    HOST_WINDOW_BLUR.borrow().pending
}

pub(crate) fn take_host_window_blur() -> bool {
    std::mem::take(&mut HOST_WINDOW_BLUR.borrow_mut().pending)
}

/// 🧭️ Records the latest blur even after the shell delivered it to the active program.
pub fn host_window_blur_generation() -> u64 {
    HOST_WINDOW_BLUR.borrow().generation
}

//#endregion 🫥️HostWindowBlur
//#endregion ShellInput

//#region ShellInput
//#region 🚪️HostWindowLifecycle
/// 🚪️ The host window's lifecycle notes the shell answers on its next drain: a close the person asked for while a document holds edits the store never acknowledged, the discard that answers it, and the OS files dropped onto the window.
#[derive(Default)]
pub struct HostWindowLifecycle {
    unsaved: bool,
    close_requested: bool,
    close_approved: bool,
    dropped: Vec<std::path::PathBuf>,
    dropped_files: Vec<HostDroppedFile>,
    local_catalog: Option<String>,
    hub_plugin_scope_changed: bool,
    extension_store_changed: bool,
}

/// 🛬️ One OS file the browser page took from a drop and holds for the shell: the page's token for the `File`, its name, byte size, MIME claim and the canvas point it was dropped at.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
pub struct HostDroppedFile {
    pub token: u32,
    pub name: String,
    pub size: u64,
    #[serde(default)]
    pub mime: String,
    #[serde(default)]
    pub at: Option<[f32; 2]>,
}

/// 🚪️ A worker cell, so a law's thread owns its own lifecycle notes.
pub static HOST_WINDOW_LIFECYCLE: semio_renderer_wgpu_contracts::WorkerCell<HostWindowLifecycle> = semio_renderer_wgpu_contracts::WorkerCell::new(Default::default);

/// 🚪️ The id of the close dialog on the chrome dialog stack.
pub const CLOSE_GUARD_DIALOG_ID: &str = "os.closeGuard";

/// 🚪️ The action the close dialog's "Close and discard" dispatches (the framework controller answers it by approving the close).
pub const CLOSE_DISCARD_ACTION_ID: &str = "os.closeDiscard";

/// 🔴️ The shell publishes whether leaving now could lose edits — React's unload predicate: a document that needs saving is not acknowledged saved, or has no store attachment.
pub fn publish_host_unsaved(unsaved: bool) {
    HOST_WINDOW_LIFECYCLE.borrow_mut().unsaved = unsaved;
}

/// 🔴️ Whether the shell last published that leaving could lose edits; the browser page asks before it unloads.
pub fn host_unsaved() -> bool {
    HOST_WINDOW_LIFECYCLE.borrow().unsaved
}

/// 🚪️ The host asks to close the window (winit `CloseRequested`): `true` closes at once, `false` holds the close until the shell's dialog answers.
pub fn request_host_close() -> bool {
    let mut lifecycle = HOST_WINDOW_LIFECYCLE.borrow_mut();
    if !lifecycle.unsaved {
        return true;
    }
    lifecycle.close_requested = true;
    false
}

/// 🚪️ Takes the held close request: the shell opens its close dialog for it.
pub fn take_host_close_request() -> bool {
    std::mem::take(&mut HOST_WINDOW_LIFECYCLE.borrow_mut().close_requested)
}

/// 🚪️ The person chose "Close and discard".
pub fn approve_host_close() {
    HOST_WINDOW_LIFECYCLE.borrow_mut().close_approved = true;
}

/// 🚪️ Takes the approval the host closes the window on.
pub fn take_host_close_approval() -> bool {
    std::mem::take(&mut HOST_WINDOW_LIFECYCLE.borrow_mut().close_approved)
}

/// 🛬️ An OS file was dropped onto the window (winit `DroppedFile`); the shell opens it like Open File.
pub fn note_host_file_drop(path: std::path::PathBuf) {
    HOST_WINDOW_LIFECYCLE.borrow_mut().dropped.push(path);
}

/// 🛬️ Takes the dropped files in drop order.
pub fn take_host_file_drops() -> Vec<std::path::PathBuf> {
    std::mem::take(&mut HOST_WINDOW_LIFECYCLE.borrow_mut().dropped)
}

/// 🛬️ OS files the browser page took from a drop (`semioWgpuHostFileDrop`, a JSON list of [`HostDroppedFile`]); an unreadable list drops nothing.
pub fn note_host_file_drop_json(json: &str) {
    let Ok(files) = serde_json::from_str::<Vec<HostDroppedFile>>(json) else { return };
    HOST_WINDOW_LIFECYCLE.borrow_mut().dropped_files.extend(files);
}

/// 🗂️ The page's local document catalog (`semioWgpuHostLocalCatalog`, the snapshot JSON of the store facet) for the shell's next drain.
pub fn note_host_local_catalog_json(json: &str) {
    HOST_WINDOW_LIFECYCLE.borrow_mut().local_catalog = Some(json.to_string());
}

/// 🗂️ Takes the page's latest local catalog snapshot, if it published one since the last drain.
pub fn take_host_local_catalog() -> Option<String> {
    HOST_WINDOW_LIFECYCLE.borrow_mut().local_catalog.take()
}

/// 🛬️ Takes the browser page's dropped files in drop order.
pub fn take_host_dropped_files() -> Vec<HostDroppedFile> {
    std::mem::take(&mut HOST_WINDOW_LIFECYCLE.borrow_mut().dropped_files)
}

/// 🔔️ Records a committed browser Hub discovery scope change for the shell turn.
#[cfg(any(test, target_arch = "wasm32"))]
pub fn note_host_hub_plugin_scope_change() {
    HOST_WINDOW_LIFECYCLE.borrow_mut().hub_plugin_scope_changed = true;
}

/// 📨️ Drains the mount's coalesced scope notification.
#[cfg(any(test, target_arch = "wasm32"))]
pub fn take_host_hub_plugin_scope_change() -> bool {
    std::mem::take(&mut HOST_WINDOW_LIFECYCLE.borrow_mut().hub_plugin_scope_changed)
}

/// 📬️ Schedules a fresh extension Store read on the owning shell turn.
pub fn note_host_extension_store_change() {
    HOST_WINDOW_LIFECYCLE.borrow_mut().extension_store_changed = true;
}

/// 📭️ Coalesces Store notifications until the shell consumes the latest listing.
pub fn take_host_extension_store_change() -> bool {
    std::mem::take(&mut HOST_WINDOW_LIFECYCLE.borrow_mut().extension_store_changed)
}

#[cfg(test)]
#[test]
fn extension_store_change_is_drained_once() {
    assert!(!take_host_extension_store_change());
    note_host_extension_store_change();
    note_host_extension_store_change();
    assert!(host_window_lifecycle_pending());
    assert!(take_host_extension_store_change());
    assert!(!take_host_extension_store_change());
}

#[cfg(test)]
#[test]
fn hub_discovery_scope_change_is_drained_once() {
    assert!(!take_host_hub_plugin_scope_change());
    note_host_hub_plugin_scope_change();
    note_host_hub_plugin_scope_change();
    assert!(host_window_lifecycle_pending());
    assert!(take_host_hub_plugin_scope_change());
    assert!(!take_host_hub_plugin_scope_change());
}

/// 🚪️ Whether a lifecycle note awaits the shell's next drain.
pub fn host_window_lifecycle_pending() -> bool {
    let lifecycle = HOST_WINDOW_LIFECYCLE.borrow();
    lifecycle.close_requested || !lifecycle.dropped.is_empty() || !lifecycle.dropped_files.is_empty() || lifecycle.local_catalog.is_some() || lifecycle.hub_plugin_scope_changed || lifecycle.extension_store_changed
}
//#endregion 🚪️HostWindowLifecycle
//#endregion ShellInput

//#region ShellInput
/// 🌳️ Retained controls whose complete pointer gesture belongs to `EventRouter`.
pub fn retained_router_owns_pointer(kind: HitKind) -> bool {
    matches!(kind, HitKind::Button | HitKind::Input | HitKind::Select | HitKind::Toggle | HitKind::Slider | HitKind::NumberStepper | HitKind::Ring | HitKind::IconSelect | HitKind::TreeItem | HitKind::TreeDragHandle | HitKind::ComponentScene)
}
//#endregion ShellInput

//#region ShellInput
//#region 🫥️HostWindowBlur
/// 🫥️ The host window lost the system focus: every open text-editor typing run ends at once (`blur`, design §13.2 of ticket
/// 26/09/30/NON-DESTRUCTIVE-HISTORY-EDITING), and the shell's next drain blurs the focused pane for its program
/// ([`ShellState::arm_host_window_blur`]) — what React's pane `onBlur` does when the page loses focus.
pub fn note_host_window_blur() {
    semio_renderer_wgpu_engine_text::text_editor::end_every_text_editor_typing(semio_renderer_wgpu_engine_registry::engine_surface_registry::TextEditorTypingEnd::Blur);
    let mut blur = HOST_WINDOW_BLUR.borrow_mut();
    blur.pending = true;
    blur.generation = blur.generation.wrapping_add(1);
}
//#endregion 🫥️HostWindowBlur
//#endregion ShellInput
