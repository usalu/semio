//! 🔌️ Plugin activation and bindings of the headless workspace: activation attempts, artifact channel opening, shell route and action adapter binding, cancellable activation jobs and installed artifact bindings. See [`super`].

use super::*;
#[cfg(not(target_arch = "wasm32"))]
use semio_plugin_host::GuestRuntime as _;

impl HeadlessWorkspace {
    /// 🔌️ Best-effort real activation attempt for `plugin_id` — see `activate_plugin_instance`'s own
    /// doc for exactly what this proves and what it deliberately does not.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn attempt_plugin_activation(&self, plugin_id: &str) -> Result<PluginActivationOutcome, GatewayError> {
        let repo_root = self.repo_root.clone().ok_or_else(|| GatewayError::new(GatewayErrorCode::Internal, "repo root not found — cannot locate the plugin registry or compiled wasm"))?;
        let registry = load_plugin_registry(&repo_root)?;
        let entry = find_plugin_entry(&registry, plugin_id)?;
        let descriptor = semio_os_mcp_catalog::plugin_paths_and_descriptor::load_plugin_model_descriptor(&repo_root, entry)?;
        let editor_app = descriptor.manifest.apps.iter().find(|app| app.role == semio_framework::AppRole::Editor).ok_or_else(|| GatewayError::new(GatewayErrorCode::NotFound, format!("plugin `{plugin_id}` declares no editor app")))?;
        let app_ref = semio_framework::AppRef { plugin_id: plugin_id.to_string(), app_id: editor_app.id.clone() };
        let runtime = shared_plugin_runtime()?;
        let (guest, outcome) = activate_plugin_instance(runtime.as_ref(), &repo_root, entry, &descriptor, &app_ref, &self.actor_label(), 1)?;
        semio_framework_async::block_on(runtime.drop_instance(guest));
        Ok(outcome)
    }

    /// 🔌️ Constructs a real `crate::actions::ArtifactChannel` for `plugin_id` — what [Design notes](README.md#source-notes-24).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn open_artifact_channel(&self, plugin_id: &str) -> Result<PluginArtifactChannel, GatewayError> {
        open_plugin_artifact_channel(self.plugin_components().as_ref(), plugin_id, None, &self.actor_label(), self.host_driver_policy, self.operation_policy)
    }

    /// 🐚️ Publishes this session's channel decision into the workspace. Called once, by
    /// `server_for_workspace_options`, with the SAME binding `ShellRoutedArtifactChannel` and
    /// `context_resolve` hold — never a second, divergent one.
    pub fn bind_shell_route(&self, binding: Arc<SessionChannelBinding>, catalog: Arc<Catalog>) {
        let _ = self.shell_route.set((binding, catalog));
    }

    /// 🔀️ The channel an artifact-level verb executes on. `create_plugin_artifact` and
    /// `export_artifact_media` used to hardcode `open_artifact_channel`, which meant a session that
    /// had resolved `shell` still created and exported against THIS process's interpreter — two
    /// document owners for one session. They now ask here, so the binding governs every verb.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn open_session_artifact_channel(&self, plugin_id: &str, app_id: Option<&str>) -> Result<ArtifactChannels, GatewayError> {
        self.open_session_artifact_channel_scoped(plugin_id, app_id, &ActivationScope::detached())
    }

    /// 🎚️ [`Self::open_session_artifact_channel`] under a caller's progress and cancel: a headless
    /// plugin channel resolves, reads, hashes and loads or compiles its component in `scope`.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn open_session_artifact_channel_scoped(&self, plugin_id: &str, app_id: Option<&str>, scope: &ActivationScope) -> Result<ArtifactChannels, GatewayError> {
        if let Some((binding, catalog)) = self.shell_route.get() {
            if binding.resolve() == ChannelKind::Shell {
                return Ok(ArtifactChannels::ShellDirect(ShellArtifactChannel::new(Arc::clone(binding), Arc::clone(catalog)).for_plugin(plugin_id)));
            }
        }
        Ok(ArtifactChannels::Plugin(open_plugin_artifact_channel_scoped(self.plugin_components().as_ref(), plugin_id, app_id, &self.actor_label(), scope, self.host_driver_policy, self.operation_policy)?))
    }

    /// 🔌️ Binds the root-owned `ActionAdapter` once, before the server serves. Idempotent: a second
    /// bind is ignored rather than swapping the adapter under an in-flight call.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn bind_root_action_adapter(&self, actions: Arc<ActionAdapter>) {
        let _ = self.root_actions.set(actions);
    }

    /// 🎬️ The root-owned `ActionAdapter` of a serving gateway, for a read that computes on demand.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn root_action_adapter(&self) -> Option<Arc<ActionAdapter>> {
        self.root_actions.get().cloned()
    }

    /// 📖️ `plugin_id`'s LIVE headless session document, off the root adapter's own guest instance —
    /// the one a committed `action_invoke` mutated. `None` when no adapter is bound (a bare
    /// workspace in a unit test) or when this workspace's catalog gives the plugin no instance slot.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn read_live_session_artifact_bytes(&self, artifact_id: &str, plugin_id: &str, app_id: &str) -> Result<Option<(Vec<u8>, Vec<u8>)>, GatewayError> {
        let Some(actions) = self.root_actions.get() else { return Ok(None) };
        let Some(instance) = actions.artifact_instance(artifact_id, plugin_id, app_id)? else { return Ok(None) };
        actions.read_session_artifact(instance).map(Some)
    }

    /// 🧾️ The pair a history read folds: a folder persists its guest's pair after every commit ([`HeadlessWorkspace::read_open_artifact_bytes`]), so
    /// only a shell-owned session, whose document lives in the shell, is read back from its owner.
    pub(crate) fn read_history_bytes(&self, artifact_id: &str) -> Result<Option<(Vec<u8>, Vec<u8>)>, GatewayError> {
        #[cfg(not(target_arch = "wasm32"))]
        if self.shell_route.get().is_some_and(|(route, _)| route.resolve() == ChannelKind::Shell) {
            return self.read_artifact_bytes(artifact_id);
        }
        self.read_open_artifact_bytes(artifact_id)
    }

    /// 🔗️ `artifact_id`'s live document for an inference binding, under `scope`. A headless plugin
    /// session is activated first — component resolved, read, content-hashed and compiled, guest
    /// opened — reporting each phase it actually runs, and the document is read from it after that.
    /// Every other lane (an open probe, a shell-owned session, a hub or folder row) only reads.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn bind_artifact_document(&self, artifact_id: &str, scope: &ActivationScope) -> Result<Option<(Vec<u8>, Vec<u8>)>, GatewayError> {
        if let Some(binding) = self.plugin_artifact_binding(artifact_id) {
            let shell_owned = self.shell_route.get().is_some_and(|(route, _)| route.resolve() == ChannelKind::Shell);
            if let (false, Some(actions), Some(instance)) = (shell_owned, self.root_actions.get(), self.root_actions.get().map(|actions| actions.artifact_instance(artifact_id, &binding.plugin_id, &binding.app_id)).transpose()?.flatten()) {
                actions.activate_session(instance, scope)?;
            }
        }
        scope.enter(ActivationPhase::ReadingDocument).map_err(activation_fault)?;
        self.read_artifact_bytes(artifact_id)
    }

    /// 🪆️ `artifact_id`'s owned members for an inference binding, read from the instance that holds the document: the shell's for a
    /// shell-owned one, else this workspace's guest, into which a folder or hub document nobody has touched yet is bound first
    /// (the route `artifact_state`'s `children` facet takes). A probe or a document no installed program owns has none.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn artifact_children(&self, artifact_id: &str, scope: &ActivationScope) -> Result<Vec<(String, Vec<u8>)>, GatewayError> {
        let Some(actions) = self.root_actions.get() else { return Ok(Vec::new()) };
        let shell_owned = self.shell_route.get().is_some_and(|(route, _)| route.resolve() == ChannelKind::Shell);
        if !shell_owned && !matches!(self.history_subject(artifact_id), Ok(crate::artifact_history::Subject::Guest)) {
            return Ok(Vec::new());
        }
        let instance = actions.select_artifact_instance(artifact_id, scope)?;
        actions.read_session_child_heads(instance)
    }

    /// ⏳️ [`Self::create_plugin_artifact`] as a job — see [`Self::run_activation_job`].
    #[cfg(not(target_arch = "wasm32"))]
    pub fn create_plugin_artifact_cancellably(self: &Arc<Self>, artifact_id: &str, kind: &InstalledArtifactKind, initial: Option<serde_json::Value>, scope: ActivationScope) -> Result<(usize, usize), GatewayError> {
        let artifact_id = artifact_id.to_string();
        let kind = kind.clone();
        self.run_activation_job(scope, move |workspace, scope| workspace.create_plugin_artifact(&artifact_id, &kind, initial.as_ref(), scope))
    }

    /// ⏳️ [`Self::bind_artifact_document`] as a job — see [`Self::run_activation_job`].
    #[cfg(not(target_arch = "wasm32"))]
    pub fn bind_artifact_document_cancellably(self: &Arc<Self>, artifact_id: &str, scope: ActivationScope) -> Result<Option<(Vec<u8>, Vec<u8>)>, GatewayError> {
        let artifact_id = artifact_id.to_string();
        self.run_activation_job(scope, move |workspace, scope| workspace.bind_artifact_document(&artifact_id, scope))
    }

    /// 📸️ The snapshot pack of `artifact_id` at its head, or at the past point `at`, materialised by the instance that holds the document.
    /// A composed document has no past point of its members, so `at` is refused for it.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn artifact_snapshot_pack(&self, artifact_id: &str, at: Option<&serde_json::Value>, composed: bool, scope: &ActivationScope) -> Result<Vec<u8>, GatewayError> {
        let shell_owned = self.shell_route.get().is_some_and(|(route, _)| route.resolve() == ChannelKind::Shell);
        if !shell_owned && matches!(self.history_subject(artifact_id), Ok(crate::artifact_history::Subject::Probe)) {
            if at.is_some() {
                return Err(GatewayError::new(GatewayErrorCode::InputInvalid, "a probe document is read at its head only").with_details(serde_json::json!({
                    "field": "at",
                    "en": "A probe document can only be read at its current state.",
                    "de": "Ein Prüfdokument kann nur im aktuellen Stand gelesen werden.",
                })));
            }
            return self.open_probe_head_pack(artifact_id);
        }
        let actions = self.root_actions.get().filter(|_| shell_owned || matches!(self.history_subject(artifact_id), Ok(crate::artifact_history::Subject::Guest))).ok_or_else(|| {
            GatewayError::new(GatewayErrorCode::PluginUnavailable, format!("no installed program holds `{artifact_id}`, so its current snapshot cannot be read")).with_details(serde_json::json!({
                "en": "The current state of this artifact needs the program that edits it.",
                "de": "Der aktuelle Stand dieses Artefakts braucht das Programm, das es bearbeitet.",
            }))
        })?;
        if at.is_some() && composed {
            return Err(GatewayError::new(GatewayErrorCode::InputInvalid, "`at` names a past point of the document alone; a composed document has none for its members").with_details(serde_json::json!({
                "field": "at",
                "en": "A composed document can only be read at its current state.",
                "de": "Ein zusammengesetztes Dokument kann nur im aktuellen Stand gelesen werden.",
            })));
        }
        let instance = actions.select_artifact_instance(artifact_id, scope)?;
        let Some(at) = at else { return actions.read_session_snapshot_pack(instance, serde_json::json!({ "part": "pack" })) };
        let checkpoint = at.get("checkpointId").is_some();
        let total = match at.get("editOrdinal").and_then(serde_json::Value::as_u64) {
            Some(ordinal) if !checkpoint => ordinal,
            _ => std::str::from_utf8(&actions.read_session_snapshot_pack(instance, serde_json::json!({ "part": "pack", "at": at, "warm": true }))?).ok().and_then(|total| total.parse().ok()).unwrap_or(0),
        };
        for through in (crate::artifact_history::REPLAY_CHUNK..total).step_by(crate::artifact_history::REPLAY_CHUNK as usize) {
            scope.checkpoint().map_err(activation_fault)?;
            let chunk = if checkpoint { at.clone() } else { serde_json::json!({ "editOrdinal": through }) };
            actions.read_session_snapshot_pack(instance, serde_json::json!({ "part": "pack", "at": chunk, "warm": true, "through": through }))?;
        }
        scope.checkpoint().map_err(activation_fault)?;
        actions.read_session_snapshot_pack(instance, serde_json::json!({ "part": "pack", "at": at }))
    }

    /// 🪆️ The whole composition of `artifact_id` for an inference binding, as one job: its snapshot pack at the head or at `at`, and every owned member.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn bind_artifact_composition_cancellably(self: &Arc<Self>, artifact_id: &str, at: Option<serde_json::Value>, scope: ActivationScope) -> Result<Option<semio_os_mcp_port::channel_port::ArtifactDocumentBinding>, GatewayError> {
        let artifact_id = artifact_id.to_string();
        self.run_activation_job(scope, move |workspace, scope| {
            if workspace.bind_artifact_document(&artifact_id, scope)?.is_none() {
                return Ok(None);
            }
            let children = workspace.artifact_children(&artifact_id, scope)?;
            let pack = workspace.artifact_snapshot_pack(&artifact_id, at.as_ref(), !children.is_empty(), scope)?;
            Ok(Some(semio_os_mcp_port::channel_port::ArtifactDocumentBinding { pack, children }))
        })
    }

    /// 🔌️ Activates `plugin_id`'s headless session — the first half of every binding — as a job, so a
    /// caller can bring a plugin up ahead of its first artifact with the same progress and cancel.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn activate_plugin_session_cancellably(self: &Arc<Self>, plugin_id: &str, scope: ActivationScope) -> Result<(), GatewayError> {
        let actions = self.root_actions.get().cloned().ok_or_else(|| GatewayError::new(GatewayErrorCode::PluginUnavailable, "no action adapter is bound to this workspace yet").retryable())?;
        let instance = plugin_instance_slot(&self.catalog.current(), plugin_id).ok_or_else(|| GatewayError::new(GatewayErrorCode::NotFound, format!("plugin `{plugin_id}` owns no instance slot in this workspace's catalog")))?;
        self.run_activation_job(scope, move |_, scope| actions.activate_session(instance, scope))
    }

    /// ⏳️ Runs `work` on the process pool's I/O lane while the caller waits for its answer or for the
    /// scope's cancel, whichever comes first, so a cancel is answered the moment it lands rather than
    /// when the phase in flight ends. The job itself stops at its next interruptible boundary and
    /// drops whatever it half-opened.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn run_activation_job<T: Send + 'static>(self: &Arc<Self>, scope: ActivationScope, work: impl FnOnce(&HeadlessWorkspace, &ActivationScope) -> Result<T, GatewayError> + Send + 'static) -> Result<T, GatewayError> {
        let cancel = scope.cancel().clone();
        let (sender, receiver) = semio_framework_async_sync::oneshot::channel();
        let workspace = Arc::clone(self);
        workspace_worker_pool().submit(
            semio_framework_async::Lane::Io,
            Box::new(move || {
                let _ = sender.send(work(&workspace, &scope));
            }),
        );
        match semio_framework_async::block_on(semio_framework_async::select2(receiver, cancel.cancelled())) {
            semio_framework_async::Either::Left(Ok(answer)) => answer,
            semio_framework_async::Either::Left(Err(_)) => Err(GatewayError::new(GatewayErrorCode::Internal, "the activation job ended without answering")),
            semio_framework_async::Either::Right(()) => Err(GatewayError::new(GatewayErrorCode::Cancelled, "the caller cancelled while its plugin session was being activated")),
        }
    }

    pub(crate) fn read_session_artifact_bytes(&self, plugin_id: &str) -> Result<Option<(Vec<u8>, Vec<u8>)>, GatewayError> {
        let Some((binding, catalog)) = self.shell_route.get() else { return Ok(None) };
        if binding.resolve() != ChannelKind::Shell {
            return Ok(None);
        }
        let mut channel = ArtifactChannels::ShellDirect(ShellArtifactChannel::new(Arc::clone(binding), Arc::clone(catalog)).for_plugin(plugin_id));
        let reply = exchange_blocking(&mut channel, 0, vec![AppCommand::ReadArtifact]);
        match first_artifact_reply(reply)? {
            Some(AppFrame::Artifact { pack, spr }) => Ok(Some((pack, spr))),
            other => Err(GatewayError::new(GatewayErrorCode::Internal, format!("`{plugin_id}` answered ReadArtifact with {other:?}"))),
        }
    }

    /// 🗂️ Every artifact kind the INSTALLED plugins actually declare, read off their descriptors [Design notes](README.md#source-notes-158).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn installed_artifact_kinds(&self) -> Result<Vec<InstalledArtifactKind>, GatewayError> {
        if matches!(self.origin, WorkspaceOrigin::Hub { .. }) {
            return self.read_installed_artifact_kinds();
        }
        let catalog = self.catalog.current();
        let mut cached = self.installed_kinds.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some((_, kinds)) = cached.as_ref().filter(|(of, _)| Arc::ptr_eq(of, &catalog)) {
            return Ok(kinds.clone());
        }
        let kinds = self.read_installed_artifact_kinds()?;
        *cached = Some((catalog, kinds.clone()));
        Ok(kinds)
    }

    /// 📖️ Reads the installed plugins' descriptors and derives their artifact kinds.
    #[cfg(not(target_arch = "wasm32"))]
    fn read_installed_artifact_kinds(&self) -> Result<Vec<InstalledArtifactKind>, GatewayError> {
        let (descriptors, activations): (Vec<semio_framework::PackageDescriptor>, Vec<(String, String)>) = match &self.origin {
            WorkspaceOrigin::Hub { .. } => {
                let descriptors: Vec<semio_framework::PackageDescriptor> = self.verified_hub_catalog_selections()?.selections.iter().map(|selection| selection.descriptor.clone()).collect();
                let activations = descriptors.iter().flat_map(|descriptor| descriptor.activation_events.iter().filter_map(|event| match event {
                    semio_framework::kernel::ActivationEvent::OnArtifactKind { kind } => Some((kind.clone(), descriptor.manifest.plugin_id.clone())),
                    _ => None,
                })).collect();
                (descriptors, activations)
            }
            WorkspaceOrigin::Folder { .. } => {
                let repo_root = self.repo_root.clone().ok_or_else(|| GatewayError::new(GatewayErrorCode::Internal, "repo root not found — cannot locate the plugin registry"))?;
                let registry = load_plugin_registry(&repo_root)?;
                let activations = registry.iter().flat_map(|entry| entry.activation_events.iter().filter_map(|event| event.strip_prefix("on-artifact-kind:").map(|kind| (kind.to_string(), entry.plugin_id.clone())))).collect();
                (registry.iter().filter_map(|entry| load_registry_plugin_descriptor(&repo_root, entry).ok()).collect(), activations)
            }
        };
        Ok(Self::installed_kinds_with_activation(&descriptors, &activations))
    }

    /// 🗂️ The declared editor ownership of the given descriptors: each editor app owns its dialect kind, its io schema and the schemas of the artifact kinds it brings, except a kind whose id is another app's own dialect kind (that app owns it; this one merely consumes it) [Design notes](README.md#source-notes-158).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn installed_kinds_of(descriptors: &[semio_framework::PackageDescriptor]) -> Vec<InstalledArtifactKind> {
        Self::installed_kinds_with_activation(descriptors, &[])
    }

    /// 🪧️ [`Self::installed_kinds_of`] under the artifact kinds plugins publish, each `(kind, publisher)`. A composed host's editor yields to the
    /// publisher's when the publisher alone claims the dialect kind, the host depends on it and hosts one of its kinds, and the publisher's
    /// descriptor activates on that kind, ships the same editor app and declares it. An editor whose kind another plugin claims without all
    /// of this is in conflict.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn installed_kinds_with_activation(descriptors: &[semio_framework::PackageDescriptor], activations: &[(String, String)]) -> Vec<InstalledArtifactKind> {
        let mut claims: std::collections::BTreeMap<&str, std::collections::BTreeSet<&str>> = std::collections::BTreeMap::new();
        for (kind, publisher) in activations {
            claims.entry(kind.as_str()).or_default().insert(publisher.as_str());
        }
        let claimed_only_by = |kind: &str, publisher: &str| claims.get(kind).is_some_and(|claimants| claimants.len() == 1 && claimants.contains(publisher));
        let claimed_by_other = |kind: &str, plugin: &str| claims.get(kind).is_some_and(|claimants| claimants.iter().any(|claimant| *claimant != plugin));
        let mut kinds: std::collections::BTreeMap<(String, String, String), InstalledArtifactKind> = std::collections::BTreeMap::new();
        for descriptor in descriptors {
            let dialects: std::collections::BTreeSet<&str> = descriptor.manifest.apps.iter().map(|app| app.dialect.artifact_kind.as_str()).collect();
            for app in &descriptor.manifest.apps {
                if app.role != semio_framework::AppRole::Editor {
                    continue;
                }
                let plugin_id = descriptor.manifest.plugin_id.as_str();
                let kind = app.dialect.artifact_kind.as_str();
                let superseded = descriptors.iter().any(|publisher| {
                    let publisher_id = publisher.manifest.plugin_id.as_str();
                    publisher_id != plugin_id
                        && claimed_only_by(kind, publisher_id)
                        && descriptor.manifest.dependencies.iter().any(|dependency| dependency.plugin_id == publisher_id)
                        && descriptor.manifest.hosted_artifact_kinds.iter().filter(|hosted| hosted.owner == publisher_id && claimed_only_by(&hosted.id, publisher_id)).any(|hosted| {
                            publisher.activation_events.iter().any(|event| matches!(event, semio_framework::kernel::ActivationEvent::OnArtifactKind { kind } if *kind == hosted.id))
                                && publisher.manifest.apps.iter().any(|own| own.id == app.id && own.role == semio_framework::AppRole::Editor && own.artifact_kinds.iter().any(|declared| declared.id == hosted.id))
                        })
                });
                if superseded {
                    continue;
                }
                let activation_conflict = claimed_by_other(kind, plugin_id)
                    || descriptor.manifest.hosted_artifact_kinds.iter().any(|hosted| app.artifact_kinds.iter().any(|declared| declared.id == hosted.id) && claimed_by_other(&hosted.id, plugin_id));
                let dialect = format!("{}@{}/{}", app.dialect.artifact_kind, app.dialect.standard, app.dialect.subset);
                let ports = app_media_out_ports(app);
                let formats: Vec<String> = app.io.export_formats.iter().chain(app.artifact_kinds.iter().flat_map(|kind| kind.export_formats.iter())).cloned().collect::<std::collections::BTreeSet<_>>().into_iter().collect();
                let own = app.artifact_kinds.iter().filter(|kind| kind.id == app.dialect.artifact_kind || !dialects.contains(kind.id.as_str()));
                for schema in std::iter::once(app.dialect.artifact_kind.clone())
                    .chain(std::iter::once(app.io.artifact_schema.clone()))
                    .chain(own.map(|kind| kind.schema.clone()))
                    .filter(|schema| !schema.is_empty())
                {
                    kinds.entry((schema.clone(), descriptor.manifest.plugin_id.clone(), app.id.clone())).or_insert_with(|| InstalledArtifactKind {
                        schema,
                        artifact_kind: app.dialect.artifact_kind.clone(),
                        plugin_id: descriptor.manifest.plugin_id.clone(),
                        app_id: app.id.clone(),
                        dialect: dialect.clone(),
                        activation_conflict,
                        media_out_ports: ports.clone(),
                        export_formats: formats.clone(),
                    });
                }
            }
        }
        kinds.into_values().collect()
    }


    /// 🪪️ Resolves declared ownership of an exact schema, artifact kind, dialect or app id without selecting an arbitrary matching app.
    pub fn declared_artifact_owner(query: &str, kinds: &[InstalledArtifactKind]) -> Result<Option<InstalledArtifactKind>, GatewayError> {
        Self::one_artifact_owner(query, kinds.iter().filter(|kind| [&kind.schema, &kind.artifact_kind, &kind.dialect, &kind.app_id].into_iter().any(|name| name == query)))
    }

    /// ☝️ The one owner among `matching` rows; several owners, or one in activation conflict, is an error.
    fn one_artifact_owner<'a>(query: &str, matching: impl Iterator<Item = &'a InstalledArtifactKind>) -> Result<Option<InstalledArtifactKind>, GatewayError> {
        let matching: Vec<_> = matching.collect();
        let owners: std::collections::BTreeSet<_> = matching.iter().map(|kind| (&kind.plugin_id, &kind.app_id)).collect();
        if owners.len() > 1 || matching.iter().any(|kind| kind.activation_conflict) {
            return Err(GatewayError::new(GatewayErrorCode::PreconditionFailed, format!("{query} has no single installed owner")).with_details(serde_json::json!({ "owners": owners.iter().map(|(plugin_id, app_id)| serde_json::json!({ "pluginId": plugin_id, "appId": app_id })).collect::<Vec<_>>() })));
        }
        Ok(matching.first().map(|kind| (*kind).clone()))
    }

    /// 📜️ The actual owner SPR selects the persisted schema and, when it names one, the exact dialect, independently of the requested kind alias.
    pub fn canonical_artifact_owner(spr: &[u8], kinds: &[InstalledArtifactKind]) -> Result<InstalledArtifactKind, GatewayError> {
        let history = semio_framework_async::block_on(store::decode_history(spr, &store::DecodeOptions::default())).ok().filter(|history| !history.schema.is_empty()).ok_or_else(|| GatewayError::new(GatewayErrorCode::InputInvalid, "owner history has no schema identity"))?;
        let schema = history.schema;
        let dialect = history.composition.and_then(|composition| composition.dialect).map(|(kind, standard, subset)| format!("{kind}@{standard}/{subset}"));
        Self::one_artifact_owner(&schema, kinds.iter().filter(|kind| kind.schema == schema && dialect.as_ref().is_none_or(|dialect| &kind.dialect == dialect)))?.ok_or_else(|| GatewayError::new(GatewayErrorCode::PluginUnavailable, format!("schema {schema} has no installed owner")))
    }

    /// 📂️ Reopens a persisted pair only through its exact declared schema owner.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn bind_folder_session_document(&self, artifact_id: &str, pack: &[u8], spr: &[u8]) -> Result<bool, GatewayError> {
        let WorkspaceOrigin::Folder { path } = &self.origin else { return Ok(false); };
        let schema = semio_framework_async::block_on(store::os_store::codec_registry::lane_schema_from_spr(spr)).ok_or_else(|| GatewayError::new(GatewayErrorCode::InputInvalid, "persisted artifact has no schema identity"))?;
        if schema == PROBE_SCHEMA { return Ok(false); }
        let kind = Self::canonical_artifact_owner(spr, &self.installed_artifact_kinds()?)?;
        let mut bindings = self.plugin_artifacts.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let (stored_pack, stored_spr, archive) = semio_framework_async::block_on(store::sync::FolderEventLogStorage::new(path.clone()).read_snapshot(artifact_id)).map_err(|error| GatewayError::new(GatewayErrorCode::Internal, error.to_string()))?.ok_or_else(|| GatewayError::new(GatewayErrorCode::NotFound, "folder artifact disappeared"))?;
        if stored_pack != pack || stored_spr != spr { return Err(GatewayError::new(GatewayErrorCode::PreconditionFailed, "folder artifact changed while reopening")); }
        if bindings.get(artifact_id).is_some_and(|binding| {
            binding.schema == schema && binding.artifact_kind == kind.artifact_kind &&
                binding.plugin_id == kind.plugin_id && binding.app_id == kind.app_id &&
                binding.archive.as_deref() == archive.as_ref() &&
                binding.document.as_ref().is_some_and(|pair| pair.pack == stored_pack && pair.spr == stored_spr)
        }) {
            return Ok(true);
        }
        bindings.insert(artifact_id.to_string(), PluginArtifactBinding {
            schema, artifact_kind: kind.artifact_kind, plugin_id: kind.plugin_id, app_id: kind.app_id, surface_id: None,
            archive: archive.map(Arc::new),
            document: Some(Arc::new(SessionDocumentPair { pack: stored_pack, spr: stored_spr })), backbone: None,
            backbone_blocked_by: None, relayed: Arc::default(), relay: self.session_relay(artifact_id), used: hub_link_tick(),
        });
        Ok(true)
    }

    /// 🧷️ Names `artifact_kind` as the stored kind of `artifact_id` without opening a guest, so a gateway test states which kind a document has.
    #[doc(hidden)]
    #[cfg(not(target_arch = "wasm32"))]
    pub fn bind_declared_artifact_kind(&self, artifact_id: &str, plugin_id: &str, app_id: &str, artifact_kind: &str) {
        self.plugin_artifacts.lock().unwrap_or_else(std::sync::PoisonError::into_inner).insert(artifact_id.to_string(), PluginArtifactBinding {
            schema: artifact_kind.to_string(), artifact_kind: artifact_kind.to_string(), plugin_id: plugin_id.to_string(), app_id: app_id.to_string(), surface_id: None,
            archive: None, document: None, backbone: None, backbone_blocked_by: None, relayed: Arc::default(), relay: Arc::default(), used: 0,
        });
    }

    /// 🗂️ The plugin binding this workspace minted for `artifact_id`, if any — see
    /// [`PluginArtifactBinding`].
    pub fn plugin_artifact_binding(&self, artifact_id: &str) -> Option<PluginArtifactBinding> {
        self.plugin_artifacts.lock().unwrap_or_else(std::sync::PoisonError::into_inner).get(artifact_id).cloned()
    }
}
