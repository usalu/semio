//! 🔃️ `shell-sync` staging of `identity-and-types`: RENDERER-WP4 steps S0 and T1, the part of the former chunk that plan Appendix B and C (re-homed by the call graph) assign to this crate.
//!
//! Members of tier-1 crates are methods of their component struct with the lower components as parameters; use-case members stay `impl ShellState` and address the components as `self.<component>.<field>`; a private item that crossed a module boundary was widened to `pub(super)`.

use super::*;

//#region 🔖️IdentityPure
/// 🛟️ One rebootstrap reseed: the control the actor raised, the pair fetch in flight, and when to ask again after a failure.
pub struct ShellSyncReseed {
    pub control: semio_os_kernel::os_directory::RebootstrapRequired,
    pub pending: Option<ShellDetached<Result<semio_os_kernel::os_directory::CanonicalCheckpointPairV1, String>>>,
    pub retry_at_ms: f64,
}

/// 🪢️ What a hub document's seed step asks: the document's canonical checkpoint pair, admitted only as the
/// checkpoint its execution-target lease authorizes, over the shell's signed-in directory client.
#[derive(Clone)]
pub struct ShellHubDocumentSeed {
    pub client: std::sync::Arc<ShellDirectoryClient>,
    pub ctx: OperationContext,
    pub scope: semio_os_kernel::os_directory::DocumentScope,
    pub checkpoint: semio_os_kernel::os_directory::DocumentOpenCheckpointV1,
}

/// 🧷️ An open whose host half is prepared — the prior document retired, the socket surface and
/// execution target bound — waiting for the guest to hold the document before its actor binds.
pub struct ShellPreparedDocumentOpen {
    pub document_id: String,
    pub schema: String,
    pub bindings: Vec<PersistenceBinding>,
    pub backbone_uri: Option<String>,
    pub seed: Option<ShellHubDocumentSeed>,
    pub plugin: ProgramBridgeEntry,
    pub session: ActiveSession,
}

//#endregion 🔖️IdentityPure
//#region ShellTypes
//#region 🔖️NativeSyncChannel
/// 🧵️ One open document's live `framework/sync` actor channel held by the wgpu shell on both
/// targets. Mirrors `os-shell.tsx`'s `openArtifactSessionsRef` entry: the shell owns the `cmd_tx`/event
/// receiver while the sandboxed plugin instance's store pumps through the registered
/// `ChannelBackbone` (see `framework/product/os/core/rs`'s `ArtifactHost` canonical sequence).
pub struct ShellSyncChannel {
    pub document_id: String,
    pub document_key: ArtifactDocumentKey,
    pub actor_uri: String,
    pub instance_id: u32,
    pub plugin_id: String,
    pub app_id: String,
    pub hub_owner: Option<ShellSeededDocument>,
    pub binding_generation: u64,
    pub guest_backbone_retired: bool,
    #[cfg(not(target_arch = "wasm32"))]
    pub native_blob_registrations: Vec<semio_framework_blob_folder::NativeBlobRegistration>,
    #[cfg(not(target_arch = "wasm32"))]
    pub native_blob_folders: std::sync::Arc<[semio_framework_blob_folder::BlobFolder]>,
    #[cfg(not(target_arch = "wasm32"))]
    pub atomic_port: Option<std::sync::Arc<store_sync::sync::AtomicPortScope>>,
    pub cmd_tx: ArtifactMailboxSender,
    pub events: tokio::sync::broadcast::Receiver<ArtifactEvent>,
    pub connected_at_ms: i64,
}

#[derive(Clone, Debug)]
pub struct ShellSeededDocument {
    pub scope: semio_os_kernel::os_directory::DocumentScope,
    pub plugin_id: String,
    pub app_id: String,
    pub instance_id: u32,
}

impl ShellSeededDocument {
    pub fn matches(&self, plugin: &str, app: &str, instance: u32, document: &str) -> bool {
        self.plugin_id == plugin && self.app_id == app && self.instance_id == instance && self.scope.document_id == document
    }

    pub fn matches_guest(&self, instance: u32, document: Option<&str>) -> bool {
        self.instance_id == instance && document == Some(self.scope.document_id.as_str())
    }
}

#[cfg(test)]
mod hub_owner_tests {
    use super::*;

    #[test]
    fn guest_identity_must_confirm_the_seeded_document() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../../../.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/hub-guest-identity-cases.json")).unwrap();
        for case in cases.as_array().unwrap() {
            let proof = ShellSeededDocument { scope: semio_os_kernel::os_directory::DocumentScope::new("space", case["document"].as_str().unwrap()), plugin_id: "plugin".into(), app_id: "app".into(), instance_id: case["instance"].as_u64().unwrap() as u32 };
            assert_eq!(proof.matches_guest(case["guestInstance"].as_u64().unwrap() as u32, case["guestDocument"].as_str()), case["accepted"].as_bool().unwrap());
        }
    }

    #[test]
    fn document_and_instance_replacement_retire_proof() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../../../.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/hub-owner-cases.json")).unwrap();
        for case in cases.as_array().unwrap() {
            let field = |key| case[key].as_str().unwrap();
            let proof = ShellSeededDocument { scope: semio_os_kernel::os_directory::DocumentScope::new(field("space"), field("document")), plugin_id: field("plugin").into(), app_id: field("app").into(), instance_id: case["instance"].as_u64().unwrap() as u32 };
            assert_eq!(proof.matches(field("livePlugin"), field("liveApp"), case["liveInstance"].as_u64().unwrap() as u32, field("liveDocument")), case["accepted"].as_bool().unwrap());
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShellSyncOwner {
    pub plugin_id: String,
    pub app_id: String,
    pub instance_id: u32,
    pub binding_generation: u64,
    pub actor_uri: String,
    pub document_key: String,
}

/// 🪟️ Bounded, unconnected custody for mounted file-open action origins.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Default)]
pub struct NativePickerOrigins { entries: Vec<NativePickerOrigin> }

#[cfg(not(target_arch = "wasm32"))]
struct NativePickerOrigin {
    origin: semio_framework::kernel::MountedUiActionOrigin,
    binding: ShellSyncOwner,
    window: semio_renderer_wgpu_program_bridge::NativePickerOwner,
}

#[cfg(not(target_arch = "wasm32"))]
fn picker_scope_matches(origin: semio_framework::kernel::MountedUiActionOrigin, binding: &ShellSyncOwner, actual: semio_framework::kernel::MountedUiActionOrigin, current: &ShellSyncOwner, live: bool) -> bool {
    live && origin == actual && binding == current
}

#[cfg(not(target_arch = "wasm32"))]
impl NativePickerOrigins {
    /// 📥️ Retains a real live window with the origin issued by the same admitted command.
    pub fn admit(&mut self, origin: semio_framework::kernel::MountedUiActionOrigin, binding: ShellSyncOwner, window: semio_renderer_wgpu_program_bridge::NativePickerOwner) -> Result<(), (ShellSyncOwner, semio_renderer_wgpu_program_bridge::NativePickerOwner)> {
        let bounded = [&binding.plugin_id, &binding.app_id, &binding.actor_uri, &binding.document_key].iter().all(|s| !s.is_empty() && s.len() <= 512);
        if origin.activation_generation == 0 || origin.action_sequence == 0 || binding.binding_generation == 0 || !bounded || self.entries.len() >= 32 || self.entries.iter().any(|entry| entry.origin == origin) || !window.owns_binding(&binding.plugin_id, &binding.app_id, binding.instance_id) {
            return Err((binding, window));
        }
        self.entries.push(NativePickerOrigin { origin, binding, window });
        Ok(())
    }

    /// 🔎️ Borrows custody only while the same window and entire document binding remain current.
    pub fn get(&self, origin: semio_framework::kernel::MountedUiActionOrigin, binding: &ShellSyncOwner) -> Option<&semio_renderer_wgpu_program_bridge::NativePickerOwner> {
        self.entries.iter().find(|entry| picker_scope_matches(entry.origin, &entry.binding, origin, binding, entry.window.owns_binding(&binding.plugin_id, &binding.app_id, binding.instance_id))).map(|entry| &entry.window)
    }

    /// 🚮️ Retires exactly one admitted origin when its owner has finished with it.
    pub fn retire(&mut self, origin: semio_framework::kernel::MountedUiActionOrigin) -> bool {
        let Some(index) = self.entries.iter().position(|entry| entry.origin == origin) else { return false };
        self.entries.swap_remove(index);
        true
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod native_picker_origin_tests {
    use super::*;
    #[test]
    fn exact_origin_and_live_binding_match_neutral_cases() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("native-picker-origin.json")).unwrap();
        let original = &fixture["origin"];
        let origin = semio_framework::kernel::MountedUiActionOrigin { activation_generation: original["activation"].as_u64().unwrap(), action_sequence: original["sequence"].as_u64().unwrap() };
        let b = &fixture["binding"];
        let binding = ShellSyncOwner { plugin_id: b["plugin"].as_str().unwrap().into(), app_id: b["app"].as_str().unwrap().into(), instance_id: b["instance"].as_u64().unwrap() as u32, binding_generation: b["generation"].as_u64().unwrap(), actor_uri: b["uri"].as_str().unwrap().into(), document_key: b["document"].as_str().unwrap().into() };
        for row in fixture["cases"].as_array().unwrap() {
            let mut actual = origin;
            actual.activation_generation = row["activation"].as_u64().unwrap_or(actual.activation_generation);
            actual.action_sequence = row["sequence"].as_u64().unwrap_or(actual.action_sequence);
            let mut current = binding.clone();
            if let Some(value) = row["plugin"].as_str() { current.plugin_id = value.into(); }
            if let Some(value) = row["app"].as_str() { current.app_id = value.into(); }
            if let Some(value) = row["instance"].as_u64() { current.instance_id = value as u32; }
            if let Some(value) = row["generation"].as_u64() { current.binding_generation = value; }
            if let Some(value) = row["uri"].as_str() { current.actor_uri = value.into(); }
            if let Some(value) = row["document"].as_str() { current.document_key = value.into(); }
            assert_eq!(picker_scope_matches(origin, &binding, actual, &current, row["live"].as_bool().unwrap_or(true)), row["accepted"].as_bool().unwrap(), "{}", row["name"]);
        }
    }
}

impl ShellSyncOwner {
    /// 🫙️ The exact native private-source identity of this mounted document binding.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn native_blob_binding(&self) -> semio_framework_blob_folder::NativeBlobBinding {
        semio_framework_blob_folder::NativeBlobBinding { plugin_id: self.plugin_id.clone(), app_id: self.app_id.clone(), instance_id: self.instance_id, binding_generation: self.binding_generation, actor_uri: self.actor_uri.clone(), document_key: self.document_key.clone() }
    }
}

/// 📚️ Physical sources captured from one exact live document and actor binding.
#[cfg(not(target_arch = "wasm32"))]
pub struct ShellNativeRangeSources {
    owner: ShellSyncOwner,
    actor_generation: u64,
    private: semio_framework_blob_folder::NativeBlobReadScope,
    durable: std::sync::Arc<[semio_framework_blob_folder::BlobFolder]>,
    mailbox: ArtifactMailboxSender,
}

#[cfg(not(target_arch = "wasm32"))]
impl ShellNativeRangeSources {
    /// 🔢️ Exact number of scoped private and durable source handles.
    pub fn source_count(&self) -> usize { self.private.source_count() + self.durable.len() }

    /// 📂️ Probes one source for an already actor-authorized link on the native I/O worker.
    pub fn open_exact_source(&self, index: usize, address: &semio_framework_blob_folder::BlobAddress, length: usize)
        -> Result<Option<semio_framework_blob_folder::ExactBlobFile>, semio_framework_blob_folder::BlobError>
    {
        let private = self.private.source_count();
        if index < private {
            return self.private.open_exact_source(index, address, length);
        }
        match self.durable.get(index - private) {
            Some(folder) => folder.open_exact(address, length),
            None => Ok(None),
        }
    }

    /// 📦️ Reads an immutable snapshot from the captured binding's private and admitted durable blob sources.
    pub fn read_raw_blob(&self, hash: &str, length: usize, cancelled: &impl Fn() -> bool) -> Result<Vec<u8>, &'static str> {
        use semio_framework_blob_folder::{BlobError, BlobRead, parse_address};
        let address = parse_address(hash).map_err(|_| "link-read.invalid-blob")?;
        let cancelled = || cancelled() || self.mailbox.live_catalog_generation() != Some(self.actor_generation);
        let result = self.private.read_raw_exact(&address, length, &self.durable, &cancelled);
        if cancelled() { return Err("link-read.cancelled"); }
        match result {
            Ok(BlobRead::Present(bytes)) => Ok(bytes),
            Ok(BlobRead::Pending) => Err("link-read.target-unavailable"),
            Err(BlobError::Corrupt(_) | BlobError::Malformed(_) | BlobError::Mismatch(_)) => Err("link-read.blob-integrity"),
            Err(BlobError::Cancelled) => Err("link-read.cancelled"),
            Err(_) => Err("link-read.target-unavailable"),
        }
    }

    /// 🪪️ Checks the original binding and actor generation against the current channel.
    pub fn is_current(&self, channel: &ShellSyncChannel) -> bool {
        channel.active_native_actor_generation() == Some(self.actor_generation)
            && shell_sync_channel_owner(channel) == self.owner
    }
}

impl ShellSyncChannel {
    /// 🗂️ Retains only the durable folders admitted by the new document's persistence bindings.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn native_durable_folders(bindings: &[PersistenceBinding]) -> std::sync::Arc<[semio_framework_blob_folder::BlobFolder]> {
        bindings.iter().filter_map(|binding| match binding {
            PersistenceBinding::Folder { path } => Some(semio_framework_blob_folder::BlobFolder::in_folder(path)),
            PersistenceBinding::Hub { .. } => None,
        }).collect::<Vec<_>>().into()
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn active_native_actor_generation(&self) -> Option<u64> {
        if self.guest_backbone_retired { return None; }
        let bound = self.atomic_port.as_ref()?.actor_generation;
        (self.cmd_tx.live_catalog_generation() == Some(bound)).then_some(bound)
    }

    /// 🎒️ Captures the mounted destination used by a witnessed catalog transfer.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn native_catalog_document(&self) -> Option<semio_renderer_wgpu_shell_surfaces::NativeCatalogDocument> {
        let actor_generation = self.active_native_actor_generation()?;
        Some(semio_renderer_wgpu_shell_surfaces::NativeCatalogDocument {
            document: self.document_key.document_id().to_owned(), binding_generation: self.binding_generation, actor_generation,
        })
    }

    /// 🪪️ Captures the live document for the mounted picker, including buffered catalog reads.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn native_catalog_document_for(&self, owner: &(String, u32)) -> Option<semio_renderer_wgpu_shell_surfaces::NativeCatalogDocument> {
        if owner.0 != self.plugin_id || owner.1 != self.instance_id { return None; }
        self.native_catalog_document()
    }

    /// 🛬️ Captures a private staging destination only when the atomic receiver is live.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn native_catalog_picker_destination(&self, owner: &(String, u32)) -> Option<semio_renderer_wgpu_shell_surfaces::NativeCatalogDocument> {
        if !self.cmd_tx.atomic_available() { return None; }
        self.native_catalog_document_for(owner)
    }

    /// 🔗️ Names a catalog operation only on the exact document and actor that issued its pick.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn native_catalog_scope(
        &self, destination: &semio_renderer_wgpu_shell_surfaces::NativeCatalogDocument,
        owner: &(String, u32), pick: &str, operation: u64, operation_generation: u64,
    ) -> Option<store_sync::sync::CatalogSourceScope> {
        let current = self.native_catalog_document_for(owner)?;
        if &current != destination || pick.is_empty() { return None; }
        Some(store_sync::sync::CatalogSourceScope {
            document: current.document, generation: current.actor_generation,
            plugin: self.plugin_id.clone(), instance: self.instance_id, pick: pick.to_owned(),
            operation, operation_generation,
        })
    }

    /// 📨️ Sends a file terminal on the same actor mailbox as its earlier catalog mutations.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn send_native_catalog_outcome(&self, scope: store_sync::sync::CatalogSourceScope) -> bool {
        use store_sync::sync::{CatalogFileOutcome, CatalogMailboxMessage};
        self.cmd_tx.send_catalog(self.atomic_port.as_ref(), CatalogMailboxMessage::Outcome { scope, outcome: CatalogFileOutcome::Drained }).is_ok()
    }

    /// 🪪️ Returns the range query owner only for the open native actor mailbox.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn native_range_owner(&self) -> Option<ShellSyncOwner> {
        self.active_native_actor_generation()?;
        Some(shell_sync_channel_owner(self))
    }

    /// 📌️ Captures only the live actor's exact private sources and admitted durable folders.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn capture_native_range_sources(&self, expected: &ShellSyncOwner) -> Option<ShellNativeRangeSources> {
        let owner = shell_sync_channel_owner(self);
        if &owner != expected { return None; }
        let actor_generation = self.active_native_actor_generation()?;
        let private = semio_framework_blob_folder::capture_owned_blob_sources(&owner.native_blob_binding());
        Some(ShellNativeRangeSources {
            owner, actor_generation, private, durable: std::sync::Arc::clone(&self.native_blob_folders), mailbox: self.cmd_tx.clone(),
        })
    }

    /// 📥️ Retains one actor-confirmed source for this exact still-live channel binding.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn retain_native_blob_source(&mut self, expected: &ShellSyncOwner, source: semio_framework_blob_folder::OwnedBlobSource) -> Result<(), semio_framework_blob_folder::BlobError> {
        let owner = shell_sync_channel_owner(self);
        if &owner != expected { return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, "native blob binding changed").into()); }
        let registration = semio_framework_blob_folder::register_owned_blob_source(owner.native_blob_binding(), source)?;
        self.native_blob_registrations.push(registration);
        Ok(())
    }

    /// 🪪️ A plugin may expose several apps with the same local instance number.
    pub fn owns_program(&self, plugin: &str, app: &str, instance: u32) -> bool {
        self.plugin_id == plugin && self.app_id == app && self.instance_id == instance
    }
}

pub fn shell_sync_channel_owner(channel: &ShellSyncChannel) -> ShellSyncOwner {
    ShellSyncOwner { plugin_id: channel.plugin_id.clone(), app_id: channel.app_id.clone(), instance_id: channel.instance_id, binding_generation: channel.binding_generation, actor_uri: channel.actor_uri.clone(), document_key: shell_hub_document_key(&channel.document_key) }
}

//#endregion 🔖️NativeSyncChannel
//#endregion ShellTypes


#[cfg(all(test, not(target_arch = "wasm32")))]
mod native_durable_folder_tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn native_range_durable_folders_follow_only_the_attached_document_bindings() {
        let value: serde_json::Value = serde_json::from_str(include_str!("native-durable-folders.json")).unwrap();
        let bindings: Vec<_> = value["bindings"].as_array().unwrap().iter().map(|row| match row["transport"].as_str().unwrap() {
            "folder" => PersistenceBinding::Folder { path: PathBuf::from(row["path"].as_str().unwrap()) },
            "hub" => PersistenceBinding::Hub { base_url: "http://localhost".into(), space_id: row["space"].as_str().unwrap().into(), surface: None },
            transport => panic!("unexpected transport {transport}"),
        }).collect();
        let expected = value["expected"].as_array().unwrap().iter().map(|row| {
            PathBuf::from(row.as_str().unwrap()).join(".semio").join("blobs").join("00").join("0".repeat(62))
        }).collect::<Vec<_>>();
        let folders = ShellSyncChannel::native_durable_folders(&bindings);
        assert_eq!(folders.iter().map(|folder| folder.path(&[0; 32])).collect::<Vec<_>>(), expected);
    }
}
