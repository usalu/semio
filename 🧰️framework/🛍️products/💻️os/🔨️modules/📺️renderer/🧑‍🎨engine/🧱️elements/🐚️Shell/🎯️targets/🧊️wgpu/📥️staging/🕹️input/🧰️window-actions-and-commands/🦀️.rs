//! 🕹️ `shell-input` staging of `window-actions-and-commands`: RENDERER-WP4 steps S0 and T1, the part of the former chunk that plan Appendix B and C (re-homed by the call graph) assign to this crate.
//!
//! Members of tier-1 crates are methods of their component struct with the lower components as parameters; use-case members stay `impl ShellState` and address the components as `self.<component>.<field>`; a private item that crossed a module boundary was widened to `pub(super)`.

use super::*;
use semio_framework::manifest::shortcuts::{ShortcutRow, ShortcutScope, ShortcutTopic, shortcut_conflicts};
use semio_ui_locale::LocalizedLabel;

//#region ActionPanelAndUtilities
/// 📇️ One shell control as a shortcut-catalogue row.
pub fn shell_shortcut_row(control_id: &str, keys: &str) -> ShortcutRow {
    let label = match control_id {
        "ui.shortcuts.open" => LocalizedLabel::native("Keyboard shortcuts", "Tastenkürzel"),
        "ui.paint.straightLine" => LocalizedLabel::native("Paint straight line", "Gerade Linie malen"),
        _ => LocalizedLabel::data(humanize_control_id(control_id)),
    };
    let yields = matches!(control_id, "ui.nav.back" | "ui.nav.forward" | "ui.nav.up" | "playground.navbar.roles.viewer");
    ShortcutRow { control_id: control_id.to_string(), label, keys: keys.to_string(), topic: ShortcutTopic::Application, scope: ShortcutScope::Shell, yields, contexts: Default::default() }
}

/// ⌨️ The key token a captured chord writes for one key event — the inverse of
/// [`key_event_matches_chord`]'s key arm, so a chord this renderer captures is one it can match again.
/// `None` for a key no chord can name (a bare modifier never reaches here as a `KeyAction`).
pub fn keybinding_capture_key_token(action: &semio_ui_wgpu_input::KeyAction) -> Option<String> {
    Some(match action {
        semio_ui_wgpu_input::KeyAction::Char(key) => {
            let key = key.trim().to_ascii_lowercase();
            if key.is_empty() {
                return None;
            }
            key
        }
        semio_ui_wgpu_input::KeyAction::Enter => "enter".into(),
        semio_ui_wgpu_input::KeyAction::Escape => return None,
        semio_ui_wgpu_input::KeyAction::Backspace => "backspace".into(),
        semio_ui_wgpu_input::KeyAction::Delete => "delete".into(),
        semio_ui_wgpu_input::KeyAction::Tab => "tab".into(),
        semio_ui_wgpu_input::KeyAction::ArrowLeft => "arrowleft".into(),
        semio_ui_wgpu_input::KeyAction::ArrowRight => "arrowright".into(),
        semio_ui_wgpu_input::KeyAction::ArrowUp => "arrowup".into(),
        semio_ui_wgpu_input::KeyAction::ArrowDown => "arrowdown".into(),
        semio_ui_wgpu_input::KeyAction::Home => "home".into(),
        semio_ui_wgpu_input::KeyAction::End => "end".into(),
        semio_ui_wgpu_input::KeyAction::PageUp => "pageup".into(),
        semio_ui_wgpu_input::KeyAction::PageDown => "pagedown".into(),
        semio_ui_wgpu_input::KeyAction::Function(number) => format!("f{number}"),
        semio_ui_wgpu_input::KeyAction::Space(_) => "space".into(),
        semio_ui_wgpu_input::KeyAction::ContextMenu => "contextmenu".into(),
    })
}

//#region ⌨️ShellShortcutTable
/// ⌨️ One row's remapped state for the Keybindings settings leaf: the chord in force, whether it is a
/// user override, and whether some LATER row claims the same first chord — React's
/// `buildSettingsKeybindingsTree` conflict marker (`📌️ChromePanels/🟦️.tsx`), whose rule is
/// last-writer-wins over the first chord of every row, so exactly the earlier row of a colliding pair
/// is flagged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShellKeybindingRow {
    pub control_id: String,
    pub keys: String,
    pub overridden: bool,
    pub conflicted: bool,
}

/// ⌨️ Every shortcut row with its remapped chord and conflict marker, sorted by control id like
/// React's own `localeCompare` row order.
pub fn shell_keybinding_rows(overrides: &HashMap<String, String>) -> Vec<ShellKeybindingRow> {
    let table = shell_shortcut_table(overrides);
    let shared: Vec<ShortcutRow> = table.iter().map(|(control_id, keys)| shell_shortcut_row(control_id, keys)).collect();
    let rivals = shortcut_conflicts(&shared, semio_renderer_wgpu_host_base::host_platform_uses_meta());
    let mut rows: Vec<ShellKeybindingRow> = table
        .iter()
        .map(|(control_id, keys)| ShellKeybindingRow {
            conflicted: rivals.iter().any(|conflict| &conflict.first == control_id || &conflict.second == control_id),
            control_id: control_id.clone(),
            keys: keys.clone(),
            overridden: overrides.contains_key(control_id),
        })
        .collect();
    rows.sort_by(|left, right| left.control_id.cmp(&right.control_id));
    rows
}

//#endregion ⌨️ShellShortcutTable
impl ShellInputState {
    /// 🖱️ The cursor the active utility requests while the pointer is inside the active window frame — maps
    /// `UtilityDefinition.cursor` onto a {@link ui_wgpu::wgpu::SemioCursor} (P5). `None` when no utility/cursor applies.
    pub fn utility_cursor_override(&self, x: f32, y: f32, docs: &DocumentState, windows: &WindowState) -> Option<semio_ui_wgpu_hosting::cursor::SemioCursor> {
        let session = docs.session.as_ref()?;
        let window_id = windows.active_window_id.as_deref()?;
        let utility_id = windows.active_utility_for_window(window_id)?;
        let cursor_name = session.app.utilities.iter().find(|utility| utility.id == utility_id)?.cursor.as_deref()?;
        let geometry = &self.presented_input_geometry;
        let visible = geometry.window_frames.get(window_id).map_or_else(|| geometry.window_content_rects.get(window_id).is_some_and(|rect| rect.contains(x, y)), |frame| frame.contains(x, y));
        visible.then(|| semio_cursor_from_name(cursor_name))
    }
}

//#endregion ActionPanelAndUtilities

