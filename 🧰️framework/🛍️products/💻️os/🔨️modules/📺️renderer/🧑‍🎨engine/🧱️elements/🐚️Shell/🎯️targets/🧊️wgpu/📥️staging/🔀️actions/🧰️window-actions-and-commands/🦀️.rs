//! 🔀️ `shell-actions` staging of `window-actions-and-commands`: RENDERER-WP4 steps S0 and T1, the part of the former chunk that plan Appendix B and C (re-homed by the call graph) assign to this crate.
//!
//! Members of tier-1 crates are methods of their component struct with the lower components as parameters; use-case members stay `impl ShellState` and address the components as `self.<component>.<field>`; a private item that crossed a module boundary was widened to `pub(super)`.

use super::*;

//#region ActionPanelAndUtilities
//#region ⌨️WindowScope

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
    if let Some(owner) = mounted.iter().find(|instance| declares(&instance.window_kind_id)) {
        return (WindowScopeTargetKindV1::Owner, Some(owner.id.clone()));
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

/// 🧰️ A utility chord addresses the focused window when its kind offers the utility, else the first mounted one that does; a repeated chord keeps an armed utility armed. Fixture: `🏛️ShellHost/🧪️tests/🧫️fixtures/🧰️utility-shortcuts/🔣️.json`.
pub fn resolve_utility_chord_v1(app: &AppDefinition, mounted: &[WindowScopeInstanceV1], focused_window_id: Option<&str>, utility_id: &str, armed: impl Fn(&str) -> bool) -> UtilityChordV1 {
    let offers = |instance: &&WindowScopeInstanceV1| app.window_kinds.iter().any(|kind| kind.id == instance.window_kind_id && kind.utilities.iter().any(|utility| utility.as_str() == utility_id));
    let focused = focused_window_id.and_then(|id| mounted.iter().find(|instance| instance.id == id)).filter(offers);
    match focused.or_else(|| mounted.iter().find(offers)) {
        Some(window) if armed(&window.id) => UtilityChordV1::Keep(window.id.clone()),
        Some(window) => UtilityChordV1::Arm(window.id.clone()),
        None => UtilityChordV1::Unowned,
    }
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

/// 🚦️ `⌘⇧G · Add Generation — not available in this mode`, in the reader's language.
pub fn keybinding_unowned_text_v1(locale: &str, chord: &str, label: &str) -> String {
    let tail = match locale {
        "en" => KEYBINDING_UNOWNED_LABEL_EN.to_owned(),
        "de" => KEYBINDING_UNOWNED_LABEL_DE.to_owned(),
        _ => format!("{KEYBINDING_UNOWNED_LABEL_EN} | {KEYBINDING_UNOWNED_LABEL_DE}"),
    };
    format!("{chord} · {label} — {tail}")
}

//#endregion ⌨️WindowScope
impl<'ctx> ActionsCtx<'ctx> {
    /// 🚀️ Executes a staged action once (P2): validates required args, dispatches exactly one
    /// `ActionDescriptor` with the merged effective args, and keeps the staged values for tweak-and-
    /// repeat. No-operations when the active utility gates this action or a required arg is still unset.
    pub fn execute_staged_action<'a>(&'a mut self, window_id: &'a str, action_id: &'a str) -> ShellTurn<'a, Result<(), String>> {
        shell_turn(async move {
            let Some(session) = self.docs.session.clone() else {
                return Ok(());
            };
            if semio_renderer_wgpu_shell_window_actions::utility_gates_window_action(!self.windows.actions_enabled_for_window(&session.app, window_id), action_id) {
                return Ok(());
            }
            let Some(action) = window_action_definition(&session.app, window_id, action_id).cloned() else {
                return Ok(());
            };
            let staged = self.commands.staged_map_for(window_id, action_id);
            let Some(effective) = resolved_execute_args(&action.args, &staged) else {
                return Ok(());
            };
            let args = (!effective.is_empty()).then(|| semio_framework::DslValue::from(Value::Object(effective)));
            self.dispatch_action(ActionDescriptor { controller_id: session.app.controller_id.clone(), action: action_id.to_string(), args }).await
        })
    }

    /// 🧭️ React's `RESET_DOCK` clears BOTH persisted dock layers — the arrangement override
    /// (`dockLayoutStore`) and the per-anchor chrome (`dockUiStateStore`) — so the panel dock
    /// returns to its computed default, not just the window layout.
    pub fn apply_os_command<'a>(&'a mut self, command_id: &'a str, option_value: Option<&'a str>) -> ShellTurn<'a, Result<(), String>> {

        shell_turn(async move {
            debug_log(&format!("[TRACE] wgpu-shell os command id={command_id} value={option_value:?}"));
            match command_id {
                "os.toggleMenuBar" => {
                    self.prefs.menu_bar_hidden = !self.prefs.menu_bar_hidden;
                    semio_renderer_wgpu_shell_prefs::stored_field_set(semio_renderer_wgpu_shell_prefs::MENU_BAR_VISIBILITY_KEY, if self.prefs.menu_bar_hidden { "hidden" } else { "shown" });
                    Ok(())
                }
                "os.toggleFullscreen" => {
                    self.chrome.fullscreen_toggle_requested = true;
                    Ok(())
                }
                "os.showShortcuts" => {
                    self.as_session().sync_dock_tabs();
                    self.dock.reveal_dock_tab(FRAMEWORK_SETTINGS_KEYBINDINGS_TAB_ID);
                    Ok(())
                }
                "os.openTaskManager" => {
                    self.as_session().sync_dock_tabs();
                    self.dock.reveal_dock_tab(FRAMEWORK_TASK_MANAGER_PANEL_ID);
                    Ok(())
                }
                "os.openHub" => {
                    self.opening.push_uri("/hub".to_string());
                    self.apply_shell_uri("/hub").await
                }
                "os.resetDock" => {
                    self.dock.layout_override = None;
                    self.as_session().sync_dock();
                    self.dock.dock_override = None;
                    self.dock.panel_anchors = Default::default();
                    self.dock.dock_collapsed_branches.clear();
                    self.dock.panel_path_memory.clear();
                    self.as_session().sync_dock_tabs();
                    let app_id = self.docs.dock_store_app_id();
                    save_dock_skeleton_to_store(app_id.as_deref(), None);
                    save_dock_ui_to_store(app_id.as_deref(), None);
                    self.chrome.chrome_present.last_persisted_dock_skeleton = Some(None);
                    self.chrome.chrome_present.last_persisted_dock_ui = Some(self.dock.dock_ui_snapshot());
                    Ok(())
                }
                "os.setAppearance" | "os.setDriver" | "os.setLocale" | "os.setTerminology" | "os.setThemeId" => {
                    let Some(value) = option_value else {
                        return Ok(());
                    };
                    let action = match command_id {
                        "os.setAppearance" => "setAppearance",
                        "os.setDriver" => "setDriver",
                        "os.setLocale" => "setLocale",
                        "os.setTerminology" => "setTerminology",
                        "os.setThemeId" => "setThemeId",
                        _ => unreachable!(),
                    };
                    self.dispatch_action(ActionDescriptor { controller_id: "framework".into(), action: action.into(), args: semio_renderer_wgpu_host_base::action_args_json!({ "value": value }) }).await
                }
                _ => Ok(()),
            }

        })

    }

    //#region ShellCommandHistory
    /// 🕒️ The `dispatch_action`-recursion delivery path (mechanism (a) — a `noteShellCommand`'s
    /// action id falls through every special-cased arm, including this one's own `"framework"`
    /// branch, straight to the normal plugin-forwarding tail) for the framework settings arms below.
    /// The recursion itself is exactly what the ticket calls for; `dispatch_action` is a [`ShellTurn`], boxed at its definition.
    /// No-ops without an active session: nothing to log a shell command against.
    pub async fn note_shell_setting_command(&mut self, command_id: &str, value: Option<&str>) -> Result<(), String> {
        let Some(controller_id) = self.plugins.host_controller_id() else {
            return Ok(());
        };
        let label = self.docs.shell_command_label_for_setting(command_id, &self.chrome, &self.prefs);
        let detail = value.map(|value| serde_json::json!({ "value": value }));
        let note = note_shell_command_action(&controller_id, command_id, &label, detail);
        self.dispatch_action(note).await
    }

    /// 🕒️ `handle_shell_hit`'s generic seam into `shell_command_for_control`'s `(commandId, label)`
    /// mapping — every discrete chrome-control arm that should log a history row calls this instead
    /// of hand-rolling the same `host_controller_id`/`dispatch_action` boilerplate. A silent no-op for
    /// any control id `shell_command_for_control` doesn't recognize, and without an active session
    /// (nothing to log a shell command against). Not itself inside `dispatch_action`, so a plain
    /// `.await` (no `Box::pin`) suffices here.
    pub async fn note_control_command(&mut self, control_id: &str, detail: Option<Value>) -> Result<(), String> {
        let Some((command_id, label)) = shell_command_for_control(control_id, self.prefs.locale_id == "de") else {
            return Ok(());
        };
        let Some(controller_id) = self.docs.shell_command_controller_id(&self.plugins) else {
            return Ok(());
        };
        let note = note_shell_command_action(&controller_id, command_id, &label, detail);
        self.dispatch_action(note).await
    }

    //#endregion ShellCommandHistory
}

//#endregion ActionPanelAndUtilities

