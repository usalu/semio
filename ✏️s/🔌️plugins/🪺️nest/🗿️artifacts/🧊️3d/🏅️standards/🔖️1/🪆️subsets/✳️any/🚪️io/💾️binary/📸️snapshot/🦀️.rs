//! 📦️ Binary pack: the semio envelope around the pack value of the document.

use crate::io::text::snapshot::NEST3D_ENVELOPE_ID;
use crate::schema::snapshot::Nest3dSnapshot;
use store::PackError;

/// 📡️ The protocol of this format.
pub const COMPONENT_PROTOCOL_SEMIO: &str = include_str!("📡️.protocol.semio");

fn refused(message: impl Into<String>) -> PackError {
    PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, message.into()))
}

/// 📦️ Encodes a document.
pub fn encode(document: &Nest3dSnapshot) -> Vec<u8> {
    let inner = store::os_pack::pack_rt::encode_pack_value(&semio_framework_value::ToValue::to_value(document));
    let envelope = store::semio_format::SemioEnvelope::from_envelope_id(NEST3D_ENVELOPE_ID, store::semio_format::Component::Pack, 1).expect("a valid envelope id");
    store::semio_format::wrap_binary(&envelope, &inner)
}

/// 📖️ Decodes a document into canonical order.
pub fn decode(bytes: &[u8]) -> Result<Nest3dSnapshot, PackError> {
    let (envelope, inner) = store::semio_format::unwrap_binary(bytes).map_err(|error| PackError::from(error.into_value_error()))?;
    if !envelope.matches_identity(NEST3D_ENVELOPE_ID, store::semio_format::Component::Pack, 1) {
        return Err(refused(format!("pack envelope mismatch: {}", envelope.binary_token())));
    }
    let value = store::os_pack::pack_rt::decode_pack_value(&inner).map_err(|error| refused(error.to_string()))?;
    let mut document: Nest3dSnapshot = semio_framework_value::FromValue::from_value(store::os_pack::pack_rt::renormalize_whole_number_floats(value))?;
    document.canonicalize();
    Ok(document)
}

impl pack::snapshot::ArtifactPack for Nest3dSnapshot {
    fn encode_pack_with(&self, _options: &store::PackEncodeOptions) -> Result<Vec<u8>, PackError> {
        Ok(encode(self))
    }
    fn decode_pack_with(bytes: &[u8], _options: &store::PackDecodeOptions) -> Result<Self, PackError> {
        decode(bytes)
    }
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, PackError> {
        Self::decode_pack_from_source_owned(source, options)
    }
    fn authored_pack_protocol() -> Option<&'static [u8]> {
        Some(concat!(include_str!("📡️.protocol.semio"), "\n", include_str!("../../../🧬️schema/📸️snapshot/🔣️.json")).as_bytes())
    }
}

impl semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for Nest3dSnapshot {
    fn sqlite_snapshot_codec() -> Option<store::os_store::serialization::ArtifactSqliteSnapshotCodec> {
        Some(<Self as store::os_store::ArtifactSqliteSnapshotOperations>::sqlite_codec())
    }

    fn reference_snapshot_codec() -> Option<semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>> {
        Some(semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())
    }
}
