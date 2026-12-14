//! 👥️ Physical grouped plugin-module custody under a retained generation root.

use super::*;
use semio_hub_trusted_catalog_contract::plugin_module::grouped::{decode_grouped_plugin_module_v1, GroupedModuleExpectedV1, GroupedPluginModuleV1};
use semio_hub_trusted_catalog_contract::schema::{group_package::CheckedTrustedBundleGroupedPackageV1, group_transport::CheckedTrustedReleaseGroupTransportV1, release_witness::{decode_bound_release_witness_v1, BoundReleaseWitnessV1}, TrustedBundleFileV1};

/// 🗂️ Hash-verified manifest and reloadable, reverified content-addressed module files.
pub struct VerifiedGroupedPluginModuleV1 { manifest_bytes: Arc<[u8]>, manifest: GroupedPluginModuleV1, files: BTreeMap<String, TrustedCatalogAsset> }

/// 📜️ Reads the package-bound private witness through the owned no-link generation root.
/// Publisher and selected-generation authorization must be checked independently by the caller.
pub async fn read_bound_release_witness_file_v1(root: &Arc<TrustedCatalogGenerationRoot>, record: &TrustedBundleFileV1, source_cut: &str, resolved_paths: &mut BTreeSet<TrustedCatalogRelativePathV1>, context: &OperationContext<'_>) -> Result<BoundReleaseWitnessV1, AuthorityError> {
    let path = TrustedCatalogRelativePathV1::parse(&record.path)?;
    if !resolved_paths.insert(path.clone()) { return Err(catalog("release witness path is already used")); }
    let bytes = root.read_regular(&path, 4_194_304, context).await?; verify_length(record.byte_length, bytes.len())?;
    let hash = sha256(&bytes, context).await?; verify_digest(&record.sha256, hash, "release witness sha256")?;
    decode_bound_release_witness_v1(&bytes, record, source_cut).map_err(catalog)
}

impl VerifiedGroupedPluginModuleV1 {
    /// 📜️ The exact manifest bytes checked at the retained root.
    pub fn manifest_bytes(&self) -> &[u8] { &self.manifest_bytes }
    /// 🧩️ The manifest whose semantic claims were checked.
    pub fn manifest(&self) -> &GroupedPluginModuleV1 { &self.manifest }
    /// 📦️ The reverified retained assets keyed by logical module path.
    pub fn files(&self) -> &BTreeMap<String, TrustedCatalogAsset> { &self.files }
}

/// 🛂️ Verifies the exact manifest and every module blob under an already-owned generation root.
/// `expected` must come from separately verified same-cut model and browser materialization receipts;
/// this function does not issue source, model, publication or catalog authorization.
pub async fn verify_grouped_plugin_module_v1(
    root: &Arc<TrustedCatalogGenerationRoot>,
    package: &CheckedTrustedBundleGroupedPackageV1,
    group: &CheckedTrustedReleaseGroupTransportV1,
    expected: GroupedModuleExpectedV1<'_>,
    resolved_paths: &mut BTreeSet<TrustedCatalogRelativePathV1>,
    cache: &mut TrustedPluginModuleBlobCacheV1,
    context: &OperationContext<'_>,
) -> Result<VerifiedGroupedPluginModuleV1, AuthorityError> {
    if !Arc::ptr_eq(root, &cache.root) { return Err(catalog("grouped module cache belongs to another generation root")); }
    let record = package.plugin_module(); let manifest_path = TrustedCatalogRelativePathV1::parse(&record.path)?;
    if !resolved_paths.insert(manifest_path.clone()) { return Err(catalog("grouped plugin module manifest path is already used")); }
    let manifest_bytes = root.read_regular(&manifest_path, TRUSTED_PLUGIN_MODULE_BUNDLE_MAX_BYTES, context).await?;
    verify_length(record.byte_length, manifest_bytes.len())?; let (sha, blake) = dual_hash(&manifest_bytes, context).await?;
    verify_digest(&record.sha256, sha, "grouped module sha256")?; verify_digest(&record.blake3, blake, "grouped module blake3")?;
    let manifest = decode_grouped_plugin_module_v1(&manifest_bytes, package, group, expected)?;
    let mut files = BTreeMap::new();
    for file in &manifest.files {
        context.checkpoint()?;
        let asset = cache.verify(root, &file.sha256, &file.blake3, file.byte_length, resolved_paths, context).await?;
        files.insert(file.path.clone(), asset);
    }
    context.checkpoint()?;
    Ok(VerifiedGroupedPluginModuleV1 { manifest_bytes: manifest_bytes.into(), manifest, files })
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
