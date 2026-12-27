//! 🪢 Hub-private static native openable catalog provider.

use semio_hub_trusted_catalog_descriptor::{NativeCodecBinding, NativeCodecProviderPackageV1, NativeCodecProviderSourceV1};
use semio_hub_artifact_authority::{AuthorityError, OperationContext};
use semio_hub_stdio_catalog::NativeCodecFactoryReceipt;
use std::collections::BTreeSet;

/// 🚪 Exact identity of the statically linked provider admitted by this boundary.
pub const NATIVE_OPENABLE_PROVIDER_SET_V1_ID: &str = "hub/native-codecs/v1";
/// 🧮 Counts the current complete schema-qualified stdio, GIS and VCS factory closure.
pub fn native_openable_provider_receipt_count() -> Result<usize, AuthorityError> {
    let mut count = 0;
    for owner in semio_hub_stdio_catalog::native_codec_owner_ids() {
        count += semio_hub_stdio_catalog::live_native_codec_factory_receipts_for_owner(owner).map_err(provider_error)?.len();
    }
    Ok(count + semio_hub_gis::native_codecs::native_codec_factory_receipts().map_err(provider_error)?.len()
        + semio_hub_vcs::native_codecs::native_codec_factory_receipts().map_err(provider_error)?.len())
}
const NATIVE_VCS_PROVIDER_RECEIPTS: usize = 1;

struct NativeCodecProviderEntryV1 {
    plugin_id: &'static str,
    package_id: &'static str,
    preview: fn(&str, &OperationContext<'_>) -> Result<Vec<NativeCodecBinding>, AuthorityError>,
}

/// 🗝️ Fixed native provider inventory; construction does not invoke factories or publish bindings.
pub struct NativeCodecProviderSetV1 {
    entries: &'static [NativeCodecProviderEntryV1],
}

impl NativeCodecProviderSetV1 {
    /// 🧷️ Selects only compiled-in providers; a package outside this table has no native codec authority.
    pub const fn linked() -> Self {
        Self { entries: &[NativeCodecProviderEntryV1 { plugin_id: "gis", package_id: "semio:gis", preview: preview_gis_bindings }, NativeCodecProviderEntryV1 { plugin_id: "vcs", package_id: "semio:vcs", preview: preview_vcs_bindings }] }
    }

    /// 🔎️ Answers the compiled bindings of one package. Three outcomes, not two: an exact
    /// entry yields its closure; a package this binary links nothing for yields an EMPTY closure, so
    /// the trusted loader binds the component's own codec instead (ticket 26/09/18 slice TC3b —
    /// refusing here is what made a fourth package structurally unloadable); and a claim that pairs
    /// one linked half with another entry's half is refused, because that is a corrupted owner
    /// identity rather than an unlinked package.
    pub fn preview(&self, plugin_id: &str, package_id: &str, version: &str, context: &OperationContext<'_>) -> Result<Vec<NativeCodecBinding>, AuthorityError> {
        context.checkpoint()?;
        let owners = semio_hub_stdio_catalog::native_codec_owner_ids();
        if owners.contains(&plugin_id) {
            if package_id != format!("semio:{plugin_id}") { return Err(provider_error("compiled native provider identity is owned by a different package")); }
            return Ok(NativeOpenableCatalogProviderV1::linked(plugin_id, version)?.into_bindings());
        }
        if owners.iter().any(|owner| package_id == format!("semio:{owner}")) {
            return Err(provider_error("compiled native provider identity is owned by a different package"));
        }
        let mut matches = self.entries.iter().filter(|entry| entry.plugin_id == plugin_id && entry.package_id == package_id);
        let Some(selected) = matches.next() else {
            if self.entries.iter().any(|entry| entry.plugin_id == plugin_id || entry.package_id == package_id) {
                return Err(provider_error("compiled native provider identity is owned by a different package"));
            }
            context.checkpoint()?;
            return Ok(Vec::new());
        };
        if matches.next().is_some() {
            return Err(provider_error("compiled native provider identity is duplicated"));
        }
        let bindings = (selected.preview)(version, context)?;
        context.checkpoint()?;
        Ok(bindings)
    }
}

impl NativeCodecProviderSourceV1 for NativeCodecProviderSetV1 {
    fn preview(&self, package: NativeCodecProviderPackageV1<'_>, descriptor: &semio_framework::PackageDescriptor, context: &OperationContext<'_>) -> Result<Vec<NativeCodecBinding>, AuthorityError> {
        context.checkpoint()?;
        if descriptor.package_id != package.package_id || descriptor.manifest.plugin_id != package.plugin_id || descriptor.manifest.version != package.version {
            return Err(provider_error("decoded descriptor has a different native package identity"));
        }
        if semio_hub_stdio_catalog::native_codec_owner_ids().contains(&package.plugin_id) {
            semio_hub_stdio_catalog::validate_native_codec_artifact_kinds_for_owner(package.plugin_id, &descriptor.manifest.artifact_kinds).map_err(provider_error)?;
            semio_hub_stdio_catalog::validate_native_artifact_catalog_contributions_for_owner(package.plugin_id, &descriptor.manifest.topic_contributions).map_err(provider_error)?;
            if package.plugin_id != "stdio" {
                semio_hub_stdio_catalog::validate_native_artifact_catalog_dependency(&descriptor.manifest.dependencies).map_err(provider_error)?;
            }
        } else if matches!(package.plugin_id, "gis" | "vcs") {
            semio_hub_stdio_catalog::validate_native_artifact_catalog_dependency(&descriptor.manifest.dependencies).map_err(provider_error)?;
            semio_hub_stdio_catalog::validate_native_artifact_catalog_contributions(&descriptor.manifest.topic_contributions).map_err(provider_error)?;
        } else if semio_hub_stdio_catalog::runtime_host_plugin_ids().map_err(provider_error)?.contains(&package.plugin_id) {
            semio_hub_stdio_catalog::validate_native_artifact_catalog_dependency(&descriptor.manifest.dependencies).map_err(provider_error)?;
            semio_hub_stdio_catalog::validate_hosted_artifact_catalog_contributions(package.plugin_id, &descriptor.manifest.topic_contributions).map_err(provider_error)?;
        }
        self.preview(package.plugin_id, package.package_id, package.version, context)
    }
}

fn preview_gis_bindings(version: &str, context: &OperationContext<'_>) -> Result<Vec<NativeCodecBinding>, AuthorityError> {
    let rejected = || AuthorityError::Catalog("gis/native-codecs/v1: exact private receipt rejected".into());
    context.checkpoint()?;
    let receipts = semio_hub_gis::native_codecs::native_codec_factory_receipts().map_err(|_| rejected())?;
    let mut bindings = Vec::with_capacity(receipts.len());
    let mut factories = BTreeSet::new();
    let mut artifacts = BTreeSet::new();
    for receipt in receipts {
        context.checkpoint()?;
        let identity = receipt.identity();
        if identity.plugin_id != "gis"
            || identity.package_id != "semio:gis"
            || identity.package_version != version
            || identity.pack_schema_hash == [0; 32]
            || !factories.insert(identity.factory_id)
            || !artifacts.insert((identity.artifact_kind, identity.schema))
        {
            return Err(rejected());
        }
        let codec = receipt.into_codec().map_err(|_| rejected())?;
        if codec.schema != identity.schema || codec.extension != identity.extension || codec.pack_schema_hash != identity.pack_schema_hash {
            return Err(rejected());
        }
        context.checkpoint()?;
        bindings.push(NativeCodecBinding::new(identity.plugin_id, identity.package_id, identity.artifact_kind, Some(identity.factory_id.to_owned()), codec));
    }
    Ok(bindings)
}

fn preview_vcs_bindings(version: &str, context: &OperationContext<'_>) -> Result<Vec<NativeCodecBinding>, AuthorityError> {
    let rejected = || AuthorityError::Catalog("vcs/native-codecs/v1: exact private receipt rejected".into());
    context.checkpoint()?;
    let receipts = semio_hub_vcs::native_codecs::native_codec_factory_receipts().map_err(|_| rejected())?;
    if receipts.len() != NATIVE_VCS_PROVIDER_RECEIPTS {
        return Err(rejected());
    }
    let mut bindings = Vec::with_capacity(receipts.len());
    let mut factories = BTreeSet::new();
    let mut artifacts = BTreeSet::new();
    for receipt in receipts {
        context.checkpoint()?;
        let identity = receipt.identity();
        if identity.plugin_id != "vcs" || identity.package_id != "semio:vcs" || identity.package_version != version
            || identity.factory_id != "vcs.vcs.v1" || identity.artifact_kind != "s.vcs.vcs" || identity.schema != "vcs.vcs" || identity.extension != "vcs" || identity.capability != "s.vcs.vcs.codec.document"
            || identity.pack_schema_hash == [0; 32] || !factories.insert(identity.factory_id) || !artifacts.insert((identity.artifact_kind, identity.schema)) {
            return Err(rejected());
        }
        let codec = receipt.into_codec().map_err(|_| rejected())?;
        if codec.schema != identity.schema || codec.extension != identity.extension || codec.pack_schema_hash != identity.pack_schema_hash {
            return Err(rejected());
        }
        context.checkpoint()?;
        bindings.push(NativeCodecBinding::new(identity.plugin_id, identity.package_id, identity.artifact_kind, Some(identity.factory_id.to_owned()), codec));
    }
    if factories.len() != NATIVE_VCS_PROVIDER_RECEIPTS || artifacts.len() != NATIVE_VCS_PROVIDER_RECEIPTS {
        return Err(rejected());
    }
    Ok(bindings)
}

/// 🔐 Complete in-memory provider result that cannot publish codecs by itself.
pub struct NativeOpenableCatalogProviderV1 {
    bindings: Vec<NativeCodecBinding>,
}

impl NativeOpenableCatalogProviderV1 {
    /// 🧬 Revalidates and consumes the complete static receipt closure atomically.
    pub fn linked(owner: &str, version: &str) -> Result<Self, AuthorityError> {
        if !semio_hub_stdio_catalog::native_codec_owner_ids().contains(&owner) { return Err(provider_error("unknown stdio native provider")); }
        let package_id = format!("semio:{owner}");
        let package = NativeCodecProviderPackageV1 { plugin_id: owner, package_id: &package_id, version };
        let expected = semio_hub_stdio_catalog::live_native_codec_factory_receipts_for_owner(owner).map_err(provider_error)?;
        Self::from_receipts(package, &expected, semio_hub_stdio_catalog::native_codec_factory_receipts_for_owner(owner).map_err(provider_error)?)
    }

    /// 🪢 Releases the complete vector only to the trusted catalog loader.
    pub fn into_bindings(self) -> Vec<NativeCodecBinding> {
        self.bindings
    }

    fn from_receipts(package: NativeCodecProviderPackageV1<'_>, expected: &[NativeCodecFactoryReceipt], receipts: Vec<NativeCodecFactoryReceipt>) -> Result<Self, AuthorityError> {
        let expected_factories = expected.iter().map(|receipt| receipt.factory_id.clone()).collect::<BTreeSet<_>>();
        let expected_descriptors = expected.iter().map(|receipt| receipt.descriptor_codec_id.clone()).collect::<BTreeSet<_>>();
        let expected_pairs = expected.iter().map(|receipt| (receipt.artifact_kind.clone(), receipt.schema.clone())).collect::<BTreeSet<_>>();
        if package.plugin_id.len() > 256
            || package.plugin_id.split('-').any(|part| part.is_empty() || !part.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit()))
            || package.package_id != format!("semio:{}", package.plugin_id)
            || package.version.is_empty()
            || expected.is_empty()
            || receipts.len() != expected.len()
            || expected_factories.len() != expected.len()
            || expected_descriptors.len() != expected.len()
            || expected_pairs.len() != expected.len()
            || expected.iter().any(|receipt| receipt.plugin_id != package.plugin_id || receipt.package_id != package.package_id || receipt.package_version != package.version)
        {
            return Err(provider_error(format!("provider closure has {} receipts outside its compiled kind/schema roster", receipts.len())));
        }
        let mut factories = BTreeSet::new();
        let mut descriptor_codecs = BTreeSet::new();
        let mut artifact_schemas = BTreeSet::new();
        let mut bindings = Vec::with_capacity(receipts.len());
        for receipt in receipts {
            let owner = expected.iter().find(|owner| owner.factory_id == receipt.factory_id).ok_or_else(|| provider_error("receipt factory is outside its compiled roster"))?;
            if receipt.descriptor_codec_id != owner.descriptor_codec_id || receipt.runtime_capability_id != owner.runtime_capability_id || receipt.artifact_kind != owner.artifact_kind || receipt.schema != owner.schema || receipt.extension != owner.extension || receipt.pack_schema_hash != owner.pack_schema_hash {
                return Err(provider_error(format!("receipt {} differs from its exact compiled kind/schema owner", receipt.factory_id)));
            }
            if receipt.plugin_id != package.plugin_id
                || receipt.package_id != package.package_id
                || receipt.package_version != package.version
                || receipt.pack_schema_hash == [0; 32]
                || !factories.insert(receipt.factory_id.clone())
                || !descriptor_codecs.insert(receipt.descriptor_codec_id.clone())
                || !artifact_schemas.insert((receipt.artifact_kind.clone(), receipt.schema.clone()))
            {
                return Err(provider_error(format!("receipt {} is not a unique exact package authority", receipt.factory_id)));
            }
            let codec = receipt.instantiate().map_err(provider_error)?;
            if codec.schema != receipt.schema || codec.extension != receipt.extension || codec.pack_schema_hash != receipt.pack_schema_hash {
                return Err(provider_error(format!("factory {} result differs from its receipt", receipt.factory_id)));
            }
            bindings.push(NativeCodecBinding::new(receipt.plugin_id, receipt.package_id, receipt.artifact_kind, Some(receipt.factory_id), codec));
        }
        if factories != expected_factories || descriptor_codecs != expected_descriptors || artifact_schemas != expected_pairs {
            return Err(provider_error("provider receipt closure is incomplete"));
        }
        Ok(Self { bindings })
    }
}

fn provider_error(error: impl std::fmt::Display) -> AuthorityError {
    AuthorityError::Catalog(format!("{NATIVE_OPENABLE_PROVIDER_SET_V1_ID}: {error}"))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
