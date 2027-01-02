//! 🚶️ `shell-session` staging of `session-and-topology`: RENDERER-WP4 steps S0 and T1, the part of the former chunk that plan Appendix B and C (re-homed by the call graph) assign to this crate.
//!
//! Members of tier-1 crates are methods of their component struct with the lower components as parameters; use-case members stay `impl ShellState` and address the components as `self.<component>.<field>`; a private item that crossed a module boundary was widened to `pub(super)`.

use super::*;
#[cfg(not(target_arch = "wasm32"))]
use semio_renderer_wgpu_shell_surfaces::{NativeLinkedActor, NativeLinkedReadSource};

/// ⏳️ How long the shell waits for a revealed find panel to present its query field.

//#region ShellLifecycle
impl<'ctx> SessionCtx<'ctx> {
    #[cfg(not(target_arch = "wasm32"))]
    fn linked_actor_is_current(&self, actor: &NativeLinkedActor) -> bool {
        self.docs.activation_owner(|session| session.plugin_id == actor.program.plugin_id &&
            session.instance_id == actor.instance && session.app.id == actor.app_id).is_some() &&
            self.plugins.plugins.iter().any(|entry| entry.same_native_identity(&actor.program) &&
                entry.owns_native_app_instance(actor.instance))
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn linked_source_is_current(&self, owner: &(String, u32), source: &NativeLinkedReadSource) -> bool {
        match source {
            NativeLinkedReadSource::Blob(expected) => self.sync.sync_channel.as_ref()
                .and_then(|channel| channel.native_catalog_document_for(owner)).as_ref() == Some(expected),
            NativeLinkedReadSource::Mounted { actor, is_live, .. } => is_live() && self.linked_actor_is_current(actor),
            NativeLinkedReadSource::Kept { file, observed_actors, runtime } => {
                let mut rows = self.history.local_files.iter().filter(|row| row.document_id == file.document_id);
                if !rows.next().is_some_and(|row| file.matches_row(&row.document_id, &row.schema, &row.name, &row.target, &row.plugin_id, &row.app_id, row.admitted_at_ms))
                    || rows.next().is_some() { return false; }
                let current_actors = self.docs.session.iter().chain(self.docs.spawned_session.iter())
                    .filter(|session| session.app.dialect == file.artifact.dialect).count();
                if current_actors != observed_actors.len() || !observed_actors.iter().all(|actor| self.linked_actor_is_current(actor)) {
                    return false;
                }
                let Some(runtime) = runtime else {
                    return self.plugins.native_program_for_linked_reader(&file.plugin_id).is_ok_and(|program| file.matches_program(&program));
                };
                if semio_renderer_wgpu_host_base::native_generation_channel::enabled()
                    || self.plugins.plugin_modules_root.as_ref() != Some(&runtime.modules_root)
                    || self.plugins.plugin_filter != runtime.plugin_filter
                    || self.plugins.suppressed_native_plugins.contains(&file.plugin_id) { return false; }
                let mut residents = self.plugins.plugins.iter().filter(|program| program.plugin_id == file.plugin_id);
                residents.next().is_none_or(|program| file.matches_runtime_descriptor(program)) && residents.next().is_none()
            }
        }
    }

    pub fn poll_shell_io(&mut self) -> bool {
        const MAX_COMPLETIONS_PER_FRAME: usize = 8;
        let mut changed = false;
        #[cfg(not(target_arch = "wasm32"))]
        {
            let channel = self.sync.sync_channel.as_ref();
            changed |= self.opening.observe_native_catalog_reads(|owner| channel?.native_catalog_document_for(owner));
        }
        for _ in 0..MAX_COMPLETIONS_PER_FRAME {
            let (answer, task_id) = (self.settle.take_shell_io_answer(), None);
            #[cfg(not(target_arch = "wasm32"))]
            let (answer, task_id) = if answer.is_none() {
                let channel = self.sync.sync_channel.as_ref();
                if let Some((id, picked)) = self.opening.take_native_catalog_read(|owner| channel?.native_catalog_document_for(owner)) {
                    changed = true;
                    let Some(picked) = picked else { continue };
                    (Some(ShellIoCompletion::Import(picked)), Some(id))
                } else { (answer, task_id) }
            } else { (answer, task_id) };
            match answer {
                Some(ShellIoCompletion::Actions(actions)) => {
                    changed |= !actions.is_empty();
                    self.settle.deferred_actions.extend(actions);
                }
                Some(ShellIoCompletion::Import(picked)) => {
                    let sequence = self.opening.pick_schedule.has_owner(&picked.owner).then(|| picked.args.as_ref().and_then(|args| args.get(semio_framework::kernel::IMPORT_ARGUMENT_PICK_SEQUENCE)).and_then(semio_framework::DslValue::as_str).map(str::to_string)).flatten();
                    if sequence.as_deref().is_some_and(|sequence| !self.opening.pick_schedule.accepts(&picked.owner, sequence)) { continue; }
                    if let Some(sequence) = sequence.as_deref().filter(|_| picked.opened.is_empty() || picked.refusal.is_some()) {
                        if self.opening.pick_schedule.retire(&picked.owner, sequence) {
                            let abort = ActionDescriptor { controller_id: picked.controller_id.clone(), action: "importAbort".into(), args: Some(semio_renderer_wgpu_shell_doc_open::pick_sequence_args(None, sequence)) };
                            self.settle.deferred_actions.push_owned(abort, picked.owner.clone());
                        }
                    }
                    let action = ActionDescriptor { controller_id: picked.controller_id.clone(), action: picked.import_action.clone(), args: None };
                    let owner = Some((picked.owner.0.as_str(), picked.owner.1));
                    if self.docs.action_session_for_owner(&action, self.plugins, owner).is_some() {
                        changed |= self.opening.begin_import_transfer(picked, task_id, &mut self.chrome, self.prefs.active_locale());
                    }
                }
                #[cfg(target_arch = "wasm32")]
                Some(ShellIoCompletion::PickSelection(selection)) => { self.opening.pending_pick_selections.push(selection); changed = true; }
                Some(ShellIoCompletion::MediaFrames { owner, controller_id, frames }) => changed |= self.opening.begin_media_frames_transfer(controller_id, frames, owner),
                #[cfg(not(target_arch = "wasm32"))]
                Some(ShellIoCompletion::LinkedArtifactRead { requester, requester_live, owner, capture, controller_id, request, answer }) => {
                    if !self.plugins.plugins.iter().any(|entry| entry.same_native_identity(&requester) && entry.owns_native_app_instance(owner.1)) {
                        continue;
                    }
                    let mounted = requester_live() && self.docs.activation_owner(|session| {
                        session.plugin_id == owner.0 && session.instance_id == owner.1 && session.app.controller_id == controller_id
                    }).is_some();
                    let current = self.docs.session.as_ref().map(|session| (session.plugin_id.clone(), session.instance_id));
                    let (answer, source) = match answer {
                        Ok((bytes, source)) if mounted && capture == current && self.linked_source_is_current(&owner, &source) => (Ok(bytes), Some(source)),
                        Err(reason) if mounted && capture == current => (Err(reason), None),
                        _ => (Err("link-read.cancelled"), None),
                    };
                    self.settle.submit_shell_io_future(async move {
                        let target_current = match source.as_ref() {
                            Some(NativeLinkedReadSource::Mounted { actor, document, revision, is_live }) if is_live() => {
                                actor.program.read_app_document_identity(actor.instance).await.is_ok_and(|identity|
                                    identity.parent_document_id.as_deref() == Some(document.as_str()) && identity.base_revision == *revision && is_live())
                            }
                            Some(NativeLinkedReadSource::Mounted { .. }) => false,
                            _ => true,
                        };
                        let (answer, source) = if target_current && requester_live() { (answer, source) }
                            else { (Err("link-read.cancelled"), None) };
                        let answer = requester.complete_linked_artifact_request(owner.1, request, answer).await;
                        ShellIoCompletion::LinkedArtifact { requester_live, owner, capture, controller_id, source, answer }
                    });
                }
                #[cfg(not(target_arch = "wasm32"))]
                Some(ShellIoCompletion::LinkedArtifact { requester_live, owner, capture, controller_id, source, answer }) => {
                    if !requester_live() || self.docs.activation_owner(|session| session.plugin_id == owner.0 && session.instance_id == owner.1 && session.app.controller_id == controller_id).is_none() {
                        continue;
                    }
                    if !self.plugins.plugins.iter().any(|entry| entry.plugin_id == owner.0 && entry.owns_native_app_instance(owner.1)) {
                        continue;
                    }
                    if capture != self.docs.session.as_ref().map(|session| (session.plugin_id.clone(), session.instance_id)) {
                        continue;
                    }
                    if source.as_ref().is_some_and(|source| !self.linked_source_is_current(&owner, source)) {
                        continue;
                    }
                    match answer {
                        Ok(invocation) => {
                            let effects = invocation.requested_effects;
                            self.settle.owe_refresh(invocation.ui_scope.merged_with(self.docs.host_effect_earned_scope(&effects)));
                            if !effects.is_empty() {
                                self.settle.held_host_effects.push_back(DeferredHostEffects {
                                    operation: None, command_receipt: None, backbone_binding: None, backbone_retry: None,
                                    session: capture, action_owner: Some(owner), dialog_origin: None,
                                    controller_id, effects: effects.into_iter(), cause: None,
                                });
                            }
                            changed = true;
                        }
                        Err(error) => debug_log(&format!("[TRACE] native linked artifact completion refused: {error}")),
                    }
                }
                Some(ShellIoCompletion::Program(Err(refusal))) => {
                    self.prefs.note_refused_open(refusal, &mut self.chrome);
                    changed = true;
                }
                Some(ShellIoCompletion::Program(Ok(())) | ShellIoCompletion::Finished) => {}
                None => break,
            }
        }
        changed
    }

    //#region 🏠️🧳️PluginHostConfig

    //#endregion 🏠️🧳️PluginHostConfig

    pub fn default_host_panel_state(&self) -> Result<SpacePanelState, String> {
        let active_panel_tab = self.plugins.host_catalogue_tab_id().ok_or_else(|| "host-panel.missing-configured-leaf".to_string())?;
        let state = SpacePanelState { active_panel_tab, spawned_apps: vec![], active_spawned_id: None };
        validate_panel_state(&state)?;
        Ok(state)
    }

    /// 🧯️ A retained document whose per-frame cursor reached its TERMINAL fault phase must release the
    /// chrome step, not hold it. `render_ui_document_step` answers `false` for "not complete", and the
    /// chrome walk used to read that as "come back next opportunity" — which for a terminal fault is
    /// never, so one unreadable body wedged the whole frame transaction and the shell presented
    /// nothing at all (ticket 26/09/09/PROCEDURAL-3D-END-TO-END, `📓️wgpu-blank-paint-2026-09-12.md`).
    /// The surface's own fault card is the right consequence; a black canvas is not.
    pub fn record_document_paint_fault(&mut self, surface_id: &str) {
        if self.plugins.surface_faults.iter().any(|fault| fault.surface_id == surface_id) {
            return;
        }
        let body_key = self.dock.document_body_key(surface_id, &self.docs).unwrap_or_else(|| surface_id.to_string());
        self.prefs.record_surface_fault(surface_id, &body_key, "retained document ingress reached its terminal fault".into(), &mut self.chrome, &mut self.plugins);
    }

    /// 🪟️ One retained body finished a paint: its paint fault (if any) clears, and its windowed tree containers are measured and
    /// reported ([`Self::observe_tree_windows`]).
    pub fn note_retained_body_painted(&mut self, surface_id: &str) {
        if self.plugins.surface_faults.iter().any(|fault| fault.surface_id == surface_id) {
            self.plugins.surface_faults.retain(|fault| fault.surface_id != surface_id);
            self.chrome.error = self.prefs.fault_status(&self.plugins);
        }
        let owner = self.dock.mounted_window(self.docs, self.plugins, surface_id).map(|(owner, _)| owner);
        let selection = self.docs.interaction_selection_for(owner);
        self.dock.observe_table_selection(surface_id, self.docs, self.plugins, selection);
        self.dock.observe_tree_windows(surface_id, self.docs, self.plugins);
    }

    /// 🎭️ Applies the boot-requested mode (`?mode=`) to the session the boot just opened: the mode
    /// becomes active AND its authored layout becomes the dock's, exactly as
    /// `handle_control_command`'s `playground.navbar.modes.*` arm does for a click. A mode the open
    /// app does not declare is ignored — a url is not a place to hard-fail a shell, the same rule
    /// `ChromeRole::from_boot_env` follows for `?role=`.
    pub fn apply_boot_mode(&mut self) {
        let Some(mode_id) = semio_renderer_wgpu_host_base::boot_app_mode() else { return };
        let Some(session) = self.docs.session.as_mut() else { return };
        if !session.app.modes.iter().any(|mode| mode.id == mode_id) {
            debug_log(&format!("[TRACE] wgpu-shell boot mode {mode_id:?} is not declared by app {} — keeping {}", session.app.id, session.app.default_mode_id));
            return;
        }
        session.view_state.active_mode_id = Some(mode_id.clone());
        let layout = semio_framework::resolve_layout_for_mode(&session.app, &mode_id);
        if let Some(layout) = layout {
            self.dock.layout_override = Some(layout);
            self.sync_dock();
            self.windows.active_window_id = self.dock.dock.active_window_id.clone();
        }
    }

    /// 🔎️ Runs an app's declared find: its panel tab is revealed and its query field takes the keyboard as soon as a
    /// presented frame shows it. `false` for a tab the app does not declare.
    pub fn open_app_find(&mut self, find: &semio_framework::manifest::shortcuts::AppFind) -> bool {
        let semio_framework::manifest::shortcuts::AppFind::Panel { panel_tab_id, field_key } = find else { return false };
        let Some(session) = self.dock.input_session(self.docs, self.windows.active_window_id.as_deref(), &self.plugins) else { return false };
        let Some(group) = flatten_panel_tab_leaves(&session.app.panel_tabs).into_iter().find(|tab| tab.id() == *panel_tab_id).map(|tab| tab.group) else { return false };
        let owner = (session.plugin_id.clone(), session.instance_id);
        let app_id = session.app.id.clone();
        let generation = self.docs.app_document_identities.generation(&owner);
        let anchor = self.dock.reveal_dock_tab(panel_tab_id).unwrap_or_else(|| {
            let anchor = PanelAnchor::from_group(group);
            let state = self.dock.anchor_state_mut(anchor);
            state.path = vec![panel_tab_id.clone()];
            state.visible = true;
            anchor
        });
        self.sync_session_chrome();
        self.input.pending_panel_find_focus = Some(semio_renderer_wgpu_shell_input::PendingPanelFindFocus {
            plugin_id: owner.0, app_id, instance_id: owner.1, document_generation: generation,
            tab_id: panel_tab_id.clone(), anchor: anchor.as_str().to_owned(), field_key: field_key.clone(),
            deadline: chrome_now_ms() + semio_renderer_wgpu_shell_input::APP_FIND_FOCUS_SETTLE_MS,
        });
        self.settle.owe_settle();
        true
    }

    /// 🧭️ The dock's tab sources are the session's own panel tabs, so every chrome sync rebuilds it.
    /// The persisted override layer is keyed by app id, so a NEW app additionally reloads that app's
    /// layer — reloading on every sync would clobber the reveal `apply_host_panel_selection` just made.
    pub fn sync_session_chrome(&mut self) {
        let Some(session) = &self.docs.session else {
            return;
        };
        let examples: Vec<String> = self.plugins
            .plugins
            .iter()
            .find(|entry| entry.plugin_id == session.plugin_id)
            .map(|entry| shell_offered_examples(&entry.manifest.examples, &session.app).into_iter().map(|example| example.id.clone()).collect())
            .unwrap_or_default();
        let resolved = resolve_boot_example_id(self.plugins.active_example_id.as_deref().unwrap_or(""), &examples, semio_renderer_wgpu_host_base::boot_app_example().as_deref());
        self.plugins.active_example_id = (!resolved.is_empty()).then_some(resolved);
        let app_id = self.docs.dock_store_app_id();
        if self.dock.dock_loaded_app_id != app_id {
            self.dock.dock_loaded_app_id = app_id;
            self.load_persisted_dock();
        } else {
            self.sync_dock_tabs();
        }
    }

    /// 🧭️ Where the tab lives NOW wins over its declared group — a tab dragged to another anchor
    /// must open where the user put it, which is exactly why `reveal_dock_tab` locates it in the live
    /// dock first and only falls back on `PanelGroup::anchor()` when the dock has no node for it yet.
    pub fn apply_host_panel_selection(&mut self, action: &ActionDescriptor) -> Option<Result<(), String>> {
        if self.plugins.host_config().is_none() || action.action != "setActivePanelTab" {
            return None;
        }
        let target_app = self.docs.session.as_ref().filter(|session| session.app.controller_id == action.controller_id).map(|session| &session.app).or_else(|| self.plugins.host_app().filter(|app| app.controller_id == action.controller_id));
        let Some(target_app) = target_app else {
            return None;
        };
        let tab_id = match action.args.as_ref().and_then(|args| args.get("tabId")).and_then(semio_framework_value::DslValue::as_str) {
            Some(tab_id) if panel_identifier(tab_id) => tab_id.to_string(),
            _ => return Some(Err("host-panel.invalid-tab-id".into())),
        };
        let Some(group) = flatten_panel_tab_leaves(&target_app.panel_tabs).into_iter().find(|tab| tab.id() == tab_id).map(|tab| tab.group) else {
            return Some(Err("host-panel.tab-is-not-configured-leaf".into()));
        };
        let Some(current) = self.docs.session.as_ref() else {
            return Some(Err("host-panel.session-missing".into()));
        };
        let mut panel = match panel_state_from_view(&current.view_state) {
            Ok(Some(panel)) => panel,
            Ok(None) => match self.default_host_panel_state() {
                Ok(panel) => panel,
                Err(error) => return Some(Err(error)),
            },
            Err(error) => return Some(Err(error)),
        };
        panel.active_panel_tab = tab_id.clone();
        let panel_json = match panel_json(&panel) {
            Ok(panel_json) => panel_json,
            Err(error) => return Some(Err(error)),
        };
        let current_identity = (current.plugin_id.clone(), current.instance_id);
        if let Some(session) = self.docs.session.as_mut() {
            session.view_state.panel_json = Some(panel_json.clone());
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(home) = self.directory.directory_home.as_mut().filter(|home| home.is_instance(&current_identity.0, current_identity.1)) {
            home.view_state.panel_json = Some(panel_json);
        }
        if self.dock.reveal_dock_tab(&tab_id).is_none() {
            let anchor = PanelAnchor::from_group(group);
            let state = self.dock.anchor_state_mut(anchor);
            state.path = vec![tab_id];
            state.visible = true;
        }
        self.sync_session_chrome();
        Some(Ok(()))
    }

    /// 🗄️ Reconciles the visible command draft with focus and the mounted app roster.
    pub fn sync_command_drafts(&mut self) {
        use semio_renderer_wgpu_shell_commands::CommandDraftOwner;
        let mut live: Vec<_> = self.docs.session.iter().map(CommandDraftOwner::from).collect();
        if self.plugins.space_mode {
            let panel = self.docs.session.as_ref().and_then(|session| panel_state_from_view(&session.view_state).ok().flatten());
            if let Some(panel) = panel {
                live.extend(panel.spawned_apps.into_iter().map(|app| CommandDraftOwner {
                    plugin_id: app.plugin_id, app_id: app.app_id, instance_id: app.instance_id,
                }));
            } else {
                live.extend(self.docs.spawned_session.iter().map(CommandDraftOwner::from));
            }
        }
        let owner = self.dock.input_session(self.docs, self.windows.active_window_id.as_deref(), self.plugins)
            .map(CommandDraftOwner::from).filter(|owner| live.contains(owner));
        self.commands.parked_command_drafts.reconcile(owner, &live, &mut self.commands.expanded_command_id, &mut self.commands.staged_command_args);
    }

    pub fn sync_dock(&mut self) {
        let owner_changed = match (&self.docs.session, &self.dock.dock_instance_owner) {
            (Some(session), Some((plugin, instance, app))) => plugin != &session.plugin_id || *instance != session.instance_id || app != &session.app.id,
            (None, None) => false,
            _ => true,
        };
        if let Some(session) = &self.docs.session {
            let owner=(session.plugin_id.clone(),session.instance_id,session.app.id.clone());
            let incoming_layout = self.dock.layout_override.as_ref().or(session.app.default_layout.as_ref());
            let roster = session_window_instances(session, &self.dock.dock).into_iter().map(|instance| instance.id).collect::<Vec<_>>();
            let source_changed = owner_changed || self.dock.dock_input_identity.as_ref().is_none_or(|input| input.source.as_ref() != incoming_layout);
            let mode_layout = incoming_layout.map(dock_mode_layout_identity);
            let input_changed = owner_changed || self.dock.dock_input_identity.as_ref().is_none_or(|input| input.mode_layout != mode_layout || input.roster != roster);
            let before = self.dock.dock.collect_window_ids();
            let previous_kinds = (source_changed || input_changed).then(|| self.dock.dock.window_instances());
            let rebuilt = source_changed || (incoming_layout.is_none() && input_changed);
            if source_changed || input_changed { self.docs.revoke_native_window_scopes_for(session); }
            if rebuilt {
                for id in &before { self.chrome.chrome_build.agent.retire_window_reads(id); }
                let maximized = self.dock.dock.maximized_stack.clone();
                if let Some(layout) = &self.dock.layout_override {
                    self.dock.dock.apply_layout_diff(layout);
                    if self.dock.dock.active_window_id.is_none() {
                        self.dock.dock.active_window_id = self.windows.active_window_id.clone().or_else(|| session.view_state.active_window_kind_id.clone());
                    }
                } else {
                    let mobile = self.dock.dock.mobile;
                    self.dock.dock = DockState::from_app(&session.app, self.windows.active_window_id.as_deref());
                    self.dock.dock.mobile = mobile;
                }
                if !input_changed {
                    self.dock.dock.maximized_stack = maximized;
                }
            }
            if source_changed || input_changed {
                self.dock.dock.reconcile_app_windows(&session.app);
            }
            let committed = self.dock.dock.collect_window_ids();
            semio_renderer_wgpu_shell_dock::reconcile_agent_window_owners(&mut self.dock.agent_window_owners, &before, &committed, &owner, owner_changed || rebuilt);
            if input_changed {
                self.dock.dock.maximized_stack = None;
            }
            let roster = session_window_instances(session, &self.dock.dock).into_iter().map(|instance| instance.id).collect();
            self.dock.dock_input_identity = Some(DockInputIdentity { source: incoming_layout.cloned(), mode_layout, roster });
            let focused = self.windows.active_window_id.as_deref();
            let hosted_focused = !owner_changed && self.plugins.space_mode && self.docs.spawned_session.as_ref().is_some_and(|hosted| {
                focused.is_some_and(|id| hosted.view_state.window_instances.is_empty() && hosted.view_state.focused_window_id.as_deref() == Some(id)
                    || self.dock.input_session(self.docs, Some(id), self.plugins).is_some_and(|owner| !self.docs.is_primary_session(owner)))
            });
            if !hosted_focused {
                if let Some(seed) = dock_seed_active_window_id_v1(&mode_layout_stacks_v1(&self.dock.dock.root), self.windows.active_window_id.as_deref()) {
                    self.windows.active_window_id = Some(seed);
                }
                if let Some(id) = &self.windows.active_window_id {
                    self.dock.sync_window_focus(id);
                }
            }
            let live = committed;
            let replaced = owner_changed && self.dock.dock_instance_owner.is_some();
            if owner_changed {
                self.windows.world_projection_template.clear();
            }
            let retired_projection_documents: Vec<String> = self.docs
                .window_projection_documents
                .keys()
                .filter(|window_id| owner_changed || !live.contains(*window_id))
                .cloned()
                .collect();
            for window_id in retired_projection_documents {
                let previous = self.docs.window_projection_documents.remove(&window_id);
                if let Err(error) = self.docs.retire_one_surface_document(previous) {
                    self.chrome.error = Some(error);
                }
            }
            self.windows.world_projection_template.retain(|window_id, _| live.contains(window_id));
            self.dock.dock_instance_owner = Some(owner);
            if let Some(previous_kinds) = previous_kinds {
                for (id, kind) in previous_kinds {
                    if replaced || self.dock.dock.window_kind_id(&id) != Some(kind.as_str()) {
                        self.retire_window_controls(&id);
                    }
                }
            }
            for window_id in live {
                self.windows.window_control_mounts.admit(&window_id);
                if let Some(session) = self.docs.session.as_ref() {
                    let kind = self.dock.dock.window_kind_id(&window_id).and_then(|id| session.app.window_kinds.iter().find(|kind| kind.id == id));
                    if let Some(kind) = kind {
                        self.windows.admit_window_utility(&window_id, || WindowState::initial_utility(&window_id, kind));
                    }
                }
                if let Some(template_id) = self.dock.dock.window_template_id(&window_id) {
                    self.windows.world_projection_template.entry(window_id).or_insert_with(|| template_id.to_string());
                }
            }
        } else {
            for id in self.dock.dock.collect_window_ids() {
                self.chrome.chrome_build.agent.retire_window_reads(&id);
                self.retire_window_controls(&id);
            }
            self.windows.world_projection_template.clear();
            self.dock.dock_instance_owner = None;
            self.dock.agent_window_owners.clear();
            self.dock.dock_input_identity = None;
        }
        self.retain_mounted_window_chrome(owner_changed);
        self.sync_command_drafts();
    }

    /// 🎛️ Retains pane chrome and page requests across unrelated dock and program transitions.
    fn retain_mounted_window_chrome(&mut self, primary_changed: bool) {
        let mounted: std::collections::BTreeMap<_, _> = self.dock.mounted_window_ids(self.docs, self.plugins).into_iter().filter_map(|id| {
            let (session, _) = self.dock.mounted_window(self.docs, self.plugins, &id)?;
            Some((id, session))
        }).collect();
        let same_owner = |id: &str, plugin: &str, app: &str, instance: u32| {
            mounted.get(id).is_some_and(|session| session.plugin_id == plugin && session.app.id == app && session.instance_id == instance)
        };
        self.windows.window_icon_overrides.retain(|id, entry| same_owner(id, &entry.plugin_id, &entry.app_id, entry.app_instance_id));
        self.windows.window_title_overrides.retain(|id, entry| same_owner(id, &entry.plugin_id, &entry.app_id, entry.app_instance_id));
        self.dock.tree_windows.retain_resource_windows(|id| {
            mounted.get(id).is_some_and(|session| !primary_changed || !self.docs.is_primary_session(session))
        });
    }

    /// 🪟️ The host-owned fields every refresh restamps onto the session's view state — including the tree windows this shell's
    /// observer measured (`tree_windows`/`tree_viewport_rows`, [`semio_renderer_wgpu_shell_dock::TreeWindowScheduler::view_state_fields`]), the
    /// same pair React's `TreeWindowHostV1::viewStateFields` stamps (`🛠️ShellHelpers/🟦️.tsx`).
    pub fn live_view_state(&self, session: &ActiveSession) -> ViewModel {
        let mut view_state = session.view_state.clone();
        view_state.locale = self.prefs.active_locale();
        view_state.terminology = self.prefs.active_terminology();
        let spawned = self.docs.spawned_session.as_ref().is_some_and(|owner| same_session(owner, session));
        if !spawned {
            view_state.window_instances = self.dock.dock.window_instances().into_iter()
                .filter(|(_, window_kind_id)| session.app.window_kinds.iter().any(|kind| &kind.id == window_kind_id))
                .map(|(id, window_kind_id)| semio_framework::ViewWindowInstance { id, window_kind_id })
                .collect();
        }
        if view_state.window_id.as_ref().is_some_and(|id| !view_state.window_instances.iter().any(|instance| &instance.id == id)) {
            view_state.window_id = None;
            view_state.active_window_kind_id = None;
            view_state.active_utility_id = None;
        }
        retire_view_roots(&mut view_state);
        self.windows.project_window_utilities(&mut view_state);
        view_state.tool_run_trace_cursor_by_window_id = infinite_world::world::world3d_tool_run_trace_cursors(self.surfaces.world3d_states.values())
            .into_iter()
            .chain(semio_renderer_wgpu_engine_attach::engine_surface_attach::board2d_tool_run_trace_cursors())
            .filter(|(id, _)| view_state.window_instances.iter().any(|window| &window.id == id))
            .collect();
        if !spawned {
            view_state.focused_window_id = self.windows.active_window_id.as_ref().and_then(|focused| {
                view_state.window_instances.iter().find(|instance| &instance.id == focused)
                    .or_else(|| self.dock.dock.active_window_id.as_ref().and_then(|active| view_state.window_instances.iter().find(|instance| &instance.id == active)))
                    .or_else(|| view_state.window_instances.first())
                    .map(|instance| instance.id.clone())
            });
        }
        view_state.session_identity = self.directory.session_identity_view();
        let owned_windows = |id: &str| view_state.window_instances.iter().any(|window| window.id == id)
            || !spawned && self.docs.panel_documents.contains_key(id);
        let panel_bodies = flatten_panel_tab_leaves(&session.app.panel_tabs).into_iter().filter_map(|tab| tab.body_key.as_deref()).collect::<std::collections::BTreeSet<_>>();
        view_state.tree_windows = self.dock.tree_windows.view_state_fields_for(owned_windows, |body| !spawned && panel_bodies.contains(body));
        view_state.tree_viewport_rows = if spawned { None } else { self.dock.tree_windows.viewport_rows };
        view_state
    }

    /// 🎯️ Projects a Tool notification only onto a live focused pane of the addressed app.
    pub fn tool_action_view(&self, session: &ActiveSession, view: &ViewModel) -> Option<ViewModel> {
        let focused = self.windows.active_window_id.as_deref()?;
        let owner = self.dock.input_session(self.docs, Some(focused), self.plugins)?;
        if !same_session(owner, session) { return None; }
        view.for_window_instance(focused)
    }

    /// 📯️ Releases each transfer journal exactly once only after its required retained body exists.
    /// Each refresh visits the cohort present at entry once, so a refused body retains its own token
    /// without blocking a later ready body. The retry ceiling retires both owners with one fault.
    pub fn complete_window_topology_refresh(&mut self) {
        let live = self.dock.mounted_window_ids(self.docs, self.plugins);
        let cohort = self.windows.window_topology_publications.len();
        for _ in 0..cohort {
            let Some(mut publication) = self.windows.window_topology_publications.pop_front() else {
                break;
            };
            if self.docs.window_ui.contains_key(&publication.window_id) {
                if let Some(token) = publication.journal_token {
                    match self.windows.take_window_topology_action(token) {
                        Some(action) => match action.into_descriptor() {
                            Ok(action) => {
                                self.settle.deferred_actions.push(action);
                                self.windows.window_topology_journal_dispatch_owed = true;
                            }
                            Err(error) => self.prefs.record_surface_fault(&publication.window_id, &publication.body_key, format!("window topology journal decode refused: {error:?}").into(), &mut self.chrome, &mut self.plugins),
                        },
                        None => self.prefs.record_surface_fault(&publication.window_id, &publication.body_key, "window topology journal owner was absent".into(), &mut self.chrome, &mut self.plugins),
                    }
                }
                continue;
            }
            if !live.iter().any(|window_id| window_id == &publication.window_id) {
                self.windows.discard_window_topology_journal(&publication, &mut self.chrome, &mut self.plugins, &mut self.prefs);
                continue;
            }
            publication.attempts = publication.attempts.saturating_add(1);
            if publication.attempts < WINDOW_TOPOLOGY_PUBLICATION_ATTEMPTS {
                self.windows.window_topology_publications.push_back(publication);
                continue;
            }
            self.windows.discard_window_topology_journal(&publication, &mut self.chrome, &mut self.plugins, &mut self.prefs);
            self.prefs.record_surface_fault(&publication.window_id, &publication.body_key, format!("initial window body publication refused after {} attempts; topology journal retired without dispatch", WINDOW_TOPOLOGY_PUBLICATION_ATTEMPTS).into(), &mut self.chrome, &mut self.plugins);
        }
        self.windows.window_topology_refresh_owed = !self.windows.window_topology_publications.is_empty();
        if self.windows.window_topology_refresh_owed {
            self.settle.owe_refresh(UiDirtyScope::Full);
            self.settle.owe_settle();
        } else if !self.settle.deferred_actions.is_empty() {
            self.settle.owe_settle();
        }
    }

    /// 🛍️ Fetches the app-static operator/palette catalogue once per app instance and pushes it into
    /// every live node-graph engine host, so the canvas spotlight and the full palette have the same
    /// operator set the React shell threads through `AppCatalogueContext`.
    ///
    /// The catalogue rides the reserved `framework.section.catalogue` retained surface, which is the
    /// ordinary `SurfaceVisible` → `AdvanceRetained` protocol every window body already uses — no
    /// second channel, and no `UiDirtyScope` concept the native shell does not have. A fetch that
    /// fails leaves the previous catalogue in place rather than blanking the palette.
    ///
    /// ⚠️ The instance is marked ATTEMPTED before the fetch, not after a successful one: the refresh
    /// that calls this runs on every settled command, so recording only successes turned one failed
    /// catalogue into a re-fetch per refresh. The second such fetch never returned from its own
    /// `submit_turn`, which wedged `boot_shell` itself and took every later pointer event with it
    /// (ticket 26/09/09/PROCEDURAL-3D-END-TO-END, `📓️wgpu-input-hit-runtime-2026-09-13.md`). "Once
    /// per app instance" is what the first line of this doc promises; the failure path now keeps it.
    pub async fn refresh_app_catalogue(&mut self, program: &ProgramBridgeEntry, instance_id: u32, view_state: &ViewModel, read_ahead: Option<Result<UiDocumentLease, semio_renderer_wgpu_program_bridge::ProgramFault>>) {
        let body_key = semio_framework::UiRefreshSection::Catalogue.body_key();
        let fetched = match read_ahead {
            Some(fetched) => fetched,
            None if claim_app_catalogue_fetch(&mut self.plugins.app_catalogue_instance, instance_id) => program.render_with_document(instance_id, body_key, body_key, view_state, None, None).await,
            None => {
                self.plugins.publish_app_catalogue(&self.surfaces);
                return;
            }
        };
        let document = match fetched {
            Ok(document) => document,
            Err(error) => {
                let detail = self.prefs.note_refused_open(error, &mut self.chrome);
                debug_log(&format!("[TRACE] wgpu shell app catalogue fetch failed: {detail}"));
                return;
            }
        };
        let payload = document.read_paged_text();
        if let Err(document) = self.docs.retain_document_for_close(document) {
            drop(document);
        }
        match payload {
            Ok(payload) => {
                debug_log(&format!("[TRACE] wgpu shell app catalogue ready bytes={}", payload.len()));
                self.plugins.app_catalogue_json = payload;
                self.plugins.publish_app_catalogue(&self.surfaces);
            }
            Err(error) => debug_log(&format!("[TRACE] wgpu shell app catalogue reassembly failed: {error:?}")),
        }
    }
}

/// 🪪️ Session equality follows the plugin's exact instance and declared app.
pub fn same_session(left: &ActiveSession, right: &ActiveSession) -> bool {
    left.plugin_id == right.plugin_id && left.instance_id == right.instance_id && left.app.id == right.app.id
}

pub fn panel_identifier(value: &str) -> bool {
    !value.is_empty() && value.chars().count() <= 256 && !value.chars().any(|character| character <= '\u{1f}' || character == '\u{7f}')
}

pub fn validate_panel_state(state: &SpacePanelState) -> Result<(), String> {
    if !panel_identifier(&state.active_panel_tab) {
        return Err("host-panel.invalid-active-tab".into());
    }
    if state.spawned_apps.len() > 64 {
        return Err("host-panel.spawned-capacity".into());
    }
    let mut ids = std::collections::BTreeSet::new();
    for spawned in &state.spawned_apps {
        if !panel_identifier(&spawned.id) || !panel_identifier(&spawned.plugin_id) || !panel_identifier(&spawned.app_id) {
            return Err("host-panel.invalid-spawned-identity".into());
        }
        if !ids.insert(spawned.id.as_str()) {
            return Err("host-panel.duplicate-spawned-identity".into());
        }
        if spawned.label.chars().count() > 65_536 || spawned.breadcrumb.len() > 64 || spawned.breadcrumb.iter().any(|part| part.chars().count() > 65_536) {
            return Err("host-panel.spawned-text-capacity".into());
        }
    }
    if state.active_spawned_id.as_ref().is_some_and(|id| !panel_identifier(id) || !ids.contains(id.as_str())) {
        return Err("host-panel.invalid-active-spawned".into());
    }
    Ok(())
}

pub fn panel_state_from_view(view_state: &ViewModel) -> Result<Option<SpacePanelState>, String> {
    let Some(json) = view_state.panel_json.as_ref() else {
        return Ok(None);
    };
    if json.chars().count() > 65_536 {
        return Err("host-panel.json-capacity".into());
    }
    let state: SpacePanelState = serde_json::from_str(json).map_err(|_| "host-panel.invalid-json".to_string())?;
    validate_panel_state(&state)?;
    Ok(Some(state))
}

pub fn panel_json(state: &SpacePanelState) -> Result<String, String> {
    validate_panel_state(state)?;
    let json = serde_json::to_string(state).map_err(|_| "host-panel.encode".to_string())?;
    if json.chars().count() > 65_536 {
        return Err("host-panel.json-capacity".into());
    }
    Ok(json)
}

/// 👁️✏️ The boot-resolved surface role, as `AppRole`. The renderer keeps it as the UI crate's
/// `ChromeRole` (that is the type its chrome reads); the boot app selection needs the manifest's
/// own spelling, and the two are wire-identical by contract (`"viewer"`/`"editor"`).
pub fn boot_app_role() -> semio_framework::manifest::AppRole {
    match semio_renderer_wgpu_host_base::boot_app_role() {
        semio_ui_declaration::role_chrome::ChromeRole::Viewer => semio_framework::manifest::AppRole::Viewer,
        semio_ui_declaration::role_chrome::ChromeRole::Editor => semio_framework::manifest::AppRole::Editor,
    }
}

pub fn declare_boot_subphase(phase: &str, state: &str, elapsed_ms: f64) {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsCast;
        let global = js_sys::global();
        if let Ok(func) = js_sys::Reflect::get(&global, &wasm_bindgen::JsValue::from_str("semioDeclareBootSubphase")) {
            if let Ok(func) = func.dyn_into::<js_sys::Function>() {
                let _ = func.call3(&wasm_bindgen::JsValue::NULL, &wasm_bindgen::JsValue::from_str(phase), &wasm_bindgen::JsValue::from_str(state), &wasm_bindgen::JsValue::from_f64(elapsed_ms));
            }
        }
    }
    let _ = (phase, state, elapsed_ms);
}

pub fn app_owns_command(app: &semio_framework::AppDefinition, command_id: &str) -> bool {
    app.commands.iter().any(|command| command.id == command_id)
}

/// 🪟️ Declared kinds and live duplicates form the dock input identity, independent of the guest's mounted roster.
pub fn session_window_instances(session: &ActiveSession, dock: &DockState) -> Vec<semio_framework::ViewWindowInstance> {
    let mut instances: Vec<semio_framework::ViewWindowInstance> = session.app.window_kinds.iter().map(|kind| semio_framework::ViewWindowInstance { id: kind.id.clone(), window_kind_id: kind.id.clone() }).collect();
    for (id, window_kind_id) in dock.window_instances() {
        if instances.iter().any(|instance| instance.id == id) || !session.app.window_kinds.iter().any(|kind| kind.id == window_kind_id) {
            continue;
        }
        instances.push(semio_framework::ViewWindowInstance { id, window_kind_id });
    }
    instances
}

//#endregion ShellLifecycle

