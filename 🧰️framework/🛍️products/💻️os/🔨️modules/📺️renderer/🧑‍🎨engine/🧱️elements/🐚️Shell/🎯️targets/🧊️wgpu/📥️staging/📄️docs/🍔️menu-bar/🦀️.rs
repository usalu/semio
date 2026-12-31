//! 🍔️ The in-window menu bar: the palette's commands and verbs plus the window actions, filed into the menus of `manifest::menu_bar`.

use super::*;

/// 🪪️ The controller of a menu row that runs a palette activation string instead of an app action.
pub const SHELL_MENU_CONTROLLER_ID: &str = "shell.menu";
/// 🪪️ The prefix of every menu button and menu row of the bar.
pub const SHELL_MENU_CONTROL_PREFIX: &str = "shell.menu.";
/// 📱️ The one button a narrow window shows instead of the bar.
pub const SHELL_MENU_COMPACT_CONTROL_ID: &str = "shell.menu.compact";

/// 📇️ One row of the bar with the category it is filed by.
pub struct ShellMenuBarEntry {
    pub category: String,
    pub item: SearchPaletteItem,
    pub shortcut: Option<String>,
}

/// 📋️ One filled menu in the shell language.
pub struct ShellMenuBarMenu {
    pub id: &'static str,
    pub label: &'static str,
    pub sections: Vec<Vec<ShellMenuBarEntry>>,
}

/// 🎯️ The menu bar and the context menu carry window and action ids in separate arguments.
pub(crate) fn window_menu_descriptor(controller_id: &str, window_id: &str, action: &str, staged: bool) -> ActionDescriptor {
    let args = if staged {
        semio_renderer_wgpu_host_base::action_args_json!({ "windowId": window_id, "actionId": action })
    } else {
        semio_renderer_wgpu_host_base::action_args_json!({ "windowId": window_id })
    };
    let verb = if staged { "shell.openActionPane" } else { action };
    ActionDescriptor { controller_id: controller_id.into(), action: verb.into(), args }
}

/// 🎯️ Records the program that declared a window entry in the palette or menu.
pub fn window_focus_descriptor(session: &ActiveSession, window_kind_id: &str) -> ActionDescriptor {
    let args = semio_renderer_wgpu_host_base::action_args_json!({
        "pluginId": session.plugin_id,
        "appId": session.app.id,
        "instanceId": session.instance_id,
        "windowKindId": window_kind_id,
    });
    ActionDescriptor { controller_id: SHELL_MENU_CONTROLLER_ID.into(), action: semio_framework::FOCUS_WINDOW_ACTION_ID.into(), args }
}

impl DocumentState {
    /// 📌️ Resolves the recorded window entry before it can dispatch to a guest.
    pub fn window_focus_activation(&self, descriptor: &ActionDescriptor, plugins: &PluginState) -> Option<(ActionDescriptor, (String, u32))> {
        let args = descriptor.args.as_ref()?;
        let plugin = args.get("pluginId")?.as_str()?;
        let instance = args.get("instanceId")?.as_f64()?;
        let app = args.get("appId")?.as_str()?;
        let kind = args.get(semio_framework::FOCUS_WINDOW_ARG_KIND)?.as_str()?;
        let owner = self.activation_owner(|live| live.plugin_id == plugin && f64::from(live.instance_id) == instance)?;
        if owner.app.id != app || !(plugins.space_mode || self.is_primary_session(owner)) { return None; }
        let action = ActionDescriptor {
            controller_id: owner.app.controller_id.clone(),
            action: semio_framework::FOCUS_WINDOW_ACTION_ID.into(),
            args: semio_renderer_wgpu_host_base::action_args_json!({ "windowKindId": kind }),
        };
        Some((action, (owner.plugin_id.clone(), owner.instance_id)))
    }

    /// 🍔️ The menus the focused session fills, left to right; none without a session.
    pub fn menu_bar_menus(&self, window: Option<(&str, &semio_framework::WindowKindDefinition)>, chrome: &ChromeState, plugins: &PluginState, prefs: &PrefsState) -> Vec<ShellMenuBarMenu> {
        let mut entries: BTreeMap<String, ShellMenuBarEntry> = BTreeMap::new();
        let mut order: Vec<String> = Vec::new();
        for entry in self.menu_bar_entries(window, chrome, plugins, prefs) {
            if !entries.contains_key(&entry.item.id) {
                order.push(entry.item.id.clone());
                entries.insert(entry.item.id.clone(), entry);
            }
        }
        let keys: Vec<(String, String)> = order.iter().filter_map(|id| entries.get(id).map(|entry| (id.clone(), entry.category.clone()))).collect();
        let listed: Vec<semio_framework::manifest::menu_bar::MenuBarEntry> = keys.iter().map(|(id, category)| semio_framework::manifest::menu_bar::MenuBarEntry { id, category }).collect();
        semio_framework::manifest::menu_bar::menu_bar(&listed)
            .into_iter()
            .map(|menu| ShellMenuBarMenu {
                id: menu.layout.id,
                label: if prefs.locale_id == "de" { menu.layout.de } else { menu.layout.en },
                sections: menu.sections.into_iter().map(|section| section.into_iter().filter_map(|id| entries.remove(id)).collect()).collect(),
            })
            .collect()
    }

    /// 🏷️ The ids and names of the menu buttons, read off the declared categories alone so that painting the navbar resolves no command.
    pub fn menu_bar_titles(&self, window: Option<(&str, &semio_framework::WindowKindDefinition)>, plugins: &PluginState, prefs: &PrefsState) -> Vec<(&'static str, &'static str)> {
        let focused = window.map(|(id, _)| id);
        let Some(session) = self.input_session(focused, plugins) else {
            return Vec::new();
        };
        let mut categories: Vec<&str> = vec!["panels", "windows", "view", "appearance", "language", "help"];
        categories.extend(session.app.commands.iter().filter(|command| command.in_palette).map(|command| command.category.as_str()));
        categories.extend(plugins.plugins.iter().filter(|plugin| plugin.plugin_id == session.plugin_id).flat_map(|plugin| plugin.manifest.commands.iter().filter(|command| command.in_palette).map(|command| command.category.as_str())));
        if let Some((_, kind)) = window {
            categories.extend(semio_framework::resolve_window_actions(&session.app, kind).into_iter().filter(|action| action.in_palette).map(|action| {
                action.category.as_deref().unwrap_or(if matches!(action.kind, semio_framework::ActionKind::History) { "history" } else { "actions" })
            }));
        }
        let listed: Vec<semio_framework::manifest::menu_bar::MenuBarEntry> = categories.iter().map(|category| semio_framework::manifest::menu_bar::MenuBarEntry { id: category, category }).collect();
        semio_framework::manifest::menu_bar::menu_bar(&listed).into_iter().map(|menu| (menu.layout.id, if prefs.locale_id == "de" { menu.layout.de } else { menu.layout.en })).collect()
    }

    fn menu_bar_entries(&self, window: Option<(&str, &semio_framework::WindowKindDefinition)>, chrome: &ChromeState, plugins: &PluginState, prefs: &PrefsState) -> Vec<ShellMenuBarEntry> {
        let focused = window.map(|(id, _)| id);
        let Some(session) = self.input_session(focused, plugins) else {
            return Vec::new();
        };
        let (terminology, locale) = (prefs.active_terminology(), prefs.active_locale());
        let overrides = &chrome.chrome_build.preferences.keybinding_overrides;
        let mut rows = semio_framework::manifest::shortcuts::app_shortcut_rows(&session.app);
        semio_framework::manifest::shortcuts::override_shortcuts(&mut rows, &overrides.iter().map(|(id, keys)| (id.clone(), keys.clone())).collect());
        let keys_of = |id: &str| rows.iter().find(|row| row.control_id == id).map(|row| format_keybinding_shortcut(&row.keys));
        let entry = |category: &str, id: String, label: String, dispatch_action: Option<ActionDescriptor>, action: Option<String>, shortcut: Option<String>| ShellMenuBarEntry {
            category: category.to_owned(),
            item: SearchPaletteItem { id, label, description: None, group: String::new(), dispatch_action, action, category: None },
            shortcut,
        };
        let mut entries = Vec::new();
        for tab in semio_renderer_wgpu_shell_plugins::flatten_panel_tab_leaves(&session.app.panel_tabs) {
            let args = semio_renderer_wgpu_host_base::action_args_json!({ "tabId": tab.id() });
            let dispatch = ActionDescriptor { controller_id: session.app.controller_id.clone(), action: "setActivePanelTab".into(), args };
            entries.push(entry("panels", format!("panel.{}", tab.id()), tab.label.resolve(terminology, locale).to_string(), Some(dispatch), None, None));
        }
        for kind in &session.app.window_kinds {
            entries.push(entry("windows", format!("window.{}", kind.id), kind.label.resolve(terminology, locale).to_string(), Some(window_focus_descriptor(session, &kind.id)), None, None));
        }
        let commands: Vec<ResolvedCommand> = self.resolved_commands(focused, chrome, plugins).into_iter().filter(|command| command.definition.in_palette).collect();
        let platform = command_host_platform();
        let mut command_ids = std::collections::BTreeSet::new();
        for (command, item) in commands.into_iter().zip(self.command_search_items(focused, chrome, plugins, prefs)) {
            let chords: Vec<String> = semio_renderer_wgpu_shell_chrome_state::command_active_chords(&command.definition, platform, overrides).iter().map(|chord| format_keybinding_shortcut(chord)).collect();
            command_ids.insert(command.definition.id.clone());
            entries.push(ShellMenuBarEntry { category: command.definition.category.clone(), item, shortcut: (!chords.is_empty()).then(|| chords.join(", ")) });
        }
        if let Some((window_id, kind)) = window {
            for definition in semio_framework::resolve_window_actions(&session.app, kind) {
                if !definition.in_palette || command_ids.contains(&definition.id) {
                    continue;
                }
                let category = definition.category.clone().unwrap_or_else(|| if matches!(definition.kind, semio_framework::ActionKind::History) { "history".to_owned() } else { "actions".to_owned() });
                let label = definition.label.resolve(terminology, locale).to_string();
                let staged = semio_framework::args_require_staged_form(&definition.args);
                let dispatch = window_menu_descriptor(&session.app.controller_id, window_id, &definition.id, staged);
                let label = if staged { format!("{label}\u{2026}") } else { label };
                entries.push(entry(&category, format!("window-action.{}", definition.id), label, Some(dispatch), None, keys_of(&definition.id)));
            }
        }
        entries
    }
}
