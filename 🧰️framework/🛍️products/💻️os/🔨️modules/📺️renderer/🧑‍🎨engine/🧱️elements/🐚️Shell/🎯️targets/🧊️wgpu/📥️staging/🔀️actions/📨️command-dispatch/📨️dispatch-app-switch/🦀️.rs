//! 📨️ Dispatch and app switch: the command and session command dispatch, the mutation and op application, the managed app and session role switch, the extension install, enable and uninstall and the shell uri. See [`super`].

use super::*;
use semio_renderer_wgpu_shell_session::LiveViewState;

//#region ShellActions
fn command_operation_receipt(operation: Option<&str>, generation: Option<&str>) -> Option<(u64, u64)> {
    let decimal = |text: &str| {
        let value = text.parse::<u64>().ok()?;
        (text == value.to_string()).then_some(value)
    };
    decimal(operation?).zip(decimal(generation?))
}

#[cfg(test)]
mod command_receipt_tests {
    use super::command_operation_receipt;

    #[test]
    fn accepts_only_exact_operation_and_generation() {
        assert_eq!(command_operation_receipt(Some("42"), Some("3")), Some((42, 3)));
        assert_eq!(command_operation_receipt(Some("042"), Some("3")), None);
        assert_eq!(command_operation_receipt(Some("42"), None), None);
        assert_eq!(command_operation_receipt(Some("42"), Some("18446744073709551616")), None);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn native_export_window<'a>(arguments: &'a std::collections::BTreeMap<String, semio_framework_value::DslValue>, focused: Option<&'a str>) -> Option<&'a str> {
    match arguments.get("windowId") { Some(value) => value.as_str(), None => focused }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod native_window_selection_tests {
    use super::*;
    #[test]
    fn implicit_commands_require_a_real_focus() {
        let empty = std::collections::BTreeMap::new();
        assert_eq!(native_export_window(&empty, None), None);
        assert_eq!(native_export_window(&empty, Some("focused")), Some("focused"));
        let mut explicit = std::collections::BTreeMap::new();
        explicit.insert("windowId".into(), semio_framework_value::DslValue::String("chosen".into()));
        assert_eq!(native_export_window(&explicit, Some("focused")), Some("chosen"));
        explicit.insert("windowId".into(), semio_framework_value::DslValue::Null);
        assert_eq!(native_export_window(&explicit, Some("focused")), None);
    }
}

impl<'ctx> ActionsCtx<'ctx> {
    /// 🖼️ Publishes effect-free transaction surfaces while retaining the original turn.
    #[cfg(not(target_arch = "wasm32"))]
    pub async fn publish_gateway_transaction_turn(&mut self, owner: &ActiveSession, turn: &semio_renderer_wgpu_program_bridge::TransactionTurn) -> Result<(), String> {
        if self.docs.session.as_ref().is_none_or(|session| !same_session(session, owner)) { return Err("transaction render owner changed".into()); }
        if turn.terminal.is_err() || !turn.outcome.effects.is_empty() || !turn.outcome.typed_results.is_empty() { return Err("transaction turn requires unsupported effect or result settlement".into()); }
        if turn.outcome.frames.iter().any(|frame| !matches!(frame, store_sync::AppFrame::TransactionPrepared { .. } | store_sync::AppFrame::TransactionCommitted { .. } | store_sync::AppFrame::TransactionRolledBack { .. } | store_sync::AppFrame::Error { .. } | store_sync::AppFrame::Ephemeral { .. })) {
            return Err("transaction turn contains an unsupported frame".into());
        }
        let windows: std::collections::BTreeSet<String> = self.dock.dock.window_instances().into_iter().filter(|(_, kind)| owner.app.window_kinds.iter().any(|candidate| candidate.id == *kind)).map(|(id, _)| id).collect();
        if windows.is_empty() { return Err("transaction has no live render window".into()); }
        let mut rendered = semio_renderer_wgpu_shell_surfaces::ShellRenderedRefresh::empty(owner.instance_id);
        let mut expected = Vec::new();
        for surface in turn.outcome.surfaces.iter() {
            let id: &str = surface.surface.as_ref();
            if !windows.contains(id) || rendered.surfaces.contains_key(id) { return Err("transaction surface is not an exact live window".into()); }
            let document = surface.document.try_alias().map_err(|error| format!("transaction surface alias refused: {error:?}"))?;
            expected.push((id.to_string(), surface.document.slot_epoch(), surface.document.generation()));
            rendered.surfaces.insert(id.to_string(), (Ok(document), Vec::new(), None));
        }
        self.as_window_actions().refresh_ui_rendered(UiDirtyScope::Full, Some(rendered)).await?;
        if self.docs.session.as_ref().is_none_or(|session| !same_session(session, owner)) || self.plugins.surface_faults.iter().any(|fault| windows.contains(&fault.surface_id)) {
            return Err("transaction render did not settle on its owner".into());
        }
        if windows.iter().any(|id| !self.docs.window_ui.contains_key(id)) || expected.iter().any(|(id, epoch, generation)| self.docs.window_ui.get(id).is_none_or(|document| document.slot_epoch() != *epoch || document.generation() != *generation)) {
            return Err("transaction surface publication was not retained".into());
        }
        Ok(())
    }

    /// 📥️ Routes a space action's document loads through its exact current session owner.
    pub fn queue_space_route_loads(&mut self, owner: &ActiveSession, effects: Vec<semio_framework::kernel::Effect>) -> Result<(), String> {
        use semio_framework::kernel::Effect;
        let loads: Vec<_> = effects.into_iter().filter(|effect| matches!(effect, Effect::LoadDocument { .. } | Effect::LoadOperationDocument { .. })).collect();
        if loads.is_empty() { return Ok(()); }
        if self.docs.session.as_ref().is_none_or(|session| session.plugin_id != owner.plugin_id || session.instance_id != owner.instance_id) || loads.iter().any(|effect| matches!(effect, Effect::LoadOperationDocument { origin, .. } if origin.receiver != owner.instance_id)) {
            return Err("wgpu-document-load.owner".into());
        }
        self.as_window_actions().queue_host_effects(&owner.app.controller_id, loads);
        Ok(())
    }

    /// 🎛️ Sends one owner-qualified non-OS command through the program command boundary.
    ///
    /// 🪟️ The LIVE view, exactly as `dispatch_action` and React's `makeEffectDispatchOne`
    /// (`resolveViewState(baseSession)`) read it: the session's stored `view_state` carries no
    /// window-instance roster, so a window-addressed command — every `flowEvalTick` the guest
    /// re-arms — was refused with `target window is absent from the exact ViewModel window
    /// instance roster` (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
    ///
    /// 🧾️ ticket §C5 — same fold `dispatch_action` performs; a command-boundary edit (e.g. a
    /// plugin-owned command dispatched from the command palette) is just as real an uncommitted
    /// edit as an action-boundary one.
    ///
    /// 🧾️ ONE host-effect funnel for both dispatch paths. This arm used to be a SECOND,
    /// shorter hand-rolled fold, and every effect it did not name was dropped without a trace —
    /// including `InvokeExtension`, so the `flowEvalTick` reply that finally asked for an
    /// extension call went nowhere and the preview chain stopped one hop before its first
    /// evaluate (ticket 26/09/09/PROCEDURAL-3D-END-TO-END). React has the same single funnel:
    /// `makeEffectDispatchOne` hands BOTH `handleAction` and `handleCommand` results to
    /// `applyHostEffects`. Only the two effects `queue_host_effects` cannot own — a `Navigate`
    /// that must also RESOLVE the uri, and the replay relay — stay here, because both are
    /// `async` and that funnel is deliberately a plain `fn`.
    pub fn dispatch_command<'a>(&'a mut self, invocation: semio_framework::manifest::CommandInvocation) -> ShellTurn<'a, Result<(), String>> {
        shell_turn(async move {
            if matches!(invocation.address.owner, semio_framework::manifest::CommandOwnerAddress::Os) {
                return Err("os commands must be dispatched by the shell".into());
            }
            let window_id = invocation.arguments.get("windowId").map(|value| value.as_str().ok_or("command.window-owner")).transpose()?;
            let owner = &invocation.address.owner;
            let session = match window_id {
                Some(id) => self.dock.command_window_session(&self.docs, &self.plugins, owner, id).ok_or("command.window-owner"),
                None => self.dock.focused_command_session(&self.docs, &self.plugins, owner, self.windows.active_window_id.as_deref())
                    .ok_or("command has no mounted app owner"),
            }.cloned()?;
            self.dispatch_session_command(invocation, session).await
        })
    }

    /// 🧵️ A retained command keeps the exact session selected by its source document.
    pub fn dispatch_session_command<'a>(&'a mut self, invocation: semio_framework::manifest::CommandInvocation, session: ActiveSession) -> ShellTurn<'a, Result<(), String>> {
        self.dispatch_session_command_with_view(invocation, session, None)
    }

    /// 🖼️ Delivers a command with the live projection of the surface that submitted it.
    pub fn dispatch_session_command_with_view<'a>(&'a mut self, invocation: semio_framework::manifest::CommandInvocation, session: ActiveSession, view: Option<LiveViewState>) -> ShellTurn<'a, Result<(), String>> {
        self.dispatch_session_command_with_view_receipt(invocation, session, view, None)
    }

    /// 🎫️ Returns the operation started by this exact command invocation.
    pub fn dispatch_session_command_with_view_receipt<'a>(&'a mut self, mut invocation: semio_framework::manifest::CommandInvocation, session: ActiveSession, view: Option<LiveViewState>, receipt: Option<&'a mut Option<(u64, u64)>>) -> ShellTurn<'a, Result<(), String>> {
        shell_turn(async move {
            let owner_plugin_id = match &invocation.address.owner {
                semio_framework::manifest::CommandOwnerAddress::Plugin { plugin_id } | semio_framework::manifest::CommandOwnerAddress::App { plugin_id, .. } | semio_framework::manifest::CommandOwnerAddress::Mode { plugin_id, .. } => plugin_id,
                semio_framework::manifest::CommandOwnerAddress::Os => return Err("os commands must be dispatched by the shell".into()),
            };
            let live = self.docs.activation_owner(|live| same_session(live, &session))
                .filter(|live| self.plugins.space_mode || self.docs.is_primary_session(live))
                .ok_or("command has no mounted app owner")?;
            if &live.plugin_id != owner_plugin_id {
                return Err("command is not declared by its owner".into());
            }
            let active_mode = live.view_state.active_mode_id.as_deref().unwrap_or(&live.app.default_mode_id);
            let definition = match &invocation.address.owner {
                semio_framework::manifest::CommandOwnerAddress::Plugin { .. } => self.plugins.plugins.iter().find(|entry| entry.plugin_id == *owner_plugin_id).and_then(|entry| entry.manifest.commands.iter().find(|command| command.id == invocation.address.command_id)),
                semio_framework::manifest::CommandOwnerAddress::App { app_id, .. } if app_id == &live.app.id => live.app.commands.iter().find(|command| command.id == invocation.address.command_id),
                semio_framework::manifest::CommandOwnerAddress::Mode { app_id, mode_id, .. } if app_id == &live.app.id && mode_id == active_mode => live.app.modes.iter().find(|mode| &mode.id == mode_id).and_then(|mode| mode.commands.iter().find(|command| command.id == invocation.address.command_id)),
                _ => None,
            }.ok_or("command is not declared by its owner")?;
            if !semio_framework::manifest::command_host_ingress_available(definition.required_host_ingress, None) {
                return Err("command host ingress unavailable".into());
            }
            let shell_command = definition.kind == semio_framework::ActionKind::Shell;
            let mut live_view_state = match view {
                Some(view) => view,
                None => {
                    let live = self.as_session().live_view_state(&session);
                    if let Some(window) = invocation.arguments.get("windowId") {
                        let window = window.as_str().ok_or("command.window-owner")?;
                        let scoped = live.for_window_instance(window).ok_or("command.window-owner")?;
                        LiveViewState(scoped)
                    } else {
                        LiveViewState(live.for_focused_window())
                    }
                }
            };
            if matches!(&invocation.address.owner, semio_framework::manifest::CommandOwnerAddress::App { .. })
                && (matches!(invocation.address.command_id.as_str(), semio_framework::SAVE_ARTIFACT_FILE_ACTION_ID | semio_framework::OPEN_ARTIFACT_FILE_ACTION_ID)
                    || cfg!(not(target_arch = "wasm32")) && (
                        matches!(invocation.address.command_id.as_str(), semio_framework::manifest::EXPORT_ARTIFACT_DOCUMENT_ACTION_ID | semio_framework::manifest::IMPORT_ARTIFACT_DOCUMENT_ACTION_ID)
                        || shell_command && (semio_framework::manifest::is_media_file_export_action(&invocation.address.command_id) || matches!(invocation.address.command_id.as_str(), semio_framework::manifest::EXPORT_PLAYBACK_FILE_ACTION_ID | semio_framework::manifest::KEEP_PLAYBACK_ARTIFACT_ACTION_ID | semio_framework::manifest::EXPORT_SNAPSHOT_FILE_ACTION_ID))
                    )) {
                let args = (!invocation.arguments.is_empty()).then(|| semio_framework_value::DslValue::Object(invocation.arguments.iter().map(|(key, value)| (key.clone(), value.clone())).collect()));
                let owner = Some((session.plugin_id.clone(), session.instance_id));
                return self.dispatch_action_for_owner(ActionDescriptor { controller_id: session.app.controller_id.clone(), action: invocation.address.command_id.clone(), args }, owner).await;
            }
            let program = self.plugins.plugins.iter().find(|entry| entry.plugin_id == *owner_plugin_id).cloned().ok_or("command program missing")?;
            if live_view_state.window_id.is_none() {
                if let Some(focused) = live_view_state.focused_window_id.clone().and_then(|window| live_view_state.for_window_instance(&window)) {
                    live_view_state = LiveViewState(focused);
                }
            }
            let clipboard_owner = matches!(&invocation.address.owner, semio_framework::manifest::CommandOwnerAddress::App { plugin_id, app_id } if plugin_id == &session.plugin_id && app_id == &session.app.id)
                && matches!(invocation.address.command_id.as_str(), "copy" | "cut" | "paste");
            if clipboard_owner {
                let requested = match invocation.arguments.get("windowId") {
                    Some(value) => Some(value.as_str().ok_or("clipboard.window-owner")?.to_string()),
                    None => None,
                };
                let window = requested.or_else(|| live_view_state.focused_window_id.clone()).or_else(|| live_view_state.window_id.clone()).ok_or("clipboard.window-owner")?;
                live_view_state = LiveViewState(live_view_state.for_window_instance(&window).ok_or("clipboard.window-owner")?);
                #[cfg(not(target_arch = "wasm32"))]
                let paste_surface = {
                    use semio_renderer_wgpu_ui_engine::retained_document_consumer::{workspace_clipboard_read_available, workspace_paste_surface_token};
                    if invocation.address.command_id == "paste"
                        && !invocation.arguments.contains_key("fragment")
                        && !invocation.arguments.contains_key("systemText")
                        && self.docs.native_clipboard.is_bound()
                        && workspace_clipboard_read_available()
                    {
                        Some(workspace_paste_surface_token(&window).ok_or("clipboard.window-owner")?)
                    } else { None }
                };
                invocation.arguments.insert("windowId".into(), semio_framework_value::DslValue::String(window));
                #[cfg(not(target_arch = "wasm32"))]
                if let Some(surface) = paste_surface {
                    if self.docs.workspace_paste.is_some() {
                        return Err("clipboard.paste-pending".into());
                    }
                    match semio_renderer_wgpu_shell_docs::WorkspacePasteRequest::capture(invocation, std::mem::replace(&mut live_view_state.0, semio_framework::ViewModel::new(self.prefs.active_locale(), self.prefs.active_terminology())), session.instance_id, surface) {
                        Ok(request) => {
                            self.docs.workspace_paste = Some(request);
                            return Ok(());
                        }
                        Err((original, view)) => {
                            invocation = original;
                            live_view_state = LiveViewState(view);
                        }
                    }
                }
                self.docs.bind_workspace_paste(&mut invocation)?;
            }
            let issued_window = live_view_state.window_id.as_ref().map(|id| semio_renderer_wgpu_shell_chrome_state::ChromeDialogWindowOrigin {
                id: id.clone(), mount: self.windows.window_control_mounts.get(id).map(str::to_owned),
            });
            let dialog_origin = DocumentState::dialog_origin(&session, issued_window);
            #[cfg(target_arch = "wasm32")]
            let command_json = semio_framework_pack_json::to_json_string(&invocation);
            #[cfg(not(target_arch = "wasm32"))]
            let window = if semio_renderer_wgpu_program_bridge::native_command_needs_custody(&invocation.address.owner, &invocation.address.command_id, &session.plugin_id, &session.app.id) {
                let binding = self.sync.sync_channel.as_ref().and_then(|channel| channel.native_range_owner()).filter(|owner| {
                    owner.plugin_id == session.plugin_id && owner.app_id == session.app.id && owner.instance_id == session.instance_id
                });
                native_export_window(&invocation.arguments, self.windows.active_window_id.as_deref())
                    .and_then(|window| self.docs.capture_native_window(&session.plugin_id, session.instance_id, &session.app.id, &live_view_state, window))
                    .and_then(|witness| match binding {
                        Some(owner) => witness.with_document(owner.binding_generation, &owner.actor_uri, &owner.document_key),
                        None => Some(witness),
                    })
            } else { None };
            #[cfg(not(target_arch = "wasm32"))]
            let answer = program.handle_mounted_command(session.instance_id, &session.app.id, &invocation, &live_view_state, window).await;
            #[cfg(target_arch = "wasm32")]
            let answer = program.handle_command(session.instance_id, &command_json, &live_view_state).await;
            let mut result = answer.map_err(|refusal| self.prefs.refused_guest_call(refusal, &session.app, &mut self.chrome))?;
            let operation = command_operation_receipt(result.output.get("operationId").and_then(|value| value.as_str()), result.output.get("generation").and_then(|value| value.as_str()));
            #[cfg(not(target_arch = "wasm32"))]
            self.opening.bind_native_drop(&(session.plugin_id.clone(), session.instance_id), &invocation.address.command_id, operation);
            #[cfg(not(target_arch = "wasm32"))]
            self.opening.filter_native_drop_effects(&(session.plugin_id.clone(), session.instance_id), operation.map(|(id, _)| id), &mut result.requested_effects);
            if let Some(receipt) = receipt { *receipt = operation; }
            #[cfg(not(target_arch = "wasm32"))]
            let command_receipt = operation.filter(|(id, generation)| program.capture_native_operation(session.instance_id, &session.app.id, *id, *generation).is_some());
            #[cfg(target_arch = "wasm32")]
            let command_receipt = None;
            self.apply_settled_session_command_with_receipt_provenance(&invocation.address.command_id, session, result, command_receipt, Some(dialog_origin)).await
        })
    }

    pub async fn apply_settled_session_command(&mut self, command_id: &str, session: ActiveSession, result: semio_framework::kernel::InvocationResult) -> Result<(), String> {
        self.apply_settled_session_command_with_receipt_provenance(command_id, session, result, None, None).await
    }

    async fn apply_settled_session_command_with_receipt_provenance(&mut self, command_id: &str, session: ActiveSession, mut result: semio_framework::kernel::InvocationResult, command_receipt: Option<(u64, u64)>, dialog_origin: Option<semio_renderer_wgpu_shell_chrome_state::ChromeDialogOrigin>) -> Result<(), String> {
        debug_log(&format!("[TRACE] wgpu-shell command {} settled effects={} mutations={}", command_id, result.requested_effects.len(), result.mutations.len()));
        if self.docs.is_primary_session(&session) {
            self.observe_invocation_history(result.history_patch.as_ref()).await;
        }
        self.docs.observe_interaction_output(&session, &result.output);
        self.chrome.chrome_build.agent.observe_agent_run(&session.plugin_id, session.instance_id, &result.output, crate::loads_document(&result.requested_effects));
        if let Some(operation) = semio_renderer_wgpu_shell_surfaces::started_operation(&result.output) { self.chrome.chrome_build.agent.replacement_guard.note_operation(&session.plugin_id, session.instance_id, operation); }
        let mut queued = Vec::with_capacity(result.requested_effects.len());
        for effect in core::mem::take(&mut result.requested_effects) {
            match effect {
                semio_framework::kernel::Effect::Navigate { uri } => {
                    self.opening.push_uri(uri.clone());
                    self.apply_shell_uri(&uri).await?;
                }
                semio_framework::kernel::Effect::ReplayShellCommand { action_id, args } => {
                    self.handle_replay_shell_command(&action_id, args.as_ref()).await;
                }
                other => queued.push(other),
            }
        }
        let scope = result.ui_scope.clone().merged_with(self.docs.host_effect_earned_scope(&queued));
        debug_log(&format!("[TRACE] wgpu-shell dispatch command={} scope={}", command_id, refresh_scope_label(&scope)));
        let operation = command_operation_receipt(result.output.get("operationId").and_then(|value| value.as_str()), result.output.get("generation").and_then(|value| value.as_str())).map(|(id, _)| id);
        self.as_window_actions().queue_command_receipt_host_effects(&session.app.controller_id, queued, Some((session.plugin_id.clone(), session.instance_id)), operation, command_receipt, dialog_origin);
        let operations: Vec<String> = result.mutations.iter().filter_map(|operation| serde_json::to_string(&operation.diff.payload).ok()).collect();
        self.apply_ops_inner(&operations, true, scope, Some(session)).await
    }

}

impl<'ctx> ActionsCtx<'ctx> {
    /// 🐢️ `scope` is what the dispatch that produced these mutations declared it dirtied, unioned
    /// with what applying its own effects dirtied — [`UiDirtyScope::Full`] for every host-owned
    /// caller that speaks for no guest.
    pub fn apply_mutations<'a>(&'a mut self, operations: &'a [String], scope: UiDirtyScope) -> ShellTurn<'a, Result<(), String>> {
        shell_turn(async move {
            self.apply_ops_inner(operations, true, scope, self.docs.session.clone()).await
        })
    }

    /// 🔗️ Document sync flows through the `framework/sync` `ArtifactHost` actor + the program
    /// store's `ChannelBackbone` (see `attach_sync_backbone`), never through a shell mutation.
    ///
    /// 🪟️ `setPanel` names no body of its own and `panel_json` feeds EVERY section, so
    /// the widest scope is the only honest one — the same widening React's
    /// `hostEffectRefreshScopeV1` performs for the `setPanel`/`loadDocument` effects.
    ///
    /// 🗑️ The `downloadMediaExport`/`requestFileOpen` MUTATION arms lived here — two CRUD-era
    /// document operations no producer in the repo emits (`grep -rn '"requestFileOpen"'`
    /// answered this shell and nothing else). They were the only reader this renderer had
    /// for either journey, so `Export Document…` and `Import Document…` looked wired and
    /// reached nobody; both are now real `Effect` arms of the ONE host-effect funnel
    /// (`queue_host_effects`), which every dispatch path feeds
    /// (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
    pub async fn apply_ops_inner(&mut self, operations: &[String], allow_navigate: bool, scope: UiDirtyScope, owner: Option<ActiveSession>) -> Result<(), String> {
        let mut pending: Vec<String> = operations.to_vec();
        let mut view_state = owner.as_ref().and_then(|owner| {
            self.docs.session.iter().chain(self.docs.spawned_session.iter())
                .find(|session| same_session(session, owner))
                .map(|session| session.view_state.clone())
                .or_else(|| Some(owner.view_state.clone()))
        });
        let mut panel_rewritten = false;
        let mut navigate_uri: Option<String> = None;
        while !pending.is_empty() {
            let batch = std::mem::take(&mut pending);
            for operation_json in batch {
                let operation: Value = serde_json::from_str(&operation_json).unwrap_or(Value::Null);
                if operation.get("operation").and_then(|v| v.as_str()) == Some("setPanel") {
                    panel_rewritten = true;
                    if let Some(panel) = operation.get("panel") {
                        if let Some(mut vs) = view_state.take() {
                            vs.panel_json = Some(panel.to_string());
                            view_state = Some(vs);
                        }
                    }
                }
                if operation.get("operation").and_then(|v| v.as_str()) == Some("requestFileSave") {
                    #[cfg(not(target_arch = "wasm32"))]
                    if let (Some(filename), Some(data), Some(space_id)) = (operation.get("filename").and_then(|v| v.as_str()), operation.get("data").and_then(|v| v.as_str()), operation.get("spaceId").and_then(|v| v.as_str())) {
                        if let Some(session) = owner.clone() {
                            let (filename, data, space_id) = (filename.to_string(), data.to_string(), space_id.to_string());
                            self.settle.submit_shell_io_future(async move {
                                let Some(path) = request_file_save(&filename).await else { return ShellIoCompletion::Finished };
                                use std::fs as system_fs;
                                if system_fs::write(&path, data.as_bytes()).is_err() {
                                    return ShellIoCompletion::Finished;
                                }
                                ShellIoCompletion::Actions(vec![ActionDescriptor {
                                    controller_id: session.app.controller_id,
                                    action: "bindSpaceFile".into(),
                                    args: semio_renderer_wgpu_host_base::action_args_json!({ "spaceId": space_id, "filePath": path.display().to_string() }),
                                }])
                            });
                        }
                    }
                }
                if operation.get("operation").and_then(|v| v.as_str()) == Some("requestFolderPick") {
                    #[cfg(not(target_arch = "wasm32"))]
                    if let Some(import_action) = operation.get("importAction").and_then(|v| v.as_str()) {
                        if let Some(session) = owner.clone() {
                            let import_action = import_action.to_string();
                            let mut args = operation.get("args").cloned().unwrap_or_else(|| serde_json::json!({}));
                            self.settle.submit_shell_io_future(async move {
                                let Some(folder_path) = pick_folder().await else { return ShellIoCompletion::Finished };
                                if let Some(obj) = args.as_object_mut() {
                                    obj.insert("folderPath".into(), serde_json::json!(folder_path));
                                }
                                ShellIoCompletion::Actions(vec![ActionDescriptor { controller_id: session.app.controller_id, action: import_action, args: Some(semio_framework::DslValue::from(args)) }])
                            });
                        }
                    }
                }
                if operation.get("operation").and_then(|v| v.as_str()) == Some("spawnProgram") {
                    if let (Some(plugin_id), Some(view_state)) = (operation.get("pluginId").and_then(|v| v.as_str()), self.docs.session.as_ref().map(|session| session.view_state.clone())) {
                        self.as_session().spawn_plugin(plugin_id, view_state).await?;
                    }
                }
                if operation.get("operation").and_then(|v| v.as_str()) == Some("navigate") {
                    if let Some(uri) = operation.get("uri").and_then(|v| v.as_str()) {
                        navigate_uri = Some(uri.to_string());
                    }
                }
            }
        }
        if allow_navigate {
            if let Some(uri) = navigate_uri.take() {
                self.opening.push_uri(uri.clone());
                self.apply_shell_uri(&uri).await?;
                return Ok(());
            }
        }
        let scope = if panel_rewritten { UiDirtyScope::Full } else { scope };
        if let (Some(owner), Some(vs)) = (owner.as_ref(), view_state) {
            if let Some(session) = self.docs.session.as_mut().filter(|session| same_session(session, owner)) {
                session.view_state = vs;
                self.as_session().sync_session_chrome();
            } else if let Some(session) = self.docs.spawned_session.as_mut().filter(|session| same_session(session, owner)) {
                session.view_state = vs;
            } else {
                return Err("mutation owner is no longer mounted".into());
            }
            self.as_window_actions().refresh_ui(scope).await?;
        } else {
            self.settle.owe_refresh(scope);
        }
        Ok(())
    }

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
                    if let Some(mut current) = self.docs.replace_session(None) {
                        current.view_state = next_view_state;
                        let _ = self.docs.replace_session(Some(current));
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
                let _ = self.docs.replace_session(Some(session));
                return self.as_window_actions().refresh_ui(UiDirtyScope::Full).await;
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let (Some(home), Some(current)) = (self.directory.directory_home.as_mut(), self.docs.session.as_ref()) {
            if home.is_instance(&current.plugin_id, current.instance_id) {
                home.view_state = current.view_state.clone();
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        let leased_program = self.plugins.native_program_for_new_actor(&cfg.plugin_id)?;
        #[cfg(not(target_arch = "wasm32"))]
        let semio_s_plugin_space = &leased_program;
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
        let _ = self.docs.replace_session(Some(ActiveSession { plugin_id: cfg.plugin_id.to_string(), instance_id, app, view_state: next_view_state }));
        self.as_window_actions().refresh_ui(UiDirtyScope::Full).await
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
        let _ = self.docs.replace_session(Some(ActiveSession { plugin_id: previous.plugin_id.clone(), instance_id, app, view_state }));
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
        #[cfg(not(target_arch = "wasm32"))]
        {
            let record = serde_json::from_value(serde_json::to_value(record).map_err(|error| error.to_string())?).map_err(|error| error.to_string())?;
            self.begin_native_direct_extension(record).await?;
            return Ok(true);
        }
        #[cfg(target_arch = "wasm32")]
        self.plugins.verify_browser_extension_record(&record).await?;
        #[cfg(target_arch = "wasm32")]
        let load = self.plugins.load_extension_record(record, self.prefs.active_terminology(), self.prefs.active_locale()).await;
        #[cfg(target_arch = "wasm32")]
        {
        self.as_session().sync_dock_tabs();
        self.as_window_actions().push_contributions().await?;
        self.as_window_actions().refresh_ui(UiDirtyScope::Full).await?;
        load.map(|_| true)
        }
    }

    pub fn set_extension_enabled<'a>(&'a mut self, extension_id: &'a str, enabled: bool) -> ShellTurn<'a, Result<bool, String>> {

        shell_turn(async move {
            let Some(index) = self.plugins.extensions.iter().position(|entry| entry.record.extension_id == extension_id) else { return Ok(false) };
            let program = self.plugins.extensions[index].program.clone();
            #[cfg(not(target_arch = "wasm32"))]
            if program.is_some() {
                let expected = self.plugins.extensions[index].native_registration.as_ref().ok_or("native extension registration missing")?;
                let registration = semio_renderer_wgpu_program_bridge::set_native_extension_program_enabled(extension_id, expected, enabled)?;
                self.plugins.extensions[index].native_registration = Some(registration);
            }
            self.plugins.extensions[index].enabled = enabled;
            #[cfg(target_arch = "wasm32")]
            semio_renderer_wgpu_program_bridge::set_extension_program_enabled(extension_id, enabled);
            if enabled {
                let label = self.plugins.extensions[index].record.label.resolve(self.prefs.active_terminology(), self.prefs.active_locale());
                semio_ui_retained_tree::reconcile::register_extension_host(extension_id, label, |_| Vec::new());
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
        let was_running = self.plugins.extensions[index].program.is_some();
        if was_running {
            #[cfg(target_arch = "wasm32")]
            semio_renderer_wgpu_program_bridge::retire_js_extension(extension_id).await?;
            #[cfg(not(target_arch = "wasm32"))]
            {
                let registration = self.plugins.extensions[index].native_registration.as_ref().ok_or("native extension registration missing")?;
                semio_renderer_wgpu_program_bridge::retire_native_extension_registration(extension_id, registration)?;
                self.plugins.extensions[index].native_registration = None;
            }
            self.plugins.plugins.retain(|entry| entry.plugin_id != extension_id);
            self.plugins.extensions[index].program = None;
            self.plugins.extensions[index].load_status = semio_renderer_wgpu_shell_plugins::ShellExtensionLoadStatus::Available;
            semio_ui_retained_tree::reconcile::retire_extension_host(extension_id);
        }
        let removed = self.plugins.extension_store(serde_json::json!({ "op": "extension-store-uninstall", "extensionId": extension_id })).await.and_then(|answer| {
            (answer.get("extensionId").and_then(serde_json::Value::as_str) == Some(extension_id)).then_some(()).ok_or_else(|| format!("extension store did not confirm removal of {extension_id}"))
        });
        if let Err(error) = removed {
            if was_running {
                let recovery = async {
                    #[cfg(target_arch = "wasm32")]
                    self.plugins.verify_browser_extension_record(&record).await?;
                    self.plugins.load_extension_record(record, self.prefs.active_terminology(), self.prefs.active_locale()).await
                }.await;
                self.as_session().sync_dock_tabs();
                self.as_window_actions().push_contributions().await?;
                self.as_window_actions().refresh_ui(UiDirtyScope::Full).await?;
                if let Err(recovery) = recovery {
                    return Err(format!("{error}; recovery failed: {recovery}"));
                }
            }
            return Err(error);
        }
        self.plugins.extensions.remove(index);
        self.as_session().sync_dock_tabs();
        self.as_window_actions().push_contributions().await?;
        self.as_window_actions().refresh_ui(UiDirtyScope::Full).await?;
        Ok(true)
    }

    /// 📇️ ticket §5/§6 — "/spaces/{id}/studio" keeps the pre-existing studio behaviour (the ONLY
    /// behaviour this route had before this lane); a bare "/spaces/{id}" now opens the `s.space`
    /// artifact-index app instead, mirroring the React shell's `applyShellUri` (`📓️w2-c-report.md`).
    ///
    /// 🧭️ Pin before the async switch so a concurrent chrome sync cannot boot the demo example over
    /// an explicit `/spaces/:id` route.
    ///
    /// 🎠️ H3-wgpu-native — `load_app_document_pack` is now async.
    pub fn apply_shell_uri<'a>(&'a mut self, uri: &'a str) -> ShellTurn<'a, Result<(), String>> {

        shell_turn(async move {
            let path = uri.split('?').next().unwrap_or(uri);
            if path.trim_end_matches('/') == "/hub" {
                self.opening.route_not_found = None;
                self.directory.hub_workspace_open = true;
                self.directory.project_verified_hub_authority();
                if self.directory.hub_workspace.session.phase == HubSessionPhase::SignedIn {
                    self.directory.start_hub_spaces_reload();
                }
                return self.as_window_actions().refresh_ui(UiDirtyScope::Full).await;
            }
            let not_found = self.opening.note_shell_route(path);
            if not_found {
                return self.as_window_actions().refresh_ui(UiDirtyScope::Full).await;
            }
            let Some(cfg) = self.plugins.host_config() else {
                return Ok(());
            };
            let raw = path.strip_prefix("/spaces/").map(|value| value.trim_end_matches('/').to_string()).filter(|value| !value.is_empty());
            if raw.is_none() {
                self.opening.open_space_id = None;
                if self.docs.session.as_ref().map(|session| session.app.id.as_str()) != Some(cfg.landing_app_id) {
                    self.switch_to_managed_app(cfg.landing_app_id, None).await?;
                }
                return Ok(());
            }
            let raw = raw.expect("space route");
            let space_route = match raw.split_once('/') {
                Some((id, "studio")) => (id.to_string(), true),
                _ => (raw.clone(), false),
            };
            let space_id = space_route.0;
            if !space_route.1 {
                self.opening.open_space_id = Some(space_id.clone());
                let host_program = self.plugins.plugins.iter().find(|program| program.plugin_id == cfg.plugin_id).cloned();
                let space_index = host_program.as_ref().and_then(program_space_index);
                let space_app = host_program
                    .as_ref()
                    .and_then(|program| find_space_index_app(program, semio_framework::manifest::AppRole::Editor).or_else(|| find_space_index_app(program, semio_framework::manifest::AppRole::Viewer)))
                    .cloned();
                let (Some(space_index), Some(space_app)) = (space_index, space_app) else {
                    debug_log(&format!("[TRACE] wgpu shell apply_shell_uri: the host plugin names no space index app (os.space-index) — not loaded yet"));
                    return Ok(());
                };
                self.as_window_actions().switch_to_app(cfg.plugin_id, space_app).await?;
                let (bindings, surface) = self.opening.default_bindings_for_current_session(&self.directory, &self.docs);
                return self.open_document(SPACE_INDEX_DOCUMENT_ID.to_string(), space_index.document_schema, bindings, surface, None).await;
            }
            let studio_changed = self.opening.open_space_id.as_deref() != Some(space_id.as_str());
            self.opening.open_space_id = Some(space_id.clone());
            self.switch_to_managed_app(cfg.host_app_id, None).await?;
            if !studio_changed {
                return Ok(());
            }
            let session = self.docs.session.clone().ok_or("space session missing")?;
            let program = self.plugins.plugins.iter().find(|entry| entry.plugin_id == session.plugin_id).ok_or("space program missing")?;
            let action = ActionDescriptor { controller_id: session.app.controller_id.clone(), action: "openSpace".into(), args: semio_renderer_wgpu_host_base::action_args_json!({ "spaceId": space_id }) };
            let action_json = serde_json::to_string(&action).map_err(|err| err.to_string())?;
            let result = program.handle_action(session.instance_id, &action_json, &session.view_state).await.map_err(|refusal| self.prefs.note_refused_open(refusal, &mut self.chrome))?;
            if result.requested_effects.iter().any(|effect| matches!(effect, semio_framework::kernel::Effect::LoadOperationDocument { .. })) {
                self.queue_space_route_loads(&session, result.requested_effects)?;
            } else {
                for effect in &result.requested_effects {
                    if let semio_framework::kernel::Effect::LoadDocument { pack, spr } = effect {
                        let locale = self.prefs.active_locale();
                        if semio_renderer_wgpu_shell_surfaces::holds_agent_replacement(&mut self.chrome, locale, &session.plugin_id, session.instance_id, &[None], chrome_now_ms() as u64) { continue; }
                        program.load_app_document_pack(session.instance_id, pack, spr).await.map_err(|refusal| self.prefs.note_refused_open(refusal, &mut self.chrome))?;
                    }
                }
            }
            self.as_session().sync_session_chrome();
            self.as_window_actions().refresh_ui(UiDirtyScope::Full).await

        })

    }

}
//#endregion ShellActions
