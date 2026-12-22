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

    /// 🪆️ `artifact_id`'s owned members for an inference binding, read from the session guest that holds the document. A document
    /// no headless plugin session owns (a shell, probe or hub row) carries none here; a guest inference that needs one refuses.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn artifact_children(&self, artifact_id: &str) -> Result<Vec<(String, Vec<u8>)>, GatewayError> {
        let Some(binding) = self.plugin_artifact_binding(artifact_id) else { return Ok(Vec::new()) };
        if self.shell_route.get().is_some_and(|(route, _)| route.resolve() == ChannelKind::Shell) {
            return Ok(Vec::new());
        }
        let Some(actions) = self.root_actions.get() else { return Ok(Vec::new()) };
        let Some(instance) = actions.artifact_instance(artifact_id, &binding.plugin_id, &binding.app_id)? else { return Ok(Vec::new()) };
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

    /// 🪆️ The whole composition of `artifact_id` for an inference binding: its pair and every owned member, as one job.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn bind_artifact_composition_cancellably(self: &Arc<Self>, artifact_id: &str, scope: ActivationScope) -> Result<Option<semio_os_mcp_port::channel_port::ArtifactDocumentBinding>, GatewayError> {
        let artifact_id = artifact_id.to_string();
        self.run_activation_job(scope, move |workspace, scope| {
            let Some((pack, spr)) = workspace.bind_artifact_document(&artifact_id, scope)? else { return Ok(None) };
            let children = workspace.artifact_children(&artifact_id)?;
            Ok(Some(semio_os_mcp_port::channel_port::ArtifactDocumentBinding { pack, spr, children }))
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
        let descriptors: Vec<semio_framework::PackageDescriptor> = match &self.origin {
            WorkspaceOrigin::Hub { .. } => self.verified_hub_catalog_selections()?.selections.iter().map(|selection| selection.descriptor.clone()).collect(),
            WorkspaceOrigin::Folder { .. } => {
                let repo_root = self.repo_root.clone().ok_or_else(|| GatewayError::new(GatewayErrorCode::Internal, "repo root not found — cannot locate the plugin registry"))?;
                load_plugin_registry(&repo_root)?.into_iter().filter_map(|entry| load_registry_plugin_descriptor(&repo_root, &entry).ok()).collect()
            }
        };
        Ok(Self::installed_kinds_of(&descriptors))
    }

    /// 🗂️ The declared editor ownership of the given descriptors: each editor app owns its dialect kind, its io schema and the schemas of the artifact kinds it brings, except a kind whose id is another app's own dialect kind (that app owns it; this one merely consumes it) [Design notes](README.md#source-notes-158).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn installed_kinds_of(descriptors: &[semio_framework::PackageDescriptor]) -> Vec<InstalledArtifactKind> {
        let mut kinds: std::collections::BTreeMap<(String, String, String), InstalledArtifactKind> = std::collections::BTreeMap::new();
        for descriptor in descriptors {
            let dialects: std::collections::BTreeSet<&str> = descriptor.manifest.apps.iter().map(|app| app.dialect.artifact_kind.as_str()).collect();
            for app in &descriptor.manifest.apps {
                if app.role != semio_framework::AppRole::Editor {
                    continue;
                }
                let ports = app_media_out_ports(app);
                let formats: Vec<String> = app.artifact_kinds.iter().flat_map(|kind| kind.export_formats.iter().cloned()).collect();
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
                        media_out_ports: ports.clone(),
                        export_formats: formats.clone(),
                    });
                }
            }
        }
        kinds.into_values().collect()
    }


    /// 🪪️ Resolves declared ownership without selecting an arbitrary matching app.
    pub fn declared_artifact_owner(schema: &str, kinds: &[InstalledArtifactKind]) -> Result<Option<InstalledArtifactKind>, GatewayError> {
        let owners: std::collections::BTreeSet<_> = kinds.iter().filter(|kind| kind.schema == schema).map(|kind| (&kind.plugin_id, &kind.app_id)).collect();
        if owners.len() > 1 { return Err(GatewayError::new(GatewayErrorCode::PreconditionFailed, format!("schema {schema} has multiple installed owners"))); }
        Ok(kinds.iter().find(|kind| kind.schema == schema).cloned())
    }


    /// 📜️ The actual owner SPR selects the persisted schema, independently of its requested kind alias.
    pub fn canonical_artifact_owner(spr: &[u8], kinds: &[InstalledArtifactKind]) -> Result<InstalledArtifactKind, GatewayError> {
        let schema = semio_framework_async::block_on(store::os_store::codec_registry::lane_schema_from_spr(spr)).ok_or_else(|| GatewayError::new(GatewayErrorCode::InputInvalid, "owner history has no schema identity"))?;
        Self::declared_artifact_owner(&schema, kinds)?.ok_or_else(|| GatewayError::new(GatewayErrorCode::PluginUnavailable, format!("schema {schema} has no installed owner")))
    }

    /// 📂️ Reopens a persisted pair only through its exact declared schema owner.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn bind_folder_session_document(&self, artifact_id: &str, pack: &[u8], spr: &[u8]) -> Result<bool, GatewayError> {
        let WorkspaceOrigin::Folder { path } = &self.origin else { return Ok(false); };
        let schema = semio_framework_async::block_on(store::os_store::codec_registry::lane_schema_from_spr(spr)).ok_or_else(|| GatewayError::new(GatewayErrorCode::InputInvalid, "persisted artifact has no schema identity"))?;
        if schema == PROBE_SCHEMA { return Ok(false); }
        let kind = Self::declared_artifact_owner(&schema, &self.installed_artifact_kinds()?)?.ok_or_else(|| GatewayError::new(GatewayErrorCode::PluginUnavailable, format!("persisted schema {schema} has no installed owner")))?;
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
            backbone_blocked_by: None, relayed: Arc::default(), relay: Arc::default(), used: hub_link_tick(),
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
