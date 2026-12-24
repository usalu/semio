//! 🧱️ binary rep for stdio.json 📸️snapshot

pub const COMPONENT_PROTOCOL_SEMIO: &str = include_str!("📡️.protocol.semio");
pub const COMPONENT_PROTOCOL_PATH: &str = concat!(module_path!(), "::📡️.protocol.semio");

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

#[allow(unused_imports)]
mod snapshot_codec {
use super::*;
use crate::snapshot::*;
use crate::{snapshot::LowpolyObject, snapshot::LowpolyPaintLayer, snapshot::LowpolyTransform, snapshot::LOWPOLY_DOCUMENT_SCHEMA};
use framework_schema::ArtifactSchema;

impl pack::snapshot::ArtifactPack for LowpolySnapshot {
    
    fn encode_pack_with(&self, options: &store::PackEncodeOptions) -> Result<Vec<u8>, store::PackError> {
        self.validate_paint_pixels().map_err(|error|store::PackError::from(semio_framework_value::ValueError::from(error)))?;
        let inner = store::pack_rt::encode_document(&Self::__dsl_spec(), &self.__dsl_to_record(), options)?;
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1).map_err(|e| store::PackError::from(e.into_value_error()))?;
        Ok(store::semio_format::wrap_binary(&envelope, &inner))
    }
    fn decode_pack_with(bytes: &[u8], options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, inner) = store::semio_format::unwrap_binary(bytes).map_err(|e| store::PackError::from(e.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch: expected {}.pack v1, got {}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _report) = store::pack_rt::decode_document(&inner, &Self::__dsl_spec(), options)?;
        let snapshot=Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)?;
        snapshot.validate_paint_pixels().map_err(|error|store::PackError::from(semio_framework_value::ValueError::from(error)))?;
        Ok(snapshot)
    }
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, inner) = store::semio_format::unwrap_binary_source(source).map_err(|e| store::PackError::from(e.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch: expected {}.pack v1, got {}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _report) = store::pack_rt::decode_document_from_source(&inner, &Self::__dsl_spec(), options)?;
        let snapshot=Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)?;
        snapshot.validate_paint_pixels().map_err(|error|store::PackError::from(semio_framework_value::ValueError::from(error)))?;
        Ok(snapshot)
    }
    fn record_spec() -> Option<semio_framework_dsl_record::RecordSpec> {
        Some(Self::__dsl_spec())
    }
}
impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for LowpolySnapshot {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}

fn sqlite_snapshot_codec() -> Option<store::os_store::serialization::ArtifactSqliteSnapshotCodec> {
        Some(<Self as store::os_store::ArtifactSqliteSnapshotOperations>::sqlite_codec())
    }
}
}
#[cfg(test)] pub use snapshot_codec::*;

/// 🫴️ The controlled native carrier of a lowpoly document; paint layers that do not fit their texture are refused both ways, as in the pack.
impl pack::snapshot::ArtifactNativeSnapshot for crate::snapshot::LowpolySnapshot {
    fn decode_native_snapshot(payload: pack::snapshot::NativeSnapshotInput<'_>, control: &mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>) -> Result<Self, semio_framework_value::ValueError> {
        let snapshot = store::decode_native_snapshot_record(payload, <Self as pack::snapshot::ArtifactDsl>::envelope_id(), Self::__dsl_spec_producer(), |record, native| Self::__dsl_from_record_controlled(record, native), control)?;
        snapshot.validate_paint_pixels().map_err(semio_framework_value::ValueError::from)?;
        Ok(snapshot)
    }
    fn encode_native_snapshot(&self, encoding: pack::snapshot::NativeSnapshotEncoding, control: &mut semio_framework_value::NativeEncodeControl<'_>) -> Result<store::io_schema::IoPayload, semio_framework_value::ValueError> {
        self.validate_paint_pixels().map_err(semio_framework_value::ValueError::from)?;
        store::encode_native_snapshot_record(encoding, <Self as pack::snapshot::ArtifactDsl>::envelope_id(), Self::__dsl_spec_producer(), |native| self.__dsl_to_record_controlled(native), control)
    }
}
