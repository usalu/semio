//! 🖐 `shell-pointer` staging of `shell-actions`: RENDERER-WP5, the part of the former chunk that plan Appendix B and C, the WP4 re-homing by the call graph and the WP5 size spill assign to this crate.

use super::*;

#[cfg(not(target_arch = "wasm32"))]
#[path = "staged-preparation.rs"]
mod staged_preparation;
#[cfg(not(target_arch = "wasm32"))]
pub use staged_preparation::NativeStagedFramePreparation;

//#region ShellActions
//#region 🔖️NativeBackboneSync
impl<'ctx> PointerCtx<'ctx> {
    /// 📬️ Drains the active document actor's event stream into the plugin store and the sync
    /// badge. Called once per frame-deferred pump on both targets — the render loop already redraws
    /// continuously, so a `try_recv` poll suffices and no `EventLoopProxy` wake is needed.
    /// `RemoteMutations` are force-applied via `apply_mutations` (idempotent by operation id), which also covers
    /// idle frames where the sandboxed store never pumps its `ChannelBackbone` on its own. Returns
    /// whether anything changed. Only a change to the guest's document refreshes the guest's bodies: a
    /// status, bootstrap or conflict change republishes the host-owned Sync panel, and a presence roster
    /// is painted from shell state by the footer on the next frame. Refreshing every guest body per
    /// presence frame (ten per second per peer) held each pump for 3.4–5.6 s in a debug build and froze
    /// the shell while a peer was online (ticket 26/09/23 slice WG8, two-user gate run 15).
    ///
    /// 📇️ ticket §1/§3 — non-blocking identity bootstrap result + directory-stream/command-queue
    /// drain, folded into this same every-frame pump (glue.rs's frame loop already calls this
    /// method once per tick; adding a second call site outside this lane's lease was avoidable).
    ///
    /// 📌️ ticket §C5 item 2 — the auto check-in poll, folded into the same every-frame pump for the
    /// identical reason (no timer wheel exists in this shell; see `auto_checkin_should_fire`'s doc).
    ///
    /// 🎠️ H3-wgpu-native — `apply_mutations` now runs its plugin turn on the
    /// dedicated kernel thread instead of in-process here; `.await` is the only
    /// change this call site needs (`pump_sync_events` was already `async fn`).
    ///
    /// 👥️ ticket §5 — shell-LOCAL roster (deliberately NOT the shared kernel
    /// `ViewModel`, which still has no presence field). Rendered by
    /// `render_presence_bar` in the footer, scoped to `presence_surface`.
    ///
    /// 👥️ This connection's hub-admitted identity (actor + colour), sent once per connection.
    /// The sync actor stamps it onto outbound heartbeats itself; the shell keeps it so its
    /// board overlays leave the local actor out and paint in the hub's own colour.
    ///
    /// 👻️ Ephemeral peer previews (wire v2's uncredited preview lane) have no native
    /// wgpu shell UI yet — same documented-follow-up status as `Presence` above.
    ///
    /// 📮️ Terminal batch dispositions (accepted/transformed/rejected) have no native
    /// wgpu shell surfacing yet — `RemoteMutations`/rollback already keep document
    /// state correct; this event is purely informational until a UI is built for it.
    pub async fn pump_sync_events(&mut self) -> bool {
        use tokio::sync::broadcast::error::TryRecvError;
        #[cfg(not(target_arch = "wasm32"))]
        semio_renderer_wgpu_program_bridge::poll_native_extension_retirements();
        #[cfg(not(target_arch = "wasm32"))]
        let shell_io_changed = self.as_session().poll_shell_io() | self.as_window_actions().poll_natural_files().await | self.as_window_actions().poll_original_media().await | self.as_actions().poll_native_plugin_reload().await;
        #[cfg(target_arch = "wasm32")]
        let shell_io_changed = self.as_session().poll_shell_io()
            | self.as_window_actions().poll_natural_files().await
            | self.as_actions().poll_browser_hub_plugins()
            | self.as_actions().poll_browser_plugin_reload().await
            | self.as_actions().poll_browser_group_retirement().await;
        let link_requested = semio_renderer_wgpu_engine_board::tiled_map::take_map_open_url().map(|address| self.as_window_actions().open_external_link(address)).is_some();
        let directory_changed = self.as_frame_pumps().pump_directory_events().await || shell_io_changed || link_requested;
        #[cfg(not(target_arch = "wasm32"))]
        let directory_changed = self.as_session().poll_time_travel_progress().await || directory_changed;
        let directory_changed = self.as_frame_pumps().drain_operation_publications().await || directory_changed;
        #[cfg(not(target_arch = "wasm32"))]
        let directory_changed = {
            use semio_renderer_wgpu_program_bridge::NativeSaveOutcome;
            let (changed, completed) = self.opening.poll_media_save(&self.docs, &self.plugins, &self.prefs, self.history.history_time_travel().is_some(),
                |id, mount, source| mount.is_none_or(|mount| self.windows.window_control_mounts.accepts(id, Some(mount))) && self.dock.mounted_window(&self.docs, &self.plugins, id).is_some_and(|(owner, _)|
                    owner.plugin_id == source.plugin_id && owner.app.id == source.app.id && owner.instance_id == source.instance_id));
            if let Some((file, outcome)) = completed {
                let german = self.prefs.locale_id == "de";
                match outcome {
                    Ok(NativeSaveOutcome::Delivered) => {
                        let message = if german { format!("„{file}“ gespeichert.") } else { format!("Saved “{file}”.") };
                        self.chrome.show_transient_notice(message, semio_framework::Severity::Info, Some("shell.documentTransfer.file-saved"));
                    }
                    Ok(NativeSaveOutcome::Cancelled) => {
                        let message = if german { format!("Das Speichern von „{file}“ wurde abgebrochen.") } else { format!("Saving “{file}” was cancelled.") };
                        self.chrome.show_transient_notice(message, semio_framework::Severity::Info, Some("shell.documentTransfer.file-save-cancelled"));
                    }
                    Err(error) if error == "timeTravel.frozen" => self.prefs.note_dispatch_fault(&error, &mut self.chrome),
                    Err(message) => {
                        self.chrome.show_transient_notice(message, semio_framework::Severity::Error, Some("shell.documentTransfer.file-save-failed"));
                    }
                    Ok(NativeSaveOutcome::ReferenceRequired) => {
                        let message = if german { "Die Datei konnte nicht gespeichert werden." } else { "The file could not be saved." };
                        self.chrome.show_transient_notice(message, semio_framework::Severity::Error, Some("shell.documentTransfer.file-save-failed"));
                    }
                }
            }
            directory_changed || changed
        };
        let directory_changed = self.directory.publish_peer_time_travel_notes(&self.chrome, &self.history, &self.prefs) || directory_changed;
        let directory_changed = self.as_frame_pumps().reattach_remembered_local_folder().await || directory_changed;
        #[cfg(target_arch = "wasm32")]
        let directory_changed = self.as_session().flush_host_route_folder().await || directory_changed;
        self.as_frame_pumps().poll_auto_checkin().await;
        let directory_changed = self.as_frame_pumps().advance_document_opening().await || directory_changed;
        let directory_changed = self.as_session().advance_sync_reseed().await || directory_changed;
        if std::mem::take(&mut self.sync.sync_bootstrap_cancel) {
            let _ = self.as_actions().detach_sync_backbone_internal().await;
            self.dock.relabel_sync_tab(&self.prefs, &self.sync);
            return true;
        }
        if let Some(error) = self.sync.sync_terminal_fault.take() {
            debug_log(&format!("[TRACE] wgpu shell retired document-backbone owner after terminal fault: {error}"));
            let _ = self.as_actions().detach_sync_backbone_internal().await;
            self.sync.sync_card_kind = Some("conflict".into());
            self.dock.relabel_sync_tab(&self.prefs, &self.sync);
            return true;
        }
        let (owner, events) = {
            let Some(channel) = self.sync.sync_channel.as_mut() else {
                return directory_changed;
            };
            let mut events: Vec<ArtifactEvent> = Vec::new();
            loop {
                match channel.events.try_recv() {
                    Ok(event) => events.push(event),
                    Err(TryRecvError::Empty) | Err(TryRecvError::Closed) => break,
                    Err(TryRecvError::Lagged(_)) => continue,
                }
            }
            if events.is_empty() {
                return directory_changed;
            }
            (shell_sync_channel_owner(channel), events)
        };
        let instance_id = owner.instance_id;
        let plugin = self.plugins.plugins.iter().find(|entry| entry.plugin_id == owner.plugin_id).cloned();
        let mut changed = directory_changed;
        let mut document_changed = false;
        let mut sync_panel_changed = false;
        for event in events {
            match event {
                ArtifactEvent::RemoteMutations { envelopes } => {
                    if let Some(plugin) = plugin.as_ref() {
                        let operations = protocol::encode_envelopes(&envelopes);
                        match plugin.apply_mutations(instance_id, &operations).await {
                            Ok(()) => {
                                changed = true;
                                document_changed = true;
                            }
                            Err(error) => { let detail = self.prefs.note_refused_open(error, &mut self.chrome); debug_log(&format!("[TRACE] wgpu shell apply_mutations failed: {detail}")); },
                        }
                    }
                }
                ArtifactEvent::DocumentArchiveReplaced { archive } => {
                    self.sync.sync_bootstrap_progress = None;
                    if let Some(plugin) = plugin.as_ref() {
                        let archive = match protocol::decode_document_archive_bytes(&archive).await {
                            Ok(archive) => archive,
                            Err(error) => {
                                debug_log(&format!("[TRACE] wgpu shell recursive document archive decode failed: {error}"));
                                continue;
                            }
                        };
                        match plugin.load_app_document_archive(instance_id, &archive).await {
                            Ok(()) => {
                                self.as_session().refresh_history_snapshot().await;
                                changed = true;
                                document_changed = true;
                            }
                            Err(error) => { let detail = self.prefs.note_refused_open(error, &mut self.chrome); debug_log(&format!("[TRACE] wgpu shell load_app_document_archive failed: {detail}")); },
                        }
                    }
                }
                ArtifactEvent::BootstrapProgress { received_bytes, total_bytes, received_chunks, total_chunks } => {
                    self.sync.sync_bootstrap_progress = Some((received_bytes, total_bytes, received_chunks, total_chunks));
                    changed = true;
                    sync_panel_changed = true;
                }
                ArtifactEvent::Status(status) => {
                    if let Some(document_key) = self.sync.sync_channel.as_ref().map(|channel| shell_hub_document_key(&channel.document_key)) {
                        self.sync.publish_hub_document_status(document_key, shell_hub_remote(&status.remote));
                    }
                    self.sync.sync_link = shell_sync_link_after_status(self.sync.sync_link, &status.remote);
                    self.sync.sync_status = Some(status);
                    changed = true;
                    sync_panel_changed = true;
                }
                ArtifactEvent::RebootstrapRequired { control } => {
                    self.sync.sync_reseed = Some(ShellSyncReseed { control, pending: None, retry_at_ms: 0.0 });
                    changed = true;
                    sync_panel_changed = true;
                }
                ArtifactEvent::Presence { peers } => {
                    self.directory.presence_peers = peers;
                    changed = true;
                }
                ArtifactEvent::Conflict(message) => {
                    if let Some((code, text, severity)) = history_refusal_notice(&message.code.0, self.prefs.active_locale()).filter(|(code, _, _)| !history_refusal_is_silent(code)) {
                        self.chrome.show_transient_notice(text, severity, Some(code));
                    }
                    if let Some(terminal) = shell_sync_link_terminal(&message.code.0) {
                        self.sync.sync_link = terminal;
                        self.sync.sync_terminal_fault = Some(message.message);
                    }
                    self.sync.sync_card_kind = Some("conflict".into());
                    changed = true;
                    sync_panel_changed = true;
                }
                ArtifactEvent::Session { actor, color } => {
                    self.directory.presence_self = Some((actor, color));
                    changed = true;
                }
                ArtifactEvent::DocumentBackbone { message } => {
                    let result = match plugin.as_ref() {
                        Some(plugin) => plugin.receive_document_backbone(owner.instance_id, &owner.actor_uri, message).await,
                        None => Err("document-backbone plugin owner is missing".into()),
                    };
                    if !self.sync.active_sync_owner().as_ref().is_some_and(|active| shell_sync_owner_matches(active, &owner)) { continue; }
                    match result {
                        Ok(effects) => {
                            let controller_id = self.docs.session.as_ref().map(|session| session.app.controller_id.clone()).unwrap_or_default();
                            self.as_window_actions().queue_owned_host_effects(&controller_id, effects, Some((owner.plugin_id.clone(), owner.instance_id)));
                            changed = true;
                            document_changed = true;
                        }
                        Err(error) => self.sync.sync_terminal_fault = Some(self.prefs.note_refused_open(error, &mut self.chrome)),
                    }
                }
                ArtifactEvent::Preview { .. } => {
                }
                ArtifactEvent::CommandOutcome { outcome: store_sync::sync::CommandAckOutcome::Rejected { code, messages, .. }, .. } => {
                    let (code, text, severity) = command_rejection_notice(code, &messages, self.prefs.active_locale());
                    self.chrome.show_transient_notice(text, severity, Some(code));
                    changed = true;
                }
                ArtifactEvent::CommandOutcome { outcome: store_sync::sync::CommandAckOutcome::Transformed, .. } => {
                    self.chrome.show_transient_notice(shell_chrome_string("conflict.hubTransformed", self.prefs.locale_id == "de"), semio_framework::Severity::Info, Some(SYNC_COMMAND_TRANSFORMED_NOTICE_CODE));
                    changed = true;
                }
                ArtifactEvent::CommandOutcome { .. } => {}
                ArtifactEvent::DocumentArchiveAbsent => {}
            }
            if self.sync.sync_terminal_fault.is_some() {
                break;
            }
        }
        if let Some(error) = self.sync.sync_terminal_fault.take() {
            debug_log(&format!("[TRACE] wgpu shell retired document-backbone owner after terminal fault: {error}"));
            let _ = self.as_actions().detach_sync_backbone_internal().await;
            self.sync.sync_card_kind = Some("conflict".into());
            changed = true;
            document_changed = true;
        }
        if changed {
            self.dock.relabel_sync_tab(&self.prefs, &self.sync);
        }
        if document_changed {
            let _ = self.as_window_actions().refresh_ui(UiDirtyScope::Full).await;
        } else if sync_panel_changed {
            let _ = self.as_session().republish_shell_panel_document(FRAMEWORK_SYNC_PANEL_TAB_ID);
        }
        changed
    }
}
//#endregion 🔖️NativeBackboneSync
//#endregion ShellActions

/// 🧾️ A borrowed staging view which excludes the host's window transport field.
#[cfg(not(target_arch = "wasm32"))]
pub struct BorrowedFrameStagedInput<'a> {
    action: &'a ActionDescriptor,
    window: &'a str,
    entries: &'a [(String, semio_framework_value::DslValue)],
}

#[cfg(not(target_arch = "wasm32"))]
impl<'a> BorrowedFrameStagedInput<'a> {
    /// 🧭️ Borrows exactly one window address and all original seed entries.
    pub fn from_action(action: &'a ActionDescriptor) -> Option<Self> {
        let entries = action.args.as_ref()?.as_object()?;
        let mut transport = entries.iter().filter(|(key, _)| key == "windowId");
        let window = transport.next()?.1.as_str().filter(|value| !value.is_empty())?;
        if transport.next().is_some() { return None; }
        Some(Self { action, window, entries })
    }

    /// 🌱️ Lends only the original application seed without copying it.
    pub fn seed(&self) -> impl Iterator<Item = &'a (String, semio_framework_value::DslValue)> { self.entries.iter().filter(|(key, _)| key != "windowId") }
}

//#region ShellActions
impl<'ctx> PointerCtx<'ctx> {
    /// 📋 Completes a native Paste against the session and surface that requested the read.
    #[cfg(not(target_arch = "wasm32"))]
    pub async fn resume_workspace_paste(&mut self, request: &mut semio_renderer_wgpu_shell_docs::WorkspacePasteRequest) -> Result<(), String> {
        self.as_actions().resume_workspace_paste(request).await
    }

    /// 🔎️ Classifies only an action declared fixed on its currently mounted window.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn is_fixed_staged_action(&self, action: &ActionDescriptor) -> bool {
        let Some(input) = BorrowedFrameStagedInput::from_action(action) else { return false };
        let window = input.window;
        let Some((owner, kind)) = self.dock.mounted_window(self.docs, self.plugins, window) else { return false };
        owner.app.controller_id == action.controller_id
            && semio_framework::window_kind_action(&owner.app, kind, &action.action)
                .and_then(|entry| entry.staging.as_ref())
                .is_some_and(|stage| stage.requires_fixed_revision())
    }

    /// 🎫️ Advances the original frame's funded scope for one mounted fixed-stage action.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn advance_fixed_staged_window(
        &self,
        action:&ActionDescriptor,
        scope:&mut Option<semio_renderer_wgpu_program_bridge::NativeFundedWindowScope>,
        frontier:&mut Option<semio_renderer_wgpu_program_bridge::NativeStagedFrontierReceipt>,
        cx:&mut semio_framework_job::StepContext<'_>,
    ) -> Result<bool,semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{RetainedWorkOutcome,ValueError,ValueRefusalKind};
        let invalid = || ValueError::literal(ValueRefusalKind::InvalidValue,"staging.window-owner");
        let input = BorrowedFrameStagedInput::from_action(action).ok_or_else(invalid)?;
        let window = input.window;
        if !self.is_fixed_staged_action(action) || self.windows.window_control_mounts.get(window).is_none_or(str::is_empty) {
            return Err(invalid().into());
        }
        let (owner, _) = self.dock.mounted_window(self.docs,self.plugins,window).ok_or_else(invalid)?;
        if !self.docs.owns_native_window(&owner.plugin_id,owner.instance_id,&owner.app.id,&owner.view_state,window) {
            return Err(invalid().into());
        }
        let registry=&self.docs.native_window_registry;
        let grant=cx.retained_grant();
        if let Some(witness)=scope.as_ref().and_then(|scope| scope.witness()) {
            if !witness.matches(&owner.plugin_id,owner.instance_id,&owner.app.id,window) { return Err(invalid().into()); }
            if frontier.is_some() { return Ok(true); }
            let (program,target)=self.fixed_staged_target(input,witness)
                .map_err(|reason| ValueError::literal(ValueRefusalKind::InvalidValue,reason))?;
            let Some((result,work))=cx.with_original_source_effect(grant,|_,effect| {
                program.reserve_native_staged_frontier(&target,frontier,effect)
            })? else { return Ok(false); };
            semio_framework_job::receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;
            return Ok(frontier.is_some());
        }
        let Some((result,work))=cx.with_original_source_effect(grant,|_,effect| {
            if let Some(scope)=scope.as_mut() {
                scope.advance(registry,effect)
            } else {
                registry.begin_funded_window(&owner.plugin_id,owner.instance_id,&owner.app.id,window,scope,effect)
            }
        })? else { return Ok(false); };
        semio_framework_job::receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;
        Ok(false)
    }

    /// ♻️ Returns the funded scope before the original deferred frame releases its source.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn close_fixed_staged_window(
        &self,
        scope:&mut Option<semio_renderer_wgpu_program_bridge::NativeFundedWindowScope>,
        frontier:&mut Option<semio_renderer_wgpu_program_bridge::NativeStagedFrontierReceipt>,
        cx:&mut semio_framework_job::StepContext<'_>,
    ) -> Result<bool,semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError,ValueRefusalKind};
        use semio_renderer_wgpu_program_bridge::{NativeFundedWindowScope,NativeStagedFrontierReceipt};
        if frontier.is_none() && scope.is_none() { return Ok(true); }
        cx.with_original_retirement(|cx| {
            let grant=cx.retained_grant();
            let registry=&self.docs.native_window_registry;
            let Some((result,work))=cx.with_original_source_effect(grant,|_,effect| {
                let owner=scope.as_mut().ok_or_else(|| ValueError::invariant("staged frontier requires its funded window"))?;
                if frontier.is_some() {
                    let witness=owner.retirement_witness().ok_or_else(|| ValueError::invariant("staged frontier requires its issued window backing"))?;
                    return NativeStagedFrontierReceipt::retire(witness,frontier,effect);
                }
                if owner.terminal_is_empty() {
                    let demand=RetirementDemand{copy_bytes:std::mem::size_of::<Option<NativeFundedWindowScope>>(),depth:1,..Default::default()};
                    if !effect.funds(demand,1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                    if !effect.performed(1)? {
                        return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"staged window scope return exceeded work"));
                    }
                    drop(scope.take());
                    return Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}));
                }
                if !owner.is_closing() {
                    let demand=NativeFundedWindowScope::close_start_demand();
                    let paid=owner.begin_close(registry,effect)?;
                    let progress=if paid { RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()} } else { Default::default() };
                    return Ok(RetainedCloneStep::Progress(progress));
                }
                owner.close(registry,effect)
            })? else { return Ok(false); };
            semio_framework_job::receive_original_retained_work(cx,RetainedWorkOutcome{result,work})?;
            Ok(scope.is_none())
        })
    }

    /// 🧾️ Reads the actor frontier using the originally funded mount and original borrowed seed.
    #[cfg(not(target_arch = "wasm32"))]
    fn fixed_staged_target<'a>(
        &'a self,
        input:BorrowedFrameStagedInput<'a>,
        witness:&'a semio_renderer_wgpu_program_bridge::NativeWindowWitness,
    ) -> Result<(&'a semio_renderer_wgpu_program_bridge::ProgramBridgeEntry, semio_renderer_wgpu_program_bridge::NativeStagedTarget<'a>), &'static str> {
        use semio_renderer_wgpu_program_bridge::NativeStagedTarget;
        let window=input.window;
        let Some((owner,kind))=self.dock.mounted_window(self.docs,self.plugins,window) else { return Err("staging.window-owner"); };
        if owner.app.controller_id != input.action.controller_id || !witness.matches(&owner.plugin_id,owner.instance_id,&owner.app.id,window) { return Err("staging.window-owner"); }
        if self.windows.window_control_mounts.get(window).is_none_or(str::is_empty)
            || !self.docs.owns_native_window(&owner.plugin_id,owner.instance_id,&owner.app.id,&owner.view_state,window)
        { return Err("staging.window-owner"); }
        let stage = semio_framework::window_kind_action(&owner.app, kind, &input.action.action)
            .and_then(|entry| entry.staging.as_ref())
            .filter(|stage| stage.requires_fixed_revision())
            .ok_or("staging.window-owner")?;
        if stage.body_key.is_empty() { return Err("staging.window-kind"); }
        let Some(program)=self.plugins.plugins.iter().find(|program| program.plugin_id==owner.plugin_id) else { return Err("staging.window-owner"); };
        let target=NativeStagedTarget{instance_id:owner.instance_id,app_id:&owner.app.id,window_id:window,window:witness,body_key:&stage.body_key,locale:owner.view_state.locale};
        Ok((program,target))
    }

    /// 🛰️ Samples the actor while the original fixed-stage window and receipt are on loan.
    #[cfg(not(target_arch = "wasm32"))]
    pub async fn preflight_borrowed_staged_action(
        &mut self,
        input: BorrowedFrameStagedInput<'_>,
        witness: Option<&semio_renderer_wgpu_program_bridge::NativeWindowWitness>,
        frontier: Option<&mut semio_renderer_wgpu_program_bridge::NativeStagedFrontierReceipt>,
        cancelled: impl Fn() -> bool,
    ) -> Result<(), &'static str> {
        let (program, target) = self.fixed_staged_target(input, witness.ok_or("staging.window-owner")?)?;
        let frontier = frontier.ok_or("staging.actor-frontier")?;
        program.observe_native_staged_frontier(&target, frontier, cancelled).await.map_err(|_| "staging.actor-frontier")
    }

    /// 🔏 Accepts the observed revision only through its original deferred frame source.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn seal_fixed_staged_frontier(
        &self,
        action: &ActionDescriptor,
        scope: &semio_renderer_wgpu_program_bridge::NativeFundedWindowScope,
        frontier: &mut semio_renderer_wgpu_program_bridge::NativeStagedFrontierReceipt,
        cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{RetainedWorkOutcome, ValueError, ValueRefusalKind};
        let invalid = |reason| ValueError::literal(ValueRefusalKind::InvalidValue, reason);
        let input = BorrowedFrameStagedInput::from_action(action).ok_or_else(|| invalid("staging.window-owner"))?;
        let witness = scope.witness().ok_or_else(|| invalid("staging.window-owner"))?;
        let (program, target) = self.fixed_staged_target(input, witness).map_err(invalid)?;
        let grant = cx.retained_grant();
        let Some((result, work)) = cx.with_original_source_effect(grant, |_, effect| {
            program.seal_native_staged_frontier(&target, frontier, effect)
        })? else { return Ok(false); };
        semio_framework_job::receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        Ok(frontier.document_revision().is_some())
    }

    pub async fn dispatch_gesture_action(&mut self, action: ActionDescriptor) -> Result<(), String> {
        self.chrome.dispatch_origin = SHELL_DISPATCH_ORIGIN_GESTURE;
        let outcome = self.as_actions().dispatch_action(action).await;
        self.chrome.dispatch_origin = SHELL_DISPATCH_ORIGIN_USER;
        outcome
    }
}
//#endregion ShellActions
