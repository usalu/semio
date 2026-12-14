//! 👥️ Grouped plugin-module manifest bound to independently verified release facts.

use std::collections::{BTreeMap, BTreeSet};
use serde::{Deserialize, Serialize};
use semio_hub_artifact_authority::AuthorityError;
use crate::{catalog, catalog_error, decode_digest};
use crate::schema::{group_package::CheckedTrustedBundleGroupedPackageV1, group_transport::CheckedTrustedReleaseGroupTransportV1};
use super::{valid_plugin_module_path, TRUSTED_PLUGIN_MODULE_BUNDLE_MAX_BYTES};

/// 🗂️ One independently verified browser module file claim.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GroupedModuleFileV1 { pub path: String, pub byte_length: u64, pub sha256: String, pub blake3: String }

/// 🧱️ One independently verified factory materialization claim.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GroupedModuleFactoryV1 { pub component: String, pub package: String, pub apps: Vec<String>, pub component_sha256: String, pub receipt_sha256: String, pub sources_sha256: String, pub transpile_sha256: String, pub cores: Vec<String> }

/// 🧩️ The canonical grouped module manifest.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GroupedPluginModuleV1 { pub schema: String, pub plugin_id: String, pub package_id: String, pub version: String, pub source_cut_digest: String, pub descriptor_sha256: String, pub default_component: String, pub module_directory: String, pub entry: String, pub factories: Vec<GroupedModuleFactoryV1>, pub files: Vec<GroupedModuleFileV1> }

/// 🛂️ Facts independently checked against held source, model and browser materialization receipts.
/// The ordered files must already have been checked for NFC/lowercase path aliasing by that authority.
pub struct GroupedModuleExpectedV1<'a> { pub default_component: &'a str, pub factories: &'a [GroupedModuleFactoryV1], pub files: &'a [GroupedModuleFileV1] }

/// 📖️ Decodes canonical bytes and compares every manifest claim to the checked group and materialization facts.
pub fn decode_grouped_plugin_module_v1(bytes: &[u8], package: &CheckedTrustedBundleGroupedPackageV1, group: &CheckedTrustedReleaseGroupTransportV1, expected: GroupedModuleExpectedV1<'_>) -> Result<GroupedPluginModuleV1, AuthorityError> {
    let fail = || catalog("grouped plugin module differs from checked evidence");
    if bytes.is_empty() || u64::try_from(bytes.len()).map_err(catalog_error)? > TRUSTED_PLUGIN_MODULE_BUNDLE_MAX_BYTES || !package.matches_group(group) { return Err(fail()); }
    let module: GroupedPluginModuleV1 = serde_json::from_slice(bytes).map_err(catalog_error)?;
    let mut canonical = serde_json::to_vec(&module).map_err(catalog_error)?; canonical.push(b'\n');
    if canonical != bytes || module.schema != "semio.hub.grouped-plugin-module/v1" || module.plugin_id != group.plugin_id() || module.package_id != group.package_id() || module.package_id != format!("semio:{}", module.plugin_id) || module.version != package.version() || module.source_cut_digest != group.source_cut_digest() || module.descriptor_sha256 != group.descriptor().sha256 || module.default_component != expected.default_component || module.factories.as_slice() != expected.factories || module.files.as_slice() != expected.files { return Err(fail()); }
    if module.module_directory.contains('/') || !valid_plugin_module_path(&module.module_directory) || module.entry != format!("{}/🌉️bridge.js", module.module_directory) || !(4..=256).contains(&module.files.len()) || module.factories.len() != group.factories().len() || module.factories.is_empty() || module.factories.len() > 64 { return Err(fail()); }
    let prefix = format!("{}/", module.module_directory); let mut files = BTreeMap::new(); let mut folded = BTreeSet::new();
    for (index, file) in module.files.iter().enumerate() {
        if !valid_plugin_module_path(&file.path) || (!file.path.starts_with(&prefix) && !file.path.starts_with("🪞️vendor/")) || !(1..=67_108_864).contains(&file.byte_length) || decode_digest(&file.sha256, "grouped file sha256").is_err() || decode_digest(&file.blake3, "grouped file blake3").is_err() || !folded.insert(file.path.to_lowercase()) || index > 0 && module.files[index - 1].path.as_bytes() >= file.path.as_bytes() { return Err(fail()); }
        files.insert(file.path.as_str(), file);
    }
    let require = |name: &str, digest: Option<&str>| -> Result<(), AuthorityError> { let file = files.get(name).ok_or_else(fail)?; if digest.is_some_and(|wanted| file.sha256 != wanted) { return Err(fail()); } Ok(()) };
    require(&module.entry, None)?; require(&format!("{prefix}🟨️.js"), None)?; require(&format!("{prefix}🔣️.json"), None)?; require(&format!("{prefix}🛂️.descriptor.semio"), Some(&module.descriptor_sha256))?; require("🪞️vendor/🔤️guestslim-typst-fonts.bin", None)?;
    let mut components = BTreeSet::new(); let mut packages = BTreeSet::new(); let mut bases = BTreeSet::new(); let mut apps = BTreeSet::new(); let mut cores = BTreeSet::new();
    for (factory, member) in module.factories.iter().zip(group.factories()) {
        let valid_name = |value: &str, underscore: bool| !value.is_empty() && value.bytes().enumerate().all(|(i, b)| b.is_ascii_lowercase() || b.is_ascii_digit() || ((b == b'-' || underscore && b == b'_') && i > 0 && i + 1 < value.len())) && !value.contains("--") && !value.contains("__") && !value.contains("-_") && !value.contains("_-");
        let base = factory.package.replace('-', "_");
        if !valid_name(&factory.component, false) || !valid_name(&factory.package, true) || factory.component != member.component() || factory.package != member.package() || factory.apps.as_slice() != member.apps() || factory.component_sha256 != member.component_file().sha256 || factory.receipt_sha256 != semio_framework_hash::sha256_hex(&member.receipt().encode_canonical()) || factory.apps.is_empty() || factory.apps.len() > 256 || factory.cores.len() > 256 || !components.insert(factory.component.as_str()) || !packages.insert(factory.package.as_str()) || !bases.insert(base.clone()) { return Err(fail()); }
        for app in &factory.apps { if !apps.insert(app) { return Err(fail()); } }
        for digest in [&factory.sources_sha256, &factory.transpile_sha256] { decode_digest(digest, "grouped materialization sha256")?; }
        require(&format!("{prefix}{base}.js"), None)?; require(&format!("{prefix}{base}.component.json"), Some(&factory.receipt_sha256))?; require(&format!("{prefix}{base}.sources.json"), Some(&factory.sources_sha256))?; require(&format!("{prefix}{base}.transpile.json"), Some(&factory.transpile_sha256))?;
        for core in &factory.cores { if !core.starts_with(&format!("{prefix}{base}.core")) || !core.ends_with(".wasm") || !cores.insert(core.as_str()) { return Err(fail()); } require(core, None)?; }
    }
    if !components.contains(module.default_component.as_str()) || files.keys().any(|path| path.starts_with(&prefix) && path.ends_with(".wasm") && path.rsplit('/').next().is_some_and(|name| name.contains(".core")) && !cores.contains(path)) { return Err(fail()); }
    Ok(module)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
