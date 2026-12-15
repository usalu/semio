//! 🫧️ Real local-ephemeral publication snapshot fixture.

use pack::snapshot::{ArtifactDsl, ArtifactPack};
use semio_os_kernel::{PackDecodeOptions, PackEncodeOptions, PackError, TextError, TextSpan};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(semio_framework_value::RetireOwned, Clone, Debug, Default, PartialEq, serde::Serialize, ToValue, serde::Deserialize, FromValue)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct PublicationTransient {
    pub revision: u64,
}

impl ArtifactDsl for PublicationTransient {
    const EXTENSION: &'static str = "publication-transient";

    fn parse_dsl(text: &str) -> Result<Self, TextError> {
        serde_json::from_str(text).map_err(|error| TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, error.to_string(), TextSpan::at(1, 1)))
    }

    fn print_dsl(&self) -> String {
        serde_json::to_string(self).expect("publication transient serializes")
    }
}

impl ArtifactPack for PublicationTransient {
    fn encode_pack_with(&self, _options: &PackEncodeOptions) -> Result<Vec<u8>, PackError> {
        serde_json::to_vec(self).map_err(|error| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, error.to_string())))
    }

    fn decode_pack_with(bytes: &[u8], _options: &PackDecodeOptions) -> Result<Self, PackError> {
        serde_json::from_slice(bytes).map_err(|error| match (u32::try_from(error.line()), u32::try_from(error.column())) { (Ok(line), Ok(column)) => store::PackError::from(semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, error.to_string(), semio_framework_diagnostic::TextSpan::at(line, column))), _ => store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::OwnershipLimit, error.to_string())) })
    }
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, _options: &PackDecodeOptions) -> Result<Self, PackError> { Self::decode_pack_from_source_owned(source, _options) }
}
impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for PublicationTransient {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}


}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize, ToValue, FromValue)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct PublicationTransientDiff {
    pub revision: Option<u64>,
}

impl protocol::DiffAlgebra<PublicationTransient> for PublicationTransientDiff {

    fn is_empty(&self) -> bool {
        self.revision.is_none()
    }
}

impl protocol::ColdDiffAlgebra<PublicationTransient> for PublicationTransientDiff {
    fn inverse(&self, base: &PublicationTransient) -> Self {
        Self { revision: self.revision.map(|_| base.revision) }
    }
}

impl protocol::MutationDiff<PublicationTransient> for PublicationTransientDiff {



}

impl protocol::ColdMutationDiff<PublicationTransient> for PublicationTransientDiff {
    fn absorb(&mut self, other: Self) {
        if other.revision.is_some() {
            self.revision = other.revision;
        }
    }

    fn apply(&self, base: &mut PublicationTransient, _capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
                if let Some(value) = self.revision { base.revision = value; }
        Ok(())
    }
}

#[path = "../../🧪️testing/📢️publication-fixtures/🫧️transient/🧬️mutations/🦀️.rs"]
pub mod mutations;
pub use crate::publication_fixture::transient::mutations::change_publication_transient::ChangePublicationTransient;
pub use crate::publication_fixture::transient::mutations::{PublicationTransientMutation, change_publication_transient};
