//! ⚓️ `shell-dock` staging of `window-actions-and-commands`: RENDERER-WP4 steps S0 and T1, the part of the former chunk that plan Appendix B and C (re-homed by the call graph) assign to this crate.
//!
//! Members of tier-1 crates are methods of their component struct with the lower components as parameters; use-case members stay `impl ShellState` and address the components as `self.<component>.<field>`; a private item that crossed a module boundary was widened to `pub(super)`.

use super::*;

fn stamp_utility_mount(nodes: &mut [UtilityNode], mount: &str) {
    for node in nodes {
        match node {
            UtilityNode::Toggle { on_change, .. } => {
                if let Some(semio_framework_value::DslValue::Object(args)) = &mut on_change.args {
                    args.push(("windowMount".into(), semio_framework_value::DslValue::String(mount.into())));
                }
            }
            UtilityNode::Collection { children, .. } => stamp_utility_mount(children, mount),
            _ => {}
        }
    }
}

//#region ActionPanelAndUtilities
//#region 🎬️WindowActionsAndSearchPanes
impl ShellDockState {
    /// 🪟️ Resolve an exact mounted pane and its app before accepting local input.
    pub fn mounted_window<'a>(&self, docs: &'a DocumentState, plugins: &PluginState, id: &str) -> Option<(&'a ActiveSession, &'a semio_framework::WindowKindDefinition)> {
        let primary = docs.session.as_ref().zip(self.dock.window_kind_id(id));
        let hosted = docs.spawned_session.as_ref().filter(|_| plugins.space_mode).and_then(|session| {
            session.view_state.window_instances.iter().find(|window| window.id == id)
                .map(|window| (session, window.window_kind_id.as_str()))
        });
        let (session, kind_id) = match (primary, hosted) {
            (Some(window), None) | (None, Some(window)) => window,
            _ => return None,
        };
        let kind = session.app.window_kinds.iter().find(|kind| kind.id == kind_id)?;
        Some((session, kind))
    }

    /// 🎹️ Resolves focused input through the committed dock; unscoped input uses the primary app.
    pub fn input_session<'a>(&self, docs: &'a DocumentState, focused: Option<&str>, plugins: &PluginState) -> Option<&'a ActiveSession> {
        match focused {
            Some(id) => self.mounted_window(docs, plugins, id).map(|(session, _)| session),
            None => docs.session.as_ref(),
        }
    }

    /// 📋️ The pane IDs that can publish window-local controls in either app.
    pub fn mounted_window_ids(&self, docs: &DocumentState, plugins: &PluginState) -> Vec<String> {
        let hosted = docs.spawned_session.iter().filter(|_| plugins.space_mode)
            .flat_map(|session| session.view_state.window_instances.iter().map(|window| window.id.clone()));
        self.dock.collect_window_ids().into_iter().chain(hosted)
            .filter(|id| self.mounted_window(docs, plugins, id).is_some()).collect()
    }

    /// 🪟️ The exact mounted window roster of one app instance.
    pub fn mounted_window_instances_for_owner(&self, docs: &DocumentState, plugins: &PluginState, owner: &ActiveSession) -> Vec<(String, String)> {
        self.mounted_window_ids(docs, plugins).into_iter().filter_map(|id| {
            let (session, kind) = self.mounted_window(docs, plugins, &id)?;
            (session.plugin_id == owner.plugin_id && session.instance_id == owner.instance_id && session.app.id == owner.app.id).then(|| (id, kind.id.clone()))
        }).collect()
    }

    /// 📬️ Resolves a window-addressed command from the same live topology as pane controls.
    pub fn command_window_session<'a>(&self, docs: &'a DocumentState, plugins: &PluginState, owner: &semio_framework::manifest::CommandOwnerAddress, id: &str) -> Option<&'a ActiveSession> {
        let (session, _) = self.mounted_window(docs, plugins, id)?;
        docs.command_session(owner, Some(session), plugins)
    }

    /// 🎹️ Resolves a command from the focused mount, or the unscoped primary context at startup.
    pub fn focused_command_session<'a>(&self, docs: &'a DocumentState, plugins: &PluginState, owner: &semio_framework::manifest::CommandOwnerAddress, focused: Option<&str>) -> Option<&'a ActiveSession> {
        match focused {
            Some(id) => {
                let (window, _) = self.mounted_window(docs, plugins, id)?;
                docs.command_session(owner, Some(window), plugins).or_else(|| docs.command_session(owner, None, plugins))
            }
            None => docs.command_session(owner, None, plugins),
        }
    }

    /// 🎯️ Resolves the mounted pane that owns a retained action binding.
    pub fn mounted_window_action_owner(&self, docs: &DocumentState, plugins: &PluginState, window_id: &str, controller_id: &str) -> Option<(String, u32)> {
        let (session, _) = self.mounted_window(docs, plugins, window_id)?;
        (session.app.controller_id == controller_id).then(|| (session.plugin_id.clone(), session.instance_id))
    }

    /// 🎯️ Admits an action only when the exact mounted pane owns its declaration.
    pub fn window_declares_action(&self, docs: &DocumentState, plugins: &PluginState, id: &str, action: &str) -> bool {
        self.mounted_window(docs, plugins, id).is_some_and(|(session, kind)| semio_framework::window_kind_actions(&session.app, kind).iter().any(|entry| entry.id == action))
    }

    /// 🧰️ A utility must be registered by the app and offered on this pane.
    pub fn utility_owner<'a>(&self, docs: &'a DocumentState, plugins: &PluginState, id: &str, utility_id: Option<&str>) -> Option<(&'a ActiveSession, &'a semio_framework::WindowKindDefinition)> {
        let (session, kind) = self.mounted_window(docs, plugins, id)?;
        if let Some(utility) = utility_id {
            if !kind.utilities.iter().any(|reference| reference.as_str() == utility)
                || !session.app.utilities.iter().any(|definition| definition.id == utility) {
                return None;
            }
        }
        Some((session, kind))
    }

    /// 🎯️ Applies each window's committed utility request once per revision; a window's first sight only records its revision.
    pub fn apply_requested_utilities(&self, windows: &mut WindowState, plugins: &PluginState, chrome: &mut ChromeState, docs: &mut DocumentState, owner: &ActiveSession, view: &semio_framework::ViewModel) -> UiDirtyScope {
        let mut due = Vec::new();
        for window in &view.window_instances {
            let window_id = &window.id;
            let Some((session, _)) = self.mounted_window(docs, plugins, window_id) else { continue };
            if session.plugin_id != owner.plugin_id || session.instance_id != owner.instance_id || session.app.id != owner.app.id { continue; }
            let request = windows.window_engagements.get(window_id).and_then(|engagement| engagement.requested_utility.as_ref());
            let revision = request.map_or(0, |request| request.revision);
            let seen = windows.utility_request_revisions.get(window_id).copied();
            if seen.is_none_or(|seen| revision > seen) {
                windows.utility_request_revisions.insert(window_id.clone(), revision);
            }
            if let (Some(seen), Some(request)) = (seen, request) {
                if revision > seen {
                    due.push((window_id.clone(), request.utility.clone()));
                }
            }
        }
        let mut scope = UiDirtyScope::None;
        for (window_id, utility) in due {
            let choice = (!utility.is_empty()).then_some(utility.as_str());
            let Some((_, kind)) = self.utility_owner(docs, plugins, &window_id, choice) else { continue };
            if windows.active_utility_for_window(&window_id) != choice {
                scope = scope.merged_with(DocumentState::activation_refresh_scope(owner, Some(kind.id.as_str())));
                windows.set_active_utility(&window_id, choice, chrome, docs);
            }
        }
        scope
    }

    /// 🎛️ Admit an action draft only for a mounted pane and a visible definition.
    pub fn accepts_action_draft(&self, docs: &DocumentState, plugins: &PluginState, id: &str, action_id: Option<&str>, arg_id: Option<&str>) -> bool {
        let Some((owner, kind)) = self.mounted_window(docs, plugins, id) else { return false };
        let Some(action_id) = action_id else { return true };
        semio_framework::resolve_window_actions(&owner.app, kind).into_iter().any(|action| {
            action.in_palette && action.id == action_id && arg_id.is_none_or(|id| action.args.iter().any(|arg| arg.id == id))
        })
    }

    /// 🎯️ Resolves only mounted menu owners. An explicit stale id never borrows the active pane.
    pub fn menu_window<'a>(&self, docs: &'a DocumentState, windows: &'a WindowState, plugins: &PluginState, source: Option<&'a str>) -> Option<(&'a str, &'a semio_framework::WindowKindDefinition)> {
        let focused = source.or(windows.active_window_id.as_deref());
        let session = self.input_session(docs, focused, plugins)?;
        let id = focused.or(session.view_state.window_id.as_deref())?;
        let (_, kind) = self.mounted_window(docs, plugins, id)?;
        Some((id, kind))
    }

    /// 🪟️ The window KIND one live instance renders, which is what `resolve_window_actions` scopes an
    /// Actions pane by — `puzzle3d-main-top` and `puzzle3d-main-perspective` are both `puzzle3d-main`.
    pub fn window_kind_of<'a>(&self, session: &'a ActiveSession, window_id: &str) -> Option<&'a semio_framework::WindowKindDefinition> {
        let kind_id = self.dock.window_kind_id(window_id)
            .or_else(|| session.view_state.window_instances.iter().find(|instance| instance.id == window_id).map(|instance| instance.window_kind_id.as_str()))
            .unwrap_or(window_id);
        session.app.window_kinds.iter().find(|kind| kind.id == kind_id)
    }

    /// 🧰️ Whether this window carries React's `actionPane` PROP — `windowActionPaneNode` answers
    /// `undefined` for a kind whose `resolveWindowActions(...).filter(inPalette)` is empty, "so the
    /// rail chip never renders" (`🛠️ShellHelpers/🟦️.tsx:4260`).
    pub fn window_has_action_pane(&self, window_id: &str, session: &ActiveSession) -> bool {
        let Some(kind) = self.window_kind_of(session, window_id) else { return false };
        session.app.scopes.window_catalogue || semio_framework::resolve_window_actions(&session.app, kind).into_iter().any(|action| action.in_palette)
    }
}

//#endregion 🎬️WindowActionsAndSearchPanes
impl ShellDockState {
    // #region utility-derivation
    /// 🪟️ Keeps the live instance address when several windows share a kind.
    pub fn derive_utility_nodes(&self, session: &ActiveSession, prefs: &PrefsState, windows: &WindowState) -> Vec<UtilityNode> {
        let Some(id) = windows.active_window_id.as_deref().or(session.view_state.window_id.as_deref()) else { return Vec::new() };
        self.derive_window_utility_nodes(session, id, prefs, windows)
    }

    /// 🧰️ Derives ONE window instance's utility bar from the app's declared utilities scoped to that
    /// window's kind, marking the host-owned active utility pressed (Architecture Decision 5) — React's
    /// `resolveUtilityNodes(session.app, kind, activeUtilityByWindowId[instance.id], instance.id, …)`
    /// (`🏛️ShellHost/🟦️.tsx:10249`), which is derived PER PANE, never once for the shell.
    pub fn derive_window_utility_nodes(&self, session: &ActiveSession, window_id: &str, prefs: &PrefsState, windows: &WindowState) -> Vec<UtilityNode> {
        let Some(mount) = windows.window_control_mounts.get(window_id) else { return Vec::new(); };
        if session.app.utilities.is_empty() {
            return Vec::new();
        }
        let Some(window_kind) = self.window_kind_of(session, window_id) else { return Vec::new() };
        let resolved = resolve_window_utilities(&session.app, window_kind);
        if resolved.is_empty() {
            return Vec::new();
        }
        let mut group_labels = std::collections::HashMap::new();
        for utility in &session.app.utilities {
            if let (Some(group), Some(label)) = (&utility.group, &utility.group_label) {
                group_labels.entry(group.as_str()).or_insert(label);
            }
        }
        let specs: Vec<semio_ui_declaration::utilities::DerivedUtilitySpec> = resolved
            .iter()
            .map(|utility| semio_ui_declaration::utilities::DerivedUtilitySpec {
                id: utility.id.clone(),
                label: utility.label.resolve(prefs.active_terminology(), prefs.active_locale()).to_string(),
                icon_id: utility.icon_id.clone(),
                group: utility.group.clone(),
                group_label: utility.group.as_deref()
                    .and_then(|group| group_labels.get(group).copied().or_else(|| session.app.utility_groups.get(group)))
                    .map(|label| label.resolve(prefs.active_terminology(), prefs.active_locale()).to_string()),
                category: utility.category,
            })
            .collect();
        let active = windows.active_utility_by_window.get(window_id).map(String::as_str);
        let mut nodes = semio_ui_declaration::utilities::derive_utility_nodes(&session.app.controller_id, window_id, &specs, active, windows.utility_generation(window_id));
        stamp_utility_mount(&mut nodes, mount);
        window_utility_bar_nodes(&nodes)
    }
}

//#endregion ActionPanelAndUtilities

