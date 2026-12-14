//! 📜️ Package-bound private release evidence; no physical or publisher custody is minted here.

use serde::Deserialize;
use serde_json::Value;
use crate::plugin_module::grouped::{GroupedModuleExpectedV1, GroupedModuleFactoryV1, GroupedModuleFileV1};
use crate::schema::{group_package::{present_creation_target, TrustedBundleGroupCreationTargetV1}, factory_roster::{read_published_release_factory_roster_v1, TrustedReleaseFactoryExpectationV1}, group_transport::{owner::{durable::trusted_release_group_durable_owner_digest_v1, trusted_release_group_owner_digest_v1}, read_trusted_release_group_transport_v1, CheckedTrustedReleaseGroupTransportV1}, TrustedBundleFileV1, TrustedBundlePluginModuleV1};

/// 🧬️ The private witness schema.
pub const TRUSTED_RELEASE_WITNESS_SCHEMA_V1: &str = include_str!("🔣️.json");
/// 🧬️ The private portable roster schema without host-local compiler paths.
pub const TRUSTED_PUBLISHED_FACTORY_ROSTER_SCHEMA_V1: &str = include_str!("📜️portable-roster/🔣️.json");

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Module { default_component: String, factories: Vec<GroupedModuleFactoryV1>, files: Vec<GroupedModuleFileV1> }

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Witness { version: u8, group_owner_sha256: String, group_evidence_sha256: String, roster: Value, transport: Value, module: Module, module_record: TrustedBundlePluginModuleV1, #[serde(default, deserialize_with = "present_creation_target")] creation_target: Option<TrustedBundleGroupCreationTargetV1> }

/// 🔐️ Exact package-bound witness data; physical bytes and publisher authorization remain separate.
pub struct BoundReleaseWitnessV1 { group: CheckedTrustedReleaseGroupTransportV1, module: Module, module_record: TrustedBundlePluginModuleV1, creation_target: Option<TrustedBundleGroupCreationTargetV1> }

impl BoundReleaseWitnessV1 {
    /// 🧱️ The reconstituted group whose internal release bindings were checked.
    pub fn group(&self) -> &CheckedTrustedReleaseGroupTransportV1 { &self.group }
    /// 🎨️ The source-authored creation target retained by this production.
    pub fn creation_target(&self) -> Option<&TrustedBundleGroupCreationTargetV1> { self.creation_target.as_ref() }
    /// 🧩️ Materialization facts for the physical grouped-module verifier.
    pub fn module_expected(&self) -> GroupedModuleExpectedV1<'_> { GroupedModuleExpectedV1 { default_component: &self.module.default_component, factories: &self.module.factories, files: &self.module.files } }
    /// 📦️ The package-bound module file claim, to compare against the checked package.
    pub fn module_record(&self) -> &TrustedBundlePluginModuleV1 { &self.module_record }
    /// 📦️ Confirms the module claim equals the package committed by the mixed generation.
    pub fn matches_module_record(&self, record: &TrustedBundlePluginModuleV1) -> bool { &self.module_record == record }
}

/// 🔍️ Checks exact package-committed witness bytes and reconstitutes the data-only checked group.
/// The caller must authenticate the containing mixed generation and publisher issuance separately,
/// then independently verify every physical asset and the module before catalog admission.
pub fn decode_bound_release_witness_v1(bytes: &[u8], record: &TrustedBundleFileV1, expected_source_cut: &str) -> Result<BoundReleaseWitnessV1, &'static str> {
    if bytes.is_empty() || u64::try_from(bytes.len()).map_err(|_| "witness size")? != record.byte_length || record.byte_length > 4_194_304 || semio_framework_hash::sha256_hex(bytes) != record.sha256 { return Err("witness file identity"); }
    let witness: Witness = serde_json::from_slice(bytes).map_err(|_| "closed release witness")?;
    let roster = &witness.roster; let text = |name| roster.get(name).and_then(Value::as_str).map(str::to_owned).ok_or("witness roster identity");
    let members = roster.get("members").and_then(Value::as_array).cloned().ok_or("witness roster members")?;
    let mut apps = Vec::new(); for member in &members { for app in member.get("apps").and_then(Value::as_array).ok_or("witness apps")? { apps.push(app.as_str().ok_or("witness app")?.to_owned()); } }
    let expected = TrustedReleaseFactoryExpectationV1 { source_cut_digest: text("sourceCutDigest")?, plugin_id: text("pluginId")?, package_id: text("packageId")?, descriptor_sha256: text("descriptorSha256")?, codec_owner: text("codecOwner")?, apps, members };
    if witness.version != 1 || expected.source_cut_digest != expected_source_cut { return Err("witness cut"); }
    let checked = read_published_release_factory_roster_v1(witness.roster, &expected)?;
    let descriptor: TrustedBundleFileV1 = serde_json::from_value(witness.transport.get("descriptor").cloned().ok_or("witness descriptor")?).map_err(|_| "witness descriptor")?;
    let group = read_trusted_release_group_transport_v1(witness.transport, &checked, &descriptor)?;
    if witness.group_owner_sha256 != trusted_release_group_durable_owner_digest_v1(&group)? || witness.group_evidence_sha256 != trusted_release_group_owner_digest_v1(&group)? { return Err("witness group identity"); }
    if witness.module.factories.len() != group.factories().len() || witness.module.files.len() < 4 || witness.module.files.len() > 256 || !group.factories().iter().any(|member| member.component() == witness.module.default_component) { return Err("witness module roster"); }
    for (fact, member) in witness.module.factories.iter().zip(group.factories()) {
        if fact.component != member.component() || fact.package != member.package() || fact.apps.as_slice() != member.apps() || fact.component_sha256 != member.component_file().sha256 || fact.receipt_sha256 != semio_framework_hash::sha256_hex(&member.receipt().encode_canonical()) || crate::decode_digest(&fact.sources_sha256, "sources").is_err() || crate::decode_digest(&fact.transpile_sha256, "transpile").is_err() { return Err("witness factory materialization"); }
    }
    if witness.creation_target.as_ref().is_some_and(|creation| {
        group.factory_for_app(&creation.app_id).is_none() || !crate::valid_identity(&creation.artifact_kind) || !crate::valid_identity(&creation.artifact_schema)
    }) { return Err("witness creation target"); }
    Ok(BoundReleaseWitnessV1 { group, module: witness.module, module_record: witness.module_record, creation_target: witness.creation_target })
}

#[path = "🗃️index/🦀️.rs"]
pub mod index;

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
