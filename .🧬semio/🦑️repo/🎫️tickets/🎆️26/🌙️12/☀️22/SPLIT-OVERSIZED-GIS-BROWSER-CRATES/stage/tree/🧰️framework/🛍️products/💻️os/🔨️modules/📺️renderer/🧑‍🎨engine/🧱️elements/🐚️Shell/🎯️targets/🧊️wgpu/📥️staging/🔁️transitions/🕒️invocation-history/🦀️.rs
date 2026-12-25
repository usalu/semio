//! 🕒️ Invocation history: folding a history patch, the landed check-in and the space index touch.

use super::*;

impl<'ctx> TransitionsCtx<'ctx> {
    /// 🧾️ ticket §C5 — folds an `InvocationResult.history_patch` (present on every `handleAction`/
    /// `handleCommand` response, per `🌉️ProgramBridge/🎯️targets/🧊️wgpu/🦀️.rs`'s `AppFrame::Invocation` decode)
    /// into the running projection, updates the idle clock, and — the instant a checkpoint THIS shell
    /// itself asked for (`checkpoint_dispatched`) is observed to have actually landed — fires
    /// `TouchArtifact` on the space index (§C5 item 6). Called from both `dispatch_action` and
    /// `dispatch_command` right after their own `program.handle_action`/`handle_command` call.
    ///
    /// 🪐️ `TouchArtifact` on the space index needs the native `ArtifactHost` document-sync
    /// backbone (it opens a second actor for the `s.space` index document). The browser build
    /// links no such host, so the checkpoint still lands and the projection still folds — only
    /// the index touch is skipped, and skipping it is visible in this one place.
    pub fn observe_invocation_history<'a>(&'a mut self, history_patch: Option<&'a semio_framework::kernel::HistoryPatch>) -> ShellTurn<'a, ()> {
        shell_turn(async move {
            let Some(patch) = history_patch else { return };
            if patch.cursor >= self.history.history_cursor {
                self.as_session().observe_history_time_travel(patch.time_travel.as_ref());
                self.history.observe_history_reprojection(patch.reprojection.as_ref());
            }
            if !fold_history_patch(&mut self.history.history_entries, &mut self.history.history_cursor, patch, false) {
                return;
            }
            let count = uncommitted_edit_count(&self.history.history_entries);
            if count == 0 {
                self.sync.last_uncommitted_edit_at_ms = None;
                self.sync.auto_checkin_pending = false;
            } else {
                self.sync.last_uncommitted_edit_at_ms = Some(chrome_now_ms() as i64);
            }
            let landed = checkpoint_landed(self.history.history_current_checkpoint_id.as_deref(), patch.current_checkpoint_id.as_deref(), self.sync.checkpoint_dispatched);
            if patch.current_checkpoint_id.is_some() {
                self.history.history_current_checkpoint_id = patch.current_checkpoint_id.clone();
            }
            if !landed {
                return;
            }
            self.sync.checkpoint_dispatched = false;
            #[cfg(not(target_arch = "wasm32"))]
            {
                let Some(space_id) = self.opening.open_space_id.clone() else { return };
                let Some(document_id) = self.sync.sync_channel.as_ref().map(|channel| channel.document_id.clone()) else { return };
                self.sync.request_hub_check_in(&space_id, &document_id);
                if document_id != SPACE_INDEX_DOCUMENT_ID {
                    self.touch_space_index_artifact(&space_id, &document_id).await;
                }
            }
        })
    }

    /// 📌️ ticket §C5 item 6 — `TouchArtifact` on the space's `index` document after a successful
    /// checkpoint, mirroring the React shell's `touchSpaceIndexArtifact`. Reuses the CURRENTLY visible
    /// session outright when it already IS this exact space's own index document (avoiding a second
    /// `document_host` actor under the shared, non-space-scoped `"index"` key entirely); otherwise
    /// spawns a FRESH, non-visible `s.space` editor instance + backbone attach for the duration of the
    /// one `touchArtifact` dispatch, then tears both down immediately. Unlike the React shell's cached
    /// background instance (`spaceIndexInstanceRef`), this does not cache across calls: `document_host`
    /// keys its actor registry by the bare document id, not `(spaceId, documentId)`, so a PERSISTENT
    /// background actor under `"index"` risks silently being replaced by a later legitimate
    /// `open_document`/`attach_sync_backbone` call for a DIFFERENT space's index (or vice versa) with
    /// no way for either side to detect the swap — spinning up fresh each time trades a little
    /// efficiency for provable correctness under that shared-key constraint.
    ///
    /// 🐚️ Reuse the live session outright when it's already this exact space's own index document.
    /// Calls `program.handle_command` DIRECTLY rather than `self.dispatch_command` (which would
    /// recurse back into `observe_invocation_history` → `touch_space_index_artifact` — `rustc`
    /// rightly refuses that as unbounded async recursion without `Box::pin`; a direct low-level
    /// call is also the more honest shape here, since `touchArtifact` requests no `Effect`s for
    /// `dispatch_command`'s own effect loop to process).
    ///
    /// 🐚️ `document_host` keys its actor registry by the bare document id ("index", not
    /// space-scoped) — opening a background actor under that key while the MAIN slot is ALSO
    /// showing "index" for a DIFFERENT space would silently sever that live session's own backbone
    /// (`ArtifactHost::open`'s own "idempotent per id" contract). Skip rather than risk it.
    #[cfg(not(target_arch = "wasm32"))]
    pub async fn touch_space_index_artifact(&mut self, space_id: &str, artifact_id: &str) {
        let now_ms = chrome_now_ms();
        let actor = self.directory.identity.as_ref().map(|identity| identity.user_id.clone()).unwrap_or_else(|| self.directory.shell_session_id.clone());
        let arguments: BTreeMap<String, DslValue> = BTreeMap::from([("id".to_string(), semio_framework_value::DslValue::String(artifact_id.to_string())), ("nowMs".to_string(), semio_framework_value::DslValue::float(now_ms)), ("actor".to_string(), semio_framework_value::DslValue::String(actor.clone()))]);
        if self.sync.sync_channel.as_ref().map(|channel| channel.document_id.as_str()) == Some(SPACE_INDEX_DOCUMENT_ID) && self.opening.open_space_id.as_deref() == Some(space_id) {
            let Some(session) = self.docs.session.clone() else { return };
            let Some(program) = self.plugins.plugins.iter().find(|entry| entry.plugin_id == session.plugin_id).cloned() else { return };
            let Some(app) = find_space_index_app(&program, semio_framework::manifest::AppRole::Editor).cloned() else { return };
            let invocation = semio_framework::manifest::CommandInvocation {
                address: semio_framework::manifest::CommandAddress { owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: session.plugin_id.clone(), app_id: app.id.clone() }, command_id: "touchArtifact".into() },
                arguments,
            };
            let command_json = semio_framework_pack_json::to_json_string(&invocation);
            match program.handle_command(session.instance_id, &command_json, &session.view_state).await {
                Ok(result) => self.as_window_actions().queue_host_effects(&session.app.controller_id, result.requested_effects),
                Err(error) => { let detail = self.prefs.note_refused_open(error, &mut self.chrome); debug_log(&format!("[TRACE] wgpu shell touchArtifact (live session) failed: {detail}")); },
            }
            return;
        }
        if self.sync.sync_channel.as_ref().map(|channel| channel.document_id.as_str()) == Some(SPACE_INDEX_DOCUMENT_ID) {
            debug_log(&format!("[TRACE] wgpu shell touchArtifact skipped: main session already holds the shared \"index\" actor for a different space"));
            return;
        }
        let Some(program) = self.plugins.plugins.iter().find(|entry| find_space_index_app(entry, semio_framework::manifest::AppRole::Editor).is_some()).cloned() else { return };
        let Some(app) = find_space_index_app(&program, semio_framework::manifest::AppRole::Editor).cloned() else { return };
        let Some(space_index) = program_space_index(&program) else { return };
        let instance_id = match program.create_app(&app.id).await {
            Ok(id) => id,
            Err(error) => {
                debug_log(&format!("[TRACE] wgpu shell touchArtifact background instance failed: {error}"));
                return;
            }
        };
        let data_dir = self.directory.identity_env.as_ref().and_then(|env| env.data_dir.as_deref());
        let surface = semio_framework::manifest::surface_app_id(&app.dialect, semio_framework::manifest::AppRole::Editor);
        let bindings = default_persistence_bindings(self.directory.identity.as_ref(), Some(space_id), data_dir, Some(surface.as_str()));
        let actor_uri = format!("actor://{SPACE_INDEX_DOCUMENT_ID}");
        if let Err(error) = bind_wgpu_document_socket_surface(&self.sync.document_host, SPACE_INDEX_DOCUMENT_ID, &space_index.document_schema, &bindings, &program, &app, &app.window_kinds.first().id) {
            debug_log(&format!("[TRACE] wgpu shell touchArtifact document admission failed: {error}"));
            program.destroy_app(instance_id);
            return;
        }
        let channels = self.sync.document_host.open(ArtifactActorConfig { actor_identity_grant: semio_framework_value::RetainedCloneGrant {maximum_items:1024,maximum_copy_bytes:65536,maximum_capacity_bytes:65536,maximum_release_bytes:65536,maximum_depth:64},  document_id: SPACE_INDEX_DOCUMENT_ID.to_string(), schema: space_index.document_schema, bindings, watch_external: true, actor: actor.clone() }).await;
        let binding_generation = match self.sync.mint_sync_binding_generation() {
            Ok(generation) => generation,
            Err(error) => {
                debug_log(&format!("[TRACE] wgpu shell touchArtifact binding generation failed: {error}"));
                self.sync.document_host.close_key(&channels.document_key);
                program.destroy_app(instance_id);
                return;
            }
        };
        let binding_effects = match program.bind_document_backbone(instance_id, binding_generation, &actor_uri).await {
            Ok(effects) => effects,
            Err(error) => {
                let detail = self.prefs.note_refused_open(error, &mut self.chrome);
                if let Err(refusal) = program.retire_document_backbone(instance_id, binding_generation, &actor_uri).await { self.prefs.note_refused_open(refusal, &mut self.chrome); }
                debug_log(&format!("[TRACE] wgpu shell touchArtifact document-backbone bind failed: {detail}"));
                let _ = channels.cmd_tx.send(ArtifactActorMsg::Detach);
                self.sync.document_host.close_key(&channels.document_key);
                program.destroy_app(instance_id);
                return;
            }
        };
        match route_document_backbone_effects(&actor_uri, &channels.cmd_tx, binding_effects) {
            Ok(remaining) => self.as_window_actions().queue_host_effects(&app.controller_id, remaining),
            Err(error) => debug_log(&format!("[TRACE] wgpu shell touchArtifact document-backbone egress failed: {error}")),
        }
        let _ = channels.cmd_tx.send(ArtifactActorMsg::LocalMutations { envelopes: Vec::new() });
        let invocation = semio_framework::manifest::CommandInvocation {
            address: semio_framework::manifest::CommandAddress { owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: program.plugin_id.clone(), app_id: app.id.clone() }, command_id: "touchArtifact".into() },
            arguments,
        };
        let command_json = semio_framework_pack_json::to_json_string(&invocation);
        let view_state = ViewModel::new(self.prefs.active_locale(), self.prefs.active_terminology());
        match program.handle_command(instance_id, &command_json, &view_state).await {
            Ok(result) => match route_document_backbone_effects(&actor_uri, &channels.cmd_tx, result.requested_effects) {
                Ok(remaining) => self.as_window_actions().queue_host_effects(&app.controller_id, remaining),
                Err(error) => debug_log(&format!("[TRACE] wgpu shell touchArtifact document-backbone egress failed: {error}")),
            },
            Err(error) => { let detail = self.prefs.note_refused_open(error, &mut self.chrome); debug_log(&format!("[TRACE] wgpu shell touchArtifact dispatch failed: {detail}")); },
        }
        if let Err(error) = program.retire_document_backbone(instance_id, binding_generation, &actor_uri).await {
            let detail = self.prefs.note_refused_open(error, &mut self.chrome);
            debug_log(&format!("[TRACE] wgpu shell touchArtifact document-backbone retirement failed: {detail}"));
        }
        let _ = channels.cmd_tx.send(ArtifactActorMsg::Detach);
        self.sync.document_host.close_key(&channels.document_key);
        program.destroy_app(instance_id);
    }
}
