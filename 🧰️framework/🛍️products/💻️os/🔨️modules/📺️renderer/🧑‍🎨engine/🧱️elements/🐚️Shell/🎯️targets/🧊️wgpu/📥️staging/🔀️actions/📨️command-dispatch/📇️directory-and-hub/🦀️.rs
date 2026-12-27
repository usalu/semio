//! 📇️ Directory and hub: the replay shell command, the directory events pump, the hub workspace actions and artifact creation, the open artifact relay and the document opening. See [`super`].

use super::*;
use semio_renderer_wgpu_shell_plugins::{relay_open_plan, RelayOpenPlan};
#[cfg(not(target_arch = "wasm32"))]
use semio_renderer_wgpu_shell_plugins::native_open_identity_matches;

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn native_open_identity_matches_portable_cases() {
    let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("🧪️native-open-identity.json")).unwrap();
    for case in cases {
        let old = &case["resident"]; let new = &case["candidate"];
        let old_consumes: Vec<String> = serde_json::from_value(old["consumes"].clone()).unwrap();
        let new_consumes: Vec<String> = serde_json::from_value(new["consumes"].clone()).unwrap();
        let old_kinds: Vec<String> = serde_json::from_value(old["kinds"].clone()).unwrap();
        let new_kinds: Vec<String> = serde_json::from_value(new["kinds"].clone()).unwrap();
        let same = native_open_identity_matches((old["plugin"].as_str().unwrap(), old["package"].as_str(), old["digest"].as_str(), &old["manifest"], &old_consumes, &old_kinds), (new["plugin"].as_str().unwrap(), new["package"].as_str(), new["digest"].as_str(), &new["manifest"], &new_consumes, &new_kinds));
        assert_eq!(same, case["match"].as_bool().unwrap(), "{}", case["name"]);
    }
}


//#region ShellActions
impl<'ctx> ActionsCtx<'ctx> {
    //#region 🔖️DirectoryAndIdentity
    //#region 📇️DirectoryLane
    /// 📇️ ticket §C6/§3/§4 — dispatches a `ReplayShellCommand`'s `action_id`/`args` onto the directory funnel, the opening
    /// relay or the creation door; an `os.*` command this shell cannot serve is refused out loud ([`Self::refuse_replay`]) —
    /// the local studio catalog (`os.local-catalog.*`) until route B's native half lands, any unknown one as unrouted.
    pub fn handle_replay_shell_command<'a>(&'a mut self, action_id: &'a str, args: Option<&'a DslValue>) -> ShellTurn<'a, ()> {
        shell_turn(async move {
            let args_json = args.map(dsl_value_as_json);
            if action_id == "os.directory.open-administration" {
                let space_id = args_json.as_ref().and_then(|args| args.get("spaceId")).and_then(Value::as_str).unwrap_or_default().to_string();
                self.directory.open_space_administration(&space_id);
                return;
            }
            if let Some(command) = directory_command_from_action(action_id, args_json.as_ref()) {
                self.directory.dispatch_directory_command(command).await;
                return;
            }
            if action_id == "os.open-artifact" || action_id == "os.open-artifact-with" {
                self.handle_open_artifact_relay(action_id, args_json.as_ref()).await;
                return;
            }
            if action_id == "os.open-kept-document" {
                let document_id = args_json.as_ref().and_then(|args| args.get("documentId")).and_then(Value::as_str).unwrap_or_default().to_string();
                if self.open_kept_file(&document_id).await.is_err() {
                    self.prefs.refuse_replay(ReplayRefusalReasonV1::InvalidRequest, &mut self.chrome);
                }
                return;
            }
            let refusal = if action_id == "os.create-space-artifact" {
                self.replay_create_space_artifact(args_json.as_ref()).await.err()
            } else if action_id.starts_with("os.local-catalog.") {
                Some(ReplayRefusalReasonV1::LocalCatalogUnavailable)
            } else if action_id.starts_with("os.directory.") {
                Some(ReplayRefusalReasonV1::InvalidRequest)
            } else if action_id.starts_with("os.") {
                Some(ReplayRefusalReasonV1::UnroutedCommand)
            } else {
                None
            };
            if let Some(reason) = refusal {
                self.prefs.refuse_replay(reason, &mut self.chrome);
            }
        })
    }

    /// 🌱️ `os.create-space-artifact {kindChoice, name}` from the mounted Space index guest onto this shell's ONE creation door —
    /// ShellHost's route: a signed-in identity, the index's own space, a choice the space's ready catalog offers
    /// ([`space_artifact_creation_replay_choice`]); the door then seals the intent under its minted key, submits it and opens the
    /// ready artifact ([`Self::pump_hub_artifact_creation`]). A busy or not-yet-ready door asks the user to try again.
    pub async fn replay_create_space_artifact(&mut self, args: Option<&Value>) -> Result<(), ReplayRefusalReasonV1> {
        if self.directory.identity.is_none() {
            return Err(ReplayRefusalReasonV1::SignInRequired);
        }
        let index_mounted = self.sync.sync_channel.as_ref().is_some_and(|channel| channel.document_id == SPACE_INDEX_DOCUMENT_ID);
        let space_id = self.opening.open_space_id.clone().filter(|space_id| index_mounted && !space_id.is_empty()).ok_or(ReplayRefusalReasonV1::SpaceIndexRequired)?;
        if self.directory.hub_workspace.open_space_id.as_deref() != Some(space_id.as_str()) || self.directory.hub_workspace.creation.catalog.as_ref().is_none_or(|catalog| catalog.space_id != space_id) {
            self.directory.hub_workspace.open_space_id = Some(space_id.clone());
            self.directory.open_hub_artifact_creation(&space_id).await;
        }
        let (kind_id, name) = space_artifact_creation_replay_choice(args, self.directory.hub_workspace.creation.catalog.as_ref(), &space_id).await?;
        let creation = &mut self.directory.hub_workspace.creation;
        creation.kind_id = Some(kind_id);
        creation.name_draft = name;
        if hub_artifact_creation_intent(&self.directory.hub_workspace).is_none() {
            let busy = self.directory.hub_workspace.creation.catalog_phase != HubArtifactCatalogPhase::Ready || self.directory.hub_workspace.creation.operation.as_ref().is_some_and(|operation| !hub_artifact_creation_terminal(operation.phase));
            return Err(if busy { ReplayRefusalReasonV1::RouterNotReady } else { ReplayRefusalReasonV1::InvalidRequest });
        }
        self.directory.begin_hub_artifact_creation();
        self.pump_hub_artifact_creation().await;
        Ok(())
    }

    //#endregion 📇️DirectoryLane
    //#region 🔐️HubWorkspaceLane
    /// 🔐️ The ONE lane every `hub*` verb the hub workspace names runs through (slice WG6). Drafts
    /// are pure state writes; the four verbs that leave the process go through the shell's own
    /// `DirectoryTransport`, so this renderer's sign-in is the same transport its directory client
    /// already uses rather than a second HTTP door.
    ///
    /// 🏠️ Nothing here can ever stop local work: every failure lands in the session's `error` slot
    /// or in the spaces `Stale` phase, and the surface keeps rendering.
    ///
    /// 📋️ `COPY_INVITE_LINK` is deliberately unreachable on this renderer: the surface only paints
    /// that control when `clipboard_available` is set, and the wgpu frame Worker owns no clipboard
    /// door (see this file's own note in the retained editor lane).
    pub fn handle_hub_workspace_action<'a>(&'a mut self, verb: &'a str, args: Option<DslValue>) -> ShellTurn<'a, ()> {
        shell_turn(async move {
            let value = args.as_ref().and_then(|args| args.get("value")).and_then(semio_framework_value::DslValue::as_str).unwrap_or_default().to_string();
            let space_id = args.as_ref().and_then(|args| args.get("spaceId")).and_then(semio_framework_value::DslValue::as_str).unwrap_or_default().to_string();
            let delegation_id = args.as_ref().and_then(|args| args.get("delegationId")).and_then(semio_framework_value::DslValue::as_str).unwrap_or_default().to_string();
            let connection_id = args.as_ref().and_then(|args| args.get("connectionId")).and_then(semio_framework_value::DslValue::as_str).unwrap_or_default().to_string();
            match verb {
                hub_action::SET_EMAIL => self.directory.hub_workspace.email_draft = value,
                hub_action::SET_PASSWORD => self.directory.hub_workspace.password_draft = value,
                hub_action::SET_ADDRESS => self.directory.hub_workspace.address_draft = value,
                hub_action::SET_SEARCH => self.directory.hub_workspace.search_draft = value,
                hub_action::SET_SPACE_NAME => self.directory.hub_workspace.space_name_draft = value,
                hub_action::SET_INVITE_TEXT => self.directory.hub_workspace.invite_draft = value,
                hub_action::DISCARD_INVITE_LINK => self.directory.hub_workspace.invite_capability = None,
                hub_action::AGENT_DOWNLOAD => {
                    if let Some((file_name, contents)) = self.directory.hub_workspace.agents.download_file() {
                        let id = self.directory.hub_workspace.agents.credential.as_ref().map(|credential| credential.receipt.delegation_id.clone()).unwrap_or_default();
                        let saved = semio_renderer_wgpu_shell_doc_open::save_text_file(file_name, "application/json", contents).await;
                        self.directory.hub_workspace.agents.download_settled(&id, saved);
                    }
                }
                hub_action::AGENT_INSTALL_MCP => {
                    let origin = self.directory.hub_workspace.origin().to_string();
                    if let Some((id, body)) = self.directory.hub_workspace.agents.begin_install(&origin) {
                        let (status, answer) = semio_renderer_wgpu_shell_doc_open::post_agent_credential_install(semio_renderer_wgpu_hub_workspace::agent_delegations::agent_credential_install_endpoint(), body).await;
                        self.directory.hub_workspace.agents.install_settled(&id, &origin, status, &answer);
                    }
                }
                hub_action::AGENT_COPY_MCP => {
                    if let Some((id, config)) = self.directory.hub_workspace.agents.credential.as_ref().and_then(|credential| Some((credential.receipt.delegation_id.clone(), credential.mcp_config.clone()?))) {
                        if semio_renderer_wgpu_shell_doc_open::write_clipboard_text(&config).await {
                            self.directory.hub_workspace.agents.mcp_copied(&id);
                        }
                    }
                }
                hub_action::AGENT_REFRESH | hub_action::AGENT_SET_NAME | hub_action::AGENT_SET_AUDIENCE | hub_action::AGENT_SET_EXPIRY | hub_action::AGENT_CREATE | hub_action::AGENT_DISMISS | hub_action::AGENT_REVOKE_ASK | hub_action::AGENT_REVOKE_CANCEL | hub_action::AGENT_REVOKE_CONFIRM => {
                    self.directory.run_hub_agent_action(verb, value, &delegation_id).await;
                }
                hub_action::REPLAY_FIRST_RUN => self.chrome.chrome_build.start_hub_first_run(semio_renderer_wgpu_hub_workspace::hub_first_run::hub_first_run_replay_step()),
                hub_action::CLOSE_WORKSPACE => {
                    self.directory.hub_workspace.agents = Default::default();
                    self.directory.hub_workspace.open_space_id = None;
                    self.directory.hub_workspace_open = false;
                }
                hub_action::SELECT_CONNECTION => {
                    let next = select_hub_connection(&self.directory.hub_workspace.book, &connection_id);
                    if next.selected_id != self.directory.hub_workspace.book.selected_id {
                        self.directory.hub_workspace.book = next;
                        self.directory.hub_workspace.session = reduce_hub_session(&self.directory.hub_workspace.session, &HubSessionEvent::SelectConnection { connection_id });
                        self.directory.clear_hub_session_owner();
                        self.directory.hub_workspace.rows.clear();
                        self.directory.hub_workspace.members.clear();
                        self.directory.hub_workspace.open_space_id = None;
                        self.directory.persist_hub_connection_book();
                    }
                }
                hub_action::ADD_CONNECTION => match parse_hub_origin(&self.directory.hub_workspace.address_draft) {
                    Some(origin) => {
                        let connection = HubConnection { id: hub_connection_id_for_origin(&origin), kind: HubConnectionKind::Remote, label: origin.clone(), last_user_id: None, origin };
                        let connection_id = connection.id.clone();
                        self.directory.hub_workspace.book = upsert_hub_connection(&self.directory.hub_workspace.book, connection);
                        self.directory.hub_workspace.session = reduce_hub_session(&self.directory.hub_workspace.session, &HubSessionEvent::SelectConnection { connection_id });
                        self.directory.hub_workspace.address_draft.clear();
                        self.directory.clear_hub_session_owner();
                        self.directory.persist_hub_connection_book();
                    }
                    None => self.directory.hub_workspace.session.error = Some(HubSignInErrorCode::MalformedRequest),
                },
                hub_action::FORGET_CONNECTION => {
                    let selected = self.directory.hub_workspace.book.selected_id.clone();
                    self.directory.hub_workspace.book = remove_hub_connection(&self.directory.hub_workspace.book, &selected);
                    let connection_id = self.directory.hub_workspace.book.selected_id.clone();
                    self.directory.hub_workspace.session = reduce_hub_session(&self.directory.hub_workspace.session, &HubSessionEvent::SelectConnection { connection_id });
                    self.directory.clear_hub_session_owner();
                    self.directory.persist_hub_connection_book();
                }
                hub_action::CANCEL_SIGN_IN => {
                    if let Some(task) = self.directory.hub_sign_in_task.take() {
                        task.cancel();
                    }
                    self.directory.hub_workspace.session = reduce_hub_session(&self.directory.hub_workspace.session, &HubSessionEvent::Failed { code: HubSignInErrorCode::Cancelled, retry_after_seconds: None });
                }
                hub_action::SIGN_IN => self.directory.start_hub_sign_in(),
                hub_action::SIGN_OUT => {
                    self.directory.run_hub_sign_out_turn().await;
                    self.directory.hub_workspace.agents = Default::default();
                }
                hub_action::REFRESH_SPACES => self.directory.start_hub_spaces_reload(),
                hub_action::OPEN_SPACE => {
                    self.directory.hub_workspace.open_space_id = (!space_id.is_empty()).then(|| space_id.clone());
                    self.directory.reload_hub_members(&space_id).await;
                    self.directory.run_hub_agents_reload_turn().await;
                    self.directory.open_hub_artifact_creation(&space_id).await;
                    if !space_id.is_empty() {
                        let uri = format!("/spaces/{space_id}");
                        self.opening.push_uri(uri.clone());
                        let _ = self.apply_shell_uri(&uri).await;
                    }
                }
                hub_action::CREATE_SPACE => {
                    let name = self.directory.hub_workspace.space_name_draft.clone();
                    if let Some(command) = semio_renderer_wgpu_hub_contracts::space_browser::create_space_command(&name, DirectorySpaceKind::Studio, DirectorySpaceVisibility::Private) {
                        self.directory.hub_workspace.phase = semio_renderer_wgpu_hub_contracts::space_browser::SpaceBrowserPhase::Submitting;
                        self.directory.dispatch_directory_command(command).await;
                        self.directory.hub_workspace.space_name_draft.clear();
                        self.directory.start_hub_spaces_reload();
                    }
                }
                hub_action::CREATE_INVITE => self.directory.run_hub_create_invite_turn(&space_id).await,
                hub_action::REDEEM_INVITE => self.directory.run_hub_redeem_turn().await,
                hub_action::SELECT_ARTIFACT_KIND => {
                    let kind_id = args.as_ref().and_then(|args| args.get("kindId")).and_then(semio_framework_value::DslValue::as_str).unwrap_or_default();
                    let creation = &mut self.directory.hub_workspace.creation;
                    if creation.catalog.as_ref().is_some_and(|catalog| catalog.kinds.iter().any(|kind| kind.kind_id == kind_id)) {
                        creation.kind_id = Some(kind_id.to_string());
                    }
                }
                hub_action::SET_ARTIFACT_NAME => self.directory.hub_workspace.creation.name_draft = value,
                hub_action::CREATE_ARTIFACT => {
                    self.directory.begin_hub_artifact_creation();
                    self.pump_hub_artifact_creation().await;
                }
                hub_action::CANCEL_ARTIFACT_CREATION => {
                    if let Some(operation) = self.directory.hub_workspace.creation.operation.as_mut().filter(|operation| !hub_artifact_creation_terminal(operation.phase)) {
                        operation.cancel_requested = true;
                    }
                    self.pump_hub_artifact_creation().await;
                }
                hub_action::OPEN_CREATED_ARTIFACT => {
                    self.open_created_hub_artifact().await;
                }
                _ => {}
            }
            let _ = self.as_window_actions().refresh_ui(UiDirtyScope::Full).await;
        })
    }

    /// 🌱️ Drives the one creation by at most one bounded hub request per frame — its submission, its
    /// cancellation, or a status poll after the shared backoff ([`crate::hub_connection::space_artifact_creation_poll_delay_ms`]) —
    /// and opens the artifact once the receipt is `Ready`. The creation is followed for as long as the hub
    /// answers; only a hub silent past the shared bound makes it `Indeterminate` (the hub may still finish
    /// it), never `Failed` — React's worker follows the same contract (`🌱️creation-polling`). A `409` on the
    /// submission means the catalog generation moved: the door re-reads the catalog instead of
    /// retrying. Answers whether the door changed.
    pub async fn pump_hub_artifact_creation(&mut self) -> bool {
        let Some(operation) = self.directory.hub_workspace.creation.operation.clone() else { return false };
        if hub_artifact_creation_terminal(operation.phase) {
            if operation.ready.is_some() && operation.opening == HubArtifactOpening::Idle {
                self.open_created_hub_artifact().await;
                return true;
            }
            if operation.opening == HubArtifactOpening::Opening && !self.opening.document_opening.as_ref().is_some_and(ShellDocumentOpening::running) {
                let opened = operation.ready.as_ref().is_some_and(|ready| self.sync.sync_channel.as_ref().is_some_and(|channel| channel.document_id == ready.artifact_id));
                if let Some(current) = self.directory.hub_workspace.creation.operation.as_mut() {
                    current.opening = if opened { HubArtifactOpening::Opened } else { HubArtifactOpening::Failed };
                }
                return true;
            }
            return false;
        }
        let Some(client) = self.directory.directory_client.clone() else { return false };
        let now_ms = directory_now_ms();
        if semio_renderer_wgpu_hub_workspace::hub_connection::space_artifact_creation_unreachable(operation.last_answered_at_ms, now_ms) {
            if let Some(current) = self.directory.hub_workspace.creation.operation.as_mut() {
                current.phase = SpaceArtifactCreationPhaseV1::Indeterminate;
            }
            return true;
        }
        let request_id = operation.intent.request_id.as_str();
        let context = self.directory.directory_command_ctx();
        let (receipt, submission, cancellation) = if !operation.submitted {
            (client.create_space_artifact(&context, &operation.space_id, &operation.intent).await, true, false)
        } else if operation.cancel_requested && !operation.cancel_sent {
            (client.cancel_space_artifact_creation(&context, &operation.space_id, request_id).await, false, true)
        } else if now_ms >= operation.next_poll_at_ms {
            (client.space_artifact_creation_status(&context, &operation.space_id, request_id).await, false, false)
        } else {
            return false;
        };
        let mut refresh_catalog = false;
        {
            let Some(current) = self.directory.hub_workspace.creation.operation.as_mut().filter(|current| current.intent.request_id == operation.intent.request_id) else { return false };
            current.submitted = true;
            current.cancel_sent |= cancellation;
            let answered_at_ms = directory_now_ms();
            current.next_poll_at_ms = answered_at_ms.saturating_add(semio_renderer_wgpu_hub_workspace::hub_connection::space_artifact_creation_poll_delay_ms(current.polls));
            current.polls = current.polls.saturating_add(1);
            if receipt.is_ok() {
                current.last_answered_at_ms = answered_at_ms;
            }
            match receipt {
                Ok(status) if status.catalog_generation_id == current.intent.expected_catalog_generation_id && status.ready.as_ref().is_none_or(|ready| ready.kind_id == current.intent.kind_id) => {
                    current.phase = status.phase;
                    current.ready = status.ready;
                }
                Ok(_) => current.phase = SpaceArtifactCreationPhaseV1::Failed,
                Err(DirectoryClientError::Http { status: 409, .. }) if submission => {
                    current.phase = SpaceArtifactCreationPhaseV1::Failed;
                    refresh_catalog = true;
                }
                Err(DirectoryClientError::Http { status, .. }) if (400..500).contains(&status) => current.phase = SpaceArtifactCreationPhaseV1::Failed,
                Err(DirectoryClientError::Unauthorized) => current.phase = SpaceArtifactCreationPhaseV1::Failed,
                Err(_) => {}
            }
        }
        if refresh_catalog {
            let space_id = operation.space_id.clone();
            let operation = self.directory.hub_workspace.creation.operation.take();
            self.directory.open_hub_artifact_creation(&space_id).await;
            self.directory.hub_workspace.creation.operation = operation;
        }
        true
    }

    /// 🚪️ Opens a ready artifact through the ordinary document-open relay, bound to its space, with
    /// the dialect and schema the hub's receipt names; the relay resolves and mounts the owning app.
    /// The relay's open is frame-pumped, so the door stays `Opening` until it settles, and is `Opened`
    /// only when this shell's document binding then names the created artifact
    /// ([`Self::pump_hub_artifact_creation`]).
    pub async fn open_created_hub_artifact(&mut self) {
use semio_framework_artifact_reference::io::text::artifact_reference::{DialectCoordinateText as _};

        let Some((ready, space_id)) = self.directory.hub_workspace.creation.operation.as_ref().and_then(|operation| operation.ready.clone().map(|ready| (ready, operation.space_id.clone()))) else { return };
        if let Some(operation) = self.directory.hub_workspace.creation.operation.as_mut() {
            operation.opening = HubArtifactOpening::Opening;
        }
        let dialect = semio_framework_artifact_reference::ArtifactDialect { artifact_kind: ready.parent_dialect.artifact_kind.clone(), standard: ready.parent_dialect.standard.clone(), subset: ready.parent_dialect.subset.clone() };
        let args = serde_json::json!({ "artifactRef": dialect.to_coordinate(), "documentId": ready.artifact_id, "schema": ready.artifact_schema, "spaceId": space_id });
        self.handle_open_artifact_relay("os.open-artifact", Some(&args)).await;
    }

    //#endregion 🔐️HubWorkspaceLane
    /// 📂️ Opens the relay's exact `documentId`/`schema` pair with `spaceId` pinning
    /// `open_space_id` first so default binding computation sees it. An app-only relay is a no-op.
    ///
    /// 🌐️ One body on both targets: resolving the owner of an artifact kind, installing it on demand
    /// (O2's `install_plugin`, whose progress + cancel band the chrome paints), switching the
    /// session to its app and binding that session to its document on the shell's `ArtifactHost`.
    /// A document the host cannot serve is refused out loud (`open-artifact.document-failed`), never
    /// dropped: the caller's `documentId` either binds or explains itself.
    ///
    /// 🎬️ The relay used to open every artifact inside whatever session happened to be mounted, so
    /// a hub that was showing `home` opened a cad document into `home`. The target's own app ref —
    /// or, when the caller has none, the kind's declared owner — decides the session, and the owner
    /// is installed on demand exactly as React's `openArtifactWithAppRef` installs it.
    pub async fn handle_open_artifact_relay(&mut self, action_id: &str, args: Option<&Value>) {
        let target = match open_artifact_relay_target(action_id, args) {
            Ok(target) => target,
            Err(error) => {
                debug_log(&format!("[TRACE] wgpu shell os.open-artifact relay rejected: {error}"));
                return;
            }
        };
        if self.opening.document_opening.as_ref().is_some_and(ShellDocumentOpening::running) {
            let is_de = self.prefs.locale_id == "de";
            self.chrome.show_transient_notice(shell_chrome_string("document.open.busy", is_de), semio_framework::Severity::Info, Some("document.open.busy"));
            return;
        }
        if let Some(space_id) = target.space_id.clone() {
            self.opening.open_space_id = Some(space_id);
        }
        #[cfg(not(target_arch = "wasm32"))]
        if self.opening.begin_document_resolution(&target, &self.plugins, &self.prefs, &self.directory) {
            return;
        }
        #[cfg(not(target_arch = "wasm32"))]
        if semio_renderer_wgpu_host_base::native_generation_channel::enabled() {
            use semio_framework_artifact_reference::io::text::artifact_reference::DialectCoordinateText as _;
            let catalog = self.plugins.native_catalog.as_ref();
            let explicit = target.plugin_id.as_ref().zip(target.app_id.as_ref()).map(|(plugin, app)| (plugin.clone(), app.clone()));
            let pinned = semio_renderer_wgpu_shell_plugins::pinned_app_for(&self.plugins.default_app_pins, &target.dialect.to_coordinate(), target.role.as_str());
            let selected = explicit.or_else(|| pinned.filter(|(plugin, app)| catalog.is_some_and(|entries| entries.iter().any(|entry| entry.plugin_id == *plugin && entry.manifest.apps.iter().any(|candidate| candidate.id == *app && candidate.dialect == target.dialect && candidate.role == target.role))))).or_else(|| {
                let entry = catalog?.iter().find(|entry| entry.native_artifact_kinds().iter().any(|kind| kind == &target.dialect.artifact_kind))?;
                let app = semio_renderer_wgpu_shell_plugins::find_dialect_app(entry, &target.dialect, target.role)?;
                Some((entry.plugin_id.clone(), app.id.clone()))
            });
            let Some((plugin_id, app_id)) = selected else {
                self.prefs.refuse_replay(ReplayRefusalReasonV1::OpenRejected, &mut self.chrome);
                return;
            };
            if !self.plugins.plugins.iter().any(|entry| entry.plugin_id == plugin_id) {
                let candidates = match self.plugins.plan_native_catalog_install(&plugin_id) {
                    Ok(entries) if entries.iter().any(|entry| entry.plugin_id == plugin_id && entry.manifest.apps.iter().any(|app| app.id == app_id)) => entries,
                    _ => { self.prefs.refuse_replay(ReplayRefusalReasonV1::OpenRejected, &mut self.chrome); return; }
                };
                let residents = self.plugins.plugins.clone();
                let suppressed = self.plugins.suppressed_native_plugins.clone();
                let session = self.docs.session.as_ref().map(|session| (session.plugin_id.clone(), session.instance_id, session.app.id.clone()));
                let space = self.opening.open_space_id.clone();
                let pins = self.plugins.default_app_pins.clone();
                let worker_candidates = candidates.clone();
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
                let document = target.document_id.zip(target.schema).map(|(document_id, schema)| ShellDocumentOpenTarget { document_id, schema, checkpoint: None });
                let mut opening = ShellDocumentOpening::new(app_id.clone(), ShellDocumentOpenPhase::Resolving, plugin_id, app_id, document, Some(pending));
                opening.cancel = Some(cancel);
                opening.resolve_step = resolve_step;
                self.opening.document_opening = Some(opening);
                self.settle.owe_refresh(UiDirtyScope::Full);
                return;
            }
            let Some(program) = self.plugins.plugins.iter().find(|entry| entry.plugin_id == plugin_id).cloned() else { return };
            let Some(app) = program.manifest.apps.iter().find(|app| app.id == app_id) else { self.prefs.refuse_replay(ReplayRefusalReasonV1::OpenRejected, &mut self.chrome); return; };
            let document = target.document_id.zip(target.schema).map(|(document_id, schema)| ShellDocumentOpenTarget { document_id, schema, checkpoint: None });
            if self.docs.session.as_ref().is_some_and(|session| session.plugin_id == plugin_id && session.app.id == app_id) {
                if let Some(document) = document { self.begin_document_seed(document).await; }
                return;
            }
            let label = app.label.resolve(self.prefs.active_terminology(), self.prefs.active_locale()).to_string();
            let Some(program) = catalog.and_then(|entries| entries.iter().find(|entry| native_open_identity_matches((&entry.plugin_id, entry.package_id.as_deref(), entry.component_sha256.as_deref(), &entry.manifest, entry.native_consumes(), entry.native_artifact_kinds()), (&program.plugin_id, program.package_id.as_deref(), program.component_sha256.as_deref(), &program.manifest, program.native_consumes(), program.native_artifact_kinds())) && entry.has_native_generation_lease() && entry.native_generation_is_active())).cloned() else {
                self.prefs.refuse_replay(ReplayRefusalReasonV1::OpenRejected, &mut self.chrome);
                return;
            };
            let requested_app = app_id.clone();
            let pending = ShellDetached::spawn_waking(async move { program.create_app(&requested_app).await.map(ShellDocumentOpenAnswer::Instantiated) });
            self.opening.document_opening = Some(ShellDocumentOpening::new(label, ShellDocumentOpenPhase::Instantiating, plugin_id, app_id, document, Some(pending)));
            self.settle.owe_refresh(UiDirtyScope::Full);
            return;
        }
        let switch = match (&target.plugin_id, &target.app_id) {
            (Some(plugin_id), Some(app_id)) => match self.plugins.install_plugin(plugin_id).await {
                Err(error) => {
                    debug_log(&format!("[TRACE] wgpu shell os.open-artifact could not install {plugin_id}: {error}"));
                    None
                }
                Ok(()) => self.plugins.plugins.iter().find(|entry| entry.plugin_id == *plugin_id).and_then(|program| program.manifest.apps.iter().find(|app| app.id == *app_id).cloned()).map(|app| (plugin_id.clone(), app)),
            },
            _ => self.plugins.resolve_activation_owner_app(&target.dialect, target.role).await,
        };
        let document = match (target.document_id, target.schema) {
            (Some(document_id), Some(schema)) => Some(ShellDocumentOpenTarget { document_id, schema, checkpoint: None }),
            _ => None,
        };
        let mounted = self.docs.session.as_ref().map(|session| (session.plugin_id.as_str(), session.app.id.as_str()));
        let plan = relay_open_plan(switch.as_ref().map(|(plugin_id, app)| (plugin_id.as_str(), app.id.as_str())), mounted);
        if plan == RelayOpenPlan::Refuse {
            self.prefs.refuse_replay(ReplayRefusalReasonV1::OpenRejected, &mut self.chrome);
            return;
        }
        match switch {
            Some((plugin_id, app)) if plan == RelayOpenPlan::Switch => {
                let Some(program) = self.plugins.plugins.iter().find(|entry| entry.plugin_id == plugin_id).cloned() else {
                    debug_log(&format!("[TRACE] wgpu shell os.open-artifact could not switch to {plugin_id}: program missing"));
                    return;
                };
                let (terminology, locale) = (self.prefs.active_terminology(), self.prefs.active_locale());
                let label = app.label.resolve(terminology, locale).to_string();
                let app_id = app.id.clone();
                let pending = ShellDetached::spawn(async move { program.create_app(&app_id).await.map(ShellDocumentOpenAnswer::Instantiated) });
                self.opening.document_opening = Some(ShellDocumentOpening::new(label, ShellDocumentOpenPhase::Instantiating, plugin_id, app.id, document, Some(pending)));
            }
            _ => {
                if let Some(document) = document {
                    self.begin_document_seed(document).await;
                }
            }
        }
    }

    /// 🌱️ Starts the document half of an open in the mounted session: the host half is prepared on
    /// this turn, and the guest's genesis load runs detached; [`Self::advance_document_opening`] binds the
    /// document once it answers. A preparation that fails settles the open as failed.
    pub async fn begin_document_seed(&mut self, document: ShellDocumentOpenTarget) {
        let Some(session) = self.docs.session.clone() else {
            self.opening.fail_document_opening("document open has no mounted session".to_string(), &mut self.chrome, &self.prefs);
            return;
        };
        let label = session.app.label.resolve(self.prefs.active_terminology(), self.prefs.active_locale()).to_string();
        let opening = self.opening.document_opening.take();
        let (bindings, surface) = self.opening.default_bindings_for_current_session(&self.directory, &self.docs);
        let prepared = match self.prepare_document_open(document.document_id, document.schema, bindings, surface, None, document.checkpoint).await {
            Ok(prepared) => prepared,
            Err(error) => {
                self.opening.document_opening = opening;
                self.opening.fail_document_opening(error, &mut self.chrome, &self.prefs);
                return;
            }
        };
        let seed_cancel = prepared.seed.as_ref().map(|seed| seed.ctx.cancel.clone());
        let pending = ShellDetached::spawn({
            let (plugin, instance_id, seed) = (prepared.plugin.clone(), prepared.session.instance_id, prepared.seed.clone());
            async move { seed_hub_document(plugin, instance_id, seed).await.map(ShellDocumentOpenAnswer::Seeded).map_err(semio_renderer_wgpu_program_bridge::ProgramFault::from) }
        });
        let mut opening = opening.unwrap_or_else(|| ShellDocumentOpening::new(label, ShellDocumentOpenPhase::Seeding, session.plugin_id.clone(), session.app.id.clone(), None, None));
        opening.phase = ShellDocumentOpenPhase::Seeding;
        opening.cancel = seed_cancel;
        opening.pending = Some(pending);
        opening.prepared = Some(prepared);
        self.opening.document_opening = Some(opening);
    }

    //#endregion 🔖️DirectoryAndIdentity
}
//#endregion ShellActions
