//! 📄️ `shell-docs` staging of `session-and-topology`: RENDERER-WP4 steps S0 and T1, the part of the former chunk that plan Appendix B and C (re-homed by the call graph) assign to this crate.
//!
//! Members of tier-1 crates are methods of their component struct with the lower components as parameters; use-case members stay `impl ShellState` and address the components as `self.<component>.<field>`; a private item that crossed a module boundary was widened to `pub(super)`.

use super::*;

fn owns_spawned_window<'a>(window_id: &str, space_mode: bool, windows: impl Iterator<Item = &'a str>) -> bool {
    space_mode && windows.into_iter().any(|id| id == window_id)
}

fn exclusive_window_owner(primary: bool, spawned: bool) -> Option<bool> {
    match (primary, spawned) { (true, false) => Some(false), (false, true) => Some(true), _ => None }
}

//#region ShellLifecycle
impl DocumentState {
    /// 🪟️ The concrete ID of the hosted pane whose body can be painted.
    pub fn hosted_window_id(&self) -> Option<&str> {
        let view = &self.spawned_session.as_ref()?.view_state;
        let id = view.window_id.as_deref()?;
        view.window_instances.iter().any(|window| window.id == id).then_some(id)
    }

    /// 🏠 Only the primary program contributes to the shell history projection.
    pub fn is_primary_session(&self, session: &ActiveSession) -> bool {
        self.session.as_ref().is_some_and(|owner| owner.plugin_id == session.plugin_id && owner.app.id == session.app.id && owner.instance_id == session.instance_id)
    }

    /// 🗨 Looks up a dialog only in the app instance that requested it.
    pub fn chrome_dialog_request(&self, dialog_id: &str, args: Option<DslValue>, prefs: &PrefsState, origin: semio_renderer_wgpu_shell_chrome_state::ChromeDialogOrigin) -> Option<ChromeDialogRequest> {
        let session = self.dialog_origin_session(&origin)?;
        if origin.window.as_ref().is_some_and(|window| !session.view_state.window_instances.iter().any(|entry| entry.id == window.id)) { return None; }
        let dialog = session.app.dialogs.iter().find(|dialog| dialog.id == dialog_id)?;
        let mut request = ChromeDialogRequest::from_definition(&session.app.controller_id, dialog, args, prefs.active_terminology(), prefs.active_locale());
        request.origin = Some(origin);
        Some(request)
    }

    /// 🪪 Captures a primary dialog origin for shell controls and tutorial restore.
    pub fn primary_dialog_origin(&self) -> Option<semio_renderer_wgpu_shell_chrome_state::ChromeDialogOrigin> {
        let session = self.session.as_ref()?;
        Some(Self::dialog_origin(session, None))
    }

    /// 🧭 Captures the program identity alongside the window's optional mount witness.
    pub fn dialog_origin(session: &ActiveSession, window: Option<semio_renderer_wgpu_shell_chrome_state::ChromeDialogWindowOrigin>) -> semio_renderer_wgpu_shell_chrome_state::ChromeDialogOrigin {
        semio_renderer_wgpu_shell_chrome_state::ChromeDialogOrigin { owner: (session.plugin_id.clone(), session.instance_id), app_id: session.app.id.clone(), window, kept_artifact: None }
    }

    /// 🎫 Resolves an origin only while its exact program session remains live.
    pub fn dialog_origin_session(&self, origin: &semio_renderer_wgpu_shell_chrome_state::ChromeDialogOrigin) -> Option<&ActiveSession> {
        self.activation_owner(|live| live.plugin_id == origin.owner.0 && live.instance_id == origin.owner.1 && live.app.id == origin.app_id)
    }

    /// 🎯 Projects the current selection of a dialog's owner.
    pub fn dialog_interaction_selection(&self, request: Option<&ChromeDialogRequest>) -> &HashMap<String, semio_framework::DomainSelection> {
        let owner = request.and_then(|request| match request.origin.as_ref() {
            Some(origin) => self.dialog_origin_session(origin),
            None => self.session.as_ref(),
        });
        self.interaction_selection_for(owner)
    }

    /// 🕒️ Who a `noteShellCommand` is addressed to: the LIVE session's app first, and only then the
    /// host program's own app — the same order `document_controller_id` resolves a document's action
    /// bindings in, and the one React uses (`noteShellCommand` closes over the mounted app).
    ///
    /// 🩸️ The command journal used to ask [`Self::host_controller_id`] alone. A play serve mounts NO
    /// host app (there is no space/studio around the plugin), so `host_config()` is `None`, the
    /// controller resolved to nothing and every window-cap and split-resize command returned before it
    /// dispatched: the dock's close, focus and resize journalled NOTHING while the panel toggles right
    /// beside them journalled fine, because those had always read the session (ticket
    /// 26/09/17/WGPU-RENDERER-REACT-PARITY, `📓️w9c-behaviour-parity-run-2.md` steps 15–17).
    pub fn shell_command_controller_id(&self, plugins: &PluginState) -> Option<String> {
        self.session.as_ref().map(|session| session.app.controller_id.clone()).or_else(|| plugins.host_controller_id())
    }

    /// 🎬️ The controller every retained document's own action bindings dispatch to: the live
    /// session's app, falling back to the host program's own app when no session is mounted (a
    /// framework panel painted before the guest opened).
    pub fn document_controller_id(&self, plugins: &PluginState) -> String {
        self.session.as_ref().map(|session| session.app.controller_id.clone()).or_else(|| plugins.host_controller_id()).unwrap_or_default()
    }

    /// 🪟️ The session whose exact retained document occupies this dock body.
    pub fn window_document_session(&self, window_id: &str, plugins: &PluginState) -> Option<&ActiveSession> {
        if let Some(spawned) = self.spawned_session.as_ref().filter(|session| owns_spawned_window(window_id, plugins.space_mode, session.view_state.window_instances.iter().map(|window| window.id.as_str()))) {
            if self.session.as_ref().is_some_and(|session| session.view_state.window_instances.iter().any(|window| window.id == window_id)) { return None; }
            return Some(spawned);
        }
        let dormant_hosted = plugins.space_mode && self.spawned_session.as_ref().is_some_and(|session| {
            session.view_state.window_instances.is_empty() && session.view_state.focused_window_id.as_deref() == Some(window_id)
        });
        if dormant_hosted { None } else { self.session.as_ref() }
    }

    /// 🎹 Routes shell input to the focused program. Retired guest addresses cannot select the host.
    pub fn input_session(&self, focused: Option<&str>, plugins: &PluginState) -> Option<&ActiveSession> {
        let Some(id) = focused else { return self.session.as_ref() };
        let session = self.window_document_session(id, plugins)?;
        if id.contains("::") && !session.view_state.window_instances.iter().any(|window| window.id == id) {
            return None;
        }
        Some(session)
    }

    /// 🪪️ Resolves an agent route only when exactly one live session claims the committed ID.
    pub fn agent_window_document_session(&self, window_id: &str, plugins: &PluginState, primary_owner: Option<&(String, u32, String)>) -> Option<&ActiveSession> {
        let primary = self.session.as_ref().filter(|session| primary_owner.is_some_and(|(plugin, instance, app)| plugin == &session.plugin_id && *instance == session.instance_id && app == &session.app.id));
        let spawned = self.spawned_session.as_ref().filter(|session| plugins.space_mode && session.view_state.window_instances.iter().any(|window| window.id == window_id));
        match exclusive_window_owner(primary.is_some(), spawned.is_some())? { false => primary, true => spawned }
    }

    /// 🎯️ The app instance addressed by a retained action's controller and surface.
    pub fn action_session(&self, action: &ActionDescriptor, plugins: &PluginState) -> Option<&ActiveSession> {
        let requested = action.args.as_ref().and_then(|args| args.get("windowId")).and_then(semio_framework_value::DslValue::as_str);
        let spawned = self.spawned_session.as_ref().filter(|_| plugins.space_mode);
        if spawned.is_some_and(|session| requested.is_some_and(|id| session.view_state.window_instances.iter().any(|window| window.id == id))) {
            return spawned.filter(|session| session.app.controller_id == action.controller_id);
        }
        if let Some(spawned) = spawned.filter(|session| session.app.controller_id == action.controller_id && self.session.as_ref().is_none_or(|host| host.app.controller_id != action.controller_id)) {
            return Some(spawned);
        }
        self.session.as_ref().filter(|session| session.app.controller_id == action.controller_id)
    }

    /// 🪪️ Resolves an explicitly owned callback only against that live app instance.
    pub fn action_session_for_owner(&self, action: &ActionDescriptor, plugins: &PluginState, owner: Option<(&str, u32)>) -> Option<&ActiveSession> {
        match owner {
            None => self.action_session(action, plugins),
            Some((plugin, instance)) => self.session.iter().chain(self.spawned_session.iter().filter(|_| plugins.space_mode)).find(|session| session.plugin_id == plugin && session.instance_id == instance && session.app.controller_id == action.controller_id),
        }
    }

    /// 📨️ Resolves a declared command owner and requires an exact mount for a window address.
    pub fn command_session<'a>(&'a self, owner: &semio_framework::manifest::CommandOwnerAddress, window_owner: Option<&'a ActiveSession>, plugins: &PluginState) -> Option<&'a ActiveSession> {
        use semio_framework::manifest::CommandOwnerAddress;
        let matches = |session: &&ActiveSession| match owner {
            CommandOwnerAddress::Os => false,
            CommandOwnerAddress::Plugin { plugin_id } => &session.plugin_id == plugin_id,
            CommandOwnerAddress::App { plugin_id, app_id } | CommandOwnerAddress::Mode { plugin_id, app_id, .. } => &session.plugin_id == plugin_id && &session.app.id == app_id,
        };
        if let Some(session) = window_owner {
            return Some(session).filter(matches);
        }
        self.session.as_ref().filter(matches)
            .or_else(|| self.spawned_session.as_ref().filter(|_| plugins.space_mode).filter(matches))
    }

    pub fn prepare_hot_reload(&mut self, plugins: Vec<ProgramBridgeEntry>, plugins_state: &mut PluginState, directory: &mut DirectoryState) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let retained_home = directory.directory_home.as_ref().map(|home| (home.plugin_id.clone(), home.instance_id));
            if let Some(mut home) = directory.directory_home.take() {
                if let Some((plugin_id, instance_id)) = home.take_destroy_authority() {
                    if let Some(program) = plugins_state.plugins.iter().find(|entry| entry.plugin_id == plugin_id) {
                        program.destroy_app(instance_id);
                    }
                }
            }
            if let Some(session) = self.replace_session(None) {
                if retained_home.as_ref().is_none_or(|(plugin_id, instance_id)| plugin_id != &session.plugin_id || *instance_id != session.instance_id) {
                    if let Some(program) = plugins_state.plugins.iter().find(|entry| entry.plugin_id == session.plugin_id) {
                        program.destroy_app(session.instance_id);
                    }
                }
            }
        }
        #[cfg(target_arch = "wasm32")]
        if let Some(session) = self.replace_session(None) {
            if let Some(program) = plugins_state.plugins.iter().find(|entry| entry.plugin_id == session.plugin_id) {
                program.destroy_app(session.instance_id);
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            plugins_state.retained_plugin_groups = plugins.iter().filter(|entry| plugins_state.plugin_modules_root.as_deref().is_some_and(|root| entry.wasm_artifact_path().and_then(|path| path.parent()).and_then(|dir| dir.parent()) == Some(root))).map(|entry| (entry.plugin_id.clone(), semio_renderer_wgpu_shell_plugins::PluginGroupMetadata::from_manifest(&entry.manifest))).collect();
        }
        plugins_state.plugins = plugins;
    }

    /// 📚️ The examples the OPEN surface offers, resolved by DIALECT through the one shared predicate
    /// (`manifest::examples_for_app`, twin of React's `examplesForApp`) rather than by plugin id: an
    /// example is a document of the artifact's subset, so a plugin that publishes several dialects
    /// must never offer another artifact's fixtures here (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
    pub fn session_example_rows(&self, plugins: &PluginState, prefs: &PrefsState) -> Vec<ShellExampleRow> {
        let Some(session) = &self.session else {
            return Vec::new();
        };
        let Some(plugin) = plugins.plugins.iter().find(|entry| entry.plugin_id == session.plugin_id) else {
            return Vec::new();
        };
        shell_overlay_example_rows(shell_example_rows(&plugin.manifest.examples, &session.app, plugins.active_example_id.as_deref(), prefs.active_terminology(), prefs.active_locale()), &self.app_labels_overlay)
    }

    /// 🏷️ Takes one published `labels` section value as the overlay, the way React's refresh dispatches `SET_APP_LABELS_OVERLAY` after `normalizeAppLabelsOverlay`: absent or malformed is the empty overlay. `true` when the overlay changed, so the caller owes a chrome refresh.
    pub fn set_app_labels_overlay_section(&mut self, section_json: Option<&str>) -> bool {
        let next = section_json.and_then(|json| serde_json::from_str(json).ok()).unwrap_or_default();
        std::mem::replace(&mut self.app_labels_overlay, next) != self.app_labels_overlay
    }

    /// 🎯 Resolve a single live activation owner, including a guest that shares its host's controller.
    pub fn activation_owner(&self, owns: impl Fn(&ActiveSession) -> bool) -> Option<&ActiveSession> {
        let mut matches = self.session.iter().chain(self.spawned_session.iter()).filter(|session| owns(session));
        let owner = matches.next()?;
        matches.next().is_none().then_some(owner)
    }

    pub(crate) fn session_owner_key(session: &ActiveSession) -> (String, String, u32) {
        (session.plugin_id.clone(), session.app.id.clone(), session.instance_id)
    }

    /// 🎯 Reads the accepted selection from one app instance's projection.
    pub fn interaction_selection_for(&self, owner: Option<&ActiveSession>) -> &HashMap<String, semio_framework::DomainSelection> {
        static EMPTY: std::sync::LazyLock<HashMap<String, semio_framework::DomainSelection>> = std::sync::LazyLock::new(HashMap::new);
        owner.and_then(|owner| self.interaction_selections.iter().find_map(|((plugin, app, instance), selection)| {
            (plugin == &owner.plugin_id && app == &owner.app.id && *instance == owner.instance_id).then_some(selection)
        })).unwrap_or(&EMPTY)
    }

    /// 🧭 Restores the selection of the primary app that owns the tutorial snapshot.
    pub fn restore_primary_interaction_selection(&mut self, selection: HashMap<String, semio_framework::DomainSelection>) {
        if let Some(owner) = self.session.as_ref() {
            let key = Self::session_owner_key(owner);
            if selection.is_empty() { self.interaction_selections.remove(&key); }
            else { self.interaction_selections.insert(key, selection); }
        }
    }

    /// 🎬 Accepts interaction output only from the addressed app instance while it is live.
    pub fn observe_interaction_output(&mut self, source: &ActiveSession, output: &DslValue) {
        let Some(view) = output.get("interactionView") else { return };
        let view = semio_renderer_wgpu_shell_prefs::dsl_value_as_json(view);
        let selection = view.get("selection").and_then(|value| serde_json::from_value::<HashMap<String, semio_framework::DomainSelection>>(value.clone()).ok());
        let Some(selection) = selection.or_else(|| (view.get("selectionCleared").and_then(serde_json::Value::as_bool) == Some(true)).then(HashMap::new)) else { return };
        let owner = self.activation_owner(|live| live.plugin_id == source.plugin_id && live.app.id == source.app.id && live.instance_id == source.instance_id);
        let Some(key) = owner.map(Self::session_owner_key) else { return };
        if selection.is_empty() { self.interaction_selections.remove(&key); }
        else { self.interaction_selections.insert(key, selection); }
    }

    /// 🔢️ Reads the generation of an app instance's tool register.
    pub fn tool_generation(&self, session: &ActiveSession) -> u64 {
        self.tool_generations.get(&Self::session_owner_key(session)).copied().unwrap_or_default()
    }

    /// 🎚️ Builds a compare-and-set press for a shell-owned tool control.
    pub fn tool_press(&self, session: &ActiveSession, tool_id: &str) -> ActionDescriptor {
        ActionDescriptor {
            controller_id: session.app.controller_id.clone(),
            action: semio_framework::SET_ACTIVE_TOOL_ACTION_ID.into(),
            args: semio_renderer_wgpu_host_base::action_args_json!({ "toolId": tool_id, "expectedGeneration": self.tool_generation(session) }),
        }
    }

    /// 🛠️ Writes the active tool on the addressed app instance.
    pub fn write_active_tool(&mut self, owns: impl Fn(&ActiveSession) -> bool, tool_id: Option<&str>) -> Option<UiDirtyScope> {
        let owner = self.activation_owner(owns)?;
        if owner.view_state.active_tool_id.as_deref() == tool_id || tool_id.is_some_and(|id| !owner.app.tools.iter().any(|tool| tool.id == id)) {
            return None;
        }
        let key = Self::session_owner_key(owner);
        let primary = self.session.as_ref().is_some_and(|session| std::ptr::eq(session, owner));
        let session = if primary { self.session.as_mut()? } else { self.spawned_session.as_mut()? };
        let generation = self.tool_generations.entry(key).or_default();
        *generation = generation.checked_add(1).expect("tool generation exhausted");
        session.view_state.active_tool_id = tool_id.map(str::to_owned);
        Some(Self::activation_refresh_scope(session, None))
    }

    /// 🪟️ Refreshes the bodies and chrome that read a changed activation: the engagement line of a window may offer itself only under one tool, exactly as its measures do.
    pub fn activation_refresh_scope(session: &ActiveSession, window_kind_id: Option<&str>) -> UiDirtyScope {
        UiDirtyScope::Partial {
            window_bodies: session.app.window_kinds.iter().filter(|kind| window_kind_id.is_none_or(|id| kind.id == id)).map(|kind| kind.body_key.clone()).collect(),
            panel_bodies: semio_renderer_wgpu_shell_plugins::flatten_panel_tab_leaves(&session.app.panel_tabs)
                .into_iter()
                .filter(|tab| tab.id() == semio_ui_declaration::layout::FRAMEWORK_PANEL_TAB_TOOL_RUN_ID)
                .filter_map(|tab| tab.body_key.clone())
                .collect(),
            utilities: true,
            tools: true,
            engagements: true,
            measures: true,
            labels: false,
        }
    }

    /// 🧰️ The scope a host-effect pass owes ON TOP of what its dispatch declared — the Rust twin of
    /// `🛠️ShellHelpers/🟦️.tsx`'s `hostEffectRefreshScopeV1`, and unioned with the guest's own scope,
    /// never substituted for it.
    ///
    /// `SetPanel`/`LoadDocument` name no body of their own and the panel payload feeds every section,
    /// so the only honest answer for those is the widest one. `SetActiveUtility`/`SetActiveTool`
    /// rewrite a render input the guest reads back, so they earn every window body plus the
    /// host-derived sections — the defect measured on the puzzle 3d editor, where an armed utility's
    /// `UiDirtyScope::None` meant the armed body was never fetched at all
    /// (ticket 26/09/02/PUZZLE-3D-END-TO-END wave B37).
    pub fn host_effect_earned_scope(&self, effects: &[semio_framework::kernel::Effect]) -> UiDirtyScope {
        use semio_framework::kernel::Effect;
        if effects.iter().any(|effect| matches!(effect, Effect::LoadDocument { .. } | Effect::LoadOperationDocument { .. })) {
            return UiDirtyScope::Full;
        }
        if !effects.iter().any(|effect| matches!(effect, Effect::SetActiveUtility { .. } | Effect::SetActiveTool { .. })) {
            return UiDirtyScope::None;
        }
        let Some(session) = self.session.as_ref() else { return UiDirtyScope::Full };
        Self::activation_refresh_scope(session, None)
    }
}

//#endregion ShellLifecycle

#[cfg(test)]
mod agent_window_owner_tests {
    use super::exclusive_window_owner;

    #[test]
    fn resolves_only_one_live_session_claim() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let id = case["windowId"].as_str().unwrap();
            let claims = |key: &str| case[key].as_array().unwrap().iter().any(|value| value.as_str() == Some(id));
            let actual = exclusive_window_owner(claims("primary"), claims("spawned") && case["spaceMode"].as_bool().unwrap()).map(|spawned| if spawned { "spawned" } else { "primary" });
            assert_eq!(actual, case["owner"].as_str(), "{}", case["id"]);
        }
    }
}

