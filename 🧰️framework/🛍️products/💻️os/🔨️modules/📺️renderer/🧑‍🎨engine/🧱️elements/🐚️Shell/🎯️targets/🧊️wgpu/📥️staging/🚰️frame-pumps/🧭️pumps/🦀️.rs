//! 🚰️ `shell-frame-pumps` staging of `pumps`: the members the frame drives once per turn (directory events, media actions, retained document opening, auto check-in, operation publications and local-folder reattach), split from `shell-actions` so that crate stays inside its source budget. See [`super`].

use super::*;
use semio_renderer_wgpu_shell_doc_open::PickOperationStage;
#[cfg(not(target_arch = "wasm32"))]
fn native_catalog_open_can_publish(cancelled: bool, residents: bool, catalog: bool, owner: bool, suppression: bool, healthy: bool) -> bool {
    !cancelled && residents && catalog && owner && suppression && healthy
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod native_catalog_open_tests {
    #[test]
    fn publication_matches_portable_cases() {
        let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("🧪️native-open-cases.json")).unwrap();
        for case in cases {
            let flag = |name| case[name].as_bool().unwrap();
            assert_eq!(super::native_catalog_open_can_publish(flag("cancelled"), flag("residents"), flag("catalog"), flag("owner"), flag("suppression"), flag("healthy")), flag("publish"), "{}", case["name"]);
        }
    }
}


//#region ShellActions
impl<'ctx> FramePumpsCtx<'ctx> {
    /// ↩️ Advances at most one disconnected transaction cleanup without blocking the frame.
    #[cfg(not(target_arch = "wasm32"))]
    fn pump_gateway_transaction_cleanup(&mut self) -> bool {
        if let Some((key, cell)) = self.plugins.gateway_cleanup.as_ref() {
            let completed = match cell.try_lock() {
                Ok(mut slot) => slot.take(),
                Err(std::sync::TryLockError::Poisoned(error)) => error.into_inner().take(),
                Err(std::sync::TryLockError::WouldBlock) => None,
            };
            let Some((owner, error)) = completed else { return false };
            if let Err(owner) = self.plugins.gateway_transactions.restore_closing(key, owner, error) {
                *cell.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some((owner, Some("transaction cleanup owner lost its slot".into())));
                return false;
            }
            self.plugins.gateway_cleanup = None;
            return true;
        }
        for key in self.plugins.gateway_transactions.closing_keys() {
            if self.plugins.gateway_transactions.take_terminal(&key).is_some() { return true; }
            let Some(owner) = self.plugins.gateway_transactions.closing_mut(&key) else { continue };
            if owner.close_unadmitted() {
                let _ = self.plugins.gateway_transactions.take_terminal(&key);
                return true;
            }
            if !owner.can_rollback() { continue; }
            let Some(owner) = self.plugins.gateway_transactions.checkout_closing(&key) else { continue };
            let cell = std::sync::Arc::new(std::sync::Mutex::new(None));
            let completion = cell.clone();
            self.plugins.gateway_cleanup = Some((key, cell));
            let guard = owner.begin_cleanup(completion);
            semio_renderer_wgpu_host_base::spawn_app_task(guard.run());
            return true;
        }
        false
    }

    /// 🧭️ Identifies selection owners from live document sessions and their committed dock windows.
    pub(super) fn selection_routes(&mut self) -> std::collections::BTreeMap<String, (u32, String)> {
        let mut routes = std::collections::BTreeMap::new();
        for window_id in self.dock.mounted_window_ids(self.docs, self.plugins) {
            let Some(session) = self.docs.agent_window_document_session(&window_id, self.plugins, self.dock.agent_window_owners.get(&window_id)) else { continue };
            if self.plugins.plugins.iter().any(|program| program.plugin_id == session.plugin_id) {
                routes.insert(window_id, (session.instance_id, session.plugin_id.clone()));
            }
        }
        routes
    }

    /// 📥️ Starts captures off the frame pump and settles only their current window owner.
    fn pump_agent_selection_reads(&mut self, routes: &std::collections::BTreeMap<String, (u32, String)>) -> bool {
        use semio_renderer_wgpu_agent_elements::agent_bridge::{AgentSelectionRead, owns_agent_read};
        let identities = &self.docs.app_document_identities;
        let owns_window = |read: &AgentSelectionRead| owns_agent_read(routes, identities.document(&(read.plugin_id.clone(), read.instance_id)), read.instance_id, &read.plugin_id, &read.window_id, &read.artifact_ref);
        let agent = &mut self.chrome.chrome_build.agent;
        for read in agent.take_selection_reads() {
            if !owns_window(&read) {
                read.complete(Err("selection window no longer belongs to the requested app".into()));
                continue;
            }
            let Some(program) = self.plugins.plugins.iter().find(|program| program.plugin_id == read.plugin_id).cloned() else {
                read.complete(Err("selection app closed".into()));
                continue;
            };
            semio_renderer_wgpu_host_base::spawn_app_task(async move {
                let probe = read.clone();
                let capture = program.gateway_selection(read.instance_id, &read.artifact_ref, move || probe.is_cancelled()).await;
                read.complete(capture);
            });
        }
        agent.settle_selection_reads(owns_window)
    }

    /// 📇️ The browser's every-frame directory turn — the same three steps the native
    /// `pump_directory_events` takes, minus the two halves whose transports this target has no door
    /// for: the retained Home projection (needs the directory WebSocket) and the document-sync
    /// backbone. Identity, the bounded administration operation and the command FIFO are the SAME
    /// code compiled for both targets.
    ///
    /// 🌉️ Packet W15e: the agent bridge's socket rides the SAME 100 ms slot rather than a timer of
    /// its own — one pump cadence for every out-of-process conversation this shell holds.
    #[cfg(target_arch = "wasm32")]
    pub async fn pump_directory_events(&mut self) -> bool {
        semio_ui_wgpu_layout::date_picker::set_today_epoch_day((semio_renderer_wgpu_host_base::app_now_ms() / 86_400_000.0).floor() as i64);
        let identity_changed = self.directory.poll_browser_identity().await;
        let administration_changed = self.directory.pump_space_administration().await;
        self.directory.flush_pending_directory_commands().await;
        let creation_changed = self.as_actions().pump_hub_artifact_creation().await;
        let hub_changed = self.sync.poll_hub_workspace_tasks(&mut self.directory);
        let bridge_changed = self.dock.pump_agent_bridge(&mut self.chrome, &mut self.directory) | self.apply_agent_shell_commands().await;
        let media_changed = self.pump_media_actions().await;
        let current_routes = self.selection_routes();
        let selection_changed = self.pump_agent_selection_reads(&current_routes);
        let artifact_changed = self.pump_agent_artifact_calls(&current_routes).await;
        identity_changed || administration_changed || creation_changed || hub_changed || bridge_changed || media_changed || selection_changed || artifact_changed
    }

    /// 📡️ Advances the finite fetch → terminal Home receipt → exact ACK → acknowledged-live owner.
    ///
    /// 🌉️ Packet W15e: the agent bridge's socket rides the SAME frame pump as the directory lane.
    ///
    /// 🏛️ One bounded administration turn per frame: the retained operation never spins, because
    /// `pump_space_administration` answers `false` the moment it reaches `Idle` or a terminal phase.
    #[cfg(not(target_arch = "wasm32"))]
    pub async fn pump_directory_events(&mut self) -> bool {
        self.sync.poll_identity_bootstrap(&mut self.chrome, &mut self.directory);
        let inference_changed = self.directory.pump_inference_port();
        let bridge_changed = self.dock.pump_agent_bridge(&mut self.chrome, &mut self.directory) | self.apply_agent_shell_commands().await;
        let disconnected = self.plugins.gateway_transactions.disconnect_except(self.chrome.chrome_build.agent.open_connection_epoch()) != 0;
        let transaction_cleanup = self.pump_gateway_transaction_cleanup();
        let current_routes = self.selection_routes();
        let selection_changed = self.pump_agent_selection_reads(&current_routes);
        let preview_changed = self.pump_agent_artifact_calls(&current_routes).await;
        let mut changed = self.directory.pump_space_administration().await || inference_changed || bridge_changed || disconnected || transaction_cleanup || selection_changed || preview_changed;
        changed |= self.as_actions().pump_hub_artifact_creation().await;
        changed |= self.opening.pump_hub_check_in(&mut self.directory, &mut self.sync).await;
        self.opening.pump_agent_bridge_offer_scope(&mut self.directory).await;
        changed |= self.sync.poll_hub_workspace_tasks(&mut self.directory);
        let runner = self.directory.directory_home.as_ref().and_then(|home| home.stream.clone());
        if let Some(runner) = runner {
            if runner.take_terminal() {
                if let Some(home) = self.directory.directory_home.as_mut() {
                    let _ = home.begin_epoch(0);
                }
                self.directory.directory_client = None;
                #[cfg(not(target_arch="wasm32"))]
        self.directory.cancel_inference_port();
        self.directory.identity = None;
                self.directory.verified_session_authority = None;
                self.directory.bootstrap_identity();
                changed = true;
            }
            let mut dirty = false;
            let mut rebootstrap = false;
            let mut live_events: Vec<semio_os_kernel::os_directory::DirectoryEvent> = Vec::new();
            for message in runner.drain() {
                match message {
                    DirectoryStreamMessage::Event { event } => {
                        live_events.push(event.as_ref().clone());
                        dirty = true;
                    }
                    DirectoryStreamMessage::Heartbeat { .. } => dirty = true,
                    DirectoryStreamMessage::Connection { .. } | DirectoryStreamMessage::Presence { .. } => {}
                    DirectoryStreamMessage::RebootstrapRequired { .. } | DirectoryStreamMessage::AccessChanged { .. } => rebootstrap = true,
                }
            }
            if !live_events.is_empty() {
                self.as_session().dispatch_fold_directory_events(&live_events);
                changed = true;
            }
            if dirty || rebootstrap {
                if let Some(home) = self.directory.directory_home.as_mut() {
                    match home.wake(rebootstrap) {
                        Ok(Some(_)) => changed = true,
                        Ok(None) => {}
                        Err(error) => {
                            home.close();
                            self.chrome.error = Some(error.to_string());
                        }
                    }
                }
            }
        }

        if let Some((epoch, result)) = self.directory.poll_directory_page_result() {
            let current = self.directory.directory_home.as_ref().is_some_and(|home| !home.closed && home.bootstrap.bootstrap_epoch() == epoch);
            if current {
                match result {
                    Ok(page) => {
                        if let Err(error) = self.docs.start_directory_home_publication(page, &self.plugins, &mut self.directory) {
                            if let Some(home) = self.directory.directory_home.as_mut() {
                                home.close();
                            }
                            self.chrome.error = Some(error);
                        }
                    }
                    Err(DirectoryClientError::Unauthorized) => {
                        if let Some(home) = self.directory.directory_home.as_mut() {
                            let _ = home.begin_epoch(0);
                        }
                        self.directory.directory_client = None;
                        #[cfg(not(target_arch="wasm32"))]
        self.directory.cancel_inference_port();
        self.directory.identity = None;
                        self.directory.verified_session_authority = None;
                        self.directory.bootstrap_identity();
                    }
                    Err(DirectoryClientError::Transport(TransportError::Io(_) | TransportError::DeadlineExceeded | TransportError::BudgetExhausted) | DirectoryClientError::Http { status: 500..=599, .. }) => {
                        if let Some(home) = self.directory.directory_home.as_mut() {
                            home.retry_at_ms = semio_renderer_wgpu_host_base::renderer_worker_pool().now_ms().saturating_add(DirectoryHomeProjection::RETRY_DELAY_MS);
                        }
                    }
                    Err(DirectoryClientError::Cancelled | DirectoryClientError::Transport(TransportError::Cancelled)) => {}
                    Err(_) => {
                        if let Some(home) = self.directory.directory_home.as_mut() {
                            home.close();
                        }
                        self.chrome.error = Some("directory event-page response was terminally rejected".into());
                    }
                }
                changed = true;
            }
        }

        if let Some((epoch, instance_id, expected, outcome)) = self.directory.poll_directory_home_publication() {
            if let ShellDirectoryHomePublicationOutcome::Rejected(refusal) = &outcome {
                if self.chrome.chrome_build.refused_frame_fault.is_none() { self.chrome.chrome_build.refused_frame_fault = refusal.frame; }if self.chrome.chrome_build.refused_kernel_fault.is_none(){self.chrome.chrome_build.refused_kernel_fault=refusal.kernel;}if self.chrome.chrome_build.refused_actor_call.is_none(){self.chrome.chrome_build.refused_actor_call=refusal.actor_call;}
            }
            let current = self.directory.directory_home.as_ref().is_some_and(|home| !home.closed && home.bootstrap.bootstrap_epoch() == epoch && home.instance_id == instance_id);
            if current {
                match outcome {
                    ShellDirectoryHomePublicationOutcome::Published(acknowledgement) => {
                        let transition = self.directory.directory_home.as_mut().expect("checked retained Home").bootstrap.acknowledge(&acknowledgement).map_err(|error| error.to_string());
                        match transition {
                            Ok(DirectoryBootstrapTransition::Fetch { .. }) => {}
                            Ok(DirectoryBootstrapTransition::Live { since }) => {
                                if let Err(error) = self.directory.open_acknowledged_directory_stream(since) {
                                    if let Some(home) = self.directory.directory_home.as_mut() {
                                        home.close();
                                    }
                                    self.chrome.error = Some(error);
                                }
                            }
                            Err(error) => {
                                if let Some(home) = self.directory.directory_home.as_mut() {
                                    home.close();
                                }
                                self.chrome.error = Some(error);
                            }
                        }
                    }
                    ShellDirectoryHomePublicationOutcome::Rejected(error) => {
                        let frame_refusal = error.frame.is_some();
                        let rebootstrap = error.text.contains("directory-event-page-rebootstrap-required");
                        let detail = self.prefs.note_refused_open(error, &mut self.chrome);
                        if let Some(home) = self.directory.directory_home.as_mut() {
                            if frame_refusal {
                                home.close();
                                self.chrome.error = Some(detail);
                            } else if rebootstrap {
                                let _ = home.begin_epoch(0);
                            } else if home.retry(semio_renderer_wgpu_host_base::renderer_worker_pool().now_ms(), &expected.receipt_sha256).is_err() {
                                home.close();
                                self.chrome.error = Some("retained Home directory rejection no longer matches the pending page".into());
                            }
                        }
                    }
                    ShellDirectoryHomePublicationOutcome::Terminal(error) => {
                        if let Some(home) = self.directory.directory_home.as_mut() {
                            home.close();
                        }
                        self.chrome.error = Some(error);
                    }
                }
                changed = true;
            }
        }

        self.directory.start_directory_event_page_fetch();
        self.directory.flush_pending_directory_commands().await;
        if self.opening.document_opening.is_none() {
            let selected = match (self.directory.identity.as_ref(), self.directory.verified_session_authority.as_ref(), self.docs.session.as_ref()) {
                (Some(identity), Some(authority), Some(session)) if self.directory.directory_client.is_some() && identity.user_id == authority.user_id && authority.validate() && std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok().is_some_and(|now| now.as_millis() < authority.expires_at as u128) => {
                    let actor = self.directory.current_shell_actor(session.instance_id);
                    semio_renderer_wgpu_host_base::native_selection::take_verified_native_document_selection(&identity.hub_base_url, &authority.user_id, &authority.session_binding_sha256, &actor, &self.directory.shell_session_id, &session.plugin_id, &session.app.id)
                }
                _ => Ok(None),
            };
            match selected {
                Ok(Some(selection)) => {
                    let origin = selection.origin.strip_prefix("http://").expect("verified native selection origin");
                    let uri = format!("remote://{origin}/{}/{}", selection.space_id, selection.document_id);
                    if let Err(error) = self.as_actions().attach_sync_backbone_as(uri, None).await { self.chrome.error = Some(error); }
                    changed = true;
                }
                Err(error) => { self.chrome.error = Some(error.into()); changed = true; }
                Ok(None) => {}
            }
        }
        changed
    }

    /// 🎞️ Runs every media-window action the page host left (the trim "Cut selection") through the same `dispatch_action` the UI intents use, so the response's mutations commit through the normal ingest path; a refused one is logged, never dropped silently. Answers whether anything ran.
    pub async fn pump_media_actions(&mut self) -> bool {
        let actions = self.dock.drain_media_actions();
        let ran = !actions.is_empty();
        for action in actions {
            let label = format!("{}/{}", action.controller_id, action.action);
            let dispatched = self.as_actions().dispatch_action(action).await;
            if let Err(error) = dispatched {
                debug_log(&format!("[TRACE] wgpu shell media action {label} refused: {error}"));
            }
        }
        ran
    }

    /// 🧷️ Rechecks the saved file and the exact source session at each native publication.
    #[cfg(not(target_arch = "wasm32"))]
    fn kept_file_is_current(&self, expected: &semio_renderer_wgpu_shell_doc_open::KeptFileContinuation) -> bool {
        let Some(session) = self.docs.session.as_ref() else { return false; };
        let Some(row) = self.history.local_files.iter().find(|row| row.document_id == expected.request.document_id) else { return false; };
        let actual = semio_renderer_wgpu_shell_doc_open::KeptFileContinuation {
            request: semio_renderer_wgpu_shell_doc_open::KeptFileRequest { document_id: row.document_id.clone(), schema: row.schema.clone(), name: row.name.clone(), target: row.target.clone() },
            plugin_id: row.plugin_id.clone(), app_id: row.app_id.clone(), source_instance: session.instance_id, admitted_at_ms: row.admitted_at_ms,
            source_plugin_id: session.plugin_id.clone(), source_app_id: session.app.id.clone(), space: self.opening.open_space_id.clone(), pins: self.plugins.default_app_pins.clone(),
        };
        semio_renderer_wgpu_shell_doc_open::kept_file_continuation_is_current(expected, &actual)
    }

    /// ⏭️ Advances the retained open by the one detached step that answered, if any: an instance mounts
    /// as the session (or is destroyed when the open was cancelled), a seeded document binds, and every
    /// render the open owes goes to the settle lane. Called once per frame from [`Self::pump_sync_events`];
    /// answers whether the open moved.
    pub async fn advance_document_opening(&mut self) -> bool {
        let Some(opening) = self.opening.document_opening.as_mut() else { return false; };
        #[cfg(not(target_arch = "wasm32"))]
        if opening.native_file_window.as_ref().is_some_and(|(_, _, witness)| !witness.is_live()) {
            if let Some(cancel) = &opening.cancel { cancel.cancel_now(); }
            opening.cancel_requested = true;
        }
        let Some(answer) = opening.pending.as_ref().and_then(ShellDetached::take) else {
            let progress = opening.native_transfer_progress.load(std::sync::atomic::Ordering::Acquire);
            return std::mem::replace(&mut opening.observed_native_transfer_progress, progress) != progress;
        };
        let Some(mut opening) = self.opening.document_opening.take() else { return false };
        opening.pending = None;
        match answer {
            #[cfg(not(target_arch = "wasm32"))]
            Ok(ShellDocumentOpenAnswer::NativeCatalogReady { candidates, residents, suppressed, session, space, pins }) => {
                if opening.cancel_requested {
                    opening.phase = ShellDocumentOpenPhase::Cancelled;
                    self.opening.document_opening = Some(opening);
                    return true;
                }
                let unchanged = residents.len() == self.plugins.plugins.len() && residents.iter().zip(&self.plugins.plugins).all(|(old, current)| old.same_native_identity(current) && old.plugin_id == current.plugin_id && old.package_id == current.package_id && old.component_sha256 == current.component_sha256 && old.manifest == current.manifest && old.wasm_artifact_path() == current.wasm_artifact_path() && old.native_consumes() == current.native_consumes() && old.native_artifact_kinds() == current.native_artifact_kinds());
                let current = self.plugins.plan_native_catalog_install(&opening.plugin_id).is_ok_and(|planned| {
                    planned.len() == candidates.len() && planned.iter().zip(&candidates).all(|(entry, candidate)| {
                        entry.has_native_generation_lease() && entry.native_generation_is_active()
                            && candidate.has_native_generation_lease() && candidate.native_generation_is_active()
                            && entry.same_native_identity(candidate) && entry.plugin_id == candidate.plugin_id
                            && entry.package_id == candidate.package_id && entry.component_sha256 == candidate.component_sha256
                            && entry.manifest == candidate.manifest && entry.wasm_artifact_path() == candidate.wasm_artifact_path()
                            && entry.native_consumes() == candidate.native_consumes() && entry.native_artifact_kinds() == candidate.native_artifact_kinds()
                    })
                });
                let owner_unchanged = session == self.docs.session.as_ref().map(|session| (session.plugin_id.clone(), session.instance_id, session.app.id.clone())) && space == self.opening.open_space_id && pins == self.plugins.default_app_pins;
                if !native_catalog_open_can_publish(opening.cancel_requested, unchanged, current, owner_unchanged, suppressed == self.plugins.suppressed_native_plugins, semio_renderer_wgpu_host_base::native_generation_channel::healthy()) {
                    self.opening.document_opening = Some(opening);
                    self.opening.fail_document_opening("native catalogue changed during document open".into(), &mut self.chrome, &self.prefs);
                    return true;
                }
                let kept = if let Some(expected) = opening.native_kept.as_ref() {
                    let target = candidates.iter().find(|entry| entry.plugin_id == expected.plugin_id).and_then(|entry| entry.manifest.apps.iter().find(|app| app.id == expected.app_id && app.io.artifact_schema == expected.request.schema).map(|app| (entry.clone(), app.clone())));
                    let valid = self.kept_file_is_current(expected)
                        && opening.cancel.as_ref().is_some_and(|cancel| !cancel.is_cancelled_now()) && self.opening.native_media_save.is_none();
                    if !valid || target.is_none() {
                        self.opening.document_opening = Some(opening);
                        self.opening.fail_document_opening("kept file target changed during admission".into(), &mut self.chrome, &self.prefs);
                        return true;
                    }
                    let (program, app) = target.expect("validated kept file target");
                    Some((opening.native_kept.take().expect("validated kept continuation"), program, app))
                } else { None };
                for entry in candidates {
                    self.plugins.suppressed_native_plugins.remove(&entry.plugin_id);
                    self.plugins.native_known_plugins.insert(entry.plugin_id.clone());
                    self.plugins.retained_plugin_groups.insert(entry.plugin_id.clone(), semio_renderer_wgpu_shell_plugins::PluginGroupMetadata::from_manifest(&entry.manifest));
                    self.plugins.plugins.push(entry);
                }
                if let Some((continuation, program, app)) = kept {
                    self.opening.resume_native_kept_file_open(opening, continuation, program, app);
                } else {
                    self.as_actions().continue_resolved_open(opening, None).await;
                }
                self.settle.owe_refresh(semio_framework::kernel::UiDirtyScope::Full);
            }
            #[cfg(not(target_arch = "wasm32"))]
            Ok(ShellDocumentOpenAnswer::Resolved { plugin_id, app_id, program, checkpoint }) => {
                if opening.cancel_requested {
                    opening.phase = ShellDocumentOpenPhase::Cancelled;
                    self.opening.document_opening = Some(opening);
                    return true;
                }
                opening.plugin_id = plugin_id;
                opening.app_id = app_id;
                if let Some(document) = opening.document.as_mut() {
                    document.checkpoint = Some(checkpoint);
                }
                self.as_actions().continue_resolved_open(opening, program).await;
            }
            #[cfg(not(target_arch = "wasm32"))]
            Ok(ShellDocumentOpenAnswer::NativeKeptPrepared(prepared)) => {
                if opening.cancel_requested || prepared.is_none() {
                    opening.phase = ShellDocumentOpenPhase::Cancelled;
                    self.opening.document_opening = Some(opening);
                } else {
                    let prepared = prepared.expect("checked prepared archive");
                    let Some(expected) = opening.native_kept.as_ref() else {
                        self.opening.document_opening = Some(opening);
                        self.opening.fail_document_opening("kept file ownership missing before replay".into(), &mut self.chrome, &self.prefs);
                        return true;
                    };
                    let current = self.plugins.native_program_for_new_actor(&expected.plugin_id).is_ok_and(|program| program.same_native_identity(&prepared.program) && program.has_native_generation_lease() && program.native_generation_is_active());
                    if !self.kept_file_is_current(expected) || !current || self.plugins.suppressed_native_plugins.contains(&expected.plugin_id) || opening.cancel.as_ref().is_none_or(|cancel| cancel.is_cancelled_now()) || self.opening.native_media_save.is_some() || prepared.app.id != expected.app_id || prepared.app.io.artifact_schema != expected.request.schema {
                        drop(prepared);
                        self.opening.document_opening = Some(opening);
                        self.opening.fail_document_opening("kept file target changed before replay".into(), &mut self.chrome, &self.prefs);
                        return true;
                    }
                    self.opening.claim_native_kept_file_archive(opening, prepared);
                    self.settle.owe_refresh(semio_framework::kernel::UiDirtyScope::Full);
                }
            }
            #[cfg(not(target_arch = "wasm32"))]
            Ok(ShellDocumentOpenAnswer::NativeFile(imported)) => {
                let mount_retired = opening.native_file_window.as_ref().is_some_and(|(_, _, witness)| !witness.is_live());
                let origin_retired = opening.native_file_origin.as_ref().is_some_and(|is_live| !is_live());
                if opening.cancel_requested || mount_retired || origin_retired || imported.is_none() {
                    opening.phase = ShellDocumentOpenPhase::Cancelled;
                    self.opening.document_opening = Some(opening);
                } else {
                    let imported = imported.expect("checked imported file");
                    if let Some(expected) = opening.native_kept.as_ref() {
                        let current = self.plugins.native_program_for_new_actor(&expected.plugin_id).is_ok_and(|program| program.same_native_identity(&imported.program) && program.has_native_generation_lease() && program.native_generation_is_active());
                        if !self.kept_file_is_current(expected) || !current || self.plugins.suppressed_native_plugins.contains(&expected.plugin_id) || opening.cancel.as_ref().is_none_or(|cancel| cancel.is_cancelled_now()) {
                            drop(imported);
                            self.opening.document_opening = Some(opening);
                            self.opening.fail_document_opening("kept file target changed during restore".into(), &mut self.chrome, &self.prefs);
                            return true;
                        }
                    }
                    let opened = self.as_actions().finish_native_open(imported, opening.native_file_window.as_ref().map(|(_, _, witness)| witness), opening.cancel.as_ref(), opening.native_file_origin.as_deref()).await;
                    if let Err(error) = opened {
                        self.opening.document_opening = Some(opening);
                        self.opening.fail_document_opening(error, &mut self.chrome, &self.prefs);
                    }
                }
            }
            #[cfg(not(target_arch = "wasm32"))]
            Ok(ShellDocumentOpenAnswer::FolderRestored { path, document_id, instance, result, custody_unresolved }) => {
                let owns_session = self.docs.session.as_ref().is_some_and(|session| session.instance_id == instance && session.plugin_id == opening.plugin_id && session.app.id == opening.app_id);
                let owns_preparation = opening.prepared.as_ref().is_some_and(|prepared| prepared.session.instance_id == instance && prepared.document_id == document_id && prepared.session.plugin_id == opening.plugin_id);
                let current_identity = self.docs.sync_program_identity().is_some_and(|identity| identity.document_id == document_id);
                match result {
                    Ok(restored) if owns_session && owns_preparation && (restored || current_identity) && (restored || !opening.cancel_requested) => {
                        let prepared = opening.prepared.take().expect("validated folder preparation");
                        if let Err(error) = self.as_actions().finish_document_open(prepared, None).await {
                            self.opening.document_opening = Some(opening);
                            self.opening.fail_document_opening(error, &mut self.chrome, &self.prefs);
                            return true;
                        }
                        self.as_window_actions().remember_restored_folder(document_id, opening.plugin_id, opening.app_id, path);
                        if restored {
                            self.as_session().refresh_history_snapshot().await;
                            self.settle.owe_refresh(UiDirtyScope::Full);
                            self.settle.owe_settle();
                        }
                    }
                    result => {
                        if !custody_unresolved && (opening.cancel_requested || !owns_session || !owns_preparation) {
                            opening.phase = ShellDocumentOpenPhase::Cancelled;
                            self.opening.document_opening = Some(opening);
                        } else {
                            self.opening.document_opening = Some(opening);
                            self.opening.fail_document_opening(result.err().unwrap_or_else(|| "folder archive restore did not complete".into()), &mut self.chrome, &self.prefs);
                        }
                    }
                }
            }
            #[cfg(target_arch = "wasm32")]
            Ok(ShellDocumentOpenAnswer::BrowserRouting(routing)) => {
                self.as_actions().continue_browser_routed(opening, routing).await;
            }
            #[cfg(target_arch = "wasm32")]
            Ok(ShellDocumentOpenAnswer::BrowserFile(imported)) => {
                if opening.cancel_requested || imported.is_none() {
                    opening.phase = ShellDocumentOpenPhase::Cancelled;
                    self.opening.document_opening = Some(opening);
                } else if let Err(error) = self.as_actions().finish_browser_open(imported.expect("checked imported file")).await {
                    self.opening.document_opening = Some(opening);
                    self.opening.fail_document_opening(error, &mut self.chrome, &self.prefs);
                }
            }
            Ok(ShellDocumentOpenAnswer::Instantiated(instance_id)) => {
                if opening.cancel_requested {
                    if let Some(program) = self.plugins.plugins.iter().find(|entry| entry.plugin_id == opening.plugin_id) {
                        program.destroy_app(instance_id);
                    }
                    opening.phase = ShellDocumentOpenPhase::Cancelled;
                    self.opening.document_opening = Some(opening);
                    return true;
                }
                let Some(app) = self.plugins.plugins.iter().find(|entry| entry.plugin_id == opening.plugin_id).and_then(|program| program.manifest.apps.iter().find(|app| app.id == opening.app_id).cloned()) else {
                    self.opening.document_opening = Some(opening);
                    self.opening.fail_document_opening("the opened app left its plugin".to_string(), &mut self.chrome, &self.prefs);
                    return true;
                };
                self.windows.install_app_session(&opening.plugin_id, app, instance_id, &self.prefs, &mut self.directory, &mut self.docs);
                self.settle.owe_refresh(UiDirtyScope::Full);
                self.settle.owe_settle();
                match opening.document.take() {
                    Some(document) => {
                        self.opening.document_opening = Some(opening);
                        self.as_actions().begin_document_seed(document).await;
                    }
                    None => self.opening.document_opening = None,
                }
            }
            Ok(ShellDocumentOpenAnswer::Seeded(pair)) => {
                let Some(prepared) = opening.prepared.take() else {
                    self.opening.document_opening = Some(opening);
                    self.opening.fail_document_opening("seeded document open lost its prepared owner".to_string(), &mut self.chrome, &self.prefs);
                    return true;
                };
                if opening.cancel_requested {
                    opening.phase = ShellDocumentOpenPhase::Cancelled;
                    self.opening.document_opening = Some(opening);
                    return true;
                }
                let proof = match self.sync.install_document_seed(&prepared, pair) {
                    Ok(proof) => proof,
                    Err(error) => {
                        self.opening.document_opening = Some(opening);
                        self.opening.fail_document_opening(error, &mut self.chrome, &self.prefs);
                        return true;
                    }
                };
                let opened = self.as_actions().finish_document_open(prepared, proof).await;
                match opened {
                    Ok(()) => {
                        self.settle.owe_refresh(UiDirtyScope::Full);
                        self.settle.owe_settle();
                    }
                    Err(error) => {
                        self.opening.document_opening = Some(opening);
                        self.opening.fail_document_opening(error, &mut self.chrome, &self.prefs);
                        return true;
                    }
                }
            }
            Err(_) if opening.cancel_requested => {
                opening.phase = ShellDocumentOpenPhase::Cancelled;
                self.opening.document_opening = Some(opening);
            }
            Err(error) => {
                self.opening.document_opening = Some(opening);
                let detail = self.prefs.note_refused_open(error, &mut self.chrome);
                self.opening.fail_document_opening(detail, &mut self.chrome, &self.prefs);
            }
        }
        true
    }

    /// 📌️ ticket §C5 item 2 — the per-frame auto check-in poll, called from `pump_sync_events` (see
    /// that method's own doc: "folded into the same every-frame pump"). Viewer sessions never arm
    /// (`can_check_in`, item 5's guard) — the SAME predicate the `#s-checkin` affordance itself checks.
    pub async fn poll_auto_checkin(&mut self) {
        let Some(session) = self.docs.session.as_ref() else { return };
        if !can_check_in(session.app.role) {
            return;
        }
        let count = uncommitted_edit_count(&self.history.history_entries);
        if count == 0 {
            self.sync.auto_checkin_pending = false;
            self.sync.last_uncommitted_edit_at_ms = None;
            return;
        }
        let now_ms = chrome_now_ms() as i64;
        if auto_checkin_should_fire(count, self.sync.auto_checkin_pending, self.sync.last_uncommitted_edit_at_ms, now_ms, AUTO_CHECKIN_IDLE_MS, AUTO_CHECKIN_EDIT_THRESHOLD) {
            self.sync.auto_checkin_pending = true;
            self.as_actions().dispatch_checkpoint("auto").await;
        }
    }

    /// ✅️ Releases older drains only after their deferred Shell work has settled.
    #[cfg(not(target_arch = "wasm32"))]
    fn finish_native_background_checkouts(&mut self) {
        let settled = self.settle.deferred_document_load.is_none()
            && self.settle.held_host_continuation.is_none()
            && self.settle.held_host_effects.is_empty()
            && self.settle.shell_io_pending.is_empty()
            && self.settle.deferred_actions.iter().next().is_none()
            && self.settle.document_load_operations.active.is_empty()
            && self.settle.owed_refresh_scope.asks_for_nothing()
            && !self.docs.native_clipboard.pending()
            && !self.opening.pending_shell_uri_apply
            && self.opening.native_original_media.is_empty()
            && self.opening.natural_actions.is_empty()
            && self.opening.pending_natural_actions.is_empty()
            && self.opening.document_opening.is_none()
            && self.opening.import_transfers.is_empty()
            && self.opening.pending_guarded_file_opens.is_empty()
            && self.opening.pending_guarded_drops.is_empty()
            && self.opening.native_catalog_reads.is_empty()
            && self.plugins.pending_extension_invocations.is_empty()
            && self.plugins.draining_native_extension_invocations.is_empty();
        if settled {
            for checkout in core::mem::take(&mut self.settle.background_checkouts) { checkout.finish(); }
        }
    }

    /// 📥️ Takes a returned actor's packet while the Shell still controls its background publication.
    #[cfg(not(target_arch = "wasm32"))]
    fn stage_native_range_membership(&mut self, current: &[semio_renderer_wgpu_program_bridge::NativeBackgroundCheckout]) -> bool {
        if self.sync.native_range_membership.is_some() || self.sync.native_range_transfer.is_some() { return false; }
        let Some(channel) = self.sync.sync_channel.as_ref() else { return false; };
        let Some(owner) = channel.native_range_owner() else { return false; };
        if !self.plugins.plugins.iter().any(|program| program.plugin_id == owner.plugin_id) { return false; }
        let Some(checkout) = self.settle.background_checkouts.iter().chain(current)
            .find(|checkout| checkout.owns_instance(owner.instance_id)) else { return false; };
        let Some(lease) = semio_renderer_wgpu_program_bridge::prepare_native_range(owner.instance_id, checkout) else { return false; };
        self.sync.native_range_membership = semio_renderer_wgpu_shell_sync::ShellNativeRangeMembership::stage(lease, channel);
        self.sync.native_range_membership.is_some()
    }

    /// 👣️ Advances one detached membership task after progress from older publications.
    #[cfg(not(target_arch = "wasm32"))]
    fn pump_native_range_membership(&mut self) -> bool {
        use semio_renderer_wgpu_shell_sync::NativeRangeMembershipProgress;
        let Some(member) = self.sync.native_range_membership.as_mut() else { return false; };
        let instance = member.owner().instance_id;
        let program = self.plugins.plugins.iter().find(|program| program.plugin_id == member.owner().plugin_id).cloned();
        let held = self.settle.background_checkouts.iter().any(|checkout| checkout.owns_instance(instance));
        let progress = match (self.sync.sync_channel.as_ref(), program) {
            (Some(channel), Some(program)) => member.advance(channel, held, program),
            _ => NativeRangeMembershipProgress::Discard,
        };
        match progress {
            NativeRangeMembershipProgress::Pending | NativeRangeMembershipProgress::Advanced => {
                let advanced = matches!(progress, NativeRangeMembershipProgress::Advanced);
                let Some(channel) = self.sync.sync_channel.as_ref() else { return advanced; };
                if self.sync.native_range_transfer.is_some() { return advanced; }
                let Some(member) = self.sync.native_range_membership.take() else { return advanced; };
                match member.into_authorized(channel) {
                    Ok(authorization) => {
                        self.sync.native_range_transfer = Some(semio_renderer_wgpu_shell_sync::ShellNativeRangeTransfer::new(authorization));
                        true
                    }
                    Err(member) => {
                        self.sync.native_range_membership = Some(member);
                        advanced
                    }
                }
            }
            NativeRangeMembershipProgress::Discard => {
                self.sync.native_range_membership = None;
                true
            }
            NativeRangeMembershipProgress::Refused(error) => {
                self.sync.native_range_membership = None;
                self.prefs.note_dispatch_fault(&error.to_string(), &mut self.chrome);
                true
            }
        }
    }

    /// 👣️ Advances the authorized worker and its second query on the mounted Shell channel.
    #[cfg(not(target_arch = "wasm32"))]
    fn pump_native_range_transfer(&mut self) -> bool {
        use semio_renderer_wgpu_shell_sync::NativeRangeMembershipProgress;
        let Some(transfer) = self.sync.native_range_transfer.as_mut() else { return false; };
        let owner = transfer.owner();
        let program = self.plugins.plugins.iter().find(|program| program.plugin_id == owner.plugin_id).cloned();
        let held = self.settle.background_checkouts.iter().any(|checkout| checkout.owns_instance(owner.instance_id));
        let progress = match (self.sync.sync_channel.as_ref(), program) {
            (Some(channel), Some(program)) => transfer.advance(channel, held, program),
            _ => NativeRangeMembershipProgress::Discard,
        };
        match progress {
            NativeRangeMembershipProgress::Pending => false,
            NativeRangeMembershipProgress::Advanced => true,
            NativeRangeMembershipProgress::Discard => {
                self.sync.native_range_transfer = None;
                true
            }
            NativeRangeMembershipProgress::Refused(error) => {
                self.sync.native_range_transfer = None;
                self.prefs.note_dispatch_fault(&error.to_string(), &mut self.chrome);
                true
            }
        }
    }

    /// 📨 Applies an exact live query response only when the rest of its turn can settle.
    #[cfg(not(target_arch = "wasm32"))]
    fn drain_native_query_publications(&mut self) -> bool {
        use semio_framework::kernel::CommandIngressStatus;
        use semio_renderer_wgpu_program_bridge::native_query_replies;
        let sessions: Vec<_> = [self.docs.session.as_ref(), self.docs.spawned_session.as_ref().filter(|_| self.plugins.space_mode)].into_iter().flatten().map(|session| (session.plugin_id.clone(), session.app.id.clone(), session.instance_id)).collect();
        let mut applied = false;
        for (plugin_id, app_id, instance) in sessions {
            let Some(program) = self.plugins.plugins.iter().find(|entry| entry.plugin_id == plugin_id).cloned() else { continue };
            let Some(mut lease) = program.take_native_query_publication(instance) else { continue };
            if let Some(before) = lease.before_mut() {
                if !before.frames.is_empty() || !before.typed_results.is_empty() || !before.retained_handoffs.is_empty() || !before.effects.is_empty() || before.fault.is_some() || before.resync {
                    lease.suspend();
                    native_query_replies::fail_owner(&plugin_id, instance);
                    continue;
                }
                lease.acknowledge_before();
            }
            let Some(outcome) = lease.outcome_mut() else { lease.suspend(); continue };
            let outcome = match outcome {
                Ok(outcome) => outcome,
                Err(error) => {
                    let message = error.to_string();
                    if lease.commit().is_ok() {
                        native_query_replies::fail_owner(&plugin_id, instance);
                        self.prefs.note_dispatch_fault(&message, &mut self.chrome);
                        applied = true;
                    }
                    continue;
                }
            };
            let retained = native_query_replies::exact_retained_response(&plugin_id, instance, &outcome.effects, &program);
            let operation = native_query_replies::exact_operation_response(&plugin_id, instance, &outcome.effects, &program);
            if !outcome.frames.is_empty() || !outcome.surfaces.is_empty() || !matches!(outcome.command_ingress, CommandIngressStatus::Idle) || !(retained || operation || native_query_replies::exact_response(&plugin_id, instance, &outcome.effects)) || !program.accepts_native_query_typed(instance, outcome) {
                lease.suspend();
                native_query_replies::fail_owner(&plugin_id, instance);
                continue;
            }
            let mut effects = core::mem::take(&mut outcome.effects);
            let typed_results = core::mem::take(&mut outcome.typed_results);
            if let Err(mut lease) = lease.commit() {
                if let Some(Ok(outcome)) = lease.outcome_mut() { outcome.effects = effects; outcome.typed_results = typed_results; }
                lease.suspend();
                continue;
            }
            program.observe_native_query_typed(instance, &typed_results);
            if retained {
                if !native_query_replies::route_retained(&plugin_id, instance, &mut effects, &program) { native_query_replies::fail_owner(&plugin_id, instance); }
            } else if operation {
                let binding = self.sync.sync_channel.as_ref().and_then(|channel| channel.native_range_owner()).filter(|owner| {
                    owner.plugin_id == plugin_id && owner.app_id == app_id && owner.instance_id == instance
                });
                let document = binding.as_ref().map(|owner| native_query_replies::NativeQueryDocument {
                    app_id: &owner.app_id,
                    generation: owner.binding_generation,
                    actor_uri: &owner.actor_uri,
                    document_key: &owner.document_key,
                });
                if !native_query_replies::route_operation(&plugin_id, instance, &mut effects, &program, document) {
                    native_query_replies::fail_owner(&plugin_id, instance);
                }
            } else {
                native_query_replies::route(&plugin_id, instance, &mut effects);
            }
            applied = true;
        }
        applied
    }

    /// 🏁️ Applies what the session's guest published between two dispatches — the wgpu twin of React's
    /// `subscribeOperationCompletions` and `subscribeOperationProgress` passes. A typed operation that outlives the host
    /// call that started it (an example load of a few hundred steps, the replay behind an accepted history edit) ends
    /// on the bridge's standing drain, and its completion is the only carrier of its dirty scope and command-log
    /// delta. Each publication's history patch takes the reply's own stale-guarded fold
    /// ([`ShellState::observe_invocation_history`]) and the union of what they owe ([`operation_publication_refresh`])
    /// goes to the settle lane ([`ShellState::owe_refresh`]) — the surface refreshes and the rows land with no further
    /// dispatch. A drain `fault` is told through the dispatch-fault funnel; `resync` re-reads the whole projection.
    /// `true` when the session, the rows or the owed refresh changed, or a fault was told.
    pub async fn drain_operation_publications(&mut self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        self.finish_native_background_checkouts();
        #[cfg(not(target_arch = "wasm32"))]
        let query_applied = self.drain_native_query_publications() | self.pump_native_range_membership() | self.pump_native_range_transfer();
        #[cfg(target_arch = "wasm32")]
        let query_applied = false;
        let primary = self.docs.session.as_ref();
        let spawned = self.docs.spawned_session.as_ref().filter(|_| self.plugins.space_mode);
        self.opening.pick_schedule.retain_owners(|(plugin, instance)| {
            [primary, spawned].into_iter().flatten().any(|session| &session.plugin_id == plugin && session.instance_id == *instance)
        });
        #[cfg(not(target_arch = "wasm32"))]
        self.opening.native_drop_loans.retain(|(owner, _, _, _)| [primary, spawned].into_iter().flatten().any(|session| session.plugin_id == owner.0 && session.instance_id == owner.1));
        let mut publications = Vec::new();
        let mut landed = Vec::new();
        #[cfg(not(target_arch = "wasm32"))]
        let mut background_checkouts = Vec::new();
        for (spawned, session) in [(false, primary), (true, spawned)] {
            let Some(session) = session else { continue };
            if spawned && primary.is_some_and(|active| active.plugin_id == session.plugin_id && active.instance_id == session.instance_id) { continue; }
            if let Some(plugin) = self.plugins.plugins.iter().find(|entry| entry.plugin_id == session.plugin_id) {
                let controller_id = session.app.controller_id.clone();
                let owner = (session.plugin_id.clone(), session.instance_id);
                #[cfg(not(target_arch = "wasm32"))]
                if !self.sync.native_range_membership.as_ref().is_some_and(|member| member.querying_instance(session.instance_id))
                    && !self.sync.native_range_transfer.as_ref().is_some_and(|transfer| transfer.querying_instance(session.instance_id)) {
                    if let Some(checkout) = self.settle.background_checkouts.iter().find(|checkout| checkout.owns_instance(session.instance_id)) {
                        publications.extend(plugin.take_native_operation_publications(session.instance_id, checkout).into_iter().map(|publication| (spawned, controller_id.clone(), owner.clone(), publication)));
                    } else if let Some(checkout) = plugin.begin_native_background_checkout(session.instance_id) {
                        publications.extend(plugin.take_native_operation_publications(session.instance_id, &checkout).into_iter().map(|publication| (spawned, controller_id.clone(), owner.clone(), publication)));
                        background_checkouts.push(checkout);
                    }
                }
                #[cfg(target_arch = "wasm32")]
                publications.extend(plugin.take_operation_publications(session.instance_id).into_iter().map(|publication| (spawned, controller_id.clone(), owner.clone(), publication)));
                if self.opening.pick_schedule.busy(&owner) {
                    let batch = plugin.take_landed_receipts(session.instance_id);
                    if batch.overflow || !batch.receipts.is_empty() {
                        landed.push((owner, batch));
                    }
                }
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        let query_applied = self.stage_native_range_membership(&background_checkouts) | query_applied;
        if publications.is_empty() && landed.is_empty() {
            #[cfg(not(target_arch = "wasm32"))]
            { self.settle.background_checkouts.extend(background_checkouts); self.finish_native_background_checkouts(); }
            return query_applied;
        }
        let before = (self.history.history_time_travel.clone(), self.history.history_reprojection.clone(), self.history.history_cursor, self.history.history_entries.len());
        let mut owed = UiDirtyScope::None;
        let mut told = false;
        for (spawned, controller_id, owner, mut publication) in publications {
            #[cfg(not(target_arch = "wasm32"))]
            if !publication.retained_handoffs.is_empty() {
                for handoff in core::mem::take(&mut publication.retained_handoffs) {
                    let current = self.plugins.plugins.iter().find(|entry| entry.plugin_id == owner.0)
                        .is_some_and(|entry| entry.owns_native_retained_handoff(owner.1, &handoff));
                    let fault = if !current { "retained-byte-range.owner-changed" }
                        else if semio_renderer_wgpu_shell_doc_open::retained_byte_plan::RetainedBytePlan::parse(handoff.page().bytes()).is_err() { "retained-byte-range.invalid-plan" }
                        else { "retained-byte-range.native-delivery-unavailable" };
                    self.prefs.note_dispatch_fault(fault, &mut self.chrome);
                    told = true;
                }
            }
            #[cfg(not(target_arch = "wasm32"))]
            if publication.fault.is_some() { if let Some(operation) = publication.operation { self.opening.cancel_native_drop_operation(&owner, operation); } }
            #[cfg(not(target_arch = "wasm32"))]
            self.opening.filter_native_drop_effects(&owner, publication.operation, &mut publication.requested_effects);
            if !publication.requested_effects.is_empty() {
                let guard = &mut self.chrome.chrome_build.agent.replacement_guard;
                let cause = guard.publication_cause(&owner.0, owner.1, publication.operation);
                let previous = guard.enter(cause);
                self.as_window_actions().queue_operation_host_effects(&controller_id, core::mem::take(&mut publication.requested_effects), Some(owner.clone()), publication.operation);
                self.chrome.chrome_build.agent.replacement_guard.enter(previous);
                told = true;
            }
            if let Some(operation) = publication.operation.filter(|_| publication.completed) {
                self.chrome.chrome_build.agent.replacement_guard.settle_operation(&owner.0, owner.1, operation, publication.fault.is_some());
            }
            if let Some(fault) = publication.fault.as_deref() {
                debug_log(&format!("[TRACE] wgpu shell operation publication fault: {fault}"));
                self.prefs.note_dispatch_fault(fault, &mut self.chrome);
                told = true;
            }
            if !spawned {
                if publication.resync { self.as_session().reread_history_projection().await; }
                self.as_actions().observe_invocation_history(publication.history_patch.as_ref()).await;
            }
            owed = owed.merged_with(operation_publication_refresh(&publication));
        }
        for (owner, batch) in landed {
            if batch.overflow {
                self.opening.pick_schedule.quarantine(&owner);
                self.as_session().discard_pick_transfers(&owner);
                self.prefs.note_dispatch_fault("pick.terminal-overflow", &mut self.chrome);
                told = true;
                continue;
            }
            for receipt in batch.receipts {
                let success = receipt.fault.is_none();
                let Some(completion) = self.opening.pick_schedule.complete(&owner, receipt.operation, receipt.generation, success) else { continue };
                match completion.stage {
                    PickOperationStage::File => {
                        self.as_session().settle_pick_file(&owner, &completion.sequence, success);
                    }
                    PickOperationStage::Finish | PickOperationStage::Abort if !success => {
                        self.as_session().discard_pick_transfers(&owner);
                    }
                    _ => {}
                }
                if let Some(fault) = receipt.fault.filter(|fault| completion.active && fault.code.as_str() != "interactive-job.cancelled") {
                    self.prefs.note_dispatch_fault(&format!("{}: {}", fault.code.as_str(), fault.message), &mut self.chrome);
                }
                told = true;
            }
        }
        let owes = !owed.asks_for_nothing();
        self.settle.owe_refresh(owed);
        #[cfg(not(target_arch = "wasm32"))]
        { self.settle.background_checkouts.extend(background_checkouts); self.finish_native_background_checkouts(); }
        query_applied || told || owes || before != (self.history.history_time_travel.clone(), self.history.history_reprojection.clone(), self.history.history_cursor, self.history.history_entries.len())
    }

    /// 🔁️ The boot reattach: once per document, the remembered folder of the session's document is reopened without a
    /// gesture. A failure is told through the dispatch-fault funnel and leaves the band offering it. `true` when it ran.
    pub async fn reattach_remembered_local_folder(&mut self) -> bool {
        self.history.ensure_local_folder_bindings();
        let Some(offer) = self.docs.direct_reattach_candidate(&self.history, &self.sync) else { return false };
        self.history.local_folder_reattach_tried = Some(offer.document_id.clone());
        let reattached = self.as_actions().reattach_local_folder(&offer).await;
        if let Err(error) = reattached {
            self.prefs.note_dispatch_fault(&error, &mut self.chrome);
        }
        true
    }
}

//#endregion ShellActions
