//! 📎️ Sync attach and document open: the sync backbone attach, the document open preparation and finish and the sync card actions. See [`super`].

use super::*;
use semio_renderer_wgpu_shell_sync::ShellSeededDocument;

//#region ShellActions
impl<'ctx> ActionsCtx<'ctx> {
    /// 🔗️ The sync card's manual attach: parses the card's uri into bindings and opens the
    /// session's own document through the ONE [`Self::open_document`] body, so the card and the
    /// `os.open-artifact` relay cannot drift into two attach sequences (the React shell's
    /// `openDocument` is the TS twin of that body).
    ///
    /// 🌐️ A `remote://` uri names the hub document itself — host, space AND document
    /// ([`parse_remote_backbone_uri`]) — and binds the session app's own canonical surface, so two
    /// shells attaching the same uri open the same hub document (the React shell's C1c fix).
    ///
    /// 🪪️ A folder or file attach addresses the program's OWN document identity — the id its store stamps on every
    /// envelope — so the actor admits the program's edits as its own document's instead of refusing each batch as another
    /// document's (`local.backbone-scope-mismatch`), React's `openSyncTarget`. A program holding no document is told so.
    /// A folder attach is remembered for this device (`os.config.local-folders`) and, natively, the folder's archive is
    /// restored into the program like a fresh load.
    pub async fn attach_sync_backbone(&mut self, uri: String) -> Result<(), String> {
        self.attach_sync_backbone_as(uri, None).await
    }

    /// 🔗️ [`Self::attach_sync_backbone`] under a remembered document: a folder reconnect names the document the folder
    /// holds, so a program minting a fresh identity per boot adopts it and later edits persist under the same lane.
    pub async fn attach_sync_backbone_as(&mut self, uri: String, remembered_document_id: Option<String>) -> Result<(), String> {
        let session = self.docs.session.clone().ok_or("session missing")?;
        let (document_id, bindings, surface) = match parse_remote_backbone_uri(&uri) {
            Some(remote) => {
                let surface = semio_framework::manifest::surface_app_id(&session.app.dialect, session.app.role);
                (remote.document_id, vec![PersistenceBinding::Hub { base_url: format!("http://{}", remote.host_port), space_id: remote.space_id, surface: Some(surface.clone()) }], Some(surface))
            }
            None => {
                let Some(mut identity) = self.docs.sync_program_identity() else {
                    let text = local_folder_text(LocalFolderText::Unidentified, "", self.prefs.active_locale());
                    self.chrome.show_transient_notice(text, semio_framework::Severity::Warning, Some(SYNC_DOCUMENT_UNIDENTIFIED_CODE));
                    return Ok(());
                };
                if let Some(document_id) = sync_attach_document_id(remembered_document_id.as_deref(), Some(identity.document_id.as_str())) {
                    identity.document_id = document_id;
                }
                #[cfg(target_arch = "wasm32")]
                if !SHELL_DOCUMENT_TRANSPORTS.folder && is_host_route_uri(&uri) {
                    return self.as_window_actions().attach_host_route_backbone(uri, identity).await;
                }
                (identity.document_id, parse_persistence_binding(&uri)?, None)
            }
        };
        let folder = bindings.iter().find_map(|binding| match binding {
            PersistenceBinding::Folder { path } => Some(path.display().to_string()),
            PersistenceBinding::Hub { .. } => None,
        });
        #[cfg(not(target_arch = "wasm32"))]
        if folder.is_some() && self.opening.document_opening.as_ref().is_some_and(|opening| opening.running()) { return Err("document.open-busy".into()); }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(path) = folder.as_ref() {
            let prepared = self.prepare_document_open(document_id.clone(), session.app.io.artifact_schema.clone(), bindings, surface, Some(uri), None).await?;
            if prepared.seed.is_some() { return Err("a folder restore cannot also require a hub seed".into()); }
            self.sync.install_document_seed(&prepared, None)?;
            self.as_window_actions().restore_folder_archive(path, &document_id).await?;
            self.opening.document_opening.as_mut().expect("started folder restore").prepared = Some(prepared);
            return Ok(());
        }
        self.open_document(document_id.clone(), session.app.io.artifact_schema.clone(), bindings, surface, Some(uri)).await?;
        #[cfg(target_arch = "wasm32")]
        let Some(path) = folder else { return Ok(()) };
        #[cfg(target_arch = "wasm32")]
        {
        self.history.ensure_local_folder_bindings();
        self.history.remember_local_folder(semio_os_config::opening_config::mutations::LocalFolderBinding {
            document_id: document_id.clone(),
            plugin_id: session.plugin_id.clone(),
            app_id: session.app.id.clone(),
            folder: semio_os_config::opening_config::mutations::LocalFolderRef::Path { path: path.clone() },
        });
        Ok(())
        }
        #[cfg(not(target_arch = "wasm32"))]
        Ok(())
    }

    /// 🗂️ React's `openKeptFile`: starts the reopen of a document the device keeps, on the surface its catalog entry names, as the shell's one cancellable document open (its band reads "Opening {name}…" with Cancel, the frame pump publishes the instance through the import's keep and rollback path). Only the owner program's install on demand, which has its own cancellable band, runs in this turn. A document already on screen stays.
    pub async fn open_kept_file(&mut self, document_id: &str) -> Result<(), String> {
        let row = self.history.local_files.iter().find(|row| row.document_id == document_id).cloned().ok_or("natural-file.kept-owner-retired")?;
        if self.docs.sync_program_identity().is_some_and(|identity| identity.document_id == row.document_id) { return Ok(()); }
        let source_instance = self.docs.session.as_ref().map(|session| session.instance_id).ok_or("natural-file.kept-owner-retired")?;
        #[cfg(not(target_arch = "wasm32"))]
        if semio_renderer_wgpu_host_base::native_generation_channel::enabled() && !self.plugins.plugins.iter().any(|entry| entry.plugin_id == row.plugin_id) {
            if self.opening.document_opening.as_ref().is_some_and(ShellDocumentOpening::running) || self.opening.native_media_save.is_some() { return Err("document.open-busy".into()); }
            let candidates = self.plugins.plan_native_catalog_install(&row.plugin_id)?;
            if !candidates.iter().any(|entry| entry.plugin_id == row.plugin_id && entry.manifest.apps.iter().any(|app| app.id == row.app_id && app.io.artifact_schema == row.schema)) { return Err("natural-file.kept-surface-unavailable".into()); }
            let continuation = semio_renderer_wgpu_shell_doc_open::KeptFileContinuation {
                request: semio_renderer_wgpu_shell_doc_open::KeptFileRequest { document_id: row.document_id, schema: row.schema, name: row.name, target: row.target },
                plugin_id: row.plugin_id, app_id: row.app_id, source_instance, admitted_at_ms: row.admitted_at_ms,
                source_plugin_id: self.docs.session.as_ref().expect("source session is present").plugin_id.clone(),
                source_app_id: self.docs.session.as_ref().expect("source session is present").app.id.clone(),
                space: self.opening.open_space_id.clone(), pins: self.plugins.default_app_pins.clone(),
            };
            let residents = self.plugins.plugins.clone();
            let suppressed = self.plugins.suppressed_native_plugins.clone();
            let session = self.docs.session.as_ref().map(|session| (session.plugin_id.clone(), session.instance_id, session.app.id.clone()));
            let space = self.opening.open_space_id.clone();
            let pins = self.plugins.default_app_pins.clone();
            let worker_candidates = candidates;
            let cancel = semio_framework_async::CancelToken::root_now();
            let worker_cancel = cancel.clone();
            let resolve_step = std::sync::Arc::new(std::sync::atomic::AtomicU8::new(1));
            let reported = resolve_step.clone();
            let pending = ShellDetached::spawn_waking(async move {
                let result = async {
                    for entry in &worker_candidates { entry.preflight_native_component(&worker_cancel).await?; }
                    if worker_cancel.is_cancelled_now() || worker_candidates.iter().any(|entry| !entry.native_generation_is_active()) { return Err("native catalogue admission cancelled or stale".to_string()); }
                    reported.store(3, std::sync::atomic::Ordering::Release);
                    Ok(ShellDocumentOpenAnswer::NativeCatalogReady { candidates: worker_candidates, residents, suppressed, session, space, pins })
                }.await.map_err(semio_renderer_wgpu_program_bridge::ProgramFault::from);
                result
            });
            let mut opening = ShellDocumentOpening::new(continuation.request.name.clone(), ShellDocumentOpenPhase::Resolving, continuation.plugin_id.clone(), continuation.app_id.clone(), None, Some(pending));
            opening.kept = true;
            opening.native_kept = Some(continuation);
            opening.cancel = Some(cancel);
            opening.resolve_step = resolve_step;
            self.opening.document_opening = Some(opening);
            self.settle.owe_refresh(UiDirtyScope::Full);
            return Ok(());
        }
        self.plugins.install_plugin(&row.plugin_id).await.map_err(|error| error.to_string())?;
        #[cfg(not(target_arch = "wasm32"))]
        let program = self.plugins.native_program_for_new_actor(&row.plugin_id)?;
        #[cfg(target_arch = "wasm32")]
        let program = self.plugins.plugins.iter().find(|entry| entry.plugin_id == row.plugin_id).cloned().ok_or("natural-file.kept-surface-unavailable")?;
        let app = program.manifest.apps.iter().find(|app| app.id == row.app_id && app.io.artifact_schema == row.schema).cloned().ok_or("natural-file.kept-surface-unavailable")?;
        let request = semio_renderer_wgpu_shell_doc_open::KeptFileRequest { document_id: row.document_id, schema: row.schema, name: row.name, target: row.target };
        #[cfg(not(target_arch = "wasm32"))]
        if semio_renderer_wgpu_host_base::native_generation_channel::enabled() {
            if self.opening.document_opening.as_ref().is_some_and(ShellDocumentOpening::running) || self.opening.native_media_save.is_some() { return Err("document.open-busy".into()); }
            let continuation = semio_renderer_wgpu_shell_doc_open::KeptFileContinuation {
                request, plugin_id: row.plugin_id, app_id: row.app_id, source_instance, admitted_at_ms: row.admitted_at_ms,
                source_plugin_id: self.docs.session.as_ref().expect("source session is present").plugin_id.clone(),
                source_app_id: self.docs.session.as_ref().expect("source session is present").app.id.clone(),
                space: self.opening.open_space_id.clone(), pins: self.plugins.default_app_pins.clone(),
            };
            let mut opening = ShellDocumentOpening::new(continuation.request.name.clone(), ShellDocumentOpenPhase::Resolving, continuation.plugin_id.clone(), continuation.app_id.clone(), None, None);
            opening.kept = true;
            opening.cancel = Some(CancelToken::root_now());
            self.opening.resume_native_kept_file_open(opening, continuation, program, app);
            self.settle.owe_refresh(UiDirtyScope::Full);
            return Ok(());
        }
        if !self.opening.start_kept_file_open(request, program, app, source_instance) { return Err("document.open-busy".into()); }
        Ok(())
    }

    /// 📇️ ticket §2/§C6 — opens an explicit document id/schema on the same `framework/sync`
    /// `ArtifactHost` sequence `attach_sync_backbone` uses, but with caller-supplied bindings (task
    /// 2's default-binding computation, or an explicit override) instead of parsing a manual sync-
    /// card uri — independent of `attach_sync_backbone`, which stays the untouched `remote://`
    /// override path. Used by the `os.open-artifact{documentId}` opening relay (§4), by the sync
    /// card's manual attach (`backbone_uri` names what the card shows) and by the identity-driven
    /// space-index auto-bind on the `/spaces/{id}` route (§6). One body on both targets: the only
    /// platform split is [`document_bindings_admitted`], refused before any actor exists.
    ///
    /// 🪢️ A hub document's guest opens on the hub's canonical checkpoint pair ([`seed_hub_document`]) before its
    /// document actor exists, and the actor starts at the same pair ([`Self::install_document_seed`]), so every
    /// mutation it authors names the document it opened and its first Hello asks the hub only for what followed the
    /// pair (ticket 26/09/23: slice WG8 gate run 12 measured the identity-less guest; slice WG10 made the pair the
    /// one seed of every shell).
    pub async fn open_document(&mut self, document_id: String, schema: String, bindings: Vec<PersistenceBinding>, surface: Option<String>, backbone_uri: Option<String>) -> Result<(), String> {
        let prepared = self.prepare_document_open(document_id, schema, bindings, surface, backbone_uri, None).await?;
        let pair = seed_hub_document(prepared.plugin.clone(), prepared.session.instance_id, prepared.seed.clone()).await.map_err(|refusal| self.prefs.note_refused_open(refusal, &mut self.chrome))?;
        let hub_owner = self.sync.install_document_seed(&prepared, pair)?;
        self.finish_document_open(prepared, hub_owner).await?;
        self.as_window_actions().refresh_ui(UiDirtyScope::Full).await
    }

    /// 🧷️ The host half of an open, before the guest holds the document: the mounted document is
    /// checkpointed and retired, the socket surface and the execution target bound.
    ///
    /// 🎠️ H3-wgpu-native — `wasm_runtime()`/`register_host_backbone` retired, see
    /// `detach_sync_backbone_internal`'s note.
    /// 📌️ ticket §C5 item 4 — checkpoint-on-close, same "switch away IS close" posture as
    /// `attach_sync_backbone` above (this shell keeps exactly one document mounted at a time).
    pub async fn prepare_document_open(
        &mut self,
        document_id: String,
        schema: String,
        bindings: Vec<PersistenceBinding>,
        surface: Option<String>,
        backbone_uri: Option<String>,
        checkpoint: Option<semio_os_kernel::os_directory::DocumentOpenCheckpointV1>,
    ) -> Result<ShellPreparedDocumentOpen, String> {
        document_bindings_admitted(SHELL_DOCUMENT_TRANSPORTS, &bindings)?;
        let session = self.docs.session.clone().ok_or("session missing")?;
        let plugin = self.plugins.plugins.iter().find(|entry| entry.plugin_id == session.plugin_id).cloned().ok_or("plugin missing")?;
        let window_id = self.windows.active_window_id.as_deref().or(session.view_state.window_id.as_deref()).unwrap_or_else(|| session.app.window_kinds.first().id.as_str());
        let window_kind_id = self.dock.live_window_kind_id(&session, window_id).unwrap_or_else(|| session.app.window_kinds.first().id.as_str()).to_string();
        self.checkpoint_before_detach().await;
        self.detach_sync_backbone_internal().await?;
        self.directory.presence_surface = surface;
        bind_wgpu_document_socket_surface(&self.sync.document_host, &document_id, &schema, &bindings, &plugin, &session.app, &window_kind_id)?;
        let seed = self.opening.bind_document_execution_target(&document_id, &schema, &bindings, &plugin, &session.app, &window_kind_id, checkpoint, &mut self.directory, &self.sync).await?;
        Ok(ShellPreparedDocumentOpen { document_id, schema, bindings, backbone_uri, seed, plugin, session })
    }

    /// 🔗️ Binds the prepared document once the guest holds it: the document actor opens, the guest's
    /// backbone binds to it and the history projection re-seeds. The caller owes the refresh.
    pub async fn finish_document_open(&mut self, prepared: ShellPreparedDocumentOpen, hub_owner: Option<ShellSeededDocument>) -> Result<(), String> {
        let ShellPreparedDocumentOpen { document_id, schema, bindings, backbone_uri, seed, plugin, session } = prepared;
        match (&seed, &hub_owner) {
            (None, None) => {}
            (Some(seed), Some(owner)) if owner.scope.space_id == seed.scope.space_id
                && owner.matches(&session.plugin_id, &session.app.id, session.instance_id, &document_id) => {}
            _ => return Err("the installed checkpoint does not match the document owner".into()),
        }
        let actor_uri = format!("actor://{document_id}");
        let binding_generation = self.sync.mint_sync_binding_generation()?;
        let actor = self.directory.current_shell_actor(session.instance_id);
        #[cfg(not(target_arch = "wasm32"))]
        let native_blob_folders = ShellSyncChannel::native_durable_folders(&bindings);
        let channels = self.sync.document_host.open(ArtifactActorConfig { actor_identity_grant: semio_framework_value::RetainedCloneGrant {maximum_items:1024,maximum_copy_bytes:65536,maximum_capacity_bytes:65536,maximum_release_bytes:65536,maximum_depth:64},  document_id: document_id.clone(), schema, bindings, watch_external: true, actor }).await;
        let events = self.sync.document_host.subscribe_key(&channels.document_key).await;
        let binding_effects = match plugin.bind_document_backbone(session.instance_id, binding_generation, &actor_uri).await {
            Ok(effects) => effects,
            Err(error) => {
                let detail = self.prefs.note_refused_open(error, &mut self.chrome);
                if let Err(refusal) = plugin.retire_document_backbone(session.instance_id, binding_generation, &actor_uri).await { self.prefs.note_refused_open(refusal, &mut self.chrome); }
                let _ = channels.cmd_tx.send(ArtifactActorMsg::Detach);
                self.sync.document_host.close_key(&channels.document_key);
                return Err(detail);
            }
        };
        #[cfg(not(target_arch = "wasm32"))]
        let mut channels = channels;
        #[cfg(not(target_arch = "wasm32"))]
        let actor_generation = channels.runner.generation();
        #[cfg(not(target_arch = "wasm32"))]
        let Some(atomic_port) = channels.runner.bind_atomic_mount(&channels.document_key, store_sync::sync::AtomicPortScope {
            document: document_id.clone(), actor_generation, plugin: session.plugin_id.clone(), app: session.app.id.clone(),
            instance: session.instance_id, binding_generation, actor_uri: actor_uri.clone(), document_key: channels.document_key.binding_key(),
        }) else {
            if let Err(refusal) = plugin.retire_document_backbone(session.instance_id, binding_generation, &actor_uri).await {
                self.prefs.note_refused_open(refusal, &mut self.chrome);
            }
            let _ = channels.cmd_tx.send(ArtifactActorMsg::Detach);
            return Err("the native document actor changed while binding the guest".into());
        };
        let cmd_tx = channels.cmd_tx.clone();
        let _ = cmd_tx.send(ArtifactActorMsg::LocalMutations { envelopes: Vec::new() });
        self.sync.sync_link = DocumentLinkStatus::Linked;
        self.sync.sync_backbone_uri = Some(backbone_uri.unwrap_or_else(|| actor_uri.clone()));
        let channel = ShellSyncChannel { document_id, document_key: channels.document_key, actor_uri, instance_id: session.instance_id, plugin_id: session.plugin_id.clone(), app_id: session.app.id.clone(), hub_owner, binding_generation, guest_backbone_retired: false, #[cfg(not(target_arch = "wasm32"))] native_blob_registrations: Vec::new(), #[cfg(not(target_arch = "wasm32"))] native_blob_folders, #[cfg(not(target_arch = "wasm32"))] atomic_port: Some(atomic_port), cmd_tx, events, connected_at_ms: chrome_now_ms() as i64 };
        self.sync.sync_channel = Some(channel);
        let channel = self.sync.sync_channel.as_ref().expect("new sync channel is installed");
        let remaining = match route_document_backbone_effects(&channel.actor_uri, &channel.cmd_tx, binding_effects) {
            Ok(remaining) => remaining,
            Err(error) => {
                let _ = self.detach_sync_backbone_internal().await;
                return Err(error);
            }
        };
        self.as_window_actions().queue_host_effects(&session.app.controller_id, remaining);
        if let Some(error) = self.sync.sync_terminal_fault.take() {
            let _ = self.detach_sync_backbone_internal().await;
            return Err(error);
        }
        self.sync.sync_status = None;
        if let Some(document_key) = self.sync.sync_channel.as_ref().map(|channel| shell_hub_document_key(&channel.document_key)) {
            self.sync.publish_hub_document_status(document_key, ShellHubRemoteV1::Detached);
        }
        self.sync.sync_card_kind = None;
        self.as_session().refresh_history_snapshot().await;
        Ok(())
    }

    /// 📌️ ticket §C5 item 4 — the one EXPLICIT close (a user-initiated "Detach"), same
    /// checkpoint-before-detach guard as the two switch-triggered closes above.
    pub fn handle_sync_action<'a>(&'a mut self, action: ActionDescriptor) -> ShellTurn<'a, Result<(), String>> {

        shell_turn(async move {
            match action.action.as_str() {
                "selectFile" => {
                    self.sync.sync_card_kind = Some("file".into());
                    self.sync.sync_card_draft = self.sync.sync_backbone_uri.as_deref().filter(|uri| uri.starts_with("file://")).map(|uri| uri.trim_start_matches("file://").to_string()).unwrap_or_default();
                    #[cfg(not(target_arch = "wasm32"))]
                    self.surfaces.schedule_sync_path_pick(pick_file_path(), &mut self.settle);
                    #[cfg(target_arch = "wasm32")]
                    if let Some(path) = pick_file_path().await {
                        self.sync.sync_card_draft = path;
                    }
                    Ok(())
                }
                "selectFolder" => {
                    self.sync.sync_card_kind = Some("folder".into());
                    self.sync.sync_card_draft = self.sync.sync_backbone_uri.as_deref().filter(|uri| uri.starts_with("folder://")).map(|uri| uri.trim_start_matches("folder://").to_string()).unwrap_or_default();
                    #[cfg(not(target_arch = "wasm32"))]
                    self.surfaces.schedule_sync_path_pick(pick_folder(), &mut self.settle);
                    #[cfg(target_arch = "wasm32")]
                    if let Some(path) = pick_folder().await {
                        self.sync.sync_card_draft = path;
                    }
                    Ok(())
                }
                "browse" => match self.sync.sync_card_kind.as_deref() {
                    Some("folder") => {
                        #[cfg(not(target_arch = "wasm32"))]
                        self.surfaces.schedule_sync_path_pick(pick_folder(), &mut self.settle);
                        #[cfg(target_arch = "wasm32")]
                        if let Some(path) = pick_folder().await {
                            self.sync.sync_card_draft = path;
                        }
                        Ok(())
                    }
                    Some("file") => {
                        #[cfg(not(target_arch = "wasm32"))]
                        self.surfaces.schedule_sync_path_pick(pick_file_path(), &mut self.settle);
                        #[cfg(target_arch = "wasm32")]
                        if let Some(path) = pick_file_path().await {
                            self.sync.sync_card_draft = path;
                        }
                        Ok(())
                    }
                    _ => Ok(()),
                },
                "setSyncDraft" => {
                    if let Some(path) = action.args.as_ref().and_then(|args| args.get("path").or_else(|| args.get("value"))).and_then(|value| value.as_str()) {
                        self.sync.sync_card_draft = path.to_string();
                    }
                    Ok(())
                }
                "selectRemote" => {
                    self.sync.sync_card_kind = Some("remote".into());
                    self.sync.sync_card_draft = self.sync.sync_backbone_uri.as_deref().filter(|uri| uri.starts_with("remote://")).map(|uri| uri.trim_start_matches("remote://").to_string()).unwrap_or_default();
                    Ok(())
                }
                "attach" => {
                    let path = action.args.as_ref().and_then(|args| args.get("path")).and_then(|value| value.as_str()).unwrap_or(self.sync.sync_card_draft.as_str());
                    if path.trim().is_empty() {
                        return Ok(());
                    }
                    let kind = action.args.as_ref().and_then(|args| args.get("kind")).and_then(|value| value.as_str()).unwrap_or(self.sync.sync_card_kind.as_deref().unwrap_or("file"));
                    let uri = match kind {
                        "folder" => format!("folder://{path}"),
                        "remote" => format!("remote://{path}"),
                        _ => format!("file://{path}"),
                    };
                    self.attach_sync_backbone(uri).await
                }
                "detach" => {
                    #[cfg(target_arch = "wasm32")]
                    if self.as_session().detach_host_route_folder().await {
                        return Ok(());
                    }
                    let folder_document = self.sync.sync_backbone_uri.as_deref().filter(|uri| uri.starts_with("folder://") || uri.starts_with("file://")).and_then(|_| self.sync.sync_channel.as_ref()).map(|channel| channel.document_id.clone());
                    self.checkpoint_before_detach().await;
                    self.detach_sync_backbone_internal().await?;
                    self.sync.sync_backbone_uri = None;
                    self.sync.sync_card_kind = None;
                    self.opening.last_envelope_dsl = None;
                    if let Some(document_id) = folder_document {
                        self.history.ensure_local_folder_bindings();
                        self.history.forget_local_folder(&document_id);
                    }
                    Ok(())
                }
                FOLDER_RECONNECT_ACTION => {
                    self.history.ensure_local_folder_bindings();
                    let Some(offer) = self.docs.folder_reconnect_offer(&self.history, &self.sync) else { return Ok(()) };
                    if let Err(error) = self.reattach_local_folder(&offer).await {
                        self.prefs.note_dispatch_fault(&error, &mut self.chrome);
                    }
                    Ok(())
                }
                semio_renderer_wgpu_shell_prefs::LOCAL_FILE_OPEN_ACTION => {
                    let Some(document_id) = action.args.as_ref().and_then(|args| args.get("documentId")).and_then(|value| value.as_str()).map(str::to_string) else { return Ok(()) };
                    if let Err(error) = self.open_kept_file(&document_id).await {
                        self.prefs.note_dispatch_fault(&error, &mut self.chrome);
                    }
                    Ok(())
                }
                FOLDER_FORGET_ACTION => {
                    self.history.ensure_local_folder_bindings();
                    if let Some(offer) = self.docs.folder_reconnect_offer(&self.history, &self.sync) {
                        self.history.forget_local_folder(&offer.document_id);
                    }
                    Ok(())
                }
                _ => Ok(()),
            }

        })

    }

}
//#endregion ShellActions
