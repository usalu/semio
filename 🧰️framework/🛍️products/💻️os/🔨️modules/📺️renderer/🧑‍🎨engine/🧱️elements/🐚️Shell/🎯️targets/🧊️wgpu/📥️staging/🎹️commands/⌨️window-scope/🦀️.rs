//! ⌨️ Which mounted window an app-wide chord addresses, twin of `🏛️ShellHost/⌨️window-scope`.

use semio_framework::AppDefinition;

/// 🪟️ A live window instance of the active mode, with the kind whose declaration owns its verbs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowScopeInstanceV1 {
    pub id: String,
    pub window_kind_id: String,
}

/// ⌨️ Where an app-wide chord lands — twin of React's `WindowScopeTargetKindV1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowScopeTargetKindV1 {
    Focused,
    Unowned,
}

/// 🚦️ The unavailable-action hint shares the browser's vocabulary and locale rules.
pub const KEYBINDING_UNOWNED_LABEL_EN: &str = "not available in this window";

pub const KEYBINDING_UNOWNED_LABEL_DE: &str = "in diesem Fenster nicht verfügbar";

pub const KEYBINDING_UNOWNED_CODE: &str = "shell.window-scope.unowned-chord";

/// ⌨️ Resolves the window an app-wide chord addresses — twin of `resolveKeybindingTargetWindowV1`.
/// `mounted` is the ACTIVE MODE's window instances in layout order, never every declared kind: a verb
/// owned by a window this mode does not mount has no reachable owner and must say so.
pub fn resolve_keybinding_target_window_v1(app: &AppDefinition, mounted: &[WindowScopeInstanceV1], focused_window_id: Option<&str>, action_id: &str) -> (WindowScopeTargetKindV1, Option<String>) {
    let declares = |window_kind_id: &str| app.window_kinds.iter().any(|kind| kind.id == window_kind_id && semio_framework::window_kind_actions(app, kind).iter().any(|action| action.id == action_id));
    if let Some(focused) = focused_window_id.and_then(|id| mounted.iter().find(|instance| instance.id == id)) {
        if declares(&focused.window_kind_id) {
            return (WindowScopeTargetKindV1::Focused, Some(focused.id.clone()));
        }
    }
    (WindowScopeTargetKindV1::Unowned, None)
}

/// 🧰️ What one utility chord does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UtilityChordV1 {
    Arm(String),
    Keep(String),
    Unowned,
}

/// 🧰️ A utility chord arms only the addressed window instance. An unsupported chord leaves sibling panes alone.
pub fn resolve_utility_chord_v1(app: &AppDefinition, mounted: &[WindowScopeInstanceV1], focused_window_id: Option<&str>, utility_id: &str, armed: impl Fn(&str) -> bool) -> UtilityChordV1 {
    let Some(window) = focused_window_id.and_then(|id| mounted.iter().find(|instance| instance.id == id)) else { return UtilityChordV1::Unowned };
    if !app.window_kinds.iter().any(|kind| kind.id == window.window_kind_id && kind.utilities.iter().any(|utility| utility.as_str() == utility_id)) {
        return UtilityChordV1::Unowned;
    }
    if armed(&window.id) { UtilityChordV1::Keep(window.id.clone()) } else { UtilityChordV1::Arm(window.id.clone()) }
}

/// ▶️ Resolve an explicit binding, the pane's runnable utility, the armed tool or a unique runnable tool.
pub fn run_chord_id_v1<'a>(
    bound: Option<&'a str>,
    utility: Option<&'a str>,
    owns_run: impl FnOnce(&str) -> bool,
    armed: Option<&'a str>,
    mut runs: impl Iterator<Item = &'a str>,
) -> Option<&'a str> {
    if let Some(id) = bound.or_else(|| utility.filter(|id| owns_run(id))) {
        return Some(id);
    }
    let first = runs.next()?;
    if Some(first) == armed {
        return Some(first);
    }
    let Some(second) = runs.next() else { return Some(first) };
    armed.filter(|id| second == *id || runs.any(|run| run == *id))
}

/// ⌨️ Where one matched app chord goes — twin of `AppKeybindingRouteV1`, pinned by `🏛️ShellHost/🧪️tests/🧫️fixtures/⌨️keybinding-route/🔣️.json`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AppKeybindingRouteV1 {
    Suppressed,
    Command,
    Window(WindowScopeTargetKindV1, String),
    Unowned,
}

/// ⌨️ Routes one matched app chord — twin of `routeAppKeybindingV1`: an editable field suppresses it, an id the program declares as a command (active mode, then app) dispatches app-wide with no window, anything else follows the window-owner rule.
pub fn route_app_keybinding_v1(plugin_id: &str, app: &AppDefinition, active_mode_id: Option<&str>, mounted: &[WindowScopeInstanceV1], focused_window_id: Option<&str>, action_id: &str, editable_focused: bool) -> AppKeybindingRouteV1 {
    if editable_focused {
        return AppKeybindingRouteV1::Suppressed;
    }
    if semio_framework::resolve_declared_command_address(plugin_id, app, active_mode_id, action_id).is_some() {
        return AppKeybindingRouteV1::Command;
    }
    match resolve_keybinding_target_window_v1(app, mounted, focused_window_id, action_id) {
        (kind, Some(window_id)) => AppKeybindingRouteV1::Window(kind, window_id),
        (_, None) => AppKeybindingRouteV1::Unowned,
    }
}

/// 🚦️ `⌘⇧G · Add Generation — not available in this window`, in the reader's language.
pub fn keybinding_unowned_text_v1(locale: &str, chord: &str, label: &str) -> String {
    let tail = match locale.split(['-', '_']).next().unwrap_or_default().to_ascii_lowercase().as_str() {
        "en" => KEYBINDING_UNOWNED_LABEL_EN.to_owned(),
        "de" => KEYBINDING_UNOWNED_LABEL_DE.to_owned(),
        _ => format!("{KEYBINDING_UNOWNED_LABEL_EN} | {KEYBINDING_UNOWNED_LABEL_DE}"),
    };
    format!("{chord} · {label} — {tail}")
}
