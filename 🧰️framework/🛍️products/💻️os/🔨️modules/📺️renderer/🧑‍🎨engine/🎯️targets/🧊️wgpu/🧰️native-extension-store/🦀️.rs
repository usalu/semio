//! 🧰️ Native extension store door: immutable package generations under `📦️packages/<directory>/<sha256>` and a current install pointer. The bridge admits verified generations through its own publication boundary.

use semio_os_kernel as protocol;
use semio_os_kernel as store;
use std::path::{Path, PathBuf};

pub const NATIVE_EXTENSION_STORE_DIRECTORY: &str = "🧩️extension-modules";
pub const NATIVE_EXTENSION_BACKEND_DIRECTORY: &str = "🧊️native";
pub const NATIVE_EXTENSION_INSTALL_META: &str = "📥️install.json";
pub const NATIVE_EXTENSION_PACKAGES: &str = "📦️packages";
pub const NATIVE_EXTENSION_OWNER: &str = "📛️owner.json";
pub const NATIVE_EXTENSION_COMPONENT_FILE: &str = "component.wasm";
pub const NATIVE_EXTENSION_WATCH_MARKER: &str = "👀️extension-watch.json";
/// 🔐️ The capability names the package manifest requests, one JSON array beside `📥️install.json` (the shared install record has no field for them; absent means none).
pub const NATIVE_EXTENSION_CAPABILITIES_FILE: &str = "🔐️capabilities.json";
/// 📏️ The store's own list bound (the shell ledger and the page door refuse more).
pub const NATIVE_EXTENSION_LIST_LIMIT: usize = 256;
/// 📏️ The largest `.sxt` package this door reads.
pub const NATIVE_EXTENSION_PACKAGE_MAX_BYTES: u64 = 64 * 1024 * 1024;

/// 🗂️ The install root beside the plugin modules root (the TypeScript store's default: "beside `🔌️plugin-modules`").
pub fn native_extension_install_root(modules_root: &Path) -> PathBuf {
    modules_root.parent().unwrap_or(modules_root).join(NATIVE_EXTENSION_STORE_DIRECTORY)
}

/// 📇️ One installed extension exactly as the store records it (`InstalledExtensionRecord` of the TypeScript store and `ShellExtensionStoreRecord` of the shell).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NativeExtensionRecord {
    pub extension_id: String,
    pub directory_name: String,
    pub version: String,
    /// 🏷️ The extension name in every terminology and locale — no default language.
    pub label: semio_os_extension::LocalizedLabel,
    #[serde(rename = "extends")]
    pub extends_host: String,
    pub module_url: String,
    pub package_hash: String,
    pub installed_at: u64,
}

//#region 📇️Records
#[doc(hidden)]
pub fn refuse_symlink(path: &Path) -> Result<(), String> {
    match std::fs::symlink_metadata(path) {
        Ok(meta) if meta.file_type().is_symlink() => Err(format!("extension store path must not be a symlink: {}", path.display())),
        _ => Ok(()),
    }
}

#[doc(hidden)]
pub fn native_extension_storage_root(root: &Path) -> Result<PathBuf, String> {
    refuse_symlink(root)?;
    let native = root.join(NATIVE_EXTENSION_BACKEND_DIRECTORY);
    refuse_symlink(&native)?;
    Ok(native)
}

/// 🔎️ Every installed extension under `root`, sorted by extension id: each non-hidden directory carrying `📥️install.json` whose `directoryName` is its own name.
pub fn native_extension_records(root: &Path) -> Result<Vec<NativeExtensionRecord>, String> {
    let native_root = native_extension_storage_root(root)?;
    let root = native_root.as_path();
    refuse_symlink(root)?;
    let packages = root.join(NATIVE_EXTENSION_PACKAGES);
    refuse_symlink(&packages)?;
    if !packages.try_exists().map_err(|error| error.to_string())? { return Ok(Vec::new()); }
    let _publication = extension_publication_lock(&packages, false)?;
    scan_native_extension_records(&packages)
}

#[doc(hidden)]
pub fn scan_native_extension_records(packages: &Path) -> Result<Vec<NativeExtensionRecord>, String> {
    let entries = std::fs::read_dir(packages).map_err(|error| error.to_string())?;
    let mut rows = Vec::new();
    let mut identities = std::collections::BTreeSet::new();
    for entry in entries {
        let entry = entry.map_err(|error| error.to_string())?;
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('_') || name.starts_with('.') || !entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            continue;
        }
        let meta = entry.path().join(NATIVE_EXTENSION_INSTALL_META);
        if !meta.exists() {
            continue;
        }
        refuse_symlink(&entry.path())?;
        refuse_symlink(&meta)?;
        let record: NativeExtensionRecord = serde_json::from_slice(&std::fs::read(&meta).map_err(|error| error.to_string())?).map_err(|error| format!("extension installation metadata {}: {error}", meta.display()))?;
        if record.directory_name != name || !directory_name_is_plain(&name) || record.extension_id.is_empty() || !valid_digest(&record.package_hash) || record.module_url != native_module_url(&name, &record.package_hash) {
            return Err("Extension installation metadata identity mismatch".to_string());
        }
        if !identities.insert(record.extension_id.clone()) { return Err("Extension installation has duplicate owners".into()); }
        let owner = entry.path().join(NATIVE_EXTENSION_OWNER);
        refuse_symlink(&owner)?;
        let owner: String = serde_json::from_slice(&std::fs::read(owner).map_err(|error| error.to_string())?).map_err(|error| error.to_string())?;
        if owner != record.extension_id { return Err("Extension owner identity mismatch".into()); }
        let generation = entry.path().join(&record.package_hash);
        refuse_symlink(&generation)?;
        let receipt = generation.join(NATIVE_EXTENSION_INSTALL_META);
        refuse_symlink(&receipt)?;
        let persisted: NativeExtensionRecord = serde_json::from_slice(&std::fs::read(&receipt).map_err(|error| error.to_string())?).map_err(|error| error.to_string())?;
        if persisted != record { return Err("Extension generation receipt mismatch".into()); }
        rows.push(record);
    }
    rows.sort_by(|left, right| left.extension_id.cmp(&right.extension_id));
    if rows.len() > NATIVE_EXTENSION_LIST_LIMIT {
        return Err("extension store returned an invalid or oversized list".to_string());
    }
    Ok(rows)
}

fn write_watch_marker(root: &Path, event: serde_json::Value) -> Result<(), String> {
    std::fs::create_dir_all(root).map_err(|error| error.to_string())?;
    let marker = root.join(NATIVE_EXTENSION_WATCH_MARKER);
    refuse_symlink(&marker)?;
    let emitted_at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis() as u64);
    let mut event = event;
    event["emittedAt"] = emitted_at.into();
    std::fs::write(marker, format!("{event}\n")).map_err(|error| error.to_string())
}

/// 🏷️ A directory name the store would accept: one plain path segment, neither hidden nor reserved.
#[doc(hidden)]
pub fn directory_name_is_plain(name: &str) -> bool {
    if name.is_empty() || name.starts_with(['.', '_']) || name.ends_with(['.', ' ']) || name.contains(['<', '>', ':', '"', '/', '\\', '|', '?', '*']) || name.chars().any(char::is_control) { return false; }
    let stem = name.split('.').next().unwrap_or_default().trim_end_matches(' ').to_ascii_uppercase();
    if matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL") { return false; }
    !stem.strip_prefix("COM").or_else(|| stem.strip_prefix("LPT")).is_some_and(|port| matches!(port, "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"))
}
#[doc(hidden)]
pub fn valid_digest(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

#[doc(hidden)]
pub fn sha256_hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut result = String::with_capacity(64);
    for byte in semio_framework_hash::Sha256::digest(bytes) { write!(&mut result, "{byte:02x}").expect("string write"); }
    result
}

#[doc(hidden)]
pub fn native_module_url(directory: &str, digest: &str) -> String {
    format!("/{NATIVE_EXTENSION_STORE_DIRECTORY}/{NATIVE_EXTENSION_BACKEND_DIRECTORY}/{NATIVE_EXTENSION_PACKAGES}/{directory}/{digest}/{NATIVE_EXTENSION_COMPONENT_FILE}")
}

#[doc(hidden)]
pub fn verify_extension_description(manifest: &semio_os_extension::ExtensionPackageManifest, evidence: &semio_os_extension::ExtensionPackageEvidence) -> Result<(semio_framework::manifest::PackageDescriptor, semio_os_kernel::os_component_receipt::ComponentReceiptV1), String> {
    use semio_framework_value::{FromValue, ToValue};
    use semio_os_kernel::os_component_receipt::ComponentReceiptV1;
    let json: semio_framework::manifest::PackageDescriptor = serde_json::from_slice(&evidence.descriptor_json).map_err(|error| error.to_string())?;
    let value = store::pack_rt::decode_wire_value(&evidence.descriptor_pack).map_err(|error| error.to_string())?;
    let package = semio_framework::manifest::PackageDescriptor::from_value(value.clone()).map_err(|error| error.to_string())?;
    if store::pack_rt::encode_wire_value(&value) != evidence.descriptor_pack || store::pack_rt::encode_wire_value(&package.to_value()) != evidence.descriptor_pack || json != package {
        return Err("extension descriptor pair differs or is not canonical".into());
    }
    if package.descriptor_version != 1 || package.execution_protocol.app_channel_version != protocol::CHANNEL_VERSION || package.role != semio_framework::manifest::PackageRole::Extension || package.manifest.plugin_id != manifest.extension_id || package.manifest.version != manifest.version || package.manifest.label != manifest.label {
        return Err("extension descriptor identity mismatch".into());
    }
    let expected_deps: Vec<_> = manifest.dependencies.iter().map(|dependency| (dependency.plugin_id.as_str(), dependency.version.as_str())).collect();
    let actual_deps = serde_json::to_value(&package.manifest.dependencies).map_err(|error| error.to_string())?;
    let actual_deps: Vec<_> = actual_deps.as_array().ok_or("invalid extension dependencies")?.iter().map(|dependency| (dependency.get("pluginId").and_then(serde_json::Value::as_str).unwrap_or(""), dependency.get("version").and_then(serde_json::Value::as_str).unwrap_or(""))).collect();
    let distinct: std::collections::BTreeSet<_> = expected_deps.iter().map(|(id, _)| *id).collect();
    if expected_deps != actual_deps || distinct.len() != expected_deps.len() || expected_deps.first().is_none_or(|(id, _)| *id != manifest.extends) { return Err("extension dependency identity mismatch".into()); }
    let descriptor_json: serde_json::Value = serde_json::from_slice(&evidence.descriptor_json).map_err(|error| error.to_string())?;
    let described = descriptor_json.get("manifest").ok_or("extension descriptor manifest is missing")?;
    for (name, expected) in [("topicContributions", &manifest.topic_contributions), ("contributions", &manifest.contributions)] {
        let expected: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_string(expected)).map_err(|error| error.to_string())?;
        if described.get(name).cloned().unwrap_or_else(|| serde_json::json!([])) != expected { return Err(format!("extension {name} differs from descriptor")); }
    }
    if described.get("capabilities").cloned().unwrap_or_else(|| serde_json::json!([])) != serde_json::json!(manifest.capabilities) { return Err("extension capabilities differ from descriptor".into()); }
    let receipt = ComponentReceiptV1::decode_canonical(&evidence.receipt).map_err(|error| error.to_string())?;
    receipt.binds(receipt.profile, &manifest.extension_id, &package.package_id, &receipt.wasm_sha256, &sha256_hex(&evidence.descriptor_pack)).map_err(|error| error.to_string())?;
    Ok((package, receipt))
}

#[doc(hidden)]
pub fn verify_extension_component(wasm: &[u8], expected_bytes: u64, expected_hash: &str) -> Result<(), String> {
    if !wasm.starts_with(b"\0asm") { return Err("extension component is not WebAssembly".into()); }
    if expected_bytes != wasm.len() as u64 { return Err("extension component length mismatch".into()); }
    if sha256_hex(wasm) != expected_hash { return Err("extension component digest mismatch".into()); }
    Ok(())
}

#[doc(hidden)]
pub fn verify_extension_evidence(manifest: &semio_os_extension::ExtensionPackageManifest, wasm: &[u8], evidence: &semio_os_extension::ExtensionPackageEvidence) -> Result<(semio_framework::manifest::PackageDescriptor, semio_os_kernel::os_component_receipt::ComponentReceiptV1), String> {
    let (descriptor, receipt) = verify_extension_description(manifest, evidence)?;
    verify_extension_component(wasm, receipt.wasm_bytes, &receipt.wasm_sha256)?;
    Ok((descriptor, receipt))
}

#[doc(hidden)]
pub fn extension_publication_lock(packages: &Path, exclusive: bool) -> Result<std::fs::File, String> {
    let path = packages.join(".native-publication");
    refuse_symlink(&path)?;
    let file = std::fs::OpenOptions::new().read(true).write(true).create(true).truncate(false).open(path).map_err(|error| error.to_string())?;
    if exclusive { file.lock() } else { file.lock_shared() }.map_err(|error| error.to_string())?;
    Ok(file)
}

struct NativeGenerationStage(PathBuf);

impl NativeGenerationStage {
    fn new(packages: &Path) -> Result<Self, String> {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        loop {
            let path = packages.join(format!(".g-{}-{}", std::process::id(), NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
            match std::fs::create_dir(&path) {
                Ok(()) => return Ok(Self(path)),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error.to_string()),
            }
        }
    }
}

impl Drop for NativeGenerationStage {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
}

fn verify_generation_file(path: &Path, bytes: &[u8]) -> Result<(), String> {
    refuse_symlink(path)?;
    let file = std::fs::metadata(path).map_err(|error| error.to_string())?;
    if file.is_file() && file.len() == bytes.len() as u64 && std::fs::read(path).map_err(|error| error.to_string())? == bytes {
        Ok(())
    } else {
        Err(format!("extension generation differs: {}", path.display()))
    }
}

fn publish_pointer(path: &Path, bytes: &[u8]) -> Result<(), String> {
    use std::io::Write;
    refuse_symlink(path)?;
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let temporary = path.with_file_name(format!(".install-{}-{}", std::process::id(), NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
    let result = (|| {
        let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(&temporary).map_err(|error| error.to_string())?;
        file.write_all(bytes).map_err(|error| error.to_string())?;
        drop(file);
        std::fs::rename(&temporary, path).map_err(|error| error.to_string())
    })();
    if result.is_err() { let _ = std::fs::remove_file(&temporary); }
    result
}
//#endregion 📇️Records

//#region 📥️Install
/// 📥️ Verifies and unpacks `.sxt` bytes (the same `semio-os-extension` verification the plugin host runs, including the `extends == dependencies[0]` gate), materializes the raw `component.wasm` and records the install — the Rust twin of the store's `install` with `nativeMaterialize`.
pub async fn native_extension_install_package(root: &Path, bytes: &[u8]) -> Result<NativeExtensionRecord, String> {
    let native_root = native_extension_storage_root(root)?;
    let root = native_root.as_path();
    refuse_symlink(root)?;
    let package = semio_os_extension::unpack(bytes).await.map_err(|error| format!("extension package: {error}"))?;
    verify_extension_evidence(&package.manifest, &package.component_wasm, &package.evidence)?;
    let manifest = package.manifest;
    let package_manifest = semio_framework_pack_json::to_string(&manifest.to_json());
    if !manifest.extends_matches_primary_dependency().await {
        return Err(format!("extension {:?} declares extends={:?} that differs from its first dependency", manifest.extension_id, manifest.extends));
    }
    if manifest.extension_id.is_empty() || !directory_name_is_plain(&manifest.directory_name) {
        return Err("extension package names an invalid identity or directory".to_string());
    }
    let package_hash = sha256_hex(bytes);
    let packages = root.join(NATIVE_EXTENSION_PACKAGES);
    refuse_symlink(&packages)?;
    std::fs::create_dir_all(&packages).map_err(|error| error.to_string())?;
    let capabilities = format!("{}\n", serde_json::to_string(&manifest.capabilities).map_err(|error| error.to_string())?);
    let files: [(&str, &[u8]); 6] = [
        (NATIVE_EXTENSION_COMPONENT_FILE, &package.component_wasm),
        (NATIVE_EXTENSION_CAPABILITIES_FILE, capabilities.as_bytes()),
        (semio_os_extension::DESCRIPTOR_JSON_ENTRY, &package.evidence.descriptor_json),
        (semio_os_extension::DESCRIPTOR_PACK_ENTRY, &package.evidence.descriptor_pack),
        (semio_os_extension::COMPONENT_RECEIPT_ENTRY, &package.evidence.receipt),
        (semio_os_extension::MANIFEST_ENTRY, package_manifest.as_bytes()),
    ];
    let staged = NativeGenerationStage::new(&packages)?;
    let payload = staged.0.join("payload");
    std::fs::create_dir(&payload).map_err(|error| error.to_string())?;
    for &(name, bytes) in &files { std::fs::write(payload.join(name), bytes).map_err(|error| error.to_string())?; }
    let _publication = extension_publication_lock(&packages, true)?;
    let records = scan_native_extension_records(&packages)?;
    if records.len() >= NATIVE_EXTENSION_LIST_LIMIT && !records.iter().any(|record| record.extension_id == manifest.extension_id) {
        return Err("extension store reached its member limit".into());
    }
    for entry in std::fs::read_dir(&packages).map_err(|error| error.to_string())? {
        let entry = entry.map_err(|error| error.to_string())?;
        if !entry.file_type().map_err(|error| error.to_string())?.is_dir() { continue; }
        let owner = entry.path().join(NATIVE_EXTENSION_OWNER);
        refuse_symlink(&owner)?;
        if !owner.exists() { continue; }
        let identity: String = serde_json::from_slice(&std::fs::read(&owner).map_err(|error| error.to_string())?).map_err(|error| error.to_string())?;
        if identity == manifest.extension_id && entry.file_name().as_os_str() != std::ffi::OsStr::new(&manifest.directory_name) { return Err("Extension identity already owns a different directory".into()); }
    }
    let out = packages.join(&manifest.directory_name);
    refuse_symlink(&out)?;
    let owner = out.join(NATIVE_EXTENSION_OWNER);
    refuse_symlink(&owner)?;
    let identity = format!("{}\n", serde_json::to_string(&manifest.extension_id).map_err(|error| error.to_string())?);
    let has_owner = owner.try_exists().map_err(|error| error.to_string())?;
    if has_owner {
        verify_generation_file(&owner, identity.as_bytes())?;
    } else {
        if out.try_exists().map_err(|error| error.to_string())? { return Err("extension installation directory has no owner".into()); }
        std::fs::write(staged.0.join(NATIVE_EXTENSION_OWNER), identity.as_bytes()).map_err(|error| error.to_string())?;
    }
    let generation = out.join(&package_hash);
    refuse_symlink(&generation)?;
    let existing = if generation.try_exists().map_err(|error| error.to_string())? {
        let receipt = generation.join(NATIVE_EXTENSION_INSTALL_META);
        refuse_symlink(&receipt)?;
        Some(serde_json::from_slice::<NativeExtensionRecord>(&std::fs::read(receipt).map_err(|error| error.to_string())?).map_err(|error| error.to_string())?)
    } else {
        None
    };
    let installed_at = existing.as_ref().map_or_else(|| std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis() as u64), |record| record.installed_at);
    let record = NativeExtensionRecord {
        module_url: native_module_url(&manifest.directory_name, &package_hash),
        package_hash,
        extension_id: manifest.extension_id,
        directory_name: manifest.directory_name,
        version: manifest.version,
        label: manifest.label,
        extends_host: manifest.extends,
        installed_at,
    };
    let metadata = format!("{}\n", serde_json::to_string_pretty(&record).map_err(|error| error.to_string())?);
    let has_generation = existing.is_some();
    if let Some(existing) = existing {
        if existing != record { return Err("extension generation receipt mismatch".into()); }
        for &(name, bytes) in &files { verify_generation_file(&generation.join(name), bytes)?; }
        if records.contains(&record) { return Ok(record); }
    } else {
        std::fs::write(payload.join(NATIVE_EXTENSION_INSTALL_META), metadata.as_bytes()).map_err(|error| error.to_string())?;
    }
    if !has_owner {
        std::fs::write(staged.0.join(NATIVE_EXTENSION_INSTALL_META), metadata.as_bytes()).map_err(|error| error.to_string())?;
        std::fs::rename(&payload, staged.0.join(&record.package_hash)).map_err(|error| error.to_string())?;
    }
    write_watch_marker(root, serde_json::json!({ "kind": "installed", "extensionId": record.extension_id, "version": record.version, "installedAt": record.installed_at }))?;
    if has_owner {
        if !has_generation { std::fs::rename(&payload, &generation).map_err(|error| error.to_string())?; }
        publish_pointer(&out.join(NATIVE_EXTENSION_INSTALL_META), metadata.as_bytes())?;
    } else {
        std::fs::rename(&staged.0, &out).map_err(|error| error.to_string())?;
    }
    Ok(record)
}

#[doc(hidden)]
pub fn native_extension_uninstall(root: &Path, extension_id: &str) -> Result<(), String> {
    let native_root = native_extension_storage_root(root)?;
    let root = native_root.as_path();
    if extension_id.is_empty() {
        return Err("extensionId is required".to_string());
    }
    refuse_symlink(root)?;
    let packages = root.join(NATIVE_EXTENSION_PACKAGES);
    refuse_symlink(&packages)?;
    if !packages.try_exists().map_err(|error| error.to_string())? { return Ok(()); }
    let _publication = extension_publication_lock(&packages, true)?;
    if let Some(record) = scan_native_extension_records(&packages)?.into_iter().find(|record| record.extension_id == extension_id) {
        write_watch_marker(root, serde_json::json!({ "kind": "uninstalled", "extensionId": extension_id }))?;
        std::fs::remove_file(packages.join(&record.directory_name).join(NATIVE_EXTENSION_INSTALL_META)).map_err(|error| error.to_string())?;
    }
    Ok(())
}

/// 🚪️ Answers one `extension-store-*` request exactly as the browser page door does. `extension-store-install-file` reads the package at the request's `path` (no `path`: `{ "cancelled": true }`, like a cancelled pick); `extension-store-install-url` takes a `file://` URL (a remote URL is refused: a native host moves no package bytes over the network here).
pub async fn native_extension_store_answer(request: &serde_json::Value, root: &Path) -> Result<serde_json::Value, String> {
    let text = |key: &str| request.get(key).and_then(serde_json::Value::as_str).map(str::trim).filter(|value| !value.is_empty());
    match request.get("op").and_then(serde_json::Value::as_str) {
        Some("extension-store-list") => Ok(serde_json::json!({ "extensions": native_extension_records(root)? })),
        Some("extension-store-uninstall") => {
            let id = text("extensionId").ok_or("extensionId is required")?;
            native_extension_uninstall(root, id)?;
            Ok(serde_json::json!({ "extensionId": id }))
        }
        Some(op @ ("extension-store-install-file" | "extension-store-install-url")) => {
            let path = if op == "extension-store-install-file" {
                text("path").map(PathBuf::from)
            } else {
                match text("url") {
                    None => None,
                    Some(url) => Some(PathBuf::from(url.strip_prefix("file://").ok_or("native extension installation takes a file:// URL or a file path")?)),
                }
            };
            let Some(path) = path else { return Ok(serde_json::json!({ "cancelled": true })) };
            let meta = std::fs::metadata(&path).map_err(|error| format!("extension package {}: {error}", path.display()))?;
            if meta.len() > NATIVE_EXTENSION_PACKAGE_MAX_BYTES {
                return Err("extension package exceeds the install size bound".to_string());
            }
            let bytes = std::fs::read(&path).map_err(|error| error.to_string())?;
            Ok(serde_json::json!({ "extension": native_extension_install_package(root, &bytes).await? }))
        }
        _ => Err("unknown extension store operation".to_string()),
    }
}
//#endregion 📥️Install

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn store_directory_names_match_neutral_cases() {
        let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("🧪️names.json")).unwrap();
        for row in rows {
            assert_eq!(directory_name_is_plain(row["name"].as_str().unwrap()), row["valid"].as_bool().unwrap());
        }
    }
}

