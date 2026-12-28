//! 🕹️ `shell-input` staging of `settings-and-dock-persistence`: RENDERER-WP4 steps S0 and T1, the part of the former chunk that plan Appendix B and C (re-homed by the call graph) assign to this crate.
//!
//! Members of tier-1 crates are methods of their component struct with the lower components as parameters; use-case members stay `impl ShellState` and address the components as `self.<component>.<field>`; a private item that crossed a module boundary was widened to `pub(super)`.

use super::*;
use semio_framework::manifest::shortcuts::{ShortcutRow, app_shortcut_rows, shortcut_conflicts, shortcut_overview, shortcut_topic_label};
use semio_renderer_wgpu_shell_chrome_state::{SHELL_SHORTCUT_ROWS, keybinding_override};

//#region ShellLifecycle
impl ShellInputState {
    /// 🎨️ React-equivalent canonical theme tree with independently expandable virtualized groups.
    pub fn build_settings_theme_ui(&self, chrome: &ChromeState, prefs: &PrefsState) -> UiNode {
        self.build_settings_theme_editor_tree(&prefs.theme_document(chrome), prefs.locale_id == "de", chrome, prefs)
    }

    /// ⌨️ The shortcut overview, the wgpu twin of React's `buildSettingsKeybindingsTree`: a search box, then every control
    /// of the focused app and the shell grouped by topic, each with the chord in force, its rivals, a capture control and,
    /// once remapped, a reset control.
    ///
    /// ⌨️ React captures the next chord from a live `keydown` on the capture button. The wgpu chord
    /// capture lives in {@link ShellState::keybinding_capture_control_id}: arming a row makes the next
    /// key event a chord write instead of a shell verb, which is the same one-gesture remap.
    pub fn build_settings_keybindings_ui(&self, chrome: &ChromeState, prefs: &PrefsState, app: Option<&semio_framework::manifest::AppDefinition>) -> UiNode {
        let is_de = prefs.locale_id == "de";
        let (terminology, locale) = (prefs.active_terminology(), prefs.active_locale());
        let overrides = &chrome.chrome_build.preferences.keybinding_overrides;
        let mut shortcuts = app.map(app_shortcut_rows).unwrap_or_default();
        shortcuts.extend(SHELL_SHORTCUT_ROWS.iter().chain(semio_renderer_wgpu_shell_chrome_state::SURFACE_SHORTCUT_ROWS).map(|(control_id, keys)| shell_shortcut_row(control_id, keys)));
        for row in &mut shortcuts {
            if let Some(keys) = keybinding_override(overrides, &row.control_id) {
                row.keys = keys.to_string();
            }
        }
        let rivals = shortcut_conflicts(&shortcuts, semio_renderer_wgpu_host_base::host_platform_uses_meta());
        let name = |control_id: &str| shortcuts.iter().find(|row| row.control_id == control_id).map_or(control_id, |row| row.label.resolve(terminology, locale)).to_string();
        let item = |row: &ShortcutRow| {
            let control_id = &row.control_id;
            let capturing = self.keybinding_capture_control_id.as_deref() == Some(control_id.as_str());
            let conflicting: Vec<String> = rivals
                .iter()
                .filter_map(|conflict| if &conflict.first == control_id { Some(name(&conflict.second)) } else if &conflict.second == control_id { Some(name(&conflict.first)) } else { None })
                .collect();
            let mut label = name(control_id);
            if !conflicting.is_empty() {
                label = format!("{label} ({}: {})", shell_chrome_string("settings.keybindings.conflict", is_de), conflicting.join(", "));
            }
            let mut controls = vec![
                settings_text_row(&format!("{label} — {}", format_keybinding_shortcut(&row.keys))),
                UiNode::Button(UiButtonNode {
                    id: Some(format!("framework.settings.keybindings.capture.{control_id}")),
                    icon_id: IconName::CircleDot,
                    label: Label::data(shell_chrome_string(if capturing { "settings.keybindings.pressKeys" } else { "settings.keybindings.capture" }, is_de)),
                    action: ActionDescriptor { controller_id: "framework".into(), action: "captureKeybinding".into(), args: semio_renderer_wgpu_host_base::action_args_json!({ "value": control_id.clone() }) },
                    style: None,
                    presence: UiPresence { selected: capturing, ..UiPresence::default() },
                    menu: None,
                }),
            ];
            if overrides.contains_key(control_id) {
                controls.push(UiNode::Button(UiButtonNode {
                    id: Some(format!("framework.settings.keybindings.reset.{control_id}")),
                    icon_id: IconName::RotateCcw,
                    label: Label::data(shell_chrome_string("settings.keybindings.reset", is_de)),
                    action: ActionDescriptor { controller_id: "framework".into(), action: "resetKeybinding".into(), args: semio_renderer_wgpu_host_base::action_args_json!({ "value": control_id.clone() }) },
                    style: None,
                    presence: UiPresence::default(),
                    menu: None,
                }));
            }
            UiNode::Stack(UiStackNode {
                direction: "column".into(),
                gap: None,
                padding: None,
                id: Some(format!("framework.settings.keybindings.{control_id}")),
                children: controls,
                presence: UiPresence::default(),
                activate: None,
                drop_action: None,
                drop_overlay: None,
                menu: None,
            })
        };
        let search = if is_de { "Tastenkürzel suchen" } else { "Search shortcuts" };
        let mut children = vec![UiNode::Input(UiInputNode {
            id: "framework.settings.keybindings.query".into(),
            input_kind: "text".into(),
            value: prefs.shortcut_query.clone(),
            placeholder: Some(Label::data(search)),
            accessibility_label: Some(Label::data(search)),
            commit: None,
            min: None,
            max: None,
            step: None,
            accept: None,
            precision: None,
            snaps: Vec::new(),
            on_change: ActionDescriptor { controller_id: "framework".into(), action: "setShortcutQuery".into(), args: None },
            on_submit: None,
            on_abort: None,
            on_repeat_last: None,
            presence: UiPresence::default(),
            menu: None,
            ..Default::default()
        })];
        for (topic, rows) in shortcut_overview(&shortcuts, &prefs.shortcut_query, terminology, locale) {
            let title = shortcut_topic_label(topic);
            children.push(settings_section(&format!("framework.settings.keybindings.{}", format!("{topic:?}").to_lowercase()), title.resolve(terminology, locale), rows.into_iter().map(item).collect()));
        }
        UiNode::Stack(UiStackNode {
            direction: "column".into(),
            gap: None,
            padding: None,
            id: Some("framework.settings.keybindings.panel".into()),
            children,
            presence: UiPresence::default(),
            activate: None,
            drop_action: None,
            drop_overlay: None,
            menu: None,
        })
    }
}

//#endregion ShellLifecycle

