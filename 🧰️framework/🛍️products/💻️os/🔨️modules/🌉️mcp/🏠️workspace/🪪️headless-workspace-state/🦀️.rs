//! 🪪️ The headless workspace state, plugin artifact binding, drop and provenance helpers.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::OnceLock;
use semio_os_mcp_catalog::catalog::Catalog;
use semio_os_mcp_dispatch::actions::ActionAdapter;
use semio_os_mcp_routing::hub_relay::InstalledArtifactKind;
use semio_os_mcp_foundation::errors::{GatewayError, GatewayErrorCode};
use semio_os_mcp_hub_remote::remote::HubRemoteBinding;
pub use semio_os_mcp_plugin_runtime::plugin_binding_and_activation::WorkspaceOrigin;
use semio_os_mcp_probe_document::probe_document::{PROBE_SCHEMA, ProbeStore, close_probe_store_to_terminal};
use semio_os_mcp_routing::routing_and_shell_routed::{PluginArtifactBinding, WorkspaceCatalog};
use semio_os_mcp_schema::schema::{UntrustedAuthors, UntrustedProvenance, UntrustedRevision, UntrustedSource, untrusted_content, untrusted_content_sha256_cancellable};
use semio_os_mcp_shell_channel::shell_channel::SessionChannelBinding;
use semio_os_mcp_wire::protocol::ResourceContent;
#[cfg(not(target_arch = "wasm32"))]
use semio_os_mcp_hub_remote::remote::NativeHubBindingDriver;
#[cfg(not(target_arch = "wasm32"))]
use semio_os_mcp_routing::routing_and_shell_routed::PluginComponentSource;

//#region 🔖️HeadlessWorkspace

/// 🏠️ The real `GatewayBackend` — see this file's module doc for the shape and the honest gaps.
pub struct HeadlessWorkspace {
    pub operation_policy: semio_os_mcp_port::channel_port::HostOperationPolicy,
    pub host_driver_policy:semio_plugin_host::GuestRelayDriverPolicy,
    #[cfg(any(test, feature = "testkit"))]
    pub test_discovery:Option<Vec<semio_framework::PackageDescriptor>>,
    pub(crate) artifact_host: store::sync::ArtifactHost,
    pub origin: WorkspaceOrigin,
    pub principal: String,
    pub session_id: String,
    pub scopes: Vec<String>,
    pub repo_root: Option<PathBuf>,
    /// 🗂️ See [`WorkspaceCatalog`]: fixed for a folder, following the hub's descriptor authority for a hub.
    pub catalog: Arc<WorkspaceCatalog>,
    /// 🧵️ Every document this workspace has opened a live `ProbeStore`/backbone attachment for —
    /// `artifact_open`/`ensure_probe_artifact` populate this; `resolve_context`/`read_resource` read
    /// through it first before falling back to a cold `FolderEventLogStorage` read.
    pub(crate) open_probes: Mutex<HashMap<String, ProbeStore>>,
    /// 🗂️ The folder's installed artifact kinds as read for one compiled catalog: every installed descriptor is parsed once per catalog, not once per call.
    pub(crate) installed_kinds: Mutex<Option<(Arc<Catalog>, Vec<InstalledArtifactKind>)>>,
    /// 🎬️ Lazily-built, cached real `ActionAdapter` — `🔀️dispatch`'s own already-real Observe→
    /// Prepare→Preview→Commit→Undo/Redo two-phase protocol, wrapping this workspace's own real
    /// `RoutingArtifactChannel` (`open_routing_channel`). `prepare_action`/`invoke_action` delegate to
    /// it rather than duplicating that protocol — see those methods' own doc for why.
    pub(crate) action_adapter: Mutex<Option<Arc<ActionAdapter>>>,
    /// 🗿️ The ROOT-owned adapter `action_prepare`/`action_invoke` actually drive
    /// (`🦀️.rs`'s `build_server_with_workspace`), bound once before the server serves. It is the
    /// only holder of the guest instances a committed mutation lives in, so it is the only place
    /// `artifact_snapshot` can read a document as the agent just left it.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) root_actions: OnceLock<Arc<ActionAdapter>>,
    /// 🗂️ `artifact_id` → the plugin-typed binding [`HeadlessWorkspace::create_plugin_artifact`] [Design notes](README.md#source-notes-54).
    pub(crate) plugin_artifacts: Arc<Mutex<HashMap<String, PluginArtifactBinding>>>,
    /// 🐚️ The session's channel decision, published once by `server_for_workspace_options`. The
    /// artifact-level verbs that open a channel of their OWN (`create_plugin_artifact`,
    /// `export_artifact_media` — they never pass through `ActionAdapter`) consult it, so a session
    /// that resolved `shell` has ONE document owner for every verb rather than a split brain
    /// (`📓️lb1-live-bridge-action-routing.md` §7.3). Unset is the ordinary headless tier.
    pub(crate) shell_route: OnceLock<(Arc<SessionChannelBinding>, Arc<Catalog>)>,
    pub hub_binding: Option<Arc<HubRemoteBinding>>,
    pub retained_guest_inferences: crate::inference_facade::RetainedGuestInferences,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) hub_driver: Option<Arc<NativeHubBindingDriver>>,
    /// 🧩️ Where this workspace's plugin components come from — see [`PluginComponentSource`].
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) plugin_components: Option<PluginComponentSource>,
    /// 🗳️ Where [`crate::merge_policy`] keeps the merge policy of this machine's documents.
    #[cfg(not(target_arch = "wasm32"))]
    pub merge_policy_dir: PathBuf,
}

/// 🚪️ Real teardown for a `--folder`/`--hub`-bound `semio-os-mcp` process (and every test that opens [Design notes](README.md#source-notes-78).
impl Drop for HeadlessWorkspace {
    /// 🧵️ Bound hub documents close FIRST, before the driver: their actors hold the socket-grant
    /// source the driver owns, and a document that is still dialling when its grant source
    /// vanishes reconnects against nothing instead of retiring its presence row.
    fn drop(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let bound = std::mem::take(&mut *self.plugin_artifacts.lock().unwrap_or_else(std::sync::PoisonError::into_inner));
            for (artifact_id, binding) in bound {
                if binding.backbone.is_some() {
                    self.artifact_host.close_key(&self.origin.artifact_document_key(&artifact_id));
                }
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        drop(self.hub_driver.take());
        let probes = std::mem::take(&mut *self.open_probes.lock().unwrap_or_else(std::sync::PoisonError::into_inner));
        for (artifact_id, probe_store) in probes {
            self.artifact_host.close_key(&self.origin.artifact_document_key(&artifact_id));
            close_probe_store_to_terminal(probe_store);
        }
    }
}

impl HeadlessWorkspace {
    /// 🔬️ Whether a live probe store is open for `artifact_id`.
    pub fn has_open_probe(&self, artifact_id: &str) -> bool {
        self.open_probes.lock().unwrap_or_else(std::sync::PoisonError::into_inner).contains_key(artifact_id)
    }

    /// 🪪️ Provenance of content read from `artifact_id`: its kind as this workspace knows it, the
    /// head it was read at, and who may have written it — the folder's one local principal, or the
    /// writers of the hub space the document lives in. `parts` are the exact bytes enveloped.
    pub fn untrusted_artifact_provenance(&self, artifact_id: &str, source: UntrustedSource, parts: &[&[u8]]) -> Result<UntrustedProvenance, GatewayError> {
        let content_sha256 = untrusted_content_sha256_cancellable(parts, semio_os_mcp_wire::notify::active_request_cancel_requested).ok_or_else(|| GatewayError::new(GatewayErrorCode::Cancelled, "artifact provenance hashing was cancelled"))?;
        if matches!(self.origin, WorkspaceOrigin::Hub { .. }) {
            let snapshot = self.hub_snapshot()?;
            let document = snapshot.documents.values().find(|document| document.scope.document_id == artifact_id).ok_or_else(|| GatewayError::new(GatewayErrorCode::NotFound, format!("no such artifact: {artifact_id}")))?;
            let artifact_kind = self.hub_catalog_snapshot()?.dialect_kinds.get(&document.scope).cloned();
            return Ok(UntrustedProvenance {
                source,
                artifact_id: Some(artifact_id.to_string()),
                artifact_kind,
                space_id: Some(document.scope.space_id.clone()),
                revision: UntrustedRevision { content_sha256, head_edit_id: None, commit_seq: Some(document.view.commit_seq) },
                authors: UntrustedAuthors::SpaceWriters { space_id: document.scope.space_id.clone() },
            });
        }
        let probe_head = self.open_probes.lock().unwrap_or_else(std::sync::PoisonError::into_inner).get(artifact_id).map(|probe_store| {
            let applied = probe_store.applied_edit_ids();
            (applied.last().cloned(), applied.len() as u64)
        });
        let artifact_kind = match &probe_head {
            Some(_) => Some(PROBE_SCHEMA.to_string()),
            None => self.plugin_artifact_binding(artifact_id).map(|binding| binding.artifact_kind),
        };
        Ok(UntrustedProvenance {
            source,
            artifact_id: Some(artifact_id.to_string()),
            artifact_kind,
            space_id: None,
            revision: UntrustedRevision { content_sha256, head_edit_id: probe_head.as_ref().and_then(|(head, _)| head.clone()), commit_seq: probe_head.map(|(_, count)| count) },
            authors: UntrustedAuthors::LocalPrincipal { principal: self.principal.clone() },
        })
    }

    /// 📸️ The document's current snapshot pack, materialised by whatever holds it: the probe store or its installed program.
    fn current_artifact_pack(&self, artifact_id: &str) -> Result<Vec<u8>, GatewayError> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let scope = semio_os_mcp_port::channel_port::ActivationScope::detached();
            self.bind_artifact_document(artifact_id, &scope)?;
            self.artifact_snapshot_pack(artifact_id, None, false, &scope)
        }
        #[cfg(target_arch = "wasm32")]
        {
            Err(GatewayError::new(GatewayErrorCode::PluginUnavailable, format!("the current snapshot of `{artifact_id}` cannot be read on wasm32")))
        }
    }

    /// 🔏️ The stamp of `artifact_id`'s current content, or of the content of the document alone at the past point `at`,
    /// materialised by whoever holds it. `None` when the document does not exist or no installed program can read it.
    pub fn content_stamp(&self, artifact_id: &str, at: Option<&serde_json::Value>, scope: &semio_os_mcp_port::channel_port::ActivationScope) -> Result<Option<semio_os_mcp_schema::schema::SnapshotContentStamp>, GatewayError> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let read = || -> Result<Option<(Vec<u8>, Vec<(String, Vec<u8>)>)>, GatewayError> {
                if self.bind_artifact_document(artifact_id, scope)?.is_none() {
                    return Ok(None);
                }
                let children = if at.is_none() { self.artifact_children(artifact_id, scope)? } else { Vec::new() };
                let pack = self.artifact_snapshot_pack(artifact_id, at, !children.is_empty(), scope)?;
                Ok(Some((pack, children)))
            };
            match read() {
                Ok(Some((pack, children))) => semio_os_mcp_schema::schema::composition_content_stamp(artifact_id, &pack, &children, semio_os_mcp_wire::notify::active_request_cancel_requested)
                    .map(Some)
                    .ok_or_else(|| GatewayError::new(GatewayErrorCode::Cancelled, "content hashing was cancelled")),
                Ok(None) => Ok(None),
                Err(error) if error.code == GatewayErrorCode::PluginUnavailable => Ok(None),
                Err(error) => Err(error),
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _ = (artifact_id, at, scope);
            Ok(None)
        }
    }

    /// 🧊️ `semio://artifact/{id}`'s body: the gateway's own sizes beside the current pack and the persisted pair (the pack
    /// the event log replays onto, and that log), which travel only inside the untrusted envelope. A document no installed
    /// program holds has no current pack: the persisted pair stays readable and `packUnavailable` says why.
    fn artifact_body(&self, artifact_id: &str, pack: &[u8], spr: &[u8]) -> Result<serde_json::Value, GatewayError> {
        let content_stamp = self.content_stamp(artifact_id, None, &semio_os_mcp_port::channel_port::ActivationScope::detached())?;
        let current = match self.current_artifact_pack(artifact_id) {
            Ok(current) => Some(current),
            Err(error) if error.code == GatewayErrorCode::PluginUnavailable => None,
            Err(error) => return Err(error),
        };
        let provenance = self.untrusted_artifact_provenance(artifact_id, UntrustedSource::ArtifactBody, &[pack, spr])?;
        let mut content = serde_json::json!({ "historyBasePackBase64": base64_encode(pack), "sprBase64": base64_encode(spr) });
        let mut body = serde_json::json!({
            "artifactId": artifact_id,
            "contentStamp": content_stamp,
            "historyBasePackBytes": pack.len(),
            "sprBytes": spr.len(),
        });
        match current {
            Some(current) => {
                body["packBytes"] = current.len().into();
                content["packBase64"] = base64_encode(&current).into();
            }
            None => {
                body["packUnavailable"] = serde_json::json!({
                    "code": "PLUGIN_UNAVAILABLE",
                    "message": {
                        "en": "No installed program holds this document, so its current state cannot be read. The stored history base and event log are complete.",
                        "de": "Kein installiertes Programm führt dieses Dokument, daher ist sein aktueller Stand nicht lesbar. Verlaufsbasis und Ereignisprotokoll sind vollständig gespeichert.",
                    },
                });
            }
        }
        body["untrusted"] = untrusted_content(&provenance, content);
        Ok(body)
    }

    /// 🗿️ The body and the schema are both answerable for a hub document: the body from the [Design notes](README.md#source-notes-159).
    pub(crate) fn read_artifact_resource(&self, artifact_id: &str, suffix: Option<&str>, uri: &str) -> Result<Vec<ResourceContent>, GatewayError> {
        if !semio_os_mcp_schema::schema::is_artifact_id(artifact_id) {
            return Err(semio_os_mcp_schema::schema::invalid_artifact_id(artifact_id));
        }
        #[cfg(not(target_arch = "wasm32"))]
        if suffix == Some("validation") {
            let body = self.validate_artifact(artifact_id, &semio_os_mcp_port::channel_port::ActivationScope::detached())?;
            return Ok(vec![ResourceContent { uri: uri.to_string(), mime_type: Some("application/json".to_string()), text: Some(body.to_string()), blob: None }]);
        }

        if matches!(self.origin, WorkspaceOrigin::Hub { .. }) {
            let snapshot = self.hub_snapshot()?;
            if !snapshot.documents.keys().any(|scope| scope.document_id == artifact_id) {
                return Err(GatewayError::new(GatewayErrorCode::NotFound, format!("no such artifact: {artifact_id}")));
            }
            match suffix {
                None => {
                    let (pack, spr) = match self.plugin_artifact_binding(artifact_id).filter(|binding| binding.document.is_some()) {
                        Some(_) => self.read_artifact_bytes(artifact_id)?.ok_or_else(|| GatewayError::new(GatewayErrorCode::NotFound, format!("no such artifact: {artifact_id}")))?,
                        None => {
                            let scope = snapshot.documents.keys().find(|scope| scope.document_id == artifact_id).cloned().ok_or_else(|| GatewayError::new(GatewayErrorCode::NotFound, format!("no such artifact: {artifact_id}")))?;
                            self.read_hub_canonical_pair(&scope)?
                        }
                    };
                    let body = self.artifact_body(artifact_id, &pack, &spr)?;
                    return Ok(vec![ResourceContent { uri: uri.to_string(), mime_type: Some("application/json".to_string()), text: Some(body.to_string()), blob: None }]);
                }
                Some("schema") => {
                    let document = snapshot.documents.values().find(|document| document.scope.document_id == artifact_id).ok_or_else(|| GatewayError::new(GatewayErrorCode::NotFound, format!("no such artifact: {artifact_id}")))?;
                    let catalog = self.hub_catalog_snapshot()?;
                    let body = serde_json::json!({ "artifactId": artifact_id, "schema": document.view.descriptor.artifact_schema, "artifactKind": catalog.dialect_kinds.get(&document.scope), "spaceId": document.scope.space_id });
                    return Ok(vec![ResourceContent { uri: uri.to_string(), mime_type: Some("application/json".to_string()), text: Some(body.to_string()), blob: None }]);
                }
                Some(history) if history == "history" || history.starts_with("history/") => {
                    let body = self.resource_history(artifact_id, history.strip_prefix("history/"))?;
                    return Ok(vec![ResourceContent { uri: uri.to_string(), mime_type: Some("application/json".to_string()), text: Some(body.to_string()), blob: None }]);
                }
                Some(_) => return Err(GatewayError::new(GatewayErrorCode::NotFound, format!("no such artifact sub-resource for {artifact_id}"))),
            }
        }
        match suffix {
            None => match self.read_artifact_bytes(artifact_id)? {
                Some((pack, spr)) => {
                    let body = self.artifact_body(artifact_id, &pack, &spr)?;
                    Ok(vec![ResourceContent { uri: uri.to_string(), mime_type: Some("application/json".to_string()), text: Some(body.to_string()), blob: None }])
                }
                None => Err(GatewayError::new(GatewayErrorCode::NotFound, format!("no such artifact: {artifact_id}"))),
            },
            Some("schema") => {
                let body = if let Some(binding) = self.plugin_artifact_binding(artifact_id) {
                    serde_json::json!({ "artifactId": artifact_id, "schema": binding.schema, "artifactKind": binding.artifact_kind, "pluginId": binding.plugin_id, "appId": binding.app_id })
                } else if self.has_open_probe(artifact_id) {
                    serde_json::json!({ "artifactId": artifact_id, "schema": PROBE_SCHEMA })
                } else {
                    let Some((_, spr)) = self.read_open_artifact_bytes(artifact_id)? else {
                        return Err(GatewayError::new(GatewayErrorCode::NotFound, format!("no such artifact: {artifact_id}")));
                    };
                    let schema = semio_framework_async::block_on(store::os_store::codec_registry::lane_schema_from_spr(&spr));
                    let Some(schema) = schema else {
                        return Err(GatewayError::new(GatewayErrorCode::PluginUnavailable, format!("`{artifact_id}` has no schema this workspace can answer for — the real wire protocol has no schema/describe/manifest query command yet, and this is neither an open probe artifact nor one created here with a declared kind")).retryable());
                    };
                    serde_json::json!({ "artifactId": artifact_id, "schema": schema })
                };
                Ok(vec![ResourceContent { uri: uri.to_string(), mime_type: Some("application/json".to_string()), text: Some(body.to_string()), blob: None }])
            },
            Some(history) if history == "history" || history.starts_with("history/") => {
                let body = self.resource_history(artifact_id, history.strip_prefix("history/"))?;
                Ok(vec![ResourceContent { uri: uri.to_string(), mime_type: Some("application/json".to_string()), text: Some(body.to_string()), blob: None }])
            },
            Some(other) => Err(GatewayError::new(GatewayErrorCode::NotFound, format!("no such artifact sub-resource: {other}"))),
        }
    }
}

pub(crate) fn directory_json_value<T: semio_framework_value::ToValue>(value: &T) -> Result<serde_json::Value, GatewayError> {
    let text = semio_framework_pack_json::to_json_string(value);
    serde_json::from_str(&text).map_err(|_| GatewayError::new(GatewayErrorCode::Internal, "directory value could not be projected to MCP JSON"))
}

pub fn base64_encode(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0];
        let b1 = *chunk.get(1).unwrap_or(&0);
        let b2 = *chunk.get(2).unwrap_or(&0);
        out.push(ALPHABET[(b0 >> 2) as usize] as char);
        out.push(ALPHABET[(((b0 & 0x03) << 4) | (b1 >> 4)) as usize] as char);
        out.push(if chunk.len() > 1 { ALPHABET[(((b1 & 0x0f) << 2) | (b2 >> 6)) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { ALPHABET[(b2 & 0x3f) as usize] as char } else { '=' });
    }
    out
}

//#endregion 🔖️HeadlessWorkspace
