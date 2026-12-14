//! 📦️ Grouped catalog package evidence; this is not live bundle admission.

use serde::Deserialize;
use serde_json::Value;
use crate::schema::{group_transport::{owner::{durable::trusted_release_group_durable_owner_digest_v1, trusted_release_group_owner_digest_v1}, CheckedTrustedReleaseGroupTransportV1}, TrustedBundleCodecV1, TrustedBundleExecutionProtocolV1, TrustedBundleFileV1, TrustedBundleIdentityV1, TrustedBundleOpenRole, TrustedBundleOpenTargetV1, TrustedBundlePackageRole, TrustedBundlePluginModuleV1};

/// 🧬️ The closed grouped package contract.
pub const TRUSTED_BUNDLE_GROUPED_PACKAGE_SCHEMA_V1: &str = include_str!("🔣️.json");

/// 🎨️ One source-authored, exact writable app choice for creating an artifact.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TrustedBundleGroupCreationTargetV1 {
    pub app_id: String,
    pub artifact_kind: String,
    pub artifact_schema: String,
}

pub(crate) fn present_creation_target<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Option<TrustedBundleGroupCreationTargetV1>, D::Error> {
    TrustedBundleGroupCreationTargetV1::deserialize(deserializer).map(Some)
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Package {
    plugin_id: String,
    package_id: String,
    version: String,
    role: TrustedBundlePackageRole,
    dependencies: Vec<TrustedBundleIdentityV1>,
    execution_protocol: TrustedBundleExecutionProtocolV1,
    group_owner_sha256: String,
    group_evidence_sha256: String,
    group: Value,
    plugin_module: TrustedBundlePluginModuleV1,
    release_witness: TrustedBundleFileV1,
    #[serde(default, deserialize_with = "present_creation_target")]
    creation_target: Option<TrustedBundleGroupCreationTargetV1>,
    native_codecs: Vec<TrustedBundleCodecV1>,
    open_targets: Vec<TrustedBundleOpenTargetV1>,
}

/// 🔐️ Exact checked package data, without artifact custody or runtime authorization.
#[derive(Clone, Debug)]
pub struct CheckedTrustedBundleGroupedPackageV1 { package: Package, value: Value }

impl CheckedTrustedBundleGroupedPackageV1 {
    /// 🏠️ Durable identity of the app routing and component roster.
    pub fn group_owner_sha256(&self) -> &str { &self.package.group_owner_sha256 }
    /// 🔏️ Exact same-cut group evidence identity.
    pub fn group_evidence_sha256(&self) -> &str { &self.package.group_evidence_sha256 }
    /// 🎯️ The source-verified open targets.
    pub fn open_targets(&self) -> &[TrustedBundleOpenTargetV1] { &self.package.open_targets }
    /// 🎨️ The source-authored unambiguous default for artifact creation.
    pub fn creation_target(&self) -> Option<&TrustedBundleGroupCreationTargetV1> { self.package.creation_target.as_ref() }
    /// 📦️ The independently verified grouped plugin-module file.
    pub fn plugin_module(&self) -> &TrustedBundlePluginModuleV1 { &self.package.plugin_module }
    /// 📜️ The package-committed private publisher witness file.
    pub fn release_witness(&self) -> &TrustedBundleFileV1 { &self.package.release_witness }
    /// 📦️ The source-verified package version.
    pub fn version(&self) -> &str { &self.package.version }
    /// 🔌️ The checked plugin identity.
    pub fn plugin_id(&self) -> &str { &self.package.plugin_id }
    /// 📦️ The checked package identity.
    pub fn package_id(&self) -> &str { &self.package.package_id }
    /// 🧱️ The package role.
    pub fn role(&self) -> TrustedBundlePackageRole { self.package.role }
    /// 🔗️ The package's declared dependency identities.
    pub fn dependencies(&self) -> &[TrustedBundleIdentityV1] { &self.package.dependencies }
    /// ⚙️ The package's declared execution protocol.
    pub fn execution_protocol(&self) -> &TrustedBundleExecutionProtocolV1 { &self.package.execution_protocol }
    /// 🗜️ The package's declared native codec identities.
    pub fn native_codecs(&self) -> &[TrustedBundleCodecV1] { &self.package.native_codecs }
    /// 🧩️ Whether this package retains exactly the checked group transport.
    pub fn matches_group(&self, group: &CheckedTrustedReleaseGroupTransportV1) -> bool { &self.package.group == group.evidence() }
    pub(crate) fn evidence(&self) -> &Value { &self.value }
}

/// 🛂️ Checks a package against a checked group and independently verified common and module facts.
/// The caller must obtain common facts from the verified merged descriptor and codec observations,
/// and check the grouped module's actual bytes and semantic claims against that same group.
pub fn read_trusted_bundle_grouped_package_v1(value: Value, group: &CheckedTrustedReleaseGroupTransportV1, common: &Value, module: &Value) -> Result<CheckedTrustedBundleGroupedPackageV1, &'static str> {
    let object = value.as_object().ok_or("group package object")?;
    let mut actual_common = object.clone();
    for key in ["groupOwnerSha256", "groupEvidenceSha256", "group", "pluginModule"] { actual_common.remove(key); }
    if &Value::Object(actual_common) != common || object.get("pluginModule") != Some(module) || object.get("group") != Some(group.evidence()) { return Err("group package differs from verified evidence"); }
    let package: Package = serde_json::from_value(value.clone()).map_err(|_| "closed grouped package")?;
    let evidence = group.evidence();
    if evidence.get("pluginId").and_then(Value::as_str) != Some(package.plugin_id.as_str()) || evidence.get("packageId").and_then(Value::as_str) != Some(package.package_id.as_str()) || package.group_owner_sha256 != trusted_release_group_durable_owner_digest_v1(group)? || package.group_evidence_sha256 != trusted_release_group_owner_digest_v1(group)? { return Err("group package identity"); }
    if package.open_targets.iter().any(|target| group.factory_for_app(&target.app_id).is_none()) { return Err("group package target app"); }
    if package.creation_target.as_ref().is_some_and(|creation| {
        package.open_targets.iter().filter(|target| target.role == TrustedBundleOpenRole::Editor && target.grant.write && target.app_id == creation.app_id && target.artifact_kind == creation.artifact_kind && target.artifact_schema == creation.artifact_schema).count() != 1
    }) { return Err("group package creation target"); }
    let path = &package.plugin_module.path;
    let digest = |text: &str| text.len() == 64 && text.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
    let relative = |text: &str| !text.is_empty() && text.encode_utf16().count() <= 256 && !text.starts_with('/') && !text.chars().any(|ch| ch == '\\' || ch == ':' || ch.is_control()) && text.split('/').all(|part| !part.is_empty() && part != "." && part != "..");
    let witness = &package.release_witness;
    if !relative(&witness.path) || !(1..=4_194_304).contains(&witness.byte_length) || !digest(&witness.sha256) || witness.path.eq_ignore_ascii_case(path) { return Err("group package witness identity"); }
    if path.is_empty() || path.encode_utf16().count() > 256 || path.starts_with('/') || path.chars().any(|ch| ch == '\\' || ch == ':' || ch.is_control()) || path.split('/').any(|part| part.is_empty() || part == "." || part == "..") || !(1..=65_536).contains(&package.plugin_module.byte_length) || !digest(&package.plugin_module.sha256) || !digest(&package.plugin_module.blake3) { return Err("group package module identity"); }
    let lower = path.to_ascii_lowercase();
    if group.descriptor().path.to_ascii_lowercase() == lower || group.descriptor().path.eq_ignore_ascii_case(&witness.path) { return Err("group package module or witness path collision"); }
    for factory in evidence["factories"].as_array().ok_or("group factories")? {
        for path in [&factory["componentFile"]["path"], &factory["descriptorFile"]["path"], &factory["browserActor"]["path"]] {
            if path.as_str().is_some_and(|value| value.to_ascii_lowercase() == lower || value.eq_ignore_ascii_case(&witness.path)) { return Err("group package module or witness path collision"); }
        }
    }
    Ok(CheckedTrustedBundleGroupedPackageV1 { package, value })
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
