//! 🧩️ Validated component models borrowed from an owning native caller.

use std::{collections::{BTreeSet, HashMap}, io::Read, path::{Path, PathBuf}};
use semio_framework_value::ToValue;
use semio_os_kernel::os_component_receipt::{ComponentProfileV1, ComponentReceiptV1, COMPONENT_RECEIPT_MAX_BYTES};

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Handoff { version: u8, source_root: PathBuf, source_digest: String, models: Vec<Model> }
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Model { plugin_id: String, component: PathBuf, descriptor: PathBuf, receipt: PathBuf }

pub struct ComponentModels { pub source_root: PathBuf, pub components: HashMap<String, PathBuf>, pub descriptors: HashMap<String, PathBuf>, pub receipts: HashMap<String, ComponentReceiptV1> }

fn canonical(path: &Path, directory: bool) -> Result<(), String> {
    if !path.is_absolute() || path.to_str().is_none_or(|value| value.chars().count() > 256) { return Err("component model path must be canonical and absolute".into()); }
    let actual = path.canonicalize().map_err(|e| e.to_string())?;
    #[cfg(windows)]
    let actual = { let text = actual.to_str().ok_or("non-Unicode component path")?; PathBuf::from(text.strip_prefix(r"\\?\UNC\").map(|v| format!(r"\\{v}")).unwrap_or_else(|| text.strip_prefix(r"\\?\").unwrap_or(text).to_owned())) };
    if actual != path { return Err("component model path must be canonical and absolute".into()); }
    let meta = std::fs::symlink_metadata(path).map_err(|e| e.to_string())?;
    if meta.file_type().is_symlink() || if directory { !meta.is_dir() } else { !meta.is_file() } { return Err("component model path must have the declared kind".into()); }
    Ok(())
}
fn read(path: &Path, maximum: u64) -> Result<Vec<u8>, String> {
    canonical(path, false)?;
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut bytes = Vec::new(); file.take(maximum + 1).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    if bytes.is_empty() || bytes.len() as u64 > maximum { return Err("component model file exceeds its bound".into()); }
    Ok(bytes)
}

pub fn load(path: &Path, selected: &BTreeSet<String>, cancel: &semio_framework_async::CancelToken) -> Result<ComponentModels, String> {
    let input = read(path, 1024 * 1024)?;
    let handoff: Handoff = serde_json::from_slice(&input).map_err(|e| e.to_string())?;
    if handoff.version != 1 || handoff.models.len() > 4096 || handoff.source_digest.len() != 64 || !handoff.source_digest.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) { return Err("invalid component model handoff".into()); }
    canonical(&handoff.source_root, true)?;
    let catalog_root = PathBuf::from(std::env::var_os("SEMIO_PLUGIN_CATALOG").ok_or("source-bound native catalog required")?);
    canonical(&catalog_root, true)?;
    if !catalog_root.starts_with(&handoff.source_root) { return Err("native catalog escapes the selected source root".into()); }
    let catalog = semio_os_kernel::native_catalog::load_native_catalog_v1(Some(&catalog_root))?;
    let registry_path = catalog_root.join("🔌️plugins.json");
    let registry: Vec<serde_json::Value> = serde_json::from_slice(&read(&registry_path, 8 * 1024 * 1024)?).map_err(|e| e.to_string())?;
    if registry.len() > 4096 { return Err("source plugin registry exceeds its row bound".into()); }
    let profile = match env!("SEMIO_BUILD_MODE") { "prototype" => ComponentProfileV1::Prototype, "release" => ComponentProfileV1::Release, _ => return Err("invalid component profile".into()) };
    let mut components = HashMap::new(); let mut descriptors = HashMap::new(); let mut receipts = HashMap::new();
    for model in handoff.models {
        if cancel.is_cancelled_now() { return Err("component validation cancelled".into()); }
        let selected = catalog.plugins.iter().find(|p| p.plugin_id == model.plugin_id).ok_or("unauthorized component model")?;
        if components.contains_key(&model.plugin_id) { return Err("duplicate component model".into()); }
        let rows: Vec<_> = registry.iter().filter(|row| row.get("pluginId").and_then(|v| v.as_str()) == Some(model.plugin_id.as_str())).collect();
        if rows.len() != 1 || rows[0].get("cratePath").and_then(|v| v.as_str()) != Some(selected.crate_path.as_str()) || rows[0].get("wasmOut").and_then(|v| v.as_str()) != Some(selected.wasm_out.as_str()) || rows[0].get("role").and_then(|v| v.as_str()) != Some(selected.role.as_str()) { return Err("source registry and native catalog differ".into()); }
        canonical(&model.component, false)?; canonical(&model.descriptor, false)?; canonical(&model.receipt, false)?;
        if model.component.parent() != model.descriptor.parent() || model.component.parent() != model.receipt.parent() { return Err("component model files must share an owned generation".into()); }
        let receipt = ComponentReceiptV1::decode_canonical(&read(&model.receipt, COMPONENT_RECEIPT_MAX_BYTES as u64)?).map_err(|e| e.to_string())?;
        let descriptor = read(&model.descriptor, semio_os_kernel::os_directory::DOCUMENT_EXECUTION_TARGET_DESCRIPTOR_MAX_BYTES)?;
        let value = semio_os_kernel::pack_rt::decode_wire_value(&descriptor).map_err(|e| e.to_string())?;
        let package: semio_framework::PackageDescriptor = semio_framework_value::FromValue::from_value(value).map_err(|e| e.to_string())?;
        if rows[0].get("packageId").and_then(|v| v.as_str()) != Some(package.package_id.as_str()) || serde_json::to_value(&package.role).map_err(|e| e.to_string())?.as_str() != Some(selected.role.as_str()) || package.descriptor_version != 1 || package.manifest.plugin_id != model.plugin_id || semio_os_kernel::pack_rt::encode_wire_value(&package.to_value()) != descriptor { return Err("descriptor identity or canonical encoding mismatch".into()); }
        receipt.binds(profile, &model.plugin_id, &package.package_id, &receipt.wasm_sha256, &framework_hash::sha256_hex(&descriptor)).map_err(|e| e.to_string())?;
        descriptors.insert(model.plugin_id.clone(), model.descriptor); receipts.insert(model.plugin_id.clone(), receipt); components.insert(model.plugin_id, model.component);
    }
    if selected.iter().any(|id| !components.contains_key(id)) { return Err("workflow component model missing".into()); }
    Ok(ComponentModels { source_root: handoff.source_root, components, descriptors, receipts })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn handoff_uses_closed_neutral_model_rows() {
        let input = include_str!("🧫️fixture.json");
        let value: Handoff = serde_json::from_str(input).unwrap();
        assert_eq!(value.version, 1);
        assert_eq!(value.models.iter().map(|m| m.plugin_id.as_str()).collect::<Vec<_>>(), ["sourcing", "puzzle"]);
        let mut bad: serde_json::Value = serde_json::from_str(input).unwrap();
        bad["models"][0]["extra"] = true.into();
        assert!(serde_json::from_value::<Handoff>(bad).is_err());
    }


}
