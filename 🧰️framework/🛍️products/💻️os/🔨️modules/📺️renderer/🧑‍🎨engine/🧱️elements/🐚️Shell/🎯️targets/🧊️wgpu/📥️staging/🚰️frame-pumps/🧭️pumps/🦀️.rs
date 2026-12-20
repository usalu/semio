//! 🚰️ `shell-frame-pumps` staging of `pumps`: the members the frame drives once per turn (directory events, media actions, retained document opening, auto check-in, operation publications and local-folder reattach), split from `shell-actions` so that crate stays inside its source budget. See [`super`].

use super::*;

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
    #[cfg(not(target_arch = "wasm32"))]
    fn selection_routes(&mut self) -> std::collections::BTreeMap<String, (u32, String)> {
        let mut routes = std::collections::BTreeMap::new();
        let windows = self.dock.dock.window_instances();
        for (window_id, _) in &windows {
            if windows.iter().filter(|(candidate, _)| candidate == window_id).count() != 1 { continue; }
            let Some(session) = self.docs.agent_window_document_session(window_id, self.plugins, self.dock.agent_window_owners.get(window_id)).cloned() else { continue };
            if !self.plugins.plugins.iter().any(|program| program.plugin_id == session.plugin_id) { continue; }
            let view = self.as_session().live_view_state(&session);
            if view.window_instances.iter().any(|window| window.id.as_str() == window_id.as_str()) {
                routes.insert(window_id.clone(), (session.instance_id, session.plugin_id));
            }
        }
        routes
    }

    /// 📥️ Starts native captures off the frame pump and settles only their current window owner.
    #[cfg(not(target_arch = "wasm32"))]
    fn pump_agent_selection_reads(&mut self, routes: &std::collections::BTreeMap<String, (u32, String)>) -> bool {
        use semio_renderer_wgpu_agent_elements::agent_bridge::AgentSelectionRead;
        let owns_window = |read: &AgentSelectionRead| routes.get(&read.window_id).is_some_and(|(instance, plugin)| *instance == read.instance_id && plugin == &read.plugin_id);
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
                let capture = program.read_local_interaction(read.instance_id, || read.is_cancelled()).await;
                read.complete(capture.map(|capture| semio_framework_value::ToValue::to_value(&capture)).map_err(|error| error.to_string()));
            });
        }
        agent.settle_selection_reads(owns_window)
    }

    /// 🔍️ Dispatches pure previews only to the current exact native window owner.
    #[cfg(not(target_arch = "wasm32"))]
    fn pump_agent_preview_reads(&mut self, routes: &std::collections::BTreeMap<String, (u32, String)>) -> bool {
        use semio_renderer_wgpu_agent_elements::agent_bridge::AgentPreviewRead;
        use semio_framework::manifest::{ActionAddress, ActionInvocation, CommandAddress, CommandInvocation, CommandOwnerAddress};
        use semio_framework::kernel::{PureCommandRequest, PureInvocation};
        let owns = |read: &AgentPreviewRead| routes.get(&read.window_id).is_some_and(|(instance, plugin)| *instance == read.instance_id && plugin == &read.plugin_id);
        let reads = self.chrome.chrome_build.agent.take_preview_reads();
        for read in reads {
            if read.command.get("kind").and_then(|value| value.as_str()) == Some("readHistory") {
                let program = owns(&read).then(|| self.plugins.plugins.iter().find(|program| program.plugin_id == read.plugin_id).cloned()).flatten();
                let artifact = read.command.get("ownerArtifactRef").and_then(|value| value.as_str()).filter(|value| !value.is_empty() && value.len() <= 256).map(str::to_owned);
                match (program, artifact) {
                    (Some(program), Some(artifact)) => semio_renderer_wgpu_host_base::spawn_app_task(async move {
                        if read.is_cancelled() { read.complete(Err("history read cancelled".into())); return; }
                        let answer = program.gateway_history(read.instance_id, &artifact).await;
                        read.complete(answer);
                    }),
                    _ => read.complete(Err("history window or artifact owner unavailable".into())),
                }
                continue;
            }
            let mut prepare = || -> Result<_, String> {
                if !owns(&read) { return Err("preview window no longer belongs to the requested app".into()); }
                let session = self.docs.agent_window_document_session(&read.window_id, self.plugins, self.dock.agent_window_owners.get(&read.window_id)).cloned().ok_or("preview session closed or ambiguous")?;
                if session.instance_id != read.instance_id || session.plugin_id != read.plugin_id { return Err("preview session owner changed".into()); }
                let program = self.plugins.plugins.iter().find(|program| program.plugin_id == read.plugin_id).cloned().ok_or("preview app closed")?;
                let artifact = read.command.get("ownerArtifactRef").and_then(|value| value.as_str()).filter(|value| !value.is_empty() && value.len() <= 256).ok_or("preview artifact owner missing")?.to_string();
                let live_view = self.as_session().live_view_state(&session);
                let view_state = match read.command.get("context").filter(|value| !value.is_null()) {
                    Some(value) => {
                        let view: semio_framework::ViewModel = semio_framework_value::FromValue::from_value(semio_framework_value::DslValue::from(value.clone())).map_err(|error| error.to_string())?;
                        if !view.is_window_projection_of(&live_view, &read.window_id) { return Err("preview context does not match the live window".into()); }
                        view
                    }
                    None => live_view.for_window_instance(&read.window_id).ok_or("preview window view missing")?,
                };
                let capability = read.command.get("capabilityId").and_then(|value| value.as_str()).ok_or("preview capability missing")?;
                let arguments = match read.command.get("input") {
                    None => Default::default(),
                    Some(value) if value.is_null() => Default::default(),
                    Some(value) => value.as_object().ok_or("preview input must be an object or null")?.iter().map(|(key, value)| (key.clone(), semio_framework_value::DslValue::from(value.clone()))).collect(),
                };
                let app = &session.app;
                let plugin = &session.plugin_id;
                let command = app.commands.iter().find(|command| capability == format!("{plugin}.{}.cmd.{}", app.id, command.id)).map(|command| (CommandOwnerAddress::App { plugin_id: plugin.clone(), app_id: app.id.clone() }, command.id.clone()))
                    .or_else(|| app.modes.iter().find_map(|mode| mode.commands.iter().find(|command| capability == format!("{plugin}.{}.mode.{}.{}", app.id, mode.id, command.id)).map(|command| (CommandOwnerAddress::Mode { plugin_id: plugin.clone(), app_id: app.id.clone(), mode_id: mode.id.clone() }, command.id.clone()))))
                    .or_else(|| program.manifest.commands.iter().find(|command| capability == format!("{plugin}.cmd.{}", command.id)).map(|command| (CommandOwnerAddress::Plugin { plugin_id: plugin.clone() }, command.id.clone())));
                let invocation = if let Some((owner, command_id)) = command {
                    PureInvocation::Command(CommandInvocation { address: CommandAddress { owner, command_id }, arguments })
                } else {
                    let window_kind = view_state.active_window_kind_id.as_deref().ok_or("preview window kind missing")?;
                    let kind = app.window_kinds.iter().find(|kind| kind.id == window_kind).ok_or("preview window kind unavailable")?;
                    let action_id = capability.strip_prefix("framework.").filter(|id| !id.is_empty()).or_else(|| kind.actions.iter().chain(app.actions.iter()).find(|action| capability == format!("{plugin}.{}.{}", app.id, action.id)).map(|action| action.id.as_str())).ok_or("preview capability is not declared by this app")?;
                    let address = ActionAddress { plugin_id: plugin.clone(), app_id: app.id.clone(), mode_id: view_state.active_mode_id.clone().ok_or("preview active mode missing")?, window_kind_id: window_kind.into(), window_instance_id: read.window_id.clone(), action_id: action_id.into() };
                    PureInvocation::Action(ActionInvocation { expected_document_revision: None, address, arguments })
                };
                Ok((program, artifact, PureCommandRequest { invocation, view_state: Some(view_state), expected_document_witness: None }))
            };
            match prepare() {
                Err(error) => read.complete(Err(error)),
                Ok((program, artifact, request)) => semio_renderer_wgpu_host_base::spawn_app_task(async move {
                    if read.is_cancelled() { read.complete(Err("preview cancelled".into())); return; }
                    let answer = async {
                        let before = program.read_app_document_identity(read.instance_id).await.map_err(|error| error.to_string())?;
                        if before.app_instance_id != read.instance_id || before.parent_document_id.as_deref() != Some(artifact.as_str()) { return Err("preview artifact owner changed".into()); }
                        if read.is_cancelled() { return Err("preview cancelled".into()); }
                        let (seq, outcome) = program.preview_command(read.instance_id, &request).await.map_err(|error| error.to_string())?;
                        let frame = program.preview_gateway_frame(seq, outcome)?;
                        if read.is_cancelled() { return Err("preview cancelled".into()); }
                        let after = program.read_app_document_identity(read.instance_id).await.map_err(|error| error.to_string())?;
                        if before != after { return Err("preview artifact changed during execution".into()); }
                        Ok(frame)
                    }.await;
                    read.complete(answer);
                }),
            }
        }
        self.chrome.chrome_build.agent.settle_preview_reads(owns)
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
        let bridge_changed = self.dock.pump_agent_bridge(&mut self.chrome, &mut self.directory, &mut self.windows, None);
        let media_changed = self.pump_media_actions().await;
        identity_changed || administration_changed || creation_changed || hub_changed || bridge_changed || media_changed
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
        let selection_routes = self.selection_routes();
        let bridge_changed = self.dock.pump_agent_bridge(&mut self.chrome, &mut self.directory, &mut self.windows, Some(&selection_routes));
        let disconnected = self.plugins.gateway_transactions.disconnect_except(self.chrome.chrome_build.agent.open_connection_epoch()) != 0;
        let transaction_cleanup = self.pump_gateway_transaction_cleanup();
        let current_routes = self.selection_routes();
        let selection_changed = self.pump_agent_selection_reads(&current_routes);
        let preview_changed = self.pump_agent_preview_reads(&current_routes);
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

    /// ⏭️ Advances the retained open by the one detached step that answered, if any: an instance mounts
    /// as the session (or is destroyed when the open was cancelled), a seeded document binds, and every
    /// render the open owes goes to the settle lane. Called once per frame from [`Self::pump_sync_events`];
    /// answers whether the open moved.
    pub async fn advance_document_opening(&mut self) -> bool {
        let Some(opening) = self.opening.document_opening.as_mut() else { return false; };
        let Some(answer) = opening.pending.as_ref().and_then(ShellDetached::take) else {
            let progress = opening.native_transfer_progress.load(std::sync::atomic::Ordering::Acquire);
            return std::mem::replace(&mut opening.observed_native_transfer_progress, progress) != progress;
        };
        let Some(mut opening) = self.opening.document_opening.take() else { return false };
        opening.pending = None;
        match answer {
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
            Ok(ShellDocumentOpenAnswer::NativeFile(imported)) => {
                if opening.cancel_requested || imported.is_none() {
                    opening.phase = ShellDocumentOpenPhase::Cancelled;
                    self.opening.document_opening = Some(opening);
                } else {
                    let opened = self.as_actions().finish_native_open(&opening.app_id, imported.expect("checked imported file")).await;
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
                        if let Err(error) = self.as_actions().finish_document_open(prepared).await {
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
        let mut publications = Vec::new();
        for (spawned, session) in [(false, self.docs.session.as_ref()), (true, self.docs.spawned_session.as_ref())] {
            let Some(session) = session else { continue };
            if spawned && !self.plugins.space_mode { continue; }
            if spawned && self.docs.session.as_ref().is_some_and(|active| active.plugin_id == session.plugin_id && active.instance_id == session.instance_id) { continue; }
            if let Some(plugin) = self.plugins.plugins.iter().find(|entry| entry.plugin_id == session.plugin_id) {
                let controller_id = session.app.controller_id.clone();
                let owner = (session.plugin_id.clone(), session.instance_id);
                publications.extend(plugin.take_operation_publications(session.instance_id).into_iter().map(|publication| (spawned, controller_id.clone(), owner.clone(), publication)));
            }
        }
        if publications.is_empty() {
            return false;
        }
        let before = (self.history.history_time_travel.clone(), self.history.history_reprojection.clone(), self.history.history_cursor, self.history.history_entries.len());
        let mut owed = UiDirtyScope::None;
        let mut told = false;
        for (spawned, controller_id, owner, mut publication) in publications {
            if !publication.requested_effects.is_empty() {
                self.as_window_actions().queue_owned_host_effects(&controller_id, core::mem::take(&mut publication.requested_effects), Some(owner));
                told = true;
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
        let owes = !owed.asks_for_nothing();
        self.settle.owe_refresh(owed);
        told || owes || before != (self.history.history_time_travel.clone(), self.history.history_reprojection.clone(), self.history.history_cursor, self.history.history_entries.len())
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
