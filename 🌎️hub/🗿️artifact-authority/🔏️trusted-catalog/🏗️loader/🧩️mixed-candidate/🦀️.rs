//! 🧩️ Private mixed-release physical staging; never activates or publishes a catalog.

use super::*;
use super::factory_assets::{stage_verified_factory_group_v1, VerifiedFactoryGroupAssetsV1};
use semio_hub_trusted_catalog_contract::schema::{group_package::{read_trusted_bundle_grouped_package_v1, CheckedTrustedBundleGroupedPackageV1}, mixed_bundle::{generation::verify_mixed_profile_generation_v1, read_checked_mixed_bundle_candidate_v1}, release_witness::{index::{verify_release_witness_index_v1, ExpectedReleaseWitnessIndexEntryV1}, BoundReleaseWitnessV1}, TrustedBundleCodecV1, TrustedBundleExecutionProtocolV1, TrustedBundleIdentityV1, TrustedBundlePackageRole, TrustedBundlePluginModuleV1, TrustedBundleProfileV1};
use semio_hub_trusted_catalog_descriptor::grouped_module::{read_bound_release_witness_file_v1, verify_grouped_plugin_module_v1, VerifiedGroupedPluginModuleV1};
use serde_json::Value;

/// 🗃️ Generation-relative private index of selected package witness references.
pub(crate) const RELEASE_WITNESS_INDEX_PATH_V1: &str = "trusted-release-witness-index.json";

struct Common { plugin: String, package: String, version: String, role: TrustedBundlePackageRole, protocol: TrustedBundleExecutionProtocolV1, dependencies: Vec<TrustedBundleIdentityV1>, codecs: Vec<TrustedBundleCodecV1>, targets: Vec<TrustedBundleOpenTargetV1> }
fn valid_target_grant(target: &TrustedBundleOpenTargetV1) -> bool { target.grant.read && target.grant.observe && target.grant.write == matches!(target.role, TrustedBundleOpenRole::Editor) }
fn common(row: &Value) -> Result<Common, AuthorityError> {
    let text = |name| row.get(name).and_then(Value::as_str).map(str::to_owned).ok_or_else(|| catalog("mixed package identity"));
    let parse = |name| row.get(name).cloned().ok_or_else(|| catalog("mixed package field"));
    Ok(Common { plugin: text("pluginId")?, package: text("packageId")?, version: text("version")?, role: serde_json::from_value(parse("role")?).map_err(catalog_error)?, protocol: serde_json::from_value(parse("executionProtocol")?).map_err(catalog_error)?, dependencies: serde_json::from_value(parse("dependencies")?).map_err(catalog_error)?, codecs: serde_json::from_value(parse("nativeCodecs")?).map_err(catalog_error)?, targets: serde_json::from_value(parse("openTargets")?).map_err(catalog_error)? })
}

fn validate_common(record: &Common, descriptor: &PackageDescriptor, packages: &[Common]) -> Result<(), AuthorityError> {
    if record.codecs.len() > TRUSTED_CATALOG_MAX_CODECS || record.targets.len() > TRUSTED_CATALOG_MAX_OPEN_TARGETS || descriptor.descriptor_version != 1 || descriptor.package_id != record.package || descriptor.manifest.plugin_id != record.plugin || descriptor.manifest.version != record.version || !record.role.matches(descriptor.role) || descriptor.execution_protocol != record.protocol || descriptor.execution_protocol.app_channel_version != directory::os_spr::CHANNEL_VERSION || descriptor.manifest.dependencies.len() != record.dependencies.len() { return Err(catalog("mixed descriptor package identity or protocol differs")); }
    let mut dependencies = BTreeSet::new();
    for dependency in &descriptor.manifest.dependencies {
        if !dependencies.insert(dependency.plugin_id.as_str()) { return Err(catalog("mixed descriptor duplicate dependency")); }
        let wanted = record.dependencies.iter().find(|row| row.plugin_id == dependency.plugin_id).ok_or_else(|| catalog("mixed descriptor dependency absent"))?;
        let package = packages.iter().find(|row| row.plugin == wanted.plugin_id && row.package == wanted.package_id && row.version == wanted.version).ok_or_else(|| catalog("mixed descriptor dependency identity differs"))?;
        if !dependency.version.matches(&Version::parse(&package.version).map_err(catalog_error)?) { return Err(catalog("mixed descriptor dependency version differs")); }
    }
    let mut codecs = BTreeSet::new();
    for codec in &record.codecs { if !semio_hub_trusted_catalog_contract::valid_identity(&codec.artifact_kind) || !semio_hub_trusted_catalog_contract::valid_identity(&codec.artifact_schema) || decode_digest(&codec.pack_schema_hash, "codec hash")? == [0; 32] || !codecs.insert((&codec.artifact_kind, &codec.artifact_schema)) { return Err(catalog("mixed codec identity")); } }
    let mut kinds = BTreeSet::new();
    for kind in &descriptor.manifest.artifact_kinds { if !kinds.insert(kind.id.as_str()) || !record.codecs.iter().any(|codec| codec.artifact_kind == kind.id && codec.artifact_schema == kind.schema) { return Err(catalog("mixed descriptor kind lacks codec")); } }
    let mut hosted = BTreeSet::new();
    for kind in &descriptor.manifest.hosted_artifact_kinds { if !hosted.insert((&kind.id, &kind.schema)) || kinds.contains(kind.id.as_str()) || kind.owner.is_empty() || kind.owner == record.plugin || !dependencies.contains(kind.owner.as_str()) { return Err(catalog("mixed hosted kind identity")); } }
    descriptor.manifest.validate_action_sets().map_err(catalog_error)?;
    let mut target_keys = BTreeSet::new();
    for target in &record.targets {
        if !valid_target_grant(target) || decode_digest(&target.pack_schema_hash, "mixed target hash")? == [0; 32] || !target_keys.insert((&target.artifact_kind, &target.artifact_schema, &target.surface_id, target.role as u8)) { return Err(catalog("mixed target grant or identity")); }
        validate_descriptor_open_target(descriptor, target)?;
        let binds = |package: &Common| package.codecs.iter().any(|row| row.artifact_kind == target.artifact_kind && row.artifact_schema == target.artifact_schema && row.pack_schema_hash == target.pack_schema_hash);
        if !binds(record) {
            let owners = packages.iter().filter(|package| record.dependencies.iter().any(|d| d.plugin_id == package.plugin) && binds(package)).collect::<Vec<_>>();
            if owners.len() != 1 || !descriptor.manifest.hosted_artifact_kinds.iter().any(|kind| kind.id == target.artifact_kind && kind.schema == target.artifact_schema && kind.owner == owners[0].plugin) { return Err(catalog("mixed target codec owner differs")); }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_mixed_package_target_grants_are_role_exact() {
        let fixture: Value = serde_json::from_str(include_str!("../../🧬️schema/🧩️mixed-bundle/🧪️tests/🔣️.json")).unwrap();
        let package = common(&fixture["bundle"]["packages"][1]).unwrap(); let mut target = package.targets[0].clone();
        assert!(valid_target_grant(&target)); target.grant.observe = false; assert!(!valid_target_grant(&target)); target.grant.observe = true; target.grant.write = false; assert!(!valid_target_grant(&target));
        target.role = TrustedBundleOpenRole::Viewer; assert!(valid_target_grant(&target)); target.grant.write = true; assert!(!valid_target_grant(&target));
        let mut malformed = fixture["bundle"]["packages"][1].clone(); malformed["role"] = Value::String("untrusted".into()); assert!(common(&malformed).is_err());
    }
}

/// 📦️ A singleton's exact retained assets and independently decoded semantic descriptor.
pub(crate) struct SingletonStage { pub(crate) record: TrustedBundlePackageV1, pub(crate) component: TrustedCatalogAsset, pub(crate) descriptor: Arc<[u8]>, pub(crate) semantic: PackageDescriptor, pub(crate) actor: Option<TrustedCatalogAsset>, pub(crate) module: VerifiedPluginModule }
/// 👥️ A group's exact retained factory roster and verified grouped module.
pub(crate) struct GroupStage { pub(crate) package: CheckedTrustedBundleGroupedPackageV1, pub(crate) assets: VerifiedFactoryGroupAssetsV1, pub(crate) module: VerifiedGroupedPluginModuleV1 }
/// 🧱️ One physically staged selected package, without catalog activation.
pub(crate) enum VerifiedMixedStagedPackageV1 { Singleton(SingletonStage), Group(GroupStage) }

/// 🔐️ Exact physical candidate, not an activated catalog or provider registration.
pub(crate) struct VerifiedMixedReleaseCandidateV1 { pub(crate) profile: TrustedBundleProfileV1, pub(crate) packages: Vec<VerifiedMixedStagedPackageV1>, factory_assets: Vec<VerifiedExecutionTargetAssets>, singleton_assets: Vec<VerifiedExecutionTargetAssets>, witness_records: Vec<TrustedBundleFileV1>, index_sha256: [u8; 32] }

struct FinalFile { path: String, length: u64, sha: String, blake: Option<String> }
/// 🔁️ The immutable physical identities to reopen after provider verification.
pub(crate) struct MixedFinalRereadPlanV1 { index_sha256: [u8; 32], files: Vec<FinalFile> }

impl MixedFinalRereadPlanV1 {
    /// 📖️ Reopens all physical leaves immediately before changing the current pointer.
    pub(crate) async fn verify(&self, root: &Arc<TrustedCatalogGenerationRoot>, context: &OperationContext<'_>) -> Result<(), AuthorityError> {
        let index = root.read_regular(&TrustedCatalogRelativePathV1::parse(RELEASE_WITNESS_INDEX_PATH_V1)?, 4_194_304, context).await?;
        if sha256(&index, context).await? != self.index_sha256 { return Err(catalog("mixed witness index changed after verification")); }
        for file in &self.files { reread_file(root, &file.path, file.length, &file.sha, file.blake.as_deref(), context).await?; }
        Ok(())
    }
}

async fn reread_file(root: &Arc<TrustedCatalogGenerationRoot>, path: &str, length: u64, sha: &str, blake: Option<&str>, context: &OperationContext<'_>) -> Result<(), AuthorityError> {
    let bytes = root.read_regular(&TrustedCatalogRelativePathV1::parse(path)?, length, context).await?; verify_length(length, bytes.len())?;
    if let Some(blake) = blake { let (s, b) = dual_hash(&bytes, context).await?; verify_digest(sha, s, "final mixed file sha256")?; verify_digest(blake, b, "final mixed file blake3")?; } else { verify_digest(sha, sha256(&bytes, context).await?, "final mixed file sha256")?; }
    Ok(())
}

impl VerifiedMixedReleaseCandidateV1 {
    /// 🎯️ The exact physically checked grouped execution targets, with no representative member.
    pub(crate) fn factory_assets(&self) -> &[VerifiedExecutionTargetAssets] { &self.factory_assets }
    /// 🎯️ The exact physically checked singleton execution targets.
    pub(crate) fn singleton_assets(&self) -> &[VerifiedExecutionTargetAssets] { &self.singleton_assets }
    /// 🧾️ Captures every immutable leaf identity before the registration adapter consumes the candidate.
    pub(crate) fn final_reread_plan(&self) -> Result<MixedFinalRereadPlanV1, AuthorityError> {
        let mut files = Vec::new();
        let mut add = |path: &str, length: u64, sha: &str, blake: Option<&str>| files.push(FinalFile { path: path.to_owned(), length, sha: sha.to_owned(), blake: blake.map(str::to_owned) });
        for file in &self.witness_records { add(&file.path, file.byte_length, &file.sha256, None); }
        for stage in &self.packages {
            match stage {
                VerifiedMixedStagedPackageV1::Singleton(row) => {
                    let record = &row.record;
                    add(&record.component.path, record.component.byte_length, &record.component.sha256, Some(&record.component.blake3));
                    add(&record.descriptor.path, record.descriptor.byte_length, &record.descriptor.sha256, None);
                    if let Some(actor) = record.browser_actor.file() { add(&actor.path, actor.byte_length, &actor.sha256, None); }
                    add(&record.plugin_module.path, record.plugin_module.byte_length, &record.plugin_module.sha256, Some(&record.plugin_module.blake3));
                    for file in &row.module.bundle.files { add(&plugin_module_blob_path(&file.sha256), file.byte_length, &file.sha256, Some(&file.blake3)); }
                },
                VerifiedMixedStagedPackageV1::Group(row) => {
                    let group = row.assets.group(); let merged = group.descriptor(); add(&merged.path, merged.byte_length, &merged.sha256, None);
                    for factory in group.factories() {
                        let component = factory.component_file(); let descriptor = factory.descriptor_file();
                        add(&component.path, component.byte_length, &component.sha256, Some(&component.blake3)); add(&descriptor.path, descriptor.byte_length, &descriptor.sha256, None);
                        let actor = factory.browser_actor().file().ok_or_else(|| catalog("group factory actor disappeared"))?; add(&actor.path, actor.byte_length, &actor.sha256, None);
                    }
                    let module = row.package.plugin_module(); add(&module.path, module.byte_length, &module.sha256, Some(&module.blake3));
                    for file in &row.module.manifest().files { add(&plugin_module_blob_path(&file.sha256), file.byte_length, &file.sha256, Some(&file.blake3)); }
                },
            }
        }
        Ok(MixedFinalRereadPlanV1 { index_sha256: self.index_sha256, files })
    }
    /// 📤️ Transfers all verified staging data to the separate registration adapter.
    pub(crate) fn into_parts(self) -> (TrustedBundleProfileV1, Vec<VerifiedMixedStagedPackageV1>, Vec<VerifiedExecutionTargetAssets>, Vec<VerifiedExecutionTargetAssets>) { (self.profile, self.packages, self.singleton_assets, self.factory_assets) }
}

/// 🛂️ Authenticates a private mixed candidate and retains its exact selected physical assets.
/// The caller supplies generation, bundle hash and source cut from its trusted private publication authority.
/// Codec activation, provider registration and catalog publication remain separate mandatory steps.
pub(crate) async fn verify_private_mixed_release_candidate_v1(root: &Arc<TrustedCatalogGenerationRoot>, bundle_path: TrustedCatalogRelativePathV1, bundle_bytes: &[u8], bundle_sha256: &str, profile_id: &str, generation: &str, source_cut: &str, context: &OperationContext<'_>) -> Result<VerifiedMixedReleaseCandidateV1, AuthorityError> {
    context.checkpoint()?; if bundle_bytes.is_empty() || bundle_bytes.len() as u64 > TRUSTED_BUNDLE_MAX_BYTES { return Err(catalog("mixed bundle size")); }
    verify_digest(bundle_sha256, sha256(bundle_bytes, context).await?, "mixed bundle sha256")?;
    let raw: Value = serde_json::from_slice(bundle_bytes).map_err(catalog_error)?; let rows = raw.get("packages").and_then(Value::as_array).ok_or_else(|| catalog("mixed package rows"))?;
    if rows.is_empty() || rows.len() > 4096 { return Err(catalog("mixed package count")); }
    let mut paths = BTreeSet::from([bundle_path]); let index_path = TrustedCatalogRelativePathV1::parse(RELEASE_WITNESS_INDEX_PATH_V1)?; if !paths.insert(index_path.clone()) { return Err(catalog("mixed index path collision")); }
    let mut checked = Vec::<(CheckedTrustedBundleGroupedPackageV1, BoundReleaseWitnessV1)>::new();
    for row in rows.iter().filter(|row| row.get("group").is_some()) {
        context.checkpoint()?; let witness: TrustedBundleFileV1 = serde_json::from_value(row.get("releaseWitness").cloned().ok_or_else(|| catalog("mixed witness record"))?).map_err(catalog_error)?;
        let bound = read_bound_release_witness_file_v1(root, &witness, source_cut, &mut paths, context).await?;
        let module: TrustedBundlePluginModuleV1 = serde_json::from_value(row.get("pluginModule").cloned().ok_or_else(|| catalog("mixed module record"))?).map_err(catalog_error)?;
        if !bound.matches_module_record(&module) { return Err(catalog("witness module differs from selected package")); }
        let mut common = row.as_object().cloned().ok_or_else(|| catalog("mixed package object"))?;
        for key in ["groupOwnerSha256", "groupEvidenceSha256", "group", "pluginModule"] { common.remove(key); }
        let group = read_trusted_bundle_grouped_package_v1(row.clone(), bound.group(), &Value::Object(common), row.get("pluginModule").unwrap()).map_err(catalog)?;
        if group.creation_target() != bound.creation_target() { return Err(catalog("witness creation target differs from selected package")); }
        checked.push((group, bound));
    }
    let proofs = checked.iter().map(|(group, _)| group.clone()).collect::<Vec<_>>();
    let candidate = read_checked_mixed_bundle_candidate_v1(bundle_bytes, &proofs).map_err(catalog)?;
    verify_mixed_profile_generation_v1(&candidate, profile_id).map_err(catalog)?;
    let profile = candidate.profiles().iter().find(|profile| profile.id == profile_id).ok_or_else(|| catalog("mixed selected profile"))?.clone();
    if profile.generation_id != generation { return Err(catalog("mixed generation differs from private publication")); }
    let expected_index = profile.selected_closure.iter().filter_map(|identity| checked.iter().find(|(group, _)| group.plugin_id() == identity.plugin_id && group.package_id() == identity.package_id && group.version() == identity.version).map(|(group, _)| ExpectedReleaseWitnessIndexEntryV1 { plugin_id: group.plugin_id(), package_id: group.package_id(), release_witness: group.release_witness() })).collect::<Vec<_>>();
    let index_bytes = root.read_regular(&index_path, 4_194_304, context).await?; verify_release_witness_index_v1(&index_bytes, generation, source_cut, &expected_index).map_err(catalog)?; let index_sha256 = sha256(&index_bytes, context).await?;
    let witness_records = checked.iter().map(|(group, _)| group.release_witness().clone()).collect();
    let records = candidate.packages().iter().map(common).collect::<Result<Vec<_>, _>>()?; let mut cache = TrustedPluginModuleBlobCacheV1::new(Arc::clone(root));
    let mut packages = Vec::new(); let mut factory_assets = Vec::new(); let mut singleton_assets = Vec::new();
    let mut pending = profile.selected_closure.iter().map(|identity| (identity.plugin_id.as_str(), identity)).collect::<BTreeMap<_, _>>(); let mut completed = BTreeSet::new(); let mut order = Vec::new();
    while !pending.is_empty() {
        let ready = pending.iter().find(|(_, identity)| records.iter().find(|record| record.plugin == identity.plugin_id).is_some_and(|record| record.dependencies.iter().all(|dependency| completed.contains(&dependency.plugin_id)))).map(|(key, identity)| (*key, *identity)).ok_or_else(|| catalog("mixed selected dependency cycle"))?;
        pending.remove(ready.0); completed.insert(ready.0.to_owned()); order.push(ready.1);
    }
    for identity in order {
        context.checkpoint()?; let index = records.iter().position(|row| row.plugin == identity.plugin_id && row.package == identity.package_id && row.version == identity.version).ok_or_else(|| catalog("selected mixed package"))?; let record = &records[index]; let raw = &candidate.packages()[index];
        if let Some((package, witness)) = checked.iter().find(|(package, _)| package.plugin_id() == identity.plugin_id) {
            if package.creation_target().is_some_and(|creation| {
                profile.open_targets.iter().filter(|selected| selected.package == *identity && selected.target.role == TrustedBundleOpenRole::Editor && selected.target.app_id == creation.app_id && selected.target.artifact_kind == creation.artifact_kind && selected.target.artifact_schema == creation.artifact_schema).count() != 1
            }) { return Err(catalog("mixed profile did not select its authored creation target")); }
            let assets = stage_verified_factory_group_v1(root, witness.group().clone(), &mut paths, context).await?; validate_common(record, assets.descriptor(), &records)?;
            let module = verify_grouped_plugin_module_v1(root, package, witness.group(), witness.module_expected(), &mut paths, &mut cache, context).await?;
            for selection in profile.open_targets.iter().filter(|selected| selected.package == *identity) { factory_assets.push(assets.execution_target(&selection.target)?); }
            packages.push(VerifiedMixedStagedPackageV1::Group(GroupStage { package: package.clone(), assets, module }));
        } else {
            let row: TrustedBundlePackageV1 = serde_json::from_value(raw.clone()).map_err(catalog_error)?;
            let path = TrustedCatalogRelativePathV1::parse(&row.component.path)?; if !paths.insert(path.clone()) { return Err(catalog("mixed component path collision")); }
            let bytes = root.read_regular(&path, TRUSTED_COMPONENT_MAX_BYTES, context).await?; verify_length(row.component.byte_length, bytes.len())?; let (sha, blake) = dual_hash(&bytes, context).await?; verify_digest(&row.component.sha256, sha, "mixed component sha256")?; verify_digest(&row.component.blake3, blake, "mixed component blake3")?;
            let component = TrustedCatalogAsset::retained(TrustedRetainedFile::new(Arc::clone(root), path, row.component.byte_length, sha, Some(blake)));
            let path = TrustedCatalogRelativePathV1::parse(&row.descriptor.path)?; if !paths.insert(path.clone()) { return Err(catalog("mixed descriptor path collision")); }
            let bytes = root.read_regular(&path, TRUSTED_DESCRIPTOR_MAX_BYTES, context).await?; verify_length(row.descriptor.byte_length, bytes.len())?; verify_digest(&row.descriptor.sha256, sha256(&bytes, context).await?, "mixed descriptor sha256")?;
            let mut descriptor = decode_package_descriptor(&bytes)?; validate_common(record, &descriptor, &records)?; descriptor.manifest = descriptor.manifest.resolved();
            row.receipt.binds(directory::os_component_receipt::ComponentProfileV1::Release, &row.plugin_id, &row.package_id, &row.component.sha256, &row.descriptor.sha256).map_err(catalog_error)?; if row.receipt.wasm_bytes != row.component.byte_length { return Err(catalog("mixed singleton receipt length")); }
            row.browser_actor.validate(DocumentBrowserActorSourceV1 { component_sha256: &row.component.sha256, descriptor_byte_sha256: &row.descriptor.sha256 }, package_actor_renderer(&row))?;
            let actor = if let Some(file) = row.browser_actor.file() { let path = TrustedCatalogRelativePathV1::parse(&file.path)?; if !paths.insert(path.clone()) { return Err(catalog("mixed actor path collision")); } let bytes = root.read_regular(&path, file.byte_length, context).await?; verify_length(file.byte_length, bytes.len())?; let digest = sha256(&bytes, context).await?; verify_digest(&file.sha256, digest, "mixed actor sha256")?; Some(TrustedCatalogAsset::retained(TrustedRetainedFile::new(Arc::clone(root), path, file.byte_length, digest, None))) } else { None };
            let module = verify_plugin_module(root, &row, &row.component.sha256, &row.descriptor.sha256, &mut paths, &mut cache, context).await?;
            let descriptor_bytes: Arc<[u8]> = bytes.into();
            for selected in profile.open_targets.iter().filter(|selected| selected.package == *identity) {
                let target = &selected.target; let parent_dialect = validate_descriptor_open_target(&descriptor, target)?;
                let actor_asset = actor.clone().ok_or_else(|| catalog("mixed singleton target lacks its closed actor"))?;
                let selection = VerifiedDocumentOpenSelectionV1 {
                    parent_dialect,
                    package: DocumentOpenPackageV1 { plugin_id: row.plugin_id.clone(), package_id: row.package_id.clone(), version: row.version.clone(), component_sha256: row.component.sha256.clone(), component_blake3: row.component.blake3.clone(), descriptor_byte_sha256: row.descriptor.sha256.clone(), execution_protocol: DocumentExecutionProtocolV1 { app_channel_version: descriptor.execution_protocol.app_channel_version }, component_receipt: row.receipt.clone(), factory_group: None },
                    artifact: DocumentOpenArtifactV1 { kind: target.artifact_kind.clone(), schema: target.artifact_schema.clone(), pack_schema_hash: target.pack_schema_hash.clone() },
                    surface: DocumentOpenSurfaceV1 { surface_id: target.surface_id.clone(), app_id: target.app_id.clone(), window_kind_id: target.window_kind_id.clone(), role: match target.role { TrustedBundleOpenRole::Viewer => DocumentOpenSurfaceRoleV1::Viewer, TrustedBundleOpenRole::Editor => DocumentOpenSurfaceRoleV1::Editor }, renderer_target: DocumentOpenRendererTargetV1::Wasm },
                    grant: DocumentOpenGrantV1 { read: target.grant.read, write: target.grant.write, observe: target.grant.observe }, browser_actor: row.browser_actor.identity(),
                };
                singleton_assets.push(VerifiedExecutionTargetAssets { selection, component: component.clone(), descriptor: Arc::clone(&descriptor_bytes), browser_actor: Some(actor_asset) });
            }
            packages.push(VerifiedMixedStagedPackageV1::Singleton(SingletonStage { record: row, component, descriptor: descriptor_bytes, semantic: descriptor, actor, module }));
        }
    }
    if singleton_assets.len() + factory_assets.len() != profile.open_targets.len() { return Err(catalog("mixed selected targets differ from the profile")); }
    Ok(VerifiedMixedReleaseCandidateV1 { profile, packages, factory_assets, singleton_assets, witness_records, index_sha256 })
}
