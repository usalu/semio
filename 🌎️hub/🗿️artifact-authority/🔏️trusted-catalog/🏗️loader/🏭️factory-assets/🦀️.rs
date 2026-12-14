//! 🏭️ Physical custody and open-target projection for a checked group of runtime factories.

use super::*;
use directory::os_directory::schema::DocumentOpenFactorySelectionV1;
use semio_hub_trusted_catalog_contract::schema::group_transport::{
    owner::durable::trusted_release_group_durable_owner_digest_v1, CheckedTrustedReleaseGroupTransportV1, TrustedReleaseTransportFactoryV1,
};

struct VerifiedFactoryMemberAssetsV1 {
    component: TrustedCatalogAsset,
    descriptor: Arc<[u8]>,
    actor: DocumentOpenBrowserActorV1,
    actor_asset: TrustedCatalogAsset,
}

pub(crate) struct VerifiedFactoryGroupAssetsV1 {
    group: CheckedTrustedReleaseGroupTransportV1,
    descriptor: PackageDescriptor,
    descriptor_bytes: Arc<[u8]>,
    owner_sha256: String,
    members: BTreeMap<String, VerifiedFactoryMemberAssetsV1>,
}

fn shared_descriptor_v1(descriptor: &PackageDescriptor) -> PackageDescriptor {
    let mut shared = descriptor.clone();
    shared.manifest.apps.clear();
    shared.manifest.capabilities.retain(|capability| capability.scope != semio_framework::Scope::App);
    shared.components.clear();
    shared.contributions.file_types.clear();
    shared.contributions.panels.clear();
    shared
}

fn merge_factory_descriptor_v1(aggregate: &mut PackageDescriptor, shared: &PackageDescriptor, member: &PackageDescriptor, component: &str, apps: &[String]) -> Result<(), AuthorityError> {
    if shared_descriptor_v1(member) != *shared
        || !member.manifest.apps.iter().map(|app| app.id.as_str()).eq(apps.iter().map(String::as_str))
        || !matches!(member.components.as_slice(), [declared] if declared.id == component && declared.apps.as_slice() == apps)
    {
        return Err(catalog("factory descriptor differs from the declared shared semantics or app roster"));
    }
    if aggregate.components.is_empty() {
        aggregate.manifest.capabilities = member.manifest.capabilities.clone();
    } else {
        for capability in &member.manifest.capabilities {
            if capability.scope == semio_framework::Scope::App && !aggregate.manifest.capabilities.contains(capability) {
                aggregate.manifest.capabilities.push(capability.clone());
            }
        }
    }
    aggregate.manifest.apps.extend(member.manifest.apps.iter().cloned());
    aggregate.components.extend(member.components.iter().cloned());
    aggregate.contributions.panels.extend(member.contributions.panels.iter().cloned());
    for row in &member.contributions.file_types {
        if !aggregate.contributions.file_types.contains(row) {
            aggregate.contributions.file_types.push(row.clone());
        }
    }
    Ok(())
}

fn admit_factory_path_v1(value: &str, paths: &mut BTreeSet<TrustedCatalogRelativePathV1>) -> Result<TrustedCatalogRelativePathV1, AuthorityError> {
    let path = TrustedCatalogRelativePathV1::parse(value)?;
    if !paths.insert(path.clone()) {
        return Err(catalog("factory asset path is already used by the selected closure"));
    }
    Ok(path)
}

async fn read_factory_descriptor_v1(root: &Arc<TrustedCatalogGenerationRoot>, file: &TrustedBundleFileV1, paths: &mut BTreeSet<TrustedCatalogRelativePathV1>, context: &OperationContext<'_>) -> Result<(Vec<u8>, PackageDescriptor), AuthorityError> {
    let path = admit_factory_path_v1(&file.path, paths)?;
    let bytes = root.read_regular(&path, TRUSTED_DESCRIPTOR_MAX_BYTES, context).await?;
    verify_length(file.byte_length, bytes.len())?;
    verify_digest(&file.sha256, sha256(&bytes, context).await?, "factory descriptor sha256")?;
    let descriptor = decode_package_descriptor(&bytes)?;
    Ok((bytes, descriptor))
}

async fn retain_factory_member_v1(root: &Arc<TrustedCatalogGenerationRoot>, member: &TrustedReleaseTransportFactoryV1, descriptor: Vec<u8>, paths: &mut BTreeSet<TrustedCatalogRelativePathV1>, context: &OperationContext<'_>) -> Result<VerifiedFactoryMemberAssetsV1, AuthorityError> {
    let raw = member.component_file();
    let component_path = admit_factory_path_v1(&raw.path, paths)?;
    let bytes = root.read_regular(&component_path, TRUSTED_COMPONENT_MAX_BYTES, context).await?;
    verify_length(raw.byte_length, bytes.len())?;
    let (component_sha256, component_blake3) = dual_hash(&bytes, context).await?;
    drop(bytes);
    verify_digest(&raw.sha256, component_sha256, "factory component sha256")?;
    verify_digest(&raw.blake3, component_blake3, "factory component blake3")?;
    let component = TrustedCatalogAsset::retained(TrustedRetainedFile::new(Arc::clone(root), component_path, raw.byte_length, component_sha256, Some(component_blake3)));
    let browser_actor = member.browser_actor();
    browser_actor.validate(DocumentBrowserActorSourceV1 { component_sha256: &raw.sha256, descriptor_byte_sha256: &member.descriptor_file().sha256 }, "wasm")?;
    let actor_file = browser_actor.file().ok_or_else(|| catalog("actual closed factory actor required"))?;
    let actor_path = admit_factory_path_v1(&actor_file.path, paths)?;
    let bytes = root.read_regular(&actor_path, actor_file.byte_length, context).await?;
    verify_length(actor_file.byte_length, bytes.len())?;
    let actor_sha256 = sha256(&bytes, context).await?;
    verify_digest(&actor_file.sha256, actor_sha256, "factory browser actor sha256")?;
    let actor_asset = TrustedCatalogAsset::retained(TrustedRetainedFile::new(Arc::clone(root), actor_path, actor_file.byte_length, actor_sha256, None));
    Ok(VerifiedFactoryMemberAssetsV1 { component, descriptor: Arc::from(descriptor), actor: browser_actor.identity(), actor_asset })
}

/// 📦️ Retains every grouped asset and independently recomputes the merged descriptor semantics.
pub(crate) async fn stage_verified_factory_group_v1(root: &Arc<TrustedCatalogGenerationRoot>, group: CheckedTrustedReleaseGroupTransportV1, paths: &mut BTreeSet<TrustedCatalogRelativePathV1>, context: &OperationContext<'_>) -> Result<VerifiedFactoryGroupAssetsV1, AuthorityError> {
    let (descriptor_bytes, mut descriptor) = read_factory_descriptor_v1(root, group.descriptor(), paths, context).await?;
    if descriptor.manifest.plugin_id != group.plugin_id() || descriptor.package_id != group.package_id() {
        return Err(catalog("merged factory descriptor has a foreign package identity"));
    }
    let shared = shared_descriptor_v1(&descriptor);
    let mut aggregate = shared.clone();
    aggregate.manifest.capabilities.clear();
    let mut members = BTreeMap::new();
    for member in group.factories() {
        context.checkpoint()?;
        let (bytes, semantic) = read_factory_descriptor_v1(root, member.descriptor_file(), paths, context).await?;
        merge_factory_descriptor_v1(&mut aggregate, &shared, &semantic, member.component(), member.apps())?;
        let retained = retain_factory_member_v1(root, member, bytes, paths, context).await?;
        if members.insert(member.component().to_owned(), retained).is_some() {
            return Err(catalog("duplicate retained factory"));
        }
    }
    if aggregate != descriptor {
        return Err(catalog("factory descriptors do not reconstruct the merged release descriptor"));
    }
    descriptor.manifest = descriptor.manifest.resolved();
    let owner_sha256 = trusted_release_group_durable_owner_digest_v1(&group).map_err(catalog)?;
    Ok(VerifiedFactoryGroupAssetsV1 { group, descriptor, descriptor_bytes: Arc::from(descriptor_bytes), owner_sha256, members })
}

impl VerifiedFactoryGroupAssetsV1 {
    /// 📜️ The independently reconstructed merged descriptor.
    pub(crate) fn descriptor(&self) -> &PackageDescriptor { &self.descriptor }

    /// 🧾️ The merged descriptor's retained canonical bytes.
    pub(crate) fn descriptor_bytes(&self) -> &[u8] { &self.descriptor_bytes }

    /// 🧱️ The exact checked source and component roster.
    pub(crate) fn group(&self) -> &CheckedTrustedReleaseGroupTransportV1 { &self.group }

    /// 🗜️ The declared codec owner's actual component and member descriptor.
    pub(crate) fn codec_assets(&self) -> Result<(&TrustedReleaseTransportFactoryV1, &TrustedCatalogAsset, &Arc<[u8]>), AuthorityError> {
        let member = self.group.codec_owner(); let assets = self.members.get(member.component()).ok_or_else(|| catalog("declared codec factory assets are absent"))?;
        Ok((member, &assets.component, &assets.descriptor))
    }

    /// 🎯️ Projects one verified catalog target to its own retained factory, using the merged descriptor for selection.
    pub(crate) fn execution_target(&self, target: &TrustedBundleOpenTargetV1) -> Result<VerifiedExecutionTargetAssets, AuthorityError> {
        if !matches!(target.renderer_target, TrustedBundleRendererTarget::Wasm) { return Err(catalog("factory target must use its verified closed wasm actor")); }
        let parent_dialect = validate_descriptor_open_target(&self.descriptor, target)?;
        let member = self.group.factory_for_app(&target.app_id).ok_or_else(|| catalog("selected app has no verified factory"))?;
        let assets = self.members.get(member.component()).ok_or_else(|| catalog("selected factory assets are absent"))?;
        let raw = member.component_file();
        let package = DocumentOpenPackageV1 {
            plugin_id: self.group.plugin_id().to_owned(),
            package_id: self.group.package_id().to_owned(),
            version: self.descriptor.manifest.version.clone(),
            component_sha256: raw.sha256.clone(),
            component_blake3: raw.blake3.clone(),
            descriptor_byte_sha256: member.descriptor_file().sha256.clone(),
            execution_protocol: DocumentExecutionProtocolV1 { app_channel_version: self.descriptor.execution_protocol.app_channel_version },
            component_receipt: member.receipt().clone(),
            factory_group: Some(DocumentOpenFactorySelectionV1 {
                owner_sha256: self.owner_sha256.clone(),
                merged_descriptor_sha256: self.group.descriptor().sha256.clone(),
                component_id: member.component().to_owned(),
                app_id: target.app_id.clone(),
            }),
        };
        let role = match target.role {
            TrustedBundleOpenRole::Viewer => DocumentOpenSurfaceRoleV1::Viewer,
            TrustedBundleOpenRole::Editor => DocumentOpenSurfaceRoleV1::Editor,
        };
        let selection = VerifiedDocumentOpenSelectionV1 {
            package,
            parent_dialect,
            artifact: DocumentOpenArtifactV1 { kind: target.artifact_kind.clone(), schema: target.artifact_schema.clone(), pack_schema_hash: target.pack_schema_hash.clone() },
            surface: DocumentOpenSurfaceV1 { surface_id: target.surface_id.clone(), app_id: target.app_id.clone(), window_kind_id: target.window_kind_id.clone(), role, renderer_target: DocumentOpenRendererTargetV1::Wasm },
            grant: DocumentOpenGrantV1 { read: target.grant.read, write: target.grant.write, observe: target.grant.observe },
            browser_actor: assets.actor.clone(),
        };
        Ok(VerifiedExecutionTargetAssets { selection, component: assets.component.clone(), descriptor: Arc::clone(&assets.descriptor), browser_actor: Some(assets.actor_asset.clone()) })
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_pdf_factory_descriptors_reconstruct_the_canonical_package() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../🧩️compositions/🗄️stdio/🧩️extensions/📘️pdf/🧩️component/🛂️.descriptor.semio");
        let bytes = std::fs::read(path).expect("canonical PDF descriptor");
        let descriptor = decode_package_descriptor(&bytes).expect("PDF descriptor");
        let shared = shared_descriptor_v1(&descriptor);
        let mut aggregate = shared.clone();
        aggregate.manifest.capabilities.clear();
        assert_eq!(descriptor.components.len(), 3);
        for (index, declaration) in descriptor.components.iter().enumerate() {
            let mut member = descriptor.clone();
            member.manifest.apps.retain(|app| declaration.apps.contains(&app.id));
            member.components = vec![declaration.clone()];
            if index == 0 {
                member.manifest.capabilities.pop();
                assert_ne!(member.manifest.capabilities, descriptor.manifest.capabilities);
            }
            if index != 0 {
                member.contributions.file_types.clear();
                member.contributions.panels.clear();
            }
            merge_factory_descriptor_v1(&mut aggregate, &shared, &member, &declaration.id, &declaration.apps).expect("exact PDF factory");
            assert!(merge_factory_descriptor_v1(&mut shared.clone(), &shared, &member, "foreign-factory", &declaration.apps).is_err());
            let mut foreign_scope = member.clone();
            foreign_scope.manifest.capabilities[0].scope = semio_framework::Scope::Global;
            assert!(merge_factory_descriptor_v1(&mut shared.clone(), &shared, &foreign_scope, &declaration.id, &declaration.apps).is_err());
            member.manifest.version.push_str("-foreign");
            assert!(merge_factory_descriptor_v1(&mut shared.clone(), &shared, &member, &declaration.id, &declaration.apps).is_err());
        }
        assert_eq!(aggregate, descriptor);
    }
}
