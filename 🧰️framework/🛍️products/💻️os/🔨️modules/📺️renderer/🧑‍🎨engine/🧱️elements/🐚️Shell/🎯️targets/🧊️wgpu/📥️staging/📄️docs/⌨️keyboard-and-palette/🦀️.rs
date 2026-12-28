//! 📄️ `shell-docs` staging of `keyboard-and-palette`: RENDERER-WP4 steps S0 and T1, the part of the former chunk that plan Appendix B and C (re-homed by the call graph) assign to this crate.
//!
//! Members of tier-1 crates are methods of their component struct with the lower components as parameters; use-case members stay `impl ShellState` and address the components as `self.<component>.<field>`; a private item that crossed a module boundary was widened to `pub(super)`.

use super::*;

//#region ShellInput
impl DocumentState {
    /// ⌨️ The app keybinding matching the current key event, if any.
    ///
    /// 🩸️ A binding's `keys` is a COMMA-SEPARATED chord list — React's `handleAppKeydown` splits it
    /// (`parseKeys`) and puzzle2d's `deleteSelection` declares `"delete,backspace"`. This target fed
    /// the whole string to [`key_event_matches_chord`], which splits on `+` alone, so every
    /// multi-chord binding in the repo was dead on this renderer: `"delete,backspace"` resolved the
    /// key token `"backspace"` with a literal `delete,` prefix and matched neither key.
    ///
    /// 🛡️ The reserved check is PER CHORD, exactly where React puts it (`if (reservedChords.has(chord))
    /// continue`), so a binding whose second chord is the shell's still fires on its first.
    pub fn match_app_keybinding(&self, focused: Option<&str>, focused_kind: Option<&str>, plugins: &PluginState, action: &semio_ui_wgpu_input::KeyAction, modifiers: &PointerModifiers, chrome: &ChromeState) -> Option<ActionDescriptor> {
        let session = self.input_session(focused, plugins)?;
        let reserved = reserved_shell_chords_v1(&chrome.shortcut_table_for(&session.app.keybindings), &[]);
        let pane = focused_kind.and_then(|id| session.app.window_kinds.iter().find(|kind| kind.id == id));
        let mut available = None;
        let mut unavailable = None;
        for binding in &session.app.keybindings {
            let descriptor = &binding.action;
            if descriptor.action == semio_framework::SET_ACTIVE_TOOL_ACTION_ID { continue; }
            let control = semio_framework::manifest::shortcuts::keybinding_control_id(&descriptor.action, descriptor.args.as_ref());
            let keys = semio_renderer_wgpu_shell_chrome_state::keybinding_override(&chrome.chrome_build.preferences.keybinding_overrides, &control).unwrap_or(&binding.keys);
            if !keys.split(',').map(|key| key.trim().to_ascii_lowercase()).any(|key| !key.is_empty() && !reserved.contains(&key) && key_event_matches_chord(action, modifiers, &key)) { continue; }
            if descriptor.action == semio_framework::SET_ACTIVE_UTILITY_ACTION_ID {
                let utility = descriptor.args.as_ref().and_then(|args| args.get("utilityId")).and_then(|value| value.as_str());
                if pane.is_some_and(|kind| kind.utilities.iter().any(|id| Some(id.as_str()) == utility)) {
                    return Some(descriptor.clone());
                }
            } else if available.is_none() {
                let owns = semio_framework::manifest::shortcuts::app_find(&descriptor.action, descriptor.args.as_ref()).is_some()
                    || semio_framework::resolve_declared_command_address(&session.plugin_id, &session.app, session.view_state.active_mode_id.as_deref(), &descriptor.action).is_some()
                    || pane.is_some_and(|kind| semio_framework::window_kind_actions(&session.app, kind).iter().any(|entry| entry.id == descriptor.action));
                if owns {
                    available = Some(descriptor);
                } else {
                    unavailable.get_or_insert(descriptor);
                }
            }
        }
        available.or(unavailable).cloned()
    }
}

//#endregion ShellInput

/// 🪶️ Drops the spawned-app entry a closed window owned and re-points `active_spawned_id` at
/// whatever is left — the pure half of [`Self::teardown_spawned_window`], mirroring React's
/// `buildSpacePanelState(nextSpawned, tab, nextSpawned[0]?.id)` (`🏛️ShellHost/🟦️.tsx:10537`).
pub fn take_spawned_entry(panel: &mut SpacePanelState, window_id: &str) -> Option<SpawnedAppEntry> {
    let slot = panel.spawned_apps.iter().position(|entry| entry.id == window_id)?;
    let closed = panel.spawned_apps.remove(slot);
    panel.active_spawned_id = panel.spawned_apps.first().map(|entry| entry.id.clone());
    Some(closed)
}
