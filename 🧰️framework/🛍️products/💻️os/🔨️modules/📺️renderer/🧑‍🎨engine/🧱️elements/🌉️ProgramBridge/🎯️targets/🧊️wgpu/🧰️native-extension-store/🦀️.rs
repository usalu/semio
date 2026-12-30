//! 🧰️ Publishes verified native extension generations through the mounted bridge.

use super::*;
use std::path::{Path, PathBuf};
pub use semio_renderer_wgpu_native_extension_store::*;
use semio_renderer_wgpu_native_extension_store::{refuse_symlink, native_extension_storage_root, scan_native_extension_records, directory_name_is_plain, valid_digest, native_module_url, verify_extension_description, verify_extension_component, extension_publication_lock};

//#region 🔌️Admission
/// 📦️ A verified immutable Store generation prepared for registry publication.
#[derive(Clone)]
pub struct PreparedNativeExtension {
    record: NativeExtensionRecord,
    entry: ProgramBridgeEntry,
    capabilities: Vec<String>,
}

impl PreparedNativeExtension {
    pub fn record(&self) -> &NativeExtensionRecord { &self.record }
    pub fn entry(&self) -> &ProgramBridgeEntry { &self.entry }
}

/// 🗂️ Describes an installed Store generation before admitting its executable.
pub struct NativeExtensionDescription {
    candidate: PreparedNativeExtension,
    wasm_bytes: u64,
}

impl NativeExtensionDescription {
    /// 🧭 Returns the entry for planning. Store registration requires checked component contents.
    pub fn entry(&self) -> &ProgramBridgeEntry { self.candidate.entry() }

    /// 🔍️ Checks the exact component before yielding a candidate that Store custody can publish.
    pub fn prepare(self) -> Result<PreparedNativeExtension, String> {
        let path = self.candidate.entry.wasm_artifact_path().ok_or("extension component path is missing")?;
        refuse_symlink(path)?;
        let hash = self.candidate.entry.component_sha256.as_deref().ok_or("extension component digest is missing")?;
        let bytes = std::fs::read(path).map_err(|error| error.to_string())?;
        verify_extension_component(&bytes, self.wasm_bytes, hash)?;
        Ok(self.candidate)
    }
}

/// 🧾️ Reads exact descriptor and receipt metadata without reading component contents.
pub fn describe_native_extension(root: &Path, record: &NativeExtensionRecord) -> Result<NativeExtensionDescription, String> {
    let native_root = native_extension_storage_root(root)?;
    let root = native_root.as_path();
    if !directory_name_is_plain(&record.directory_name) || !valid_digest(&record.package_hash) || record.module_url != native_module_url(&record.directory_name, &record.package_hash) { return Err("invalid extension generation identity".into()); }
    let generation = root.join(NATIVE_EXTENSION_PACKAGES).join(&record.directory_name).join(&record.package_hash);
    for path in [root.to_path_buf(), root.join(NATIVE_EXTENSION_PACKAGES), root.join(NATIVE_EXTENSION_PACKAGES).join(&record.directory_name), generation.clone()] { refuse_symlink(&path)?; }
    refuse_symlink(&generation.join(NATIVE_EXTENSION_INSTALL_META))?;
    refuse_symlink(&generation.join(NATIVE_EXTENSION_CAPABILITIES_FILE))?;
    let receipt: NativeExtensionRecord = serde_json::from_slice(&std::fs::read(generation.join(NATIVE_EXTENSION_INSTALL_META)).map_err(|error| error.to_string())?).map_err(|error| error.to_string())?;
    if &receipt != record { return Err("extension generation receipt mismatch".into()); }
    let component = generation.join(NATIVE_EXTENSION_COMPONENT_FILE);
    refuse_symlink(&component)?;
    let component_metadata = std::fs::metadata(&component).map_err(|error| error.to_string())?;
    if !component_metadata.is_file() { return Err(format!("extension {}: {} is missing", record.extension_id, component.display())); }
    let read = |name: &str| -> Result<Vec<u8>, String> { let path = generation.join(name); refuse_symlink(&path)?; std::fs::read(path).map_err(|error| error.to_string()) };
    let manifest_bytes = read(semio_os_extension::MANIFEST_ENTRY)?;
    let manifest_value = semio_framework_pack_json::parse_bytes(&manifest_bytes, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| error.to_string())?;
    let package_manifest = semio_os_extension::ExtensionPackageManifest::from_json(&manifest_value)?;
    let evidence = semio_os_extension::ExtensionPackageEvidence { descriptor_json: read(semio_os_extension::DESCRIPTOR_JSON_ENTRY)?, descriptor_pack: read(semio_os_extension::DESCRIPTOR_PACK_ENTRY)?, receipt: read(semio_os_extension::COMPONENT_RECEIPT_ENTRY)? };
    let (descriptor, receipt) = verify_extension_description(&package_manifest, &evidence)?;
    if component_metadata.len() != receipt.wasm_bytes { return Err("extension component length mismatch".into()); }
    if package_manifest.extension_id != record.extension_id || package_manifest.version != record.version || package_manifest.extends != record.extends_host || package_manifest.directory_name != record.directory_name || package_manifest.label != record.label { return Err("extension record differs from package manifest".into()); }
    let kinds = super::document_render_plugin_install_and_native_loading::native_artifact_kinds(&descriptor.activation_events);
    let entry = ProgramBridgeEntry::from_wasm(record.extension_id.clone(), Some(descriptor.package_id), Some(receipt.wasm_sha256), component, descriptor.manifest.resolved())?.with_native_artifact_kinds(kinds);
    if entry.manifest.plugin_id != record.extension_id || entry.manifest.version != record.version {
        return Err(format!("extension {}: loaded manifest identity/version mismatch", record.extension_id));
    }
    let capabilities = serde_json::from_slice::<Vec<String>>(&std::fs::read(generation.join(NATIVE_EXTENSION_CAPABILITIES_FILE)).map_err(|error| error.to_string())?).map_err(|error| error.to_string())?;
    if capabilities != package_manifest.capabilities { return Err("extension capabilities differ from package manifest".into()); }
    let candidate = PreparedNativeExtension { record: record.clone(), entry, capabilities };
    Ok(NativeExtensionDescription { candidate, wasm_bytes: receipt.wasm_bytes })
}

/// 🔌️ Verifies the exact component and constructs a detached entry for Store publication.
pub fn prepare_native_extension(root: &Path, record: &NativeExtensionRecord) -> Result<PreparedNativeExtension, String> {
    describe_native_extension(root, record)?.prepare()
}

/// 📌️ Holds the validated Store roster stable through publication of prepared extension entries.
pub struct NativeExtensionPublication {
    _lock: std::fs::File,
    current: Vec<NativeExtensionRecord>,
    prepared: Vec<PreparedNativeExtension>,
}

impl NativeExtensionPublication {
    pub fn current_records(&self) -> &[NativeExtensionRecord] { &self.current }

    /// 📥️ Publishes the batch against the exact registry predecessors captured by the caller.
    pub fn commit(&self, expected: &[Option<NativeExtensionRegistration>]) -> Result<Vec<(String, NativeExtensionRegistration)>, String> {
        self.commit_with_removals(expected, &[])
    }

    /// 🎯️ Publishes only prepared owners selected by the caller under the same Store guard.
    pub fn commit_selected_with_removals(&self, selected: &[(String, Option<NativeExtensionRegistration>, bool)], removals: &[(String, NativeExtensionRegistration)]) -> Result<Vec<(String, NativeExtensionRegistration)>, String> {
        let mut ids = std::collections::BTreeSet::new();
        let mut replacements = Vec::with_capacity(selected.len());
        for (id, predecessor, enabled) in selected {
            if !ids.insert(id.as_str()) { return Err("duplicate native extension batch identity".into()); }
            let candidate = self.prepared.iter().find(|candidate| candidate.record.extension_id == *id).ok_or_else(|| format!("extension is not prepared: {id}"))?;
            replacements.push((candidate.record.extension_id.clone(), candidate.entry.clone(), None, Some(candidate.record.extends_host.clone()), candidate.capabilities.clone(), *enabled, predecessor.clone()));
        }
        super::extension_splice::register_extension_program_batch(replacements, removals)
    }

    /// 🔄️ Publishes replacements and removes the captured registrations in one registry transaction.
    pub fn commit_with_removals(&self, expected: &[Option<NativeExtensionRegistration>], removals: &[(String, NativeExtensionRegistration)]) -> Result<Vec<(String, NativeExtensionRegistration)>, String> {
        if expected.len() != self.prepared.len() { return Err("extension publication predecessors are incomplete".into()); }
        let replacements = self.prepared.iter().zip(expected).map(|(candidate, predecessor)| (
            candidate.record.extension_id.clone(),
            candidate.entry.clone(),
            None,
            Some(candidate.record.extends_host.clone()),
            candidate.capabilities.clone(),
            true,
            predecessor.clone(),
        ));
        super::extension_splice::register_extension_program_batch(replacements, removals)
    }
}

/// 🔐️ Acquires shared Store custody and rejects any prepared generation that has since been superseded.
pub fn pin_current_native_extensions(root: &Path, prepared: &[PreparedNativeExtension]) -> Result<NativeExtensionPublication, String> {
    let native_root = native_extension_storage_root(root)?;
    let root = native_root.as_path();
    let packages = root.join(NATIVE_EXTENSION_PACKAGES);
    refuse_symlink(root)?;
    refuse_symlink(&packages)?;
    std::fs::create_dir_all(&packages).map_err(|error| error.to_string())?;
    let lock = extension_publication_lock(&packages, false)?;
    let current = scan_native_extension_records(&packages)?;
    if prepared.iter().any(|candidate| !current.contains(&candidate.record)) {
        return Err("prepared extension generation is no longer current".into());
    }
    Ok(NativeExtensionPublication { _lock: lock, current, prepared: prepared.to_vec() })
}

/// 🕊️ Attempts shared Store custody without waiting for a writer.
pub fn try_pin_current_native_extensions(root: &Path, prepared: &[PreparedNativeExtension]) -> Result<Option<NativeExtensionPublication>, String> {
    let native_root = native_extension_storage_root(root)?;
    let packages = native_root.join(NATIVE_EXTENSION_PACKAGES);
    refuse_symlink(&packages)?;
    std::fs::create_dir_all(&packages).map_err(|error| error.to_string())?;
    let path = packages.join(".native-publication");
    refuse_symlink(&path)?;
    let lock = std::fs::OpenOptions::new().read(true).write(true).create(true).truncate(false).open(path).map_err(|error| error.to_string())?;
    match lock.try_lock_shared() {
        Ok(()) => {},
        Err(std::fs::TryLockError::WouldBlock) => return Ok(None),
        Err(std::fs::TryLockError::Error(error)) => return Err(error.to_string()),
    }
    let current = scan_native_extension_records(&packages)?;
    if prepared.iter().any(|candidate| !current.contains(&candidate.record)) { return Err("prepared extension generation is no longer current".into()); }
    Ok(Some(NativeExtensionPublication { _lock: lock, current, prepared: prepared.to_vec() }))
}

/// 🔌️ Admits the current Store generation and registers it for activation beside its declared host.
pub fn install_native_extension(root: &Path, record: &NativeExtensionRecord, expected: Option<NativeExtensionRegistration>, enabled: bool) -> Result<(ProgramBridgeEntry, NativeExtensionRegistration), String> {
    let prepared = [prepare_native_extension(root, record)?];
    let publication = pin_current_native_extensions(root, &prepared)?;
    let mut published = publication.commit_selected_with_removals(&[(record.extension_id.clone(), expected, enabled)], &[])?;
    let (_, registration) = published.pop().ok_or("native extension registration missing")?;
    Ok((prepared[0].entry.clone(), registration))
}

//#endregion 🔌️Admission

#[cfg(test)]
#[path = "../../../🧪️tests/🧰️native-extension-store/🦀️.rs"]
mod native_extension_store_tests;
