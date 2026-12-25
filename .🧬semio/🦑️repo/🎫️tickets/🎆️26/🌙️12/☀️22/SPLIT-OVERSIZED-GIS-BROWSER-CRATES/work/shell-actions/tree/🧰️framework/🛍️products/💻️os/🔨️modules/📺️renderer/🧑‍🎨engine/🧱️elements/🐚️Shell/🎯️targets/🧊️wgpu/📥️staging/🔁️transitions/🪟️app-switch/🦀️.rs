//! 🪟️ App switching: the managed app and session role switch and the extension install, enable and uninstall that change the mounted programs.

use super::*;

impl<'ctx> TransitionsCtx<'ctx> {
    /// 🏠️🧳️ Generic replacement for the old `switch_to_s_app` — switches to either the host plugin's
    /// landing or host app by id (both resolved via `host_config()`, never a specific app's identity).
    ///
    /// 🎬️ The host plugin is resident on every healthy boot, so this is a one-scan no-op then. It is
    /// not decoration: `mountPluginHandles` skips a plugin whose module load faulted, and a boot
    /// that lost the HOST plugin that way used to answer `host program missing` for every later
    /// switch with no way back. One lazy install is the way back, on both targets.
    pub async fn switch_to_managed_app(&mut self, app_id: &str, view_state: Option<ViewModel>) -> Result<(), String> {
        let cfg = self.plugins.host_config().ok_or("host config missing")?;
        self.plugins.install_plugin(&cfg.plugin_id).await?;
        let semio_s_plugin_space = self.plugins.plugins.iter().find(|program| program.plugin_id == cfg.plugin_id).ok_or("host program missing")?;
        let app = semio_s_plugin_space.manifest.apps.iter().find(|candidate| candidate.id == app_id).ok_or("host app missing")?.clone();
        if let Some(session) = &self.docs.session {
            if session.plugin_id == semio_s_plugin_space.plugin_id && session.app.id == app_id {
                if let Some(next_view_state) = view_state {
                    if let Some(mut current) = self.docs.session.take() {
                        current.view_state = next_view_state;
                        self.docs.session = Some(current);
                        self.as_window_actions().refresh_ui(UiDirtyScope::Full).await?;
                    }
                }
                return Ok(());
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        if app_id == cfg.landing_app_id {
            if let Some(home) = self.directory.directory_home.as_mut().filter(|home| home.plugin_id == semio_s_plugin_space.plugin_id && home.app.id == app_id) {
                if let Some(next_view_state) = view_state {
                    home.view_state = next_view_state;
                }
                let session = home.active_session();
                self.windows.active_window_id = Some(session.app.window_kinds.first().id.clone());
                self.opening.open_space_id = None;
                self.docs.session = Some(session);
                return self.as_window_actions().refresh_ui(UiDirtyScope::Full).await;
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let (Some(home), Some(current)) = (self.directory.directory_home.as_mut(), self.docs.session.as_ref()) {
            if home.is_instance(&current.plugin_id, current.instance_id) {
                home.view_state = current.view_state.clone();
            }
        }
        let instance_id = semio_s_plugin_space.create_app(&app.id).await.map_err(|error| error.to_string())?;
        let panel_state = self.as_session().default_host_panel_state()?;
        let default_view_state = ViewModel {
            active_mode_id: Some(app.default_mode_id.clone()),
            active_window_kind_id: Some(app.window_kinds.first().id.clone()),
            active_utility_id: None,
            panel_json: Some(panel_json(&panel_state)?),
            extension_input_json: None,
            session_identity: None,
            locale: self.prefs.active_locale(),
            terminology: self.prefs.active_terminology(),
            window_id: None,
            focused_window_id: Some(app.window_kinds.first().id.clone()),
            window_instances: Vec::new(),
            active_tool_id: None,
            active_utility_by_window_id: Default::default(),
            tool_run_trace_cursor_by_window_id: Default::default(),
            tree_windows: Vec::new(),
            tree_viewport_rows: None,
        };
        let next_view_state = view_state.unwrap_or(default_view_state);
        self.windows.active_window_id = Some(app.window_kinds.first().id.clone());
        if app_id == cfg.landing_app_id {
            self.opening.open_space_id = None;
        }
        self.docs.session = Some(ActiveSession { plugin_id: cfg.plugin_id.to_string(), instance_id, app, view_state: next_view_state });
        self.as_window_actions().refresh_ui(UiDirtyScope::Full).await
    }

    /// 👁️✏️ Opens the sibling surface of the OPEN document's dialect — the wgpu twin of React's
    /// `switchToSessionRole` (`🧱️elements/🏛️ShellHost/🟦️.tsx`). A role the dialect does not declare,
    /// the role already mounted, and a missing session or program refuse with the localized
    /// `role-switch-unavailable` notice: nothing is created, retired or refreshed.
    pub async fn switch_to_session_role(&mut self, requested: semio_framework::manifest::AppRole) -> Result<(), String> {
        let Some(session) = self.docs.session.clone() else {
            self.prefs.refuse_replay(ReplayRefusalReasonV1::RoleSwitchUnavailable, &mut self.chrome);
            return Ok(());
        };
        let Some(program) = self.plugins.plugins.iter().find(|entry| entry.plugin_id == session.plugin_id).cloned() else {
            self.prefs.refuse_replay(ReplayRefusalReasonV1::RoleSwitchUnavailable, &mut self.chrome);
            return Ok(());
        };
        let Some(target) = role_switch_target(&program.manifest.apps, &session.app.dialect, session.app.role, requested).cloned() else {
            self.prefs.refuse_replay(ReplayRefusalReasonV1::RoleSwitchUnavailable, &mut self.chrome);
            return Ok(());
        };
        self.run_session_app_switch(&program, target).await
    }

    /// 🔀️ Transfers the current document archive into a sibling app before retiring the source.
    ///
    /// The unpublished successor is released if restoration or surface sealing fails. Surface
    /// retirement preserves the fixed process-wide permit for subsequent renders.
    pub async fn run_session_app_switch(&mut self, program: &ProgramBridgeEntry, app: AppDefinition) -> Result<(), String> {
        let Some(previous) = self.docs.session.clone() else {
            return Ok(());
        };
        let archive = program.read_app_document_archive(previous.instance_id).await.map_err(|refusal| self.prefs.note_refused_open(refusal, &mut self.chrome))?;
        let instance_id = program.create_app(&app.id).await.map_err(|refusal| self.prefs.note_refused_open(refusal, &mut self.chrome))?;
        debug_log(&format!("[TRACE] shell session switch {}", serde_json::json!({ "step": "create", "plugin": program.plugin_id, "from": previous.app.id, "to": app.id, "instance": instance_id })));
        if let Err(refusal) = program.load_app_document_archive(instance_id, &archive).await {
            program.destroy_app(instance_id);
            return Err(self.prefs.note_refused_open(refusal, &mut self.chrome));
        }
        let sealed = self.docs.retire_documents_outside(&[], true, &mut self.chrome)
            .and_then(|_| self.docs.retire_documents_outside(&[], false, &mut self.chrome));
        if let Err(error) = sealed {
            program.destroy_app(instance_id);
            return Err(error);
        }
        debug_log(&format!("[TRACE] shell session switch {}", serde_json::json!({ "step": "seal", "instance": previous.instance_id })));
        program.destroy_app(previous.instance_id);
        debug_log(&format!("[TRACE] shell session switch {}", serde_json::json!({ "step": "retire", "instance": previous.instance_id })));
        let landing_window_id = app.window_kinds.first().id.clone();
        let view_state = ViewModel {
            active_mode_id: Some(app.default_mode_id.clone()),
            active_window_kind_id: Some(landing_window_id.clone()),
            active_utility_id: None,
            panel_json: None,
            extension_input_json: None,
            session_identity: None,
            locale: self.prefs.active_locale(),
            terminology: self.prefs.active_terminology(),
            window_id: None,
            focused_window_id: Some(landing_window_id.clone()),
            window_instances: Vec::new(),
            active_tool_id: None,
            active_utility_by_window_id: Default::default(),
            tool_run_trace_cursor_by_window_id: Default::default(),
            tree_windows: Vec::new(),
            tree_viewport_rows: None,
        };
        self.dock.layout_override = None;
        self.windows.active_window_id = Some(landing_window_id);
        self.docs.session = Some(ActiveSession { plugin_id: previous.plugin_id.clone(), instance_id, app, view_state });
        self.as_session().sync_session_chrome();
        self.as_session().sync_dock();
        self.as_window_actions().push_contributions().await?;
        debug_log(&format!("[TRACE] shell session switch {}", serde_json::json!({ "step": "publish", "app": self.docs.session.as_ref().map(|session| session.app.id.clone()) })));
        self.as_window_actions().refresh_ui(UiDirtyScope::Full).await?;
        debug_log(&format!(
            "[TRACE] shell session switch {}",
            serde_json::json!({ "step": "refresh", "app": self.docs.session.as_ref().map(|session| session.app.id.clone()), "role": self.docs.session.as_ref().map(|session| session.app.role.as_str()) })
        ));
        Ok(())
    }

    pub async fn install_extension_from_store(&mut self, request: serde_json::Value) -> Result<bool, String> {
        let answer = self.plugins.extension_store(request).await?;
        if answer.get("cancelled").and_then(serde_json::Value::as_bool) == Some(true) {
            return Ok(false);
        }
        let record: ShellExtensionStoreRecord = serde_json::from_value(answer.get("extension").cloned().ok_or("extension store install missing extension")?).map_err(|error| error.to_string())?;
        let load = self.plugins.load_extension_record(record).await;
        self.as_session().sync_dock_tabs();
        self.as_window_actions().push_contributions().await?;
        self.as_window_actions().refresh_ui(UiDirtyScope::Full).await?;
        load.map(|_| true)
    }

    pub fn set_extension_enabled<'a>(&'a mut self, extension_id: &'a str, enabled: bool) -> ShellTurn<'a, Result<bool, String>> {

        shell_turn(async move {
            let Some(index) = self.plugins.extensions.iter().position(|entry| entry.record.extension_id == extension_id) else { return Ok(false) };
            let program = self.plugins.extensions[index].program.clone();
            self.plugins.extensions[index].enabled = enabled;
            semio_renderer_wgpu_program_bridge::set_extension_program_enabled(extension_id, enabled);
            if enabled {
                semio_ui_retained_tree::reconcile::register_extension_host(extension_id, &self.plugins.extensions[index].record.label, |_| Vec::new());
            } else {
                semio_ui_retained_tree::reconcile::retire_extension_host(extension_id);
            }
            self.plugins.plugins.retain(|entry| entry.plugin_id != extension_id);
            if enabled {
                if let Some(program) = program {
                    self.plugins.plugins.push(program);
                }
            }
            self.as_window_actions().push_contributions().await?;
            self.as_window_actions().refresh_ui(UiDirtyScope::Full).await?;
            Ok(true)

        })

    }

    pub async fn uninstall_extension(&mut self, extension_id: &str) -> Result<bool, String> {
        let Some(index) = self.plugins.extensions.iter().position(|entry| entry.record.extension_id == extension_id) else { return Ok(false) };
        let record = self.plugins.extensions[index].record.clone();
        self.plugins.plugins.retain(|entry| entry.plugin_id != extension_id);
        semio_ui_retained_tree::reconcile::retire_extension_host(extension_id);
        semio_renderer_wgpu_program_bridge::unregister_extension_program(extension_id);
        self.as_window_actions().push_contributions().await?;
        self.as_window_actions().refresh_ui(UiDirtyScope::Full).await?;
        #[cfg(target_arch = "wasm32")]
        let retired = semio_renderer_wgpu_program_bridge::retire_js_extension(extension_id).await;
        #[cfg(not(target_arch = "wasm32"))]
        let retired: Result<(), String> = {
            semio_renderer_wgpu_program_bridge::retire_native_extension(extension_id);
            Ok(())
        };
        if let Err(error) = retired {
            let recovery = self.plugins.load_extension_record(record.clone()).await;
            self.as_window_actions().push_contributions().await?;
            self.as_window_actions().refresh_ui(UiDirtyScope::Full).await?;
            if let Err(recovery) = recovery {
                return Err(format!("{error}; recovery failed: {recovery}"));
            }
            return Err(error);
        }
        if let Err(error) = self.plugins.extension_store(serde_json::json!({ "op": "extension-store-uninstall", "extensionId": extension_id })).await {
            let recovery = self.plugins.load_extension_record(record).await;
            self.as_window_actions().push_contributions().await?;
            self.as_window_actions().refresh_ui(UiDirtyScope::Full).await?;
            if let Err(recovery) = recovery {
                return Err(format!("{error}; recovery failed: {recovery}"));
            }
            return Err(error);
        }
        self.plugins.extensions.remove(index);
        self.as_session().sync_dock_tabs();
        self.as_window_actions().refresh_ui(UiDirtyScope::Full).await?;
        Ok(true)
    }
}
