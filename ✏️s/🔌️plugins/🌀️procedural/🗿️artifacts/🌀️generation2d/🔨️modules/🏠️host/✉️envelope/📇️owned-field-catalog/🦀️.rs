//! 📇️ Owned field catalog of the Generation2d envelope: the exact field catalog, the decode owner bundle and the catalog trait impl. See [`super`].

use super::*;

//#region 🔖️TypedOwnedEnvelopeCatalog
/// 🎭️ Owner-local exact catalog for the Generation2d fresh-envelope decode cohort.
#[derive(semio_framework_value::FactoryPayloadRetirement)]
pub struct Generation2dEnvelopeOwnedFieldCatalog;

/// 📦️ Installs Generation2d's exact field catalog and nested owner retirement factories as
/// one indivisible app decode authority.
pub fn generation2d_envelope_decode_owner_bundle() -> store::os_store::owned_schema_decode::ArtifactEnvelopeDecodeOwnerBundle<Generation2dSnapshot, Generation2dMutation> {
    store::os_store::owned_schema_decode::ArtifactEnvelopeDecodeOwnerBundle::new(std::sync::Arc::new(Generation2dEnvelopeOwnedFieldCatalog), std::sync::Arc::new(semio_framework_value::OwnedValueRetirementFactory::<Generation2dSnapshot>::default()), std::sync::Arc::new(semio_framework_value::OwnedValueRetirementFactory::<Generation2dMutation>::default()))
}

impl store::os_store::owned_schema_decode::ArtifactEnvelopeOwnedFieldCatalog<Generation2dSnapshot, Generation2dMutation> for Generation2dEnvelopeOwnedFieldCatalog {
    fn begin_vcs(&self, replacement: Option<semio_framework_job::ReplacementIdentity>, path: store::os_store::owned_schema_decode::OwnedSchemaPath) -> Result<Box<dyn store::os_store::owned_schema_decode::ArtifactEnvelopeVcsFieldAuthority<Generation2dSnapshot, Generation2dMutation>>, Box<dyn store::os_store::owned_schema_decode::ArtifactEnvelopeSnapshotFieldAuthority<Generation2dSnapshot>>> {
        store::os_store::owned_schema_decode::ArtifactEnvelopeFreshVcsAuthority::try_new(
            self.begin_snapshot(replacement, path),
            std::sync::Arc::new(semio_framework_value::OwnedValueRetirementFactory::<Generation2dSnapshot>::default()),
            std::sync::Arc::new(semio_framework_value::OwnedValueRetirementFactory::<Generation2dMutation>::default()),
            self.edit_history_decoder(),
        )
        .map(|authority| Box::new(authority) as Box<dyn store::os_store::owned_schema_decode::ArtifactEnvelopeVcsFieldAuthority<Generation2dSnapshot, Generation2dMutation>>)
    }

    fn maximum_vcs_close_byte_demand(&self) -> usize {
        store::os_store::owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_MAXIMUM_CLOSE_ALLOCATION_BYTES
    }

    fn maximum_retained_vcs_close_bytes(&self) -> usize {
        store::os_store::owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_MAXIMUM_RETAINED_VCS_BYTES
    }

    fn begin_snapshot(&self, replacement: Option<semio_framework_job::ReplacementIdentity>, path: store::os_store::owned_schema_decode::OwnedSchemaPath) -> Box<dyn store::os_store::owned_schema_decode::ArtifactEnvelopeSnapshotFieldAuthority<Generation2dSnapshot>> {
        Box::new(Generation2dPackSnapshotAuthority::new(replacement, path))
    }

    fn begin_mutation(&self, replacement: Option<semio_framework_job::ReplacementIdentity>, path: store::os_store::owned_schema_decode::OwnedSchemaPath) -> Box<dyn store::os_store::owned_schema_decode::ArtifactEnvelopeMutationFieldAuthority<Generation2dMutation>> {
        Box::new(Generation2dMutationDecodeAuthority::new(replacement, path))
    }

    fn begin_spr_conflict(&self, _replacement: Option<semio_framework_job::ReplacementIdentity>, _path: store::os_store::owned_schema_decode::OwnedSchemaPath) -> Box<dyn store::os_store::owned_schema_decode::ArtifactEnvelopeSprConflictAuthority> {
        Box::new(Generation2dRejectedConflictAuthority { terminal: false })
    }

    fn edit_history_decoder(&self) -> std::sync::Arc<dyn store::os_store::owned_schema_decode::ArtifactOwnedHistoryEntryDecoder<protocol::Edit<Generation2dMutation>>> {
        store::os_store::owned_schema_decode::artifact_owned_spr_edit_history_decoder(std::sync::Arc::new(Self), std::sync::Arc::new(semio_framework_value::OwnedValueRetirementFactory::<Generation2dMutation>::default()))
    }
}
//#endregion 🔖️TypedOwnedEnvelopeCatalog
