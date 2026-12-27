//! 🧩️ Registers physically verified singleton and factory-backed release packages.
use super::{mixed_candidate::{GroupStage, SingletonStage, VerifiedMixedReleaseCandidateV1, VerifiedMixedStagedPackageV1}, *};
use semio_hub_trusted_catalog_contract::schema::{TrustedBundleCodecV1, TrustedBundleIdentityV1};

enum RetainedPackage {
    Singleton(VerifiedTrustedPackage),
    Group(VerifiedGroupedModuleEntryV1),
}

struct RegistrationPackage {
    descriptor: Arc<PackageDescriptor>,
    native_codecs: Vec<TrustedBundleCodecV1>,
    dependencies: Vec<TrustedBundleIdentityV1>,
    codec_package: DocumentOpenPackageV1,
    durable_sha256: String,
    component: TrustedCatalogAsset,
    retained: RetainedPackage,
}

impl RegistrationPackage {
    fn provider_package(&self) -> NativeCodecProviderPackageV1<'_> {
        NativeCodecProviderPackageV1 { plugin_id: &self.codec_package.plugin_id, package_id: &self.codec_package.package_id, version: &self.codec_package.version }
    }

    fn identity(&self, artifact: &DocumentOpenArtifactV1) -> TrustedArtifactIdentity {
        TrustedArtifactIdentity { plugin_id: self.codec_package.plugin_id.clone(), package_id: self.codec_package.package_id.clone(), version: self.codec_package.version.clone(), package_hash: self.durable_sha256.clone(), artifact_kind: artifact.kind.clone(), artifact_schema: artifact.schema.clone(), pack_schema_hash: artifact.pack_schema_hash.clone() }
    }

    fn owns(&self, target: &VerifiedDocumentOpenSelectionV1) -> bool {
        target.package.plugin_id == self.codec_package.plugin_id && target.package.package_id == self.codec_package.package_id && target.package.version == self.codec_package.version
    }

    fn dependency_codec_owner(&self, artifact: &DocumentOpenArtifactV1) -> Result<Option<&TrustedBundleIdentityV1>, AuthorityError> {
        if self.native_codecs.iter().any(|row| row.artifact_kind == artifact.kind && row.artifact_schema == artifact.schema && row.pack_schema_hash == artifact.pack_schema_hash) {
            return Ok(None);
        }
        let kind = self.descriptor.manifest.hosted_artifact_kinds.iter().find(|row| row.id == artifact.kind && row.schema == artifact.schema).ok_or_else(|| catalog("mixed open target has no declared codec owner"))?;
        self.dependencies.iter().find(|row| row.plugin_id == kind.owner).map(Some).ok_or_else(|| catalog("mixed open target codec owner is absent from its dependencies"))
    }
}

impl TryFrom<VerifiedMixedStagedPackageV1> for RegistrationPackage {
    type Error = AuthorityError;

    fn try_from(stage: VerifiedMixedStagedPackageV1) -> Result<Self, AuthorityError> {
        match stage {
            VerifiedMixedStagedPackageV1::Singleton(SingletonStage { record, component, descriptor, semantic, actor, module }) => {
                let semantic = Arc::new(semantic);
                let component_sha256 = decode_digest(&record.component.sha256, "singleton component sha256")?;
                let component_blake3 = decode_digest(&record.component.blake3, "singleton component blake3")?;
                let descriptor_sha256 = decode_digest(&record.descriptor.sha256, "singleton descriptor sha256")?;
                let codec_package = DocumentOpenPackageV1 {
                    factory_group: None,
                    plugin_id: record.plugin_id.clone(), package_id: record.package_id.clone(), version: record.version.clone(),
                    component_sha256: record.component.sha256.clone(), component_blake3: record.component.blake3.clone(), descriptor_byte_sha256: record.descriptor.sha256.clone(),
                    execution_protocol: DocumentExecutionProtocolV1 { app_channel_version: semantic.execution_protocol.app_channel_version },
                    component_receipt: record.receipt.clone(),
                };
                let package = VerifiedTrustedPackage {
                    plugin_id: record.plugin_id,
                    package: PackageRef { package: PackageId(record.package_id), hash: PackageHash(component_blake3) },
                    version: record.version,
                    dependencies: record.dependencies.iter().map(|dependency| dependency.plugin_id.clone()).collect(),
                    plugin_module: module, component_sha256, descriptor_sha256, component: component.clone(),
                    descriptor_bytes: descriptor, receipt: record.receipt, browser_actor: record.browser_actor.identity(),
                    browser_actor_asset: actor, descriptor: Arc::clone(&semantic),
                };
                Ok(Self { descriptor: semantic, native_codecs: record.native_codecs, dependencies: record.dependencies, codec_package, durable_sha256: record.component.sha256, component, retained: RetainedPackage::Singleton(package) })
            }
            VerifiedMixedStagedPackageV1::Group(GroupStage { package, assets, module }) => {
                let descriptor = Arc::new(assets.descriptor().clone());
                let (member, component, _) = assets.codec_assets()?;
                let codec_package = DocumentOpenPackageV1 {
                    factory_group: None,
                    plugin_id: package.plugin_id().to_owned(), package_id: package.package_id().to_owned(), version: package.version().to_owned(),
                    component_sha256: member.component_file().sha256.clone(), component_blake3: member.component_file().blake3.clone(), descriptor_byte_sha256: member.descriptor_file().sha256.clone(),
                    execution_protocol: DocumentExecutionProtocolV1 { app_channel_version: descriptor.execution_protocol.app_channel_version },
                    component_receipt: member.receipt().clone(),
                };
                let native_codecs = package.native_codecs().to_vec();
                let dependencies = package.dependencies().to_vec();
                let durable_sha256 = package.group_owner_sha256().to_owned();
                let component = component.clone();
                let retained = VerifiedGroupedModuleEntryV1::new(package, assets.group().clone(), module, Arc::clone(&descriptor), assets.descriptor_bytes())?;
                Ok(Self { descriptor, native_codecs, dependencies, codec_package, durable_sha256, component, retained: RetainedPackage::Group(retained) })
            }
        }
    }
}

fn register_codec(
    codecs: &mut Vec<VerifiedNativeArtifactCodec>,
    identity: TrustedArtifactIdentity,
    codec: Option<ArtifactCodec>,
    guest: &Arc<GuestArtifactComponent>,
    owner_declaration: ArtifactCatalogBinding,
) -> Result<(), AuthorityError> {
    if codecs.len() >= TRUSTED_CATALOG_MAX_CODECS {
        return Err(AuthorityError::ResourceLimit("trusted codec count"));
    }
    if codecs.iter().any(|entry| entry.identity == identity) {
        return Err(catalog("duplicate exact mixed artifact identity"));
    }
    let binding = GuestArtifactCodecBinding { component: Arc::clone(guest), artifact_schema: identity.artifact_schema.clone() };
    codecs.push(VerifiedNativeArtifactCodec { identity, codec, guest: binding, owner_declaration });
    Ok(())
}

type HostedCodec = (TrustedArtifactIdentity, Option<ArtifactCodec>, ArtifactCatalogBinding);

/// 🔌️ Creates a registry plan from physically verified stages without committing it.
pub(super) async fn activate_verified_mixed_release_v1(
    candidate: VerifiedMixedReleaseCandidateV1,
    providers: &dyn NativeCodecProviderSourceV1,
    verifications: &GuestCodecVerificationCacheV1,
    progress: &Arc<TrustedCatalogLoadProgressCellV1>,
    context: &OperationContext<'_>,
) -> Result<(VerifiedTrustedCatalog, ArtifactAssemblyRegistryPlan), AuthorityError> {
    let (profile, stages, singleton_assets, factory_assets) = candidate.into_parts();
    let packages = stages.into_iter().map(RegistrationPackage::try_from).collect::<Result<Vec<_>, _>>()?;
    let mut open_targets = singleton_assets.into_iter().map(|row| row.selection).chain(factory_assets.iter().map(|row| row.selection.clone())).collect::<Vec<_>>();
    sort_open_targets(&mut open_targets);
    if open_targets.len() != profile.open_targets.len() || open_targets.is_empty() || open_targets.windows(2).any(|pair| document_open_target_sort_key(&pair[0]) == document_open_target_sort_key(&pair[1])) {
        return Err(catalog("mixed generation does not have the uniquely selected open targets"));
    }
    let requirements = packages.iter().flat_map(|package| package.native_codecs.iter().map(move |row| NativeCodecProviderRequirementV1 { package: package.provider_package(), artifact_kind: &row.artifact_kind, artifact_schema: &row.artifact_schema, pack_schema_hash: &row.pack_schema_hash })).collect::<Vec<_>>();
    providers.preflight_selection(&requirements)?;
    drop(requirements);

    let residency = GuestResidencyLedgerV1::new(TRUSTED_CATALOG_GUEST_RESIDENCY);
    let guest_runtime = Arc::new(semio_plugin_host::GuestRuntimes::Owned(semio_plugin_interpreter_runtime::OwnedRuntime::new(semio_framework_job::default_now_us)));
    let verifications = Arc::new(verifications.clone());
    let mut guests = Vec::with_capacity(packages.len());
    let mut singletons = Vec::new();
    let mut grouped_modules = Vec::new();
    let mut codecs: Vec<VerifiedNativeArtifactCodec> = Vec::new();
    let mut registration = ArtifactAssemblyRegistryPlan::default();
    let total_units = u64::try_from(packages.len()).map_err(catalog_error)?;
    progress.select(packages.iter().map(|package| TrustedCatalogPackageProgressV1 {
        plugin_id: package.codec_package.plugin_id.clone(), component_bytes: package.component.byte_length(), phase: TrustedCatalogPackagePhaseV1::Staged, rows: package.native_codecs.len() as u64, rows_pinned: 0, rows_verified: 0,
    }).collect());

    for (position, package) in packages.into_iter().enumerate() {
        context.checkpoint()?;
        progress.component_read(position);
        let bindings = providers.preview(package.provider_package(), &package.descriptor, context)?;
        let mut bound = validate_native_bindings(&bindings)?;
        let mut owned = Vec::with_capacity(package.native_codecs.len());
        let mut pins = BTreeSet::new();
        for row in &package.native_codecs {
            let artifact = DocumentOpenArtifactV1 { kind: row.artifact_kind.clone(), schema: row.artifact_schema.clone(), pack_schema_hash: row.pack_schema_hash.clone() };
            let key = CodecKey::from_parts(&package.codec_package.plugin_id, &package.codec_package.package_id, &artifact.kind, &artifact.schema);
            let binding = bound.remove(&key);
            let hash = decode_digest(&artifact.pack_schema_hash, "mixed native codec hash")?;
            if hash == [0; 32] || binding.is_some_and(|binding| binding.codec.pack_schema_hash != hash || binding.codec.schema != artifact.schema) {
                return Err(catalog("mixed native codec hash differs from its closed declaration"));
            }
            if binding.is_none() { pins.insert((artifact.schema.clone(), hash)); }
            owned.push((artifact, binding));
        }
        if !bound.is_empty() { return Err(catalog("mixed provider returned a codec outside its package declaration")); }

        let choices = open_targets.iter().filter(|row| package.owns(row)).collect::<Vec<_>>();
        let mut hosted: Vec<HostedCodec> = Vec::new();
        for selection in &choices {
            let Some(owner) = package.dependency_codec_owner(&selection.artifact)? else { continue };
            let identity = package.identity(&selection.artifact);
            if hosted.iter().any(|(registered, _, _)| *registered == identity) { continue; }
            let codec = codecs.iter().find(|row| row.identity.plugin_id == owner.plugin_id && row.identity.package_id == owner.package_id && row.identity.version == owner.version && row.identity.artifact_kind == selection.artifact.kind && row.identity.artifact_schema == selection.artifact.schema && row.identity.pack_schema_hash == selection.artifact.pack_schema_hash).ok_or_else(|| catalog("mixed open target codec owner was not verified before its host"))?;
            if codec.codec.is_none() {
                pins.insert((selection.artifact.schema.clone(), decode_digest(&selection.artifact.pack_schema_hash, "mixed hosted codec hash")?));
            }
            hosted.push((identity, codec.codec.clone(), codec.owner_declaration.clone()));
        }
        let component_sha256 = decode_digest(&package.codec_package.component_sha256, "mixed codec component sha256")?;
        let component_blake3 = decode_digest(&package.codec_package.component_blake3, "mixed codec component blake3")?;
        let mut pending = Vec::new();
        for (schema, hash) in pins {
            context.checkpoint()?;
            if verifications.recall(&component_sha256, &schema).await != Some(hash) { pending.push((schema, hash)); }
        }
        progress.package(position, |state| {
            state.rows = (owned.len() + hosted.len()) as u64;
            state.rows_pinned = state.rows.saturating_sub(pending.len() as u64);
            if pending.is_empty() { state.phase = TrustedCatalogPackagePhaseV1::Ready; }
        });
        let guest = Arc::new(GuestArtifactComponent {
            runtime: Arc::clone(&guest_runtime),
            package: PackageRef { package: PackageId(package.codec_package.package_id.clone()), hash: PackageHash(component_blake3) },
            component: package.component.clone(), compiled: residency.register(package.component.byte_length()),
            position, component_sha256, rows: pending, verified: tokio::sync::OnceCell::new(),
            verifications: Arc::clone(&verifications), progress: Arc::clone(progress),
        });
        for (artifact, binding) in owned {
            let identity = package.identity(&artifact);
            let owner_declaration = ArtifactCatalogBinding {
                contributor: package.codec_package.clone(), owner: package.codec_package.clone(), artifact, target: None,
                capability: binding.map_or(ArtifactCatalogCapability::UnlinkedGuest, |binding| ArtifactCatalogCapability::linked(&binding.codec, binding.factory_id.clone())),
            };
            let codec = binding.map(|binding| binding.codec.clone());
            if let Some(codec) = &codec { registration.document_codecs.push(codec.clone()); }
            registration.catalog_bindings.push(owner_declaration.clone());
            register_codec(&mut codecs, identity, codec, &guest, owner_declaration)?;
        }
        for (identity, codec, declaration) in hosted {
            register_codec(&mut codecs, identity, codec, &guest, declaration)?;
        }
        for selection in choices {
            let identity = package.identity(&selection.artifact);
            let executable = codecs.iter().find(|row| row.identity == identity).ok_or_else(|| catalog("mixed target codec was not registered for its verified contributor"))?;
            registration.catalog_bindings.push(ArtifactCatalogBinding {
                contributor: selection.package.clone(), owner: executable.owner_declaration.owner.clone(), artifact: selection.artifact.clone(),
                target: Some(ArtifactCatalogTarget { parent_dialect: selection.parent_dialect.clone(), surface: selection.surface.clone(), grant: selection.grant, browser_actor: selection.browser_actor.clone() }),
                capability: executable.owner_declaration.capability.clone(),
            });
        }
        guests.push(guest);
        match package.retained {
            RetainedPackage::Singleton(row) => singletons.push(row),
            RetainedPackage::Group(row) => grouped_modules.push(row),
        }
        context.report(AuthorityProgress { stage: AuthorityProgressStage::CatalogResolved, completed_units: (position + 1) as u64, total_units })?;
    }
    if codecs.is_empty() { return Err(catalog("mixed generation exposes no executable artifact codecs")); }
    for codec in &registration.document_codecs {
        let binding = ArtifactCodecBinding::schema_only(codec);
        if !registration.document_bindings.contains(&binding) { registration.document_bindings.push(binding); }
    }
    let artifact_kind_count = codecs.iter().map(|row| row.identity.artifact_kind.as_str()).collect::<BTreeSet<_>>().len();
    let catalog = VerifiedTrustedCatalog {
        residency, guests: guests.into_boxed_slice(), progress: Arc::clone(progress), packages: singletons.into_boxed_slice(), grouped_modules: grouped_modules.into_boxed_slice(),
        codecs: codecs.into_boxed_slice(), artifact_kind_count, open_targets: open_targets.into_boxed_slice(), factory_assets: factory_assets.into_boxed_slice(), generation_id: profile.generation_id, current_pointer_token: None,
    };
    Ok((catalog, registration))
}
