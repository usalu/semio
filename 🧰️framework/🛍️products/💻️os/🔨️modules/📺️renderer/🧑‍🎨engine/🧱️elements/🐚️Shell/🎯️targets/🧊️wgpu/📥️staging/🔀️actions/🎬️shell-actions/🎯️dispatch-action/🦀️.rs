//! 🎯️ Dispatch action: the single funnel that every shell action crosses, `ActionsCtx::dispatch_action`. See [`super`].

use super::*;

#[cfg(not(target_arch = "wasm32"))]
fn strip_staged_transport_window(arguments: &mut std::collections::BTreeMap<String, DslValue>, window: &str) -> bool {
    if window.is_empty() || !matches!(arguments.get("windowId"), Some(DslValue::String(value)) if value == window) { return false; }
    arguments.remove("windowId");
    true
}

fn document_operation_cancel(args: Option<&semio_framework::DslValue>) -> Option<(u64, u64)> {
    let semio_framework::DslValue::Object(fields) = args? else { return None };
    let window = fields.iter().filter(|(name, _)| name == "windowId").count();
    if window > 1 || fields.len() != 2 + window { return None; }
    let read = |name: &str| {
        let text = fields.iter().find(|(key, _)| key == name)?.1.as_str()?;
        if text.len() != 16 || !text.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) { return None; }
        u64::from_str_radix(text, 16).ok()
    };
    Some((read("operationId")?, read("generation")?))
}

#[path = "🎛️settings/🦀️.rs"]
mod settings;

#[path = "🎨️theme-actions/🦀️.rs"]
mod theme_actions;

#[path = "⌨️staging/🦀️.rs"]
mod staging;

#[path = "🪟️layouts/🦀️.rs"]
mod layouts;

#[path = "🧩️plugins-chat/🦀️.rs"]
mod plugins_chat;

#[cfg(not(target_arch = "wasm32"))]
#[path = "📂️open.rs"]
mod native_file_open;

#[cfg(target_arch = "wasm32")]
#[path = "🌐️open.rs"]
mod browser_file_open;

use semio_renderer_wgpu_shell_session::LiveViewState;

//#region ShellActions
impl<'ctx> ActionsCtx<'ctx> {
    /// 🧹️ Delivers retirement while the owner and window are still in the live roster.
    pub async fn dispatch_dock_window_retirement(&mut self, close: &semio_renderer_wgpu_shell_surfaces::DeferredWindowClose) -> bool {
        let Some(event) = self.as_session().dock_window_retirement_event(close) else { return false };
        if let Err(error) = self.dispatch_action_for_owner(event, Some((close.owner.0.clone(), close.owner.1))).await {
            debug_log(&format!("[TRACE] window retirement refused: {error}"));
        }
        self.as_session().dock_window_retirement_event(close).is_some()
    }

    /** 🪪️ One action a live ENGINE SURFACE derived from raw pointer/wheel input — the world pane's
     * hover, pick, navigation note and camera report, the board's and the map's twins. Identical to
     * [`Self::dispatch_action`] except for the provenance the chrome ledger records, which is what
     * separates a gesture stream from a control press on both renderers. */

    /// 🪟️ Projects a declared command from its retained surface or panel onto the live owner view.
    pub fn command_action_context(&mut self, session: &ActiveSession, action: &ActionDescriptor) -> Result<(LiveViewState, std::collections::BTreeMap<String, semio_framework_value::DslValue>), String> {
        let mut view = LiveViewState(self.as_session().live_view_state(session));
        let arguments = if let Some(window) = action.args.as_ref().and_then(|args| args.get("windowId")) {
            window.as_str().ok_or("command.window-owner")?;
            let scoped = self.prefs.session_surface_invocation(session, action, &view)?;
            view = LiveViewState(if scoped.arguments.contains_key("windowId") {
                view.for_window_instance(&scoped.address.window_instance_id).ok_or("command.window-owner")?
            } else {
                view.for_panel()
            });
            scoped.arguments
        } else {
            action.args.as_ref().and_then(semio_framework_value::DslValue::as_object).map(|entries| entries.iter().cloned().collect()).unwrap_or_default()
        };
        Ok((view, arguments))
    }

    /// 🎯️ Routes shell and app actions through the chrome ledger and shared effect funnel.
    /// Tutorial recording, window ownership, local chrome state and deferred effects are handled
    /// before the completed action advances the tour.
    pub fn dispatch_action<'a>(&'a mut self, action: ActionDescriptor) -> ShellTurn<'a, Result<(), String>> {
        self.dispatch_action_for_owner(action, None)
    }

    /// 🚧️ Runs a picker's follow-up action under the agent run that asked for the pick.
    pub fn dispatch_action_for_owner<'a>(&'a mut self, action: ActionDescriptor, action_owner: Option<(String, u32)>) -> ShellTurn<'a, Result<(), String>> {
        shell_turn(self.dispatch_with_cause(action, action_owner, None))
    }

    /// 🎫️ Returns the retained operation identity from this exact invocation, when one started.
    pub fn dispatch_action_for_owner_receipt<'a>(&'a mut self, action: ActionDescriptor, action_owner: Option<(String, u32)>) -> ShellTurn<'a, Result<Option<(u64, u64)>, String>> {
        shell_turn(async move {
            let mut receipt = None;
            self.dispatch_with_cause(action, action_owner, Some(&mut receipt)).await?;
            Ok(receipt)
        })
    }

    async fn dispatch_with_cause(&mut self, action: ActionDescriptor, action_owner: Option<(String, u32)>, receipt: Option<&mut Option<(u64, u64)>>) -> Result<(), String> {
        let guard = &mut self.chrome.chrome_build.agent.replacement_guard;
        let previous = guard.current();
        let cause = previous.or_else(|| guard.action_cause(&action.controller_id, &action.action));
        guard.enter(cause);
        let dispatched = self.dispatch_caused_action(action, action_owner, receipt).await;
        self.chrome.chrome_build.agent.replacement_guard.enter(previous);
        dispatched
    }

    /// 🪪️ Dispatches a callback to its retained app owner, refusing a retired instance.
    fn dispatch_caused_action<'a>(&'a mut self, mut action: ActionDescriptor, action_owner: Option<(String, u32)>, receipt: Option<&'a mut Option<(u64, u64)>>) -> ShellTurn<'a, Result<(), String>> {

        shell_turn(async move {
            self.chrome.chrome_build.refused_guest_fault = None;
            if matches!(action.action.as_str(), "setCommandExpanded" | "stageCommandArg" | "resetStagedCommand" | "executeStagedCommand" | "executeResolvedCommand") {
                self.as_session().sync_command_drafts();
            }
            if self.chrome.chrome_build.agent.replacement_guard.current().is_some() && semio_renderer_wgpu_shell_surfaces::loads_outside_effects(&action.controller_id, &action.action) {
                if let Some((plugin, instance)) = action_owner.clone().or_else(|| self.docs.session.as_ref().map(|session| (session.plugin_id.clone(), session.instance_id))) {
                    let locale = self.prefs.active_locale();
                    if semio_renderer_wgpu_shell_surfaces::holds_agent_replacement(&mut self.chrome, locale, &plugin, instance, &[None], chrome_now_ms() as u64) { return Err("approval.required".into()); }
                }
            }
            if action_owner.is_some() && self.docs.action_session_for_owner(&action, &self.plugins, action_owner.as_ref().map(|(plugin, instance)| (plugin.as_str(), *instance))).is_none() { return Err("action owner is no longer mounted".into()); }
            let owner = self.docs.session.as_ref().map(|session| (session.plugin_id.clone(), session.instance_id));
            self.settle.document_load_operations.bind(owner);
            if let Some(owner) = action.args.as_ref().and_then(|args| args.get("windowId")).and_then(semio_framework_value::DslValue::as_str).and_then(window_pane_owner).map(str::to_string) {
                scope_action_to_window(&mut action, &owner);
            }
            semio_renderer_wgpu_ui_engine_dump::chrome_ledger::note_dispatched_action(&action, self.chrome.dispatch_origin);
            match action.action.as_str() {
                "undo" => semio_renderer_wgpu_shell_chrome_state::announce_shell(semio_renderer_wgpu_shell_chrome_state::ShellAnnouncement::Undo),
                "redo" => semio_renderer_wgpu_shell_chrome_state::announce_shell(semio_renderer_wgpu_shell_chrome_state::ShellAnnouncement::Redo),
                _ => {}
            }
            if action.action == semio_framework::FOCUS_WINDOW_ACTION_ID {
                return self.framework_focus_window(&action, action_owner.as_ref().map(|(plugin, instance)| (plugin.as_str(), *instance)));
            }
            if action.controller_id == "framework" && action.action == ui_contract::window_resource::WINDOW_RESOURCE_REQUEST_ACTION_ID {
                return self.framework_set_window_resource_page(&action, action_owner.as_ref());
            }
            if action.controller_id == "framework" && action.action == "setFormPage" {
                return self.framework_set_form_page(&action, action_owner.as_ref());
            }
            if action.action == semio_framework::FOCUS_ROW_CONTROL_ACTION_ID {
                return self.framework_focus_row_control(&action, action_owner.as_ref());
            }
            if action.controller_id == "framework" && action.action == semio_renderer_wgpu_shell_window_actions::CLOSE_DISCARD_ACTION_ID {
                semio_renderer_wgpu_shell_window_actions::approve_host_close();
                return Ok(());
            }
            if action.action == semio_framework::NODE_GRAPH_FIT_ACTION_ID {
                return self.framework_fit_node_graph(&action).await;
            }
            if action.action == semio_renderer_wgpu_shell_vocab::NODE_GRAPH_TIDY_ACTION_ID {
                return self.framework_tidy_node_graph(&action).await;
            }
            if action.action == semio_framework::onboarding::START_TUTORIAL_ACTION_ID {
                if let Some(tutorial_id) = action.args.as_ref().and_then(|args| args.get("tutorialId")).and_then(|v| v.as_str()) {
                    self.as_window_actions().tutorial_start(tutorial_id);
                }
                return Ok(());
            }
            let record_tutorial_after_acceptance = action.action == semio_framework::onboarding::RECORD_TUTORIAL_ACTION_ID;
            if !self.chrome.chrome_build.tutorial_dispatch_internal {
                self.tutorial.tutorial_note_real_dispatch(&action);
            }
            if let Some(result) = self.as_session().apply_host_panel_selection(&action) {
                return result;
            }
            #[cfg(not(target_arch = "wasm32"))]
            if matches!(action.action.as_str(), semio_framework::OPEN_ARTIFACT_FILE_ACTION_ID | semio_framework::manifest::IMPORT_ARTIFACT_DOCUMENT_ACTION_ID) {
                return self.start_native_open(&action, action_owner.as_ref().map(|(plugin, instance)| (plugin.as_str(), *instance)), None);
            }
            #[cfg(target_arch = "wasm32")]
            if action.action == semio_framework::OPEN_ARTIFACT_FILE_ACTION_ID {
                return self.start_browser_open(&action).await;
            }
            #[cfg(not(target_arch = "wasm32"))]
            if matches!(action.action.as_str(), semio_framework::manifest::EXPORT_MEDIA_FILE_ACTION_ID | semio_framework::manifest::EXPORT_PLAYBACK_FILE_ACTION_ID | semio_framework::manifest::EXPORT_SNAPSHOT_FILE_ACTION_ID | semio_framework::SAVE_ARTIFACT_FILE_ACTION_ID | semio_framework::manifest::EXPORT_ARTIFACT_DOCUMENT_ACTION_ID) {
                let session = self.docs.action_session_for_owner(&action, &self.plugins, action_owner.as_ref().map(|(plugin, instance)| (plugin.as_str(), *instance))).ok_or("media-export.document-owner")?;
                let natural_save = action.action == semio_framework::SAVE_ARTIFACT_FILE_ACTION_ID;
                let selected = action.action == semio_framework::EXPORT_PLAYBACK_FILE_ACTION_ID;
                let primary = self.docs.is_primary_session(session);
                if natural_save && primary && self.history.history_time_travel().is_some() {
                    return Err("timeTravel.frozen".into());
                }
                let natural_window = if let Some(window) = action.args.as_ref().and_then(|args| args.get("windowId")) {
                    let id = window.as_str().ok_or("media-export.window-owner")?;
                    if !self.dock.mounted_window(self.docs, self.plugins, id).is_some_and(|(owner, _)| same_session(owner, session)) {
                        return Err("media-export.window-owner".into());
                    }
                    if natural_save {
                        let mount = self.windows.window_control_mounts.get(id).ok_or("media-export.window-owner")?;
                        let witness = self.docs.capture_native_window(&session.plugin_id, session.instance_id, &session.app.id, &session.view_state, id).ok_or("media-export.window-owner")?;
                        Some((id.to_owned(), mount.to_owned(), witness))
                    } else { None }
                } else if selected {
                    return Err("media-export.window-owner".into());
                } else { None };
                let program = self.plugins.plugins.iter().find(|entry| entry.plugin_id == session.plugin_id)
                    .cloned().ok_or("media-export.program-unavailable")?;
                if action.action == semio_framework::manifest::EXPORT_ARTIFACT_DOCUMENT_ACTION_ID {
                    if !self.opening.start_archive_save(program, session.app.id.clone(), session.instance_id) {
                        return Err("media-export.transfer-busy".into());
                    }
                    return Ok(());
                }
                if let Some(declaration) = program.declared_native_media_save(&session.app.id, &action.action) {
                    let selection = if selected {
                        Some(action.args.as_ref().and_then(|args| declaration.playback_selection(session.instance_id, args))
                            .ok_or("media-export.selection-mismatch")?)
                    } else { None };
                    if !self.opening.start_media_save(program, session.app.id.clone(), session.instance_id, declaration, natural_save, selection, natural_window) {
                        return Err("media-export.transfer-busy".into());
                    }
                    return Ok(());
                }
                if !natural_save {
                    return Err("media-export.declaration-unavailable".into());
                }
            }
            if !record_tutorial_after_acceptance && action.controller_id != "framework" {
                if let Some(session) = self.docs.action_session_for_owner(&action, &self.plugins, action_owner.as_ref().map(|(plugin, instance)| (plugin.as_str(), *instance))).cloned() {
                    if let Some(address) = semio_framework::resolve_declared_command_address(&session.plugin_id, &session.app, session.view_state.active_mode_id.as_deref().or(Some(session.app.default_mode_id.as_str())), &action.action).filter(|_| !matches!(action.action.as_str(), semio_framework::SAVE_ARTIFACT_FILE_ACTION_ID | semio_framework::OPEN_ARTIFACT_FILE_ACTION_ID)) {
                        let (view, arguments) = self.command_action_context(&session, &action)?;
                        let receipt = receipt.filter(|_| action_owner.as_ref().is_some_and(|(plugin, instance)| plugin == &session.plugin_id && *instance == session.instance_id));
                        return self
                            .dispatch_session_command_with_view_receipt(semio_framework::manifest::CommandInvocation {
                                address,
                                arguments,
                            }, session, Some(view), receipt)
                            .await;
                    }
                }
            }
            if action.controller_id == TASK_MANAGER_CONTROLLER_ID {
                if self.opening.queue_task_manager_request(&action) {
                    self.opening.forward_actor_requests();
                    self.opening.take_video_render_cancel_requests();
                    if self.opening.take_install_cancel_requests() > 0 {
                        self.plugins.cancel_plugin_install();
                    }
                    self.settle.deferred_actions.extend(self.opening.take_tool_run_control_actions());
                    #[cfg(not(target_arch = "wasm32"))]
                    for key in self.opening.take_job_cancel_requests() {
                        semio_renderer_wgpu_host_base::cancel_spawned_job(&key);
                    }
                }
                return Ok(());
            }
            if action.controller_id == "framework" {
                match action.action.as_str() {
                    NAVIGATE_SHELL_URI_ACTION => {
                        if let Some(uri) = action.args.as_ref().and_then(|args| args.get("uri")).and_then(semio_framework_value::DslValue::as_str).map(str::to_string) {
                            self.opening.push_uri(uri.clone());
                            return self.apply_shell_uri(&uri).await;
                        }
                        return Ok(());
                    }
                    "setAppearance" => return self.framework_set_appearance(&action).await,
                    "setDriver" => return self.framework_set_driver(&action).await,
                    "setDriverField" => return self.framework_set_driver_field(&action).await,
                    "setDriverSaveLabel" => return self.framework_set_driver_save_label(&action).await,
                    "setShortcutQuery" => return self.framework_set_shortcut_query(&action).await,
                    "saveDriver" => return self.framework_save_driver().await,
                    "deleteDriver" => return self.framework_delete_driver(&action).await,
                    "setLocale" => return self.framework_set_locale(&action).await,
                    "setTerminology" => return self.framework_set_terminology(&action).await,
                    "setThemeId" => return self.framework_set_theme_id(&action).await,
                    "runOsCommand" => return self.framework_run_os_command(&action).await,
                    "setLayout" => return self.framework_set_layout(&action).await,
                    "setOperationRevealDelay" => return self.framework_set_operation_reveal_delay(&action).await,
                    "setDefaultApp" => return self.framework_set_default_app(&action).await,
                    "captureKeybinding" => return self.framework_capture_keybinding(&action).await,
                    "resetKeybinding" => return self.framework_reset_keybinding(&action).await,
                    "setCommandExpanded" => return self.framework_set_command_expanded(&action).await,
                    "executeResolvedCommand" => return self.framework_execute_resolved_command(&action).await,
                    "stageCommandArg" => return self.framework_stage_command_arg(&action).await,
                    "resetStagedCommand" => return self.framework_reset_staged_command(&action).await,
                    "executeStagedCommand" => return self.framework_execute_staged_command(&action).await,
                    "setActionExpanded" => return self.framework_set_action_expanded(&action).await,
                    IMPORT_TRANSFER_CANCEL_ACTION => {
                        if let Some(transfer) = action.args.as_ref().map(dsl_value_as_json).and_then(|args| args.get("transfer").and_then(Value::as_u64)) {
                            if self.opening.cancel_natural_action(transfer) { return Ok(()); }
                            #[cfg(not(target_arch = "wasm32"))]
                            if self.opening.cancel_media_save(transfer) || self.opening.cancel_original_media(transfer)
                                || self.opening.cancel_native_catalog_read(transfer) { return Ok(()); }
                            self.as_session().cancel_import_transfer(transfer);
                        }
                        return Ok(());
                    }
                    "stageActionArg" => return self.framework_stage_action_arg(&action).await,
                    "resetActionArgs" => return self.framework_reset_action_args(&action).await,
                    "executeStagedAction" => return self.framework_execute_staged_action(&action).await,
                    "setCatalogueQuery" => return self.framework_set_catalogue_query(&action).await,
                    "setEngagementInput" => return self.framework_set_engagement_input(&action).await,
                    "releaseEngagementInput" => return self.framework_release_engagement_input(&action).await,
                    "selectSearchTool" | "selectSearchAction" => return self.framework_select_search_row(&action).await,
                    "toggleSearchPossibles" => return self.framework_toggle_search_possibles(&action).await,
                    "setWorldProjectionTemplate" => return self.framework_set_world_projection_template(&action).await,
                    "setLayoutSaveLabel" => return self.framework_set_layout_save_label(&action).await,
                    "saveCurrentLayout" => return self.framework_save_current_layout().await,
                    "applyNamedLayout" => return self.framework_apply_named_layout(&action).await,
                    "deleteUserLayout" => return self.framework_delete_user_layout(&action).await,
                    "openDisplayWindow" => return self.framework_open_display_window(&action).await,
                    "selectConflict" => return self.framework_select_conflict(&action).await,
                    "resolveConflict" => return self.framework_resolve_conflict(&action).await,
                    semio_renderer_wgpu_shell_plugins::CANCEL_PLUGIN_INSTALL_ACTION => {
                        let operation = action.args.as_ref().and_then(|args| args.get("operation")).and_then(semio_framework::DslValue::as_str).and_then(|value| value.parse::<u64>().ok());
                        if self.plugins.plugin_install.as_ref().is_some_and(|install| Some(install.operation_id()) == operation) {
                            self.plugins.cancel_plugin_install();
                            self.settle.owe_refresh(UiDirtyScope::Full);
                        }
                        return Ok(());
                    }
                    #[cfg(target_arch = "wasm32")]
                    "refreshHubPlugins" => return self.refresh_browser_hub_plugins(),
                    "installPlugin" | "reloadPlugin" | "restartPlugin" => return self.framework_install_or_reload_plugin(&action).await,
                    "loadPluginGroup" | "unloadPluginGroup" | "reloadPluginGroup" => {
                        let result = self.framework_plugin_group(&action).await;
                        if let Err(error) = &result { self.chrome.show_transient_notice(error.clone(), semio_framework::Severity::Error, Some("plugin-group")); }
                        return result;
                    },
                    "uninstallPlugin" => return self.framework_uninstall_plugin(&action).await,
                    "activateOnDemand" => return self.framework_activate_on_demand(&action).await,
                    "quarantinePlugin" => return self.framework_quarantine_plugin(&action).await,
                    "installExtensionUrl" => return self.framework_install_extension_url(&action).await,
                    "installExtensionFile" => return self.framework_install_extension_file(&action).await,
                    "setExtensionEnabled" => return self.framework_set_extension_enabled(&action).await,
                    "uninstallExtension" => return self.framework_uninstall_extension(&action).await,
                    semio_ui_declaration::ui::UiIconSelectNode::IMPORT_ACTION => return framework_import_icon_file(self.prefs, self.settle, &action).await,
                    semio_ui_declaration::ui::UiInputNode::PICK_FILE_ACTION => return framework_pick_input_file(self.prefs, self.settle, &action).await,
                    "openRowContextMenu" => return self.framework_open_row_context_menu(&action),
                    "setChatDraft" => return self.framework_set_chat_draft(&action).await,
                    "sendChatDraft" => return self.framework_send_chat_draft().await,
                    "cancelToolCall" => return self.framework_cancel_tool_call(&action).await,
                    other if other.starts_with("hub") => {
                        self.handle_hub_workspace_action(&action.action.clone(), action.args.clone()).await;
                        return Ok(());
                    }
                    "setMergePolicy" => return self.framework_set_merge_policy(&action).await,
                    "setThemeColor" | "setThemeSpacing" | "setThemeFontStack" | "setThemeStroke" | "setThemeRadius" | "setThemeOpacity" | "setThemeMetric" | "setThemeAppearancePaint" => return self.framework_set_theme_token(&action).await,
                    "setThemeSaveLabel" => return self.framework_set_theme_save_label(&action).await,
                    "saveTheme" => return self.framework_save_theme().await,
                    "exportTheme" => return self.framework_export_theme().await,
                    "importTheme" => return self.framework_import_theme(&action).await,
                    "applyImportedTheme" => return self.framework_apply_imported_theme(&action).await,
                    "resetThemeId" => return self.framework_reset_theme_id().await,
                    "deleteThemeId" => return self.framework_delete_theme_id(&action).await,
                    _ => {}
                }
            }
            if action.controller_id == "framework.sync" {
                self.handle_sync_action(action).await?;
                return self.as_session().republish_shell_panel_document(FRAMEWORK_SYNC_PANEL_TAB_ID);
            }
            if action.controller_id == "framework.checkin" {
                return self.handle_checkin_action(action).await;
            }
            let Some(mut session) = self.docs.action_session_for_owner(&action, &self.plugins, action_owner.as_ref().map(|(plugin, instance)| (plugin.as_str(), *instance))).cloned() else {
                return Err("action has no mounted app owner".into());
            };
            let mut activation_scope = UiDirtyScope::None;
            let tool_activation = action.action == semio_framework::SET_ACTIVE_TOOL_ACTION_ID;
            if tool_activation {
                let args = action.args.as_ref().ok_or("tool activation needs arguments")?;
                let requested = args.get("toolId").and_then(DslValue::as_str).ok_or("tool activation needs a tool id")?;
                if !requested.is_empty() && !session.app.tools.iter().any(|tool| tool.id == requested) {
                    return Err(format!("app {} does not own tool {requested}", session.app.id));
                }
                if let Some(expected) = args.get("expectedGeneration") {
                    let generation = expected.as_u64().ok_or("tool generation must be an unsigned integer")?;
                    if self.docs.tool_generation(&session) != generation {
                        return Ok(());
                    }
                }
                let next = WindowState::resolve_utility_activation(session.view_state.active_tool_id.as_deref(), requested, false);
                if let Some(scope) = self.docs.write_active_tool(|owner| same_session(owner, &session), next) {
                    session.view_state.active_tool_id = next.map(str::to_owned);
                    self.settle.owe_refresh(scope);
                }
                action.args = semio_renderer_wgpu_host_base::action_args_json!({ "toolId": next });
            } else if action.action == semio_framework::SET_ACTIVE_UTILITY_ACTION_ID {
                let args = action.args.as_ref().ok_or("utility activation needs arguments")?;
                let utility_id = args.get("utilityId").and_then(|value| value.as_str()).ok_or("utility activation needs a utility id")?;
                let window_id = match args.get("windowId") {
                    Some(value) => Some(value.as_str().ok_or("utility window must be a string")?),
                    None => self.windows.active_window_id.as_deref(),
                }.ok_or("utility activation needs a window")?.to_owned();
                let mount = args.get("windowMount");
                let expected_generation = args.get("expectedGeneration");
                if (mount.is_some() || expected_generation.is_some())
                    && !self.windows.window_control_mounts.accepts(&window_id, mount.and_then(DslValue::as_str)) {
                    return Ok(());
                }
                if let Some(expected) = expected_generation {
                    let generation = expected.as_u64().ok_or("utility generation must be an unsigned integer")?;
                    if self.windows.utility_generation(&window_id) != generation {
                        return Ok(());
                    }
                }
                let utility = (!utility_id.is_empty()).then_some(utility_id);
                let (_, kind) = self.dock.utility_owner(self.docs, self.plugins, &window_id, utility)
                    .filter(|(owner, _)| same_session(owner, &session))
                    .ok_or_else(|| format!("window {window_id} does not own utility {utility_id}"))?;
                let select = args.get("select").and_then(|value| value.as_bool()) == Some(true);
                let current = self.windows.active_utility_for_window(&window_id);
                let next = WindowState::resolve_utility_activation(current, utility_id, select);
                if current != next {
                    activation_scope = DocumentState::activation_refresh_scope(&session, Some(kind.id.as_str()));
                }
                self.windows.set_active_utility(&window_id, next, &mut self.chrome, &mut self.docs);
                action.args = semio_renderer_wgpu_host_base::action_args_json!({ "windowId": window_id, "utilityId": next });
            }
            let mut cancelled_handoff = None;
            if action.action == "cancelTypedOperation" {
                if let Some((operation, generation)) = document_operation_cancel(action.args.as_ref()).filter(|_| self.docs.is_primary_session(&session)) {
                    let key = semio_renderer_wgpu_shell_surfaces::DocumentLoadOperation { plugin: session.plugin_id.clone(), instance: session.instance_id, operation, generation };
                    if self.settle.document_load_operations.committed.contains(&key) {
                        let code = "interactive-job.cancellation-already-finished";
                        let mut refusal = semio_renderer_wgpu_program_bridge::ProgramFault::from(code);
                        refusal.fault = Some(semio_framework::Fault::new(semio_framework::FaultOrigin::Framework, semio_framework::FaultCode::new(code), "the operation to cancel has already finished"));
                        return Err(self.prefs.refused_guest_call(refusal, &session.app, &mut self.chrome));
                    }
                    let matches_origin = |origin: &semio_framework::kernel::HostEffectOrigin| origin.receiver == session.instance_id && origin.operation == operation.to_string() && origin.generation == generation.to_string();
                    let queued = matches!(self.settle.deferred_document_load.as_ref(), Some(semio_renderer_wgpu_shell_surfaces::DeferredDocumentLoad::Queued { origin: Some(origin), following, .. }) if following.session.as_ref().is_some_and(|(plugin, instance)| plugin == &session.plugin_id && *instance == session.instance_id) && matches_origin(origin));
                    let held = self.settle.held_host_continuation.iter().chain(self.settle.held_host_effects.iter()).filter(|batch| batch.session.as_ref().is_some_and(|(plugin, instance)| plugin == &session.plugin_id && *instance == session.instance_id)).flat_map(|batch| batch.effects.as_slice()).any(|effect| matches!(effect, semio_framework::kernel::Effect::LoadOperationDocument { origin, .. } if matches_origin(origin)));
                    let active = self.settle.document_load_operations.active.iter().any(|(operation, _)| operation == &key);
                    if queued || held || active {
                        let cancel = self.settle.document_load_operations.reserve(key.clone()).map_err(str::to_string)?;
                        cancel.store(true, std::sync::atomic::Ordering::Release);
                    }
                    if let Some(program) = self.plugins.plugins.iter().find(|program| program.plugin_id == session.plugin_id) {
                        program.cancel_operation_document_load(session.instance_id, operation, generation);
                    }
                    cancelled_handoff = Some(key);
                }
            }
            let live_view_state = LiveViewState(self.as_session().live_view_state(&session));
            let live_view_state = if tool_activation {
                let Some(view) = self.as_session().tool_action_view(&session, &live_view_state) else { return Ok(()); };
                LiveViewState(view)
            } else {
                live_view_state
            };
            let program = self.plugins.plugins.iter().find(|p| p.plugin_id == session.plugin_id).ok_or("action program missing")?;
            let invocation = match self.prefs.session_action_invocation(&session, &action, &live_view_state) {
                #[cfg(not(target_arch = "wasm32"))]
                Err(error) if error == "staging.fixed-revision-unavailable" => {
                    let mut staged = self.prefs.session_surface_invocation(&session, &action, &live_view_state)?;
                    let window = &staged.address.window_instance_id;
                    let kind = session.app.window_kinds.iter().find(|kind| kind.id == staged.address.window_kind_id).ok_or("staging.window-kind")?;
                    let exact_window = live_view_state.window_instances.iter().filter(|entry| entry.id == *window && entry.window_kind_id == kind.id).count() == 1;
                    let mounted = self.dock.mounted_window(self.docs, self.plugins, window).is_some_and(|(owner, _)| owner.plugin_id == session.plugin_id && owner.instance_id == session.instance_id && owner.app.id == session.app.id);
                    let mount = self.windows.window_control_mounts.get(window).filter(|mount| !mount.is_empty());
                    let actions = semio_framework::window_kind_actions(&session.app, kind);
                    let mut matching = actions.into_iter().filter(|entry| entry.id == action.action);
                    let declared = matching.next().and_then(|entry| entry.staging.as_ref()).is_some_and(|stage| stage.requires_fixed_revision() && !stage.body_key.is_empty()) && matching.next().is_none();
                    if !exact_window || !mounted || mount.is_none() || !declared || !strip_staged_transport_window(&mut staged.arguments, window) {
                        return Err("staging.window-owner".into());
                    }
                    if !self.docs.owns_native_window(&session.plugin_id, session.instance_id, &session.app.id, &live_view_state, window) { return Err("staging.window-owner".into()); }
                    return Err(error);
                }
                result => result?,
            };
            let live_view_state = if invocation.arguments.contains_key("windowId") {
                LiveViewState(live_view_state.for_window_instance(&invocation.address.window_instance_id).ok_or("action.window-owner")?)
            } else {
                live_view_state
            };
            if receipt.is_some() {
                let owner = (session.plugin_id.clone(), session.instance_id);
                if self.opening.pick_schedule.busy(&owner) { return Err("pick.awaiting-terminal".into()); }
                program.take_landed_receipts(session.instance_id);
            }
            let issued_window = live_view_state.window_id.as_ref().map(|id| semio_renderer_wgpu_shell_chrome_state::ChromeDialogWindowOrigin {
                id: id.clone(), mount: self.windows.window_control_mounts.get(id).map(str::to_owned),
            });
            let dialog_origin = DocumentState::dialog_origin(&session, issued_window);
            let answer = program.handle_action_invocation(session.instance_id, &invocation, &live_view_state).await;
            let mut result = answer.map_err(|refusal| self.prefs.refused_guest_call(refusal, &session.app, &mut self.chrome))?;
            let receipt = receipt.filter(|_| action_owner.as_ref().is_some_and(|(plugin, instance)| plugin == &session.plugin_id && *instance == session.instance_id));
            let started = if let Some(receipt) = receipt {
                let decimal = |name| {
                    let text = result.output.get(name)?.as_str()?;
                    let value = text.parse::<u64>().ok()?;
                    (text == value.to_string()).then_some(value)
                };
                let started = decimal("operationId").zip(decimal("generation"));
                *receipt = started;
                started
            } else { None };
            #[cfg(not(target_arch = "wasm32"))]
            let command_receipt = started.filter(|(id, generation)| program.capture_native_operation(session.instance_id, &session.app.id, *id, *generation).is_some());
            #[cfg(target_arch = "wasm32")]
            let command_receipt = None;
            if action_owner.is_some() && self.docs.session.as_ref().is_none_or(|focused| focused.plugin_id != session.plugin_id || focused.instance_id != session.instance_id) && result.requested_effects.iter().any(|effect| matches!(effect, semio_framework::kernel::Effect::LoadDocument { .. } | semio_framework::kernel::Effect::LoadOperationDocument { .. })) {
                let code = "document.load-owner-not-focused";
                let mut refusal = semio_renderer_wgpu_program_bridge::ProgramFault::from(code);
                refusal.fault = Some(semio_framework::Fault::new(semio_framework::FaultOrigin::Framework, semio_framework::FaultCode::new(code), "the document load owner is not the focused instance"));
                return Err(self.prefs.refused_guest_call(refusal, &session.app, &mut self.chrome));
            }
            if let Some(key) = &cancelled_handoff { self.settle.document_load_operations.discard_cancelled_handoff(key, &mut result.requested_effects); }
            self.chrome.chrome_build.agent.observe_agent_run(&session.plugin_id, session.instance_id, &result.output, crate::loads_document(&result.requested_effects));
            if let Some(operation) = semio_renderer_wgpu_shell_surfaces::started_operation(&result.output) { self.chrome.chrome_build.agent.replacement_guard.note_operation(&session.plugin_id, session.instance_id, operation); }
            if self.docs.is_primary_session(&session) {
                self.observe_invocation_history(result.history_patch.as_ref()).await;
            }
            self.docs.observe_interaction_output(&session, &result.output);
            if record_tutorial_after_acceptance {
                self.as_window_actions().tutorial_start_recording();
            }
            self.docs.chrome_tour_note_action_performed(&action.action, &mut self.chrome);
            let mut queued = Vec::with_capacity(result.requested_effects.len());
            for effect in core::mem::take(&mut result.requested_effects) {
                match effect {
                    semio_framework::kernel::Effect::Navigate { uri } => {
                        self.opening.push_uri(uri.clone());
                        if let Err(error) = self.apply_shell_uri(&uri).await {
                            debug_log(&format!("[TRACE] wgpu shell navigate effect failed: {error}"));
                        }
                    }
                    semio_framework::kernel::Effect::ReplayShellCommand { action_id, args } => {
                        self.handle_replay_shell_command(&action_id, args.as_ref()).await;
                    }
                    other => queued.push(other),
                }
            }
            let scope = result.ui_scope.clone().merged_with(self.docs.host_effect_earned_scope(&queued)).merged_with(activation_scope);
            debug_log(&format!("[TRACE] wgpu-shell dispatch action={} scope={}", action.action, refresh_scope_label(&scope)));
            let operation = started.map(|(id, _)| id);
            self.as_window_actions().queue_command_receipt_host_effects(&session.app.controller_id, queued, Some((session.plugin_id.clone(), session.instance_id)), operation, command_receipt, Some(dialog_origin));
            let operations: Vec<String> = result.mutations.iter().filter_map(|operation| serde_json::to_string(&operation.diff.payload).ok()).collect();
            self.apply_ops_inner(&operations, true, scope, Some(session)).await

        })

    }
}
//#endregion ShellActions

#[cfg(all(test, not(target_arch = "wasm32")))]
mod staged_window_tests {
    use super::*;
    #[test]
    fn neutral_vectors_remove_only_the_exact_transport_window() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("staged-window.json")).unwrap();
        for row in cases.as_array().unwrap() {
            let mut arguments: std::collections::BTreeMap<String, DslValue> = row["args"].as_object().unwrap().iter().map(|(key, value)| {
                let value = match value {
                    serde_json::Value::String(text) => DslValue::String(text.clone()),
                    serde_json::Value::Bool(value) => DslValue::Bool(*value),
                    serde_json::Value::Null => DslValue::Null,
                    _ => panic!("invalid fixture value"),
                };
                (key.clone(), value)
            }).collect();
            let original = arguments.clone();
            let admitted = strip_staged_transport_window(&mut arguments, row["window"].as_str().unwrap());
            assert_eq!(admitted, row["admitted"].as_bool().unwrap(), "{}", row["id"]);
            if admitted {
                let mut expected = original;
                expected.remove("windowId");
                assert_eq!(arguments, expected, "{}", row["id"]);
            } else {
                assert_eq!(arguments, original, "{}", row["id"]);
            }
        }
    }
}
