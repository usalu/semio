//! 🪝️ `shell-window-actions` staging of `settings-and-dock-persistence`: RENDERER-WP4 steps S0 and T1, the part of the former chunk that plan Appendix B and C (re-homed by the call graph) assign to this crate.
//!
//! Members of tier-1 crates are methods of their component struct with the lower components as parameters; use-case members stay `impl ShellState` and address the components as `self.<component>.<field>`; a private item that crossed a module boundary was widened to `pub(super)`.

use super::*;
use super::staged_window_actions__identity_and_types::{document_backbone_matches, try_route_document_backbone};
#[cfg(not(target_arch = "wasm32"))]
#[path = "🎞️original-picker.rs"]
mod original_picker;
#[path = "📎️natural-picker.rs"]
mod natural_picker;
#[cfg(not(target_arch = "wasm32"))]
#[path = "🔗️linked-artifact.rs"]
mod linked_artifact;
#[cfg(not(target_arch = "wasm32"))]
#[path = "🔐️linked-catalog.rs"]
mod linked_catalog;
#[cfg(not(target_arch = "wasm32"))]
use linked_catalog::try_route_native_catalog_backbone;
#[path = "🗂️artifact-dialog.rs"]
mod artifact_dialog;

//#region ShellLifecycle
impl<'ctx> WindowActionsCtx<'ctx> {
    /// 🎠️ terra-shell-unpark — this used to synchronously drive the kernel
    /// round trip right here. Unlike the two `glue.rs` call sites, `ShellState`
    /// has no `Weak<RefCell<AppRuntime>>` to re-borrow after the `.await` (only
    /// `AppRuntime` carries `self_weak`), which is exactly why an earlier packet
    /// left this one alone rather than force a borrow that doesn't exist. It
    /// doesn't need one: nothing here mutates shell state after firing, only logs
    /// on failure, so `plugin` (`ProgramBridgeEntry` is `Clone`) and the already-
    /// owned `pack`/`spr` from the matched `Effect` are enough to detach this into
    /// a fully self-contained `spawn_app_task` future — `queue_host_effects`
    /// itself stays a plain, non-async `fn`.
    ///
    /// 💡️ Slice D — the host-owned ephemeral inference port. The program named only an
    /// intent; this shell resolves the document scope, checks the execution-target lease,
    /// and drives the whole lifecycle itself. It never writes the document.
    ///
    /// 📥️ The extension door. This used to fire a DETACHED `spawn_app_task` and throw the
    /// answer away — so the `flowEvalResolve` the answer arms never reached the shell and
    /// the chain stopped after exactly one evaluate (ticket
    /// 26/09/09/PROCEDURAL-3D-END-TO-END). React's `dispatchInvokeExtensionEffect`
    /// publishes the response through `applyHostEffects`; this parks the request for the
    /// flush below, which owns `&mut self` and can do the same.
    ///
    /// ⬇️ Every plugin's export door. This arm did not exist: a `DownloadMediaExport` fell
    /// into the loud drop below, so no plugin could export ANYTHING on this renderer while
    /// React's shell was saving the same export as corrupt base64 text (ticket
    /// 26/09/09/PROCEDURAL-3D-END-TO-END, `📓️io-surface-2026-09-13.md` §7.3).
    ///
    /// 📤️ Every plugin's IMPORT door. This arm did not exist either, and the only
    /// `requestFileOpen` reader this shell had read it out of a document MUTATION payload
    /// no producer in the repo emits — so `Import Document…` reached the guest, the guest
    /// emitted its effect, and the user never saw a picker (ticket
    /// 26/09/09/PROCEDURAL-3D-END-TO-END, `📓️wgpu-end-to-end-verification-2026-09-14.md` §C).
    /// Parked, never opened here: a picker ends on a user gesture and this funnel is a
    /// plain `fn`; `drain_deferred_actions` owns the `&mut self` the pick needs.
    pub fn queue_host_effects(&mut self, controller_id: &str, effects: Vec<semio_framework::kernel::Effect>) {
        self.queue_owned_host_effects(controller_id, effects, None);
    }

    /// 🪪️ Retains the exact originating app for deferred guest callbacks.
    pub fn queue_owned_host_effects(&mut self, controller_id: &str, effects: Vec<semio_framework::kernel::Effect>, action_owner: Option<(String, u32)>) {
        self.queue_operation_host_effects(controller_id, effects, action_owner, None);
    }

    /// 🎫 Preserves the issuing operation across deferred host effects.
    pub fn queue_operation_host_effects(&mut self, controller_id: &str, effects: Vec<semio_framework::kernel::Effect>, action_owner: Option<(String, u32)>, operation: Option<u64>) {
        self.queue_command_receipt_host_effects(controller_id, effects, action_owner, operation, None, None);
    }

    /// 🪪️ Retains a correlated command generation across deferred effects.
    pub fn queue_command_receipt_host_effects(&mut self, controller_id: &str, effects: Vec<semio_framework::kernel::Effect>, action_owner: Option<(String, u32)>, operation: Option<u64>, command_receipt: Option<(u64, u64)>, dialog_origin: Option<semio_renderer_wgpu_shell_chrome_state::ChromeDialogOrigin>) {
        if effects.is_empty() { return; }
        let backbone_binding = self.sync.sync_channel.as_ref().map(|channel| channel.binding_generation);
        let origins = semio_renderer_wgpu_shell_surfaces::replacement_origins(&effects);
        if let Some((plugin, instance)) = action_owner.clone().or_else(|| self.document_effect_session()).filter(|_| !origins.is_empty()) {
            let locale = self.prefs.active_locale();
            if semio_renderer_wgpu_shell_surfaces::holds_agent_replacement(&mut self.chrome, locale, &plugin, instance, &origins, chrome_now_ms() as u64) { return; }
        }
        #[cfg(not(target_arch = "wasm32"))]
        let clipboard_pending = self.docs.native_clipboard.pending();
        #[cfg(target_arch = "wasm32")]
        let clipboard_pending = false;
        let batch = DeferredHostEffects {
            operation,
            command_receipt,
            backbone_binding,
            backbone_retry: None,
            session: self.document_effect_session(),
            action_owner,
            dialog_origin,
            controller_id: controller_id.into(),
            effects: effects.into_iter(),
            cause: self.chrome.chrome_build.agent.replacement_guard.current(),
        };
        if clipboard_pending || self.settle.deferred_document_load.is_some() || self.settle.held_host_continuation.is_some() || !self.settle.held_host_effects.is_empty() {
            self.settle.held_host_effects.push_back(batch);
            return;
        }
        self.apply_host_effects_until_load(batch, true);
    }

    fn document_effect_session(&self) -> Option<(String, u32)> {
        self.docs.session.as_ref().map(|session| (session.plugin_id.clone(), session.instance_id))
    }

    /// 🧭️ Advances one document-load boundary before releasing its dependent effects.
    pub fn poll_deferred_document_effects(&mut self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        if self.docs.native_clipboard.pending() { return false; }
        let owner = self.document_effect_session();
        self.settle.document_load_operations.bind(owner);
        let Some(load) = self.settle.deferred_document_load.take() else {
            #[cfg(not(target_arch = "wasm32"))]
            if let Some(batch) = self.settle.held_host_continuation.as_ref().or_else(|| self.settle.held_host_effects.front()) {
                if batch.session == self.document_effect_session() && !self.docs.native_clipboard.is_bound()
                    && matches!(batch.backbone_retry.as_ref().or_else(|| batch.effects.as_slice().first()), Some(semio_framework::kernel::Effect::ClipboardWrite { .. })) { return false; }
            }
            let Some(batch) = self.settle.held_host_continuation.take().or_else(|| self.settle.held_host_effects.pop_front()) else { return false; };
            if batch.session == self.document_effect_session() {
                self.apply_caused_host_effects(batch);
            }
            return true;
        };
        match load {
            DeferredDocumentLoad::Queued { pack, spr, origin, following } => {
                let Some((plugin_id, instance_id)) = self.document_effect_session() else { return true; };
                if following.session.as_ref().is_none_or(|(id, instance)| id != &plugin_id || *instance != instance_id) {
                    return true;
                }
                if origin.as_ref().is_some_and(|origin| origin.receiver != instance_id) {
                    return true;
                }
                let Some(plugin) = self.plugins.plugins.iter().find(|entry| entry.plugin_id == plugin_id).cloned() else { return true; };
                let operation = match origin.as_ref() {
                    Some(origin) => {
                        let (Ok(operation), Ok(generation)) = (origin.operation.parse::<u64>(), origin.generation.parse::<u64>()) else { return true; };
                        if operation.to_string() != origin.operation || generation.to_string() != origin.generation { return true; }
                        Some(semio_renderer_wgpu_shell_surfaces::DocumentLoadOperation { plugin: plugin_id.clone(), instance: instance_id, operation, generation })
                    }
                    None => None,
                };
                let cancel = match operation.as_ref().map(|key| self.settle.document_load_operations.reserve(key.clone())).transpose() {
                    Ok(cancel) => cancel,
                    Err(error) => { self.prefs.note_dispatch_fault(error, &mut self.chrome); return true; }
                };
                if cancel.as_ref().is_some_and(|cancel| cancel.load(std::sync::atomic::Ordering::Acquire)) {
                    if let Some(operation) = &operation { self.settle.document_load_operations.finish(operation, false); }
                    return true;
                }
                let (sender, completion) = std::sync::mpsc::channel();
                let load = async move {
                    let result = match (origin, cancel) {
                        (Some(origin), Some(cancel)) => plugin.load_operation_document_pack(instance_id, &pack, &spr, &origin, &cancel).await,
                        _ => plugin.load_app_document_pack(instance_id, &pack, &spr).await,
                    };
                    let _ = sender.send(result);
                };
                #[cfg(not(target_arch = "wasm32"))]
                self.settle.submit_shell_io_future(async move { load.await; ShellIoCompletion::Finished });
                #[cfg(target_arch = "wasm32")]
                semio_renderer_wgpu_host_base::spawn_app_task(load);
                self.settle.deferred_document_load = Some(DeferredDocumentLoad::Loading { completion, operation, following });
            }
            DeferredDocumentLoad::Loading { operation, following, .. } if following.session != self.document_effect_session() => {
                if let Some(operation) = &operation {
                    if let Some(plugin) = self.plugins.plugins.iter().find(|plugin| plugin.plugin_id == operation.plugin) {
                        plugin.cancel_operation_document_load(operation.instance, operation.operation, operation.generation);
                    }
                    self.settle.document_load_operations.finish(operation, false);
                }
            }
            DeferredDocumentLoad::Loading { completion, operation, following } => match completion.try_recv() {
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    self.settle.deferred_document_load = Some(DeferredDocumentLoad::Loading { completion, operation, following });
                    return false;
                }
                Ok(Ok(())) => {
                    let cancelled = operation.as_ref().is_some_and(|operation| self.settle.document_load_operations.finish(operation, true));
                    if cancelled {
                        let code = "interactive-job.cancellation-already-finished";
                        if let Some((en, de)) = semio_framework::kernel::framework_fault_notice(code) {
                            let text = semio_ui_locale::LocalizedLabel::native(en, de).resolve(self.prefs.active_terminology(), self.prefs.active_locale()).to_string();
                            self.chrome.show_transient_notice(text, semio_framework::Severity::Warning, Some(code));
                        }
                    }
                    self.settle.owe_refresh(UiDirtyScope::Full);
                    if let Some((plugin_id, instance_id)) = &following.session { self.chrome.chrome_build.agent.settle_agent_follow_ups(plugin_id, *instance_id, true); }
                    self.apply_caused_host_effects(following);
                }
                Ok(Err(error)) => {
                    if let Some((plugin_id, instance_id)) = &following.session { self.chrome.chrome_build.agent.settle_agent_follow_ups(plugin_id, *instance_id, false); }
                    let cancelled = operation.as_ref().is_some_and(|operation| self.settle.document_load_operations.finish(operation, false));
                    if !cancelled || !(error.text.contains("document.load-cancelled") || error.text.contains("AbortError")) {
                        let _ = self.prefs.note_refused_open(error, &mut self.chrome);
                    }
                }
                _ => { if let Some(operation) = &operation { self.settle.document_load_operations.finish(operation, false); } }
            },
        }
        true
    }

    /// 🔗️ The shell's one way out to a link: the page on the browser build, the operating system natively.
    pub fn open_external_link(&mut self, address: String) {
        let locale = self.prefs.active_locale();
        let text = |(en, de): (&'static str, &'static str)| match locale { Locale::En => en, Locale::De => de };
        if !ui_host::is_external_link(&address) {
            self.chrome.show_transient_notice(text(ui_host::EXTERNAL_LINK_REFUSED_NOTICE), semio_framework::Severity::Warning, Some("shell.externalLink.refused"));
            return;
        }
        #[cfg(target_arch = "wasm32")]
        self.settle.submit_shell_io_future(async move {
            if !semio_renderer_wgpu_shell_doc_open::open_external_link_in_page(&address).await {
                debug_log("[TRACE] wgpu shell: the page did not open an external link");
            }
            ShellIoCompletion::Finished
        });
        #[cfg(not(target_arch = "wasm32"))]
        if ui_host::open_external_link(&address).is_err() {
            self.chrome.show_transient_notice(text(ui_host::EXTERNAL_LINK_FAILED_NOTICE), semio_framework::Severity::Error, Some("shell.externalLink.failed"));
        }
    }

    fn apply_caused_host_effects(&mut self, batch: DeferredHostEffects) {
        let previous = self.chrome.chrome_build.agent.replacement_guard.enter(batch.cause);
        self.apply_host_effects_until_load(batch, false);
        self.chrome.chrome_build.agent.replacement_guard.enter(previous);
    }

    fn apply_host_effects_until_load(&mut self, batch: DeferredHostEffects, _from_dispatch: bool) {
        let DeferredHostEffects { operation, command_receipt, backbone_binding, mut backbone_retry, session, action_owner, dialog_origin, controller_id, mut effects, .. } = batch;
        #[cfg(target_arch = "wasm32")]
        let _ = &session;
        let controller_id = controller_id.as_str();
        loop {
            #[cfg(not(target_arch = "wasm32"))]
            if !_from_dispatch && !self.docs.native_clipboard.is_bound()
                && matches!(backbone_retry.as_ref().or_else(|| effects.as_slice().first()), Some(semio_framework::kernel::Effect::ClipboardWrite { .. })) {
                self.settle.held_host_continuation = Some(DeferredHostEffects { operation, command_receipt, backbone_binding, backbone_retry: None, session: self.document_effect_session(), action_owner, dialog_origin, controller_id: controller_id.into(), effects, cause: self.chrome.chrome_build.agent.replacement_guard.current() });
                return;
            }
            let Some(effect) = backbone_retry.take().or_else(|| effects.next()) else { break };
            match effect {
                semio_framework::kernel::Effect::SetActiveTool { tool_id } => {
                    let active = (!tool_id.is_empty()).then_some(tool_id.as_str());
                    if let Some(scope) = self.docs.write_active_tool(|session| session.app.controller_id == controller_id && action_owner.as_ref().is_none_or(|(plugin, instance)| session.plugin_id == *plugin && session.instance_id == *instance), active) {
                        self.settle.owe_refresh(scope);
                    }
                }
                semio_framework::kernel::Effect::SetActiveUtility { window_id, utility_id } => {
                    let utility = (!utility_id.is_empty()).then_some(utility_id.as_str());
                    let Some(owner) = self.docs.activation_owner(|session| {
                        session.app.controller_id == controller_id && action_owner.as_ref().is_none_or(|(plugin, instance)| session.plugin_id == *plugin && session.instance_id == *instance)
                    }) else {
                        continue;
                    };
                    let Some((pane_owner, _)) = self.dock.utility_owner(self.docs, self.plugins, &window_id, utility) else {
                        continue;
                    };
                    if std::ptr::eq(pane_owner, owner) {
                        self.windows.set_active_utility(&window_id, utility, &mut self.chrome, &mut self.docs);
                    }
                }
                semio_framework::kernel::Effect::Navigate { uri } => {
                    self.opening.push_uri(uri);
                }
                semio_framework::kernel::Effect::Notify { message } => {
                    self.chrome.show_transient_notice(message, semio_framework::Severity::Info, None);
                }
                semio_framework::kernel::Effect::OpenExternalUrl { url } => {
                    self.open_external_link(url);
                }
                semio_framework::kernel::Effect::OpenDialog { dialog_id, args, .. } => {
                    let origin = dialog_origin.clone().or_else(|| {
                        let owner = self.docs.activation_owner(|session| session.app.controller_id == controller_id && action_owner.as_ref().is_none_or(|(plugin, instance)| session.plugin_id == *plugin && session.instance_id == *instance))?;
                        Some(DocumentState::dialog_origin(owner, None))
                    });
                    let Some(origin) = origin else { continue };
                    if origin.window.as_ref().is_some_and(|window| !self.windows.window_control_mounts.accepts(&window.id, window.mount.as_deref())) { continue; }
                    if let Some(request) = self.docs.chrome_dialog_request(&dialog_id, args, &self.prefs, origin) {
                        let request = self.present_kept_artifact_dialog(request, "", 0);
                        self.chrome.chrome_build.open_dialog(request);
                    } else {
                        debug_log(&format!("[TRACE] wgpu shell ignored unknown dialog {dialog_id}"));
                    }
                }
                semio_framework::kernel::Effect::LoadDocument { pack, spr } => {
                    self.settle.deferred_document_load = Some(DeferredDocumentLoad::Queued {
                        pack, spr, origin: None,
                        following: DeferredHostEffects {
                            operation,
                            command_receipt,
                            backbone_binding,
                            backbone_retry: None,
                            session: self.document_effect_session(),
                            action_owner,
                            dialog_origin,
                            controller_id: controller_id.into(),
                            effects,
                            cause: self.chrome.chrome_build.agent.replacement_guard.current(),
                        },
                    });
                    return;
                }
                semio_framework::kernel::Effect::LoadOperationDocument { pack, spr, origin } => {
                    self.settle.deferred_document_load = Some(DeferredDocumentLoad::Queued {
                        pack, spr, origin: Some(origin),
                        following: DeferredHostEffects {
                            operation,
                            command_receipt,
                            backbone_binding,
                            backbone_retry: None,
                            session: self.document_effect_session(),
                            action_owner,
                            dialog_origin,
                            controller_id: controller_id.into(),
                            effects,
                            cause: self.chrome.chrome_build.agent.replacement_guard.current(),
                        },
                    });
                    return;
                }
                semio_framework::kernel::Effect::DispatchAction { action: dispatch_action_id, args, delay_ms, .. } => {
                    let action = ActionDescriptor { controller_id: controller_id.to_string(), action: dispatch_action_id, args };
                    let cause = self.chrome.chrome_build.agent.replacement_guard.current();
                    if delay_ms > 0 { self.settle.deferred_actions.push_at(semio_renderer_wgpu_shell_async::chrome_now_ms() + delay_ms as f64, action, action_owner.clone(), cause); }
                    else { self.settle.deferred_actions.push_caused(action, action_owner.clone(), cause); }
                }
                semio_framework::kernel::Effect::RequestMediaFrames { accept, frame_action, done_action, fallback_action, sample_stride, max_frames, max_long_edge_px, fps_hint, payload, args, .. } => {
                    let Some(owner) = action_owner.clone().or_else(|| self.document_effect_session()) else { continue };
                    for action in [&frame_action, &done_action, &fallback_action] {
                        self.chrome.chrome_build.agent.replacement_guard.follow_action(controller_id, action);
                    }
                    #[cfg(not(target_arch = "wasm32"))]
                    {
                        let controller_id = controller_id.to_string();
                        let args = optional_dsl_value_as_json(args);
                        self.settle.submit_shell_io_future(async move {
                            let frames = request_media_frames(&controller_id, &accept, &frame_action, &done_action, &fallback_action, sample_stride, max_frames, max_long_edge_px, fps_hint, payload.as_deref(), args).await;
                            ShellIoCompletion::MediaFrames { owner, controller_id, frames }
                        });
                    }
                    #[cfg(target_arch = "wasm32")]
                    {
                        let frames = request_media_frames(controller_id, &accept, &frame_action, &done_action, &fallback_action, sample_stride, max_frames, max_long_edge_px, fps_hint, payload.as_deref(), optional_dsl_value_as_json(args));
                        self.opening.begin_media_frames_transfer(controller_id.to_string(), frames, owner);
                    }
                }
                semio_framework::kernel::Effect::SendMessage { target: semio_framework::kernel::MessageEndpoint::Backbone { uri }, payload, origin } => {
                    let outcome =
                        self.sync.sync_channel.as_ref().ok_or_else(|| "document-backbone effect has no active shell owner".to_string()).and_then(|channel| {
                            if !document_backbone_matches(&channel.plugin_id, channel.instance_id, channel.binding_generation, action_owner.as_ref(), backbone_binding) {
                                return Err("document-backbone effect does not own the active app and binding".into());
                            }
                            #[cfg(not(target_arch = "wasm32"))]
                            if let Some((owner, origin)) = action_owner.as_ref().zip(origin.as_ref()) {
                                if let Some(transfer) = self.opening.import_transfers.iter_mut().find(|transfer|
                                    &transfer.owner == owner && transfer.native_catalog.as_ref().is_some_and(|catalog| catalog.is_operation(origin.operation))
                                ) {
                                    let catalog = transfer.native_catalog.as_mut().expect("identified catalog transfer");
                                    let sequence = transfer.pick_sequence.as_deref().ok_or("native catalog mutation has no witnessed pick")?;
                                    if !catalog.owns_operation(origin.operation, origin.admission_generation) || uri != channel.actor_uri {
                                        return Err("native catalog mutation changed its admitted operation".into());
                                    }
                                    let scope = channel.native_catalog_scope(&catalog.picked.destination, owner, sequence, origin.operation, origin.admission_generation)
                                        .ok_or("native catalog mutation changed its mounted document actor")?;
                                    if document_backbone_drain(&channel.actor_uri, &uri, &payload, Some(origin))? {
                                        catalog.drain();
                                        return Ok(None);
                                    }
                                    return try_route_native_catalog_backbone(&channel.cmd_tx, channel.atomic_port.as_ref(), scope, catalog, payload);
                                }
                            }
                            if document_backbone_drain(&channel.actor_uri, &uri, &payload, origin.as_ref())? {
                                if action_owner.is_none() { return Err("document-backbone operation drain has no issuing app".into()); }
                                return Ok(None);
                            }
                            try_route_bound_document_backbone(channel, &uri, payload)
                        });
                    match outcome {
                        Ok(None) => {}
                        Ok(Some(payload)) => {
                            let retry = semio_framework::kernel::Effect::SendMessage {
                                target: semio_framework::kernel::MessageEndpoint::Backbone { uri }, payload, origin,
                            };
                            self.settle.held_host_continuation = Some(DeferredHostEffects {
                                operation, command_receipt, backbone_binding, backbone_retry: Some(retry),
                                session: self.document_effect_session(), action_owner, dialog_origin, controller_id: controller_id.into(), effects,
                                cause: self.chrome.chrome_build.agent.replacement_guard.current(),
                            });
                            return;
                        }
                        Err(error) => self.sync.sync_terminal_fault = Some(error),
                    }
                }
                #[cfg(not(target_arch = "wasm32"))]
                semio_framework::kernel::Effect::RequestServiceOperation {owner,service_id,action,payload} => {
                    self.open_service_port(&owner,&service_id,&action,payload);
                }
                #[cfg(not(target_arch = "wasm32"))]
                semio_framework::kernel::Effect::LinkResolve { req, link } => {
                    let Some(owner) = action_owner.clone().or_else(|| session.clone()) else { continue; };
                    if !self.settle.can_submit_shell_io() {
                        self.settle.held_host_continuation = Some(DeferredHostEffects {
                            operation, command_receipt, backbone_binding,
                            backbone_retry: Some(semio_framework::kernel::Effect::LinkResolve { req, link }),
                            session, action_owner, dialog_origin, controller_id: controller_id.into(), effects,
                            cause: self.chrome.chrome_build.agent.replacement_guard.current(),
                        });
                        return;
                    }
                    self.start_linked_artifact_read(owner, session.clone(), controller_id.into(), req.0, link);
                }
                semio_framework::kernel::Effect::InvokeExtension { req, extension_id, capability, request_json, .. } => {
                    self.chrome.chrome_build.agent.replacement_guard.follow_request(req.0);
                    self.plugins.pending_extension_invocations.push(PendingExtensionInvocation { req: req.0, extension_id, capability, request_json });
                }
                semio_framework::kernel::Effect::DownloadMediaExport { filename, mime_type, data, encoding } => {
                    #[cfg(target_arch = "wasm32")]
                    download_media_export(&filename, &mime_type, &data, encoding.as_deref());
                    #[cfg(not(target_arch = "wasm32"))]
                    {
                        let _ = mime_type;
                        let authority = action_owner.as_ref().or(session.as_ref());
                        let owner = self.docs.activation_owner(|source| source.app.controller_id == controller_id && authority.is_some_and(|(plugin, instance)| source.plugin_id == *plugin && source.instance_id == *instance));
                        let target = owner.and_then(|source| self.plugins.plugins.iter().find(|program| program.plugin_id == source.plugin_id && !self.plugins.suppressed_native_plugins.contains(&program.plugin_id))
                            .map(|program| (program.clone(), source.app.id.clone(), source.instance_id)));
                        let started = target.is_some_and(|(program, app, instance)| self.opening.start_effect_media_save(program, app, instance, filename, data, encoding));
                        if started { self.settle.owe_settle(); }
                        else {
                            let message = if self.prefs.locale_id == "de" { "Die Datei konnte nicht gespeichert werden." } else { "The file could not be saved." };
                            self.chrome.show_transient_notice(message.to_owned(), semio_framework::Severity::Warning, Some("shell.media.export-refused"));
                        }
                    }
                }
                semio_framework::kernel::Effect::IconRenderExport { items } => {
                    self.opening.enqueue_icon_export(items);
                }
                semio_framework::kernel::Effect::PublishEvent { topic, payload } if topic == crate::artifact_access::ARTIFACT_REQUEST_TOPIC_V1 => {
                    let (owner, instance) = action_owner.clone().or_else(|| self.document_effect_session()).unwrap_or_else(|| (controller_id.to_string(), 0));
                    let capabilities = semio_renderer_wgpu_host_base::plugin_catalog::plugin_catalog_v1().plugins.iter().find(|row| row.plugin_id == owner).map(|row| row.capabilities.clone()).unwrap_or_default();
                    let mut replies = Vec::new();
                    semio_framework_async::poll::resolve_ready(crate::artifact_access::answer_artifact_request_v1(&payload, &format!("{owner}:{instance}"), &capabilities, None::<&mut crate::artifact_access::NoArtifactPortV1>, &mut |reply| {
                        replies.push(reply);
                        true
                    }, &|_| false));
                    for reply in replies {
                        let action = ActionDescriptor { controller_id: controller_id.to_string(), action: reply.action, args: Some(reply.args) };
                        if let Some(owner) = action_owner.clone() { self.settle.deferred_actions.push_owned(action, owner); } else { self.settle.deferred_actions.push(action); }
                    }
                }
                semio_framework::kernel::Effect::VideoRenderExport { filename, program } => {
                    let owner = self.docs.session.as_ref().map_or_else(|| controller_id.to_string(), |session| session.plugin_id.clone());
                    let capabilities = semio_renderer_wgpu_host_base::plugin_catalog::plugin_catalog_v1().plugins.iter().find(|row| row.plugin_id == owner).map(|row| row.capabilities.clone()).unwrap_or_default();
                    self.opening.enqueue_video_render(filename, &owner, &capabilities, program, &mut self.chrome, self.prefs.locale_id == "de");
                }
                semio_framework::kernel::Effect::RequestFileOpen { accept, read_as, import_action, args, multiple, max_file_bytes, .. } => {
                    let Some(owner) = action_owner.clone().or_else(|| self.document_effect_session()) else { continue };
                    self.chrome.chrome_build.agent.replacement_guard.follow_action(controller_id, &import_action);
                    #[cfg(target_arch = "wasm32")]
                    {
                        if self.queue_natural_file(controller_id, &import_action, args.as_ref(), multiple, max_file_bytes, &owner) { continue; }
                        let target = ActionDescriptor { controller_id: controller_id.to_string(), action: import_action.clone(), args: None };
                        let Some(session) = self.docs.action_session_for_owner(&target, self.plugins, Some((&owner.0, owner.1))) else { continue };
                        let vector_picture_maximum_pixels = session.app.vector_picture_maximum_pixels(&import_action);
                        let begin = ActionDescriptor { controller_id: controller_id.to_string(), action: semio_framework::kernel::BEGIN_IMPORT_PICK_ACTION_ID.into(), args: None };
                        let enabled = self.docs.action_session_for_owner(&begin, self.plugins, Some((&owner.0, owner.1)))
                            .is_some_and(|session| session.app.actions.iter().any(|action| action.id == semio_framework::kernel::BEGIN_IMPORT_PICK_ACTION_ID));
                        let args = if enabled {
                            let Some(sequence) = self.opening.pick_schedule.allocate(&owner, true) else { continue };
                            self.opening.pending_pick_begins.push((owner.clone(), controller_id.to_string(), sequence.clone()));
                            Some(semio_renderer_wgpu_shell_doc_open::pick_sequence_args(args, &sequence))
                        } else { args };
                        self.opening.pending_file_opens.push(PendingFileOpen { owner, controller_id: controller_id.to_string(), accept, read_as, import_action, args, multiple, max_file_bytes, vector_picture_maximum_pixels, pick_guarded: enabled });
                        if enabled { self.opening.submit_pending_file_opens(self.settle); }
                    }
                    #[cfg(not(target_arch = "wasm32"))]
                    {
                        if self.queue_original_media(controller_id, args.as_ref(), &accept, &owner, operation, command_receipt) { continue; }
                        if self.queue_natural_file(controller_id, &import_action, args.as_ref(), multiple, max_file_bytes, &owner) { continue; }
                        let begin = ActionDescriptor { controller_id: controller_id.to_string(), action: semio_framework::kernel::BEGIN_IMPORT_PICK_ACTION_ID.into(), args: None };
                        let enabled = self.docs.action_session_for_owner(&begin, self.plugins, Some((&owner.0, owner.1)))
                            .is_some_and(|session| session.app.actions.iter().any(|action| action.id == semio_framework::kernel::BEGIN_IMPORT_PICK_ACTION_ID));
                        if enabled {
                            if let Some(sequence) = self.opening.pick_schedule.allocate(&owner, true) {
                                let args = Some(semio_renderer_wgpu_shell_doc_open::pick_sequence_args(args, &sequence));
                                self.opening.pending_guarded_file_opens.push((semio_renderer_wgpu_shell_doc_open::PendingFileOpen { owner, controller_id: controller_id.to_string(), accept, read_as, import_action, args, multiple, max_file_bytes, vector_picture_maximum_pixels: None, pick_guarded: true }, sequence));
                            }
                            continue;
                        }
                        let schema = semio_renderer_wgpu_shell_doc_open::native_catalog_schema_for(self.docs, self.plugins, &owner, controller_id, &import_action);
                        let request = PendingFileOpen { owner, controller_id: controller_id.to_string(), accept, read_as, import_action, args, multiple, max_file_bytes, vector_picture_maximum_pixels: None, pick_guarded: false };
                        if schema.is_some() && self.opening.can_start_native_catalog_read() {
                            let owner = request.owner.clone();
                            let document = self.sync.sync_channel.as_ref().and_then(|channel| channel.native_catalog_document_for(&owner));
                            self.opening.start_native_catalog_read(owner, None, document, move |progress| async move {
                                semio_renderer_wgpu_shell_doc_open::request_native_action_import(request, schema, None, None, Some(progress)).await
                            });
                            self.settle.owe_settle();
                        } else {
                            self.settle.submit_shell_io_future(async move {
                                ShellIoCompletion::Import(semio_renderer_wgpu_shell_doc_open::request_native_action_import(request, schema, None, None, None).await)
                            });
                        }
                    }
                }
                semio_framework::kernel::Effect::ClipboardWrite { fragment } => {
                    self.docs.workspace_clipboard = Some(fragment);
                    #[cfg(not(target_arch = "wasm32"))]
                    {
                        let bound = self.docs.native_clipboard.is_bound();
                        self.docs.native_clipboard.wrote(bound);
                        if bound && !effects.as_slice().is_empty() {
                            self.settle.held_host_continuation = Some(DeferredHostEffects { operation, command_receipt, backbone_binding, backbone_retry: None, session: self.document_effect_session(), action_owner, dialog_origin, controller_id: controller_id.into(), effects, cause: self.chrome.chrome_build.agent.replacement_guard.current() });
                            return;
                        }
                    }
                }
                semio_framework::kernel::Effect::OpenWindow { kind, params, .. } => {
                    use semio_framework_value::DslValue;
                    let text = |key: &str| params.get(key).and_then(DslValue::as_str).map(str::to_string);
                    let mut focus = vec![(semio_framework::FOCUS_WINDOW_ARG_KIND.to_string(), DslValue::String(kind.0.clone()))];
                    if let Some(fallback) = text(semio_framework::FOCUS_WINDOW_ARG_FALLBACK) {
                        focus.push((semio_framework::FOCUS_WINDOW_ARG_FALLBACK.to_string(), DslValue::String(fallback)));
                    }
                    self.settle.deferred_actions.push(ActionDescriptor { controller_id: "framework".into(), action: semio_framework::FOCUS_WINDOW_ACTION_ID.into(), args: Some(DslValue::object(focus)) });
                    if let Some(seed) = text("action") {
                        let mut args: Vec<(String, DslValue)> = params.get("args").and_then(DslValue::as_object).map(|entries| entries.iter().cloned().collect()).unwrap_or_default();
                        args.retain(|(key, _)| key != "windowId" && key != "windowKindId");
                        args.push(("windowKindId".to_string(), DslValue::String(kind.0)));
                        let action = ActionDescriptor { controller_id: controller_id.to_string(), action: seed, args: Some(DslValue::object(args)) };
                        if let Some(owner) = action_owner.clone() { self.settle.deferred_actions.push_owned(action, owner); } else { self.settle.deferred_actions.push(action); }
                    }
                }
                #[cfg(target_arch = "wasm32")]
                semio_framework::kernel::Effect::PublishEvent { topic, payload } if topic == "os.on-demand.request" => match String::from_utf8(payload) {
                    Ok(request) => self.settle.deferred_actions.push(ActionDescriptor { controller_id: "framework".into(), action: "activateOnDemand".into(), args: Some(semio_framework_value::DslValue::object([("request".to_string(), semio_framework_value::DslValue::String(request))])) }),
                    Err(error) => debug_log(&format!("[TRACE] wgpu shell on-demand activation request is not text: {error}")),
                },
                other => {
                    debug_log(&format!("[TRACE] wgpu-shell effect dropped tag={other:?}"));
                }
            }
        }
    }
}

//#endregion ShellLifecycle

