//! 📦️ The binary pack document of `.nest2d`: the pack form of the text record.

//#region 📡️SemioProtocol
/// 📡️ Normative handcrafted binary protocol for this facet (`dialect protocol`).
pub const COMPONENT_PROTOCOL_SEMIO: &str = include_str!("📡️.protocol.semio");
/// 📍️ The protocol's module path.
pub const COMPONENT_PROTOCOL_PATH: &str = concat!(module_path!(), "::📡️.protocol.semio");
//#endregion 📡️SemioProtocol

use crate::schema::snapshot::Nest2dSnapshot;
use store::PackError;

/// 📦️ Encodes a document to its binary pack form.
pub fn encode(document: &Nest2dSnapshot) -> Vec<u8> {
    pack::snapshot::ArtifactPack::encode_pack(document)
}

/// 📖️ Decodes a document from its binary pack form.
pub fn decode(bytes: &[u8]) -> Result<Nest2dSnapshot, PackError> {
    <Nest2dSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes)
}

mod native_codec {
    use crate::schema::snapshot::Nest2dSnapshot;
    use crate::standards::v1::subsets::any::io::text::snapshot::{construct, from_dsl, project, to_dsl, Nest2dSnapshotDsl};

    fn mismatch(envelope: String) -> store::PackError {
        store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch: expected nest.nest2d.pack v1, got {envelope} / Pack-Umschlag passt nicht: erwartet nest.nest2d.pack v1, erhalten {envelope}")))
    }

    impl pack::snapshot::ArtifactPack for Nest2dSnapshotDsl {
        fn encode_pack_with(&self, options: &store::PackEncodeOptions) -> Result<Vec<u8>, store::PackError> {
            let inner = store::pack_rt::encode_document(&Self::__dsl_spec(), &self.__dsl_to_record(), options)?;
            let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1).map_err(|error| store::PackError::from(error.into_value_error()))?;
            Ok(store::semio_format::wrap_binary(&envelope, &inner))
        }

        fn decode_pack_with(bytes: &[u8], options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
            if bytes.is_empty() {
                return Ok(Self::default());
            }
            let (envelope, inner) = store::semio_format::unwrap_binary(bytes).map_err(|error| store::PackError::from(error.into_value_error()))?;
            if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
                return Err(mismatch(envelope.binary_token()));
            }
            let (record, _report) = store::pack_rt::decode_document(&inner, &Self::__dsl_spec(), options)?;
            Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
        }

        fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
            if source.byte_len() == 0 {
                return Ok(Self::default());
            }
            let (envelope, inner) = store::semio_format::unwrap_binary_source(source).map_err(|error| store::PackError::from(error.into_value_error()))?;
            if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
                return Err(mismatch(envelope.binary_token()));
            }
            let (record, _report) = store::pack_rt::decode_document_from_source(&inner, &Self::__dsl_spec(), options)?;
            Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
        }

        fn record_spec() -> Option<semio_framework_dsl_record::RecordSpec> {
            Some(Self::__dsl_spec())
        }
    }

    impl semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for Nest2dSnapshotDsl {
        fn reference_snapshot_codec() -> Option<semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>> {
            Some(semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())
        }
    }

    impl pack::snapshot::ArtifactNativeSnapshot for Nest2dSnapshot {
        fn decode_native_snapshot(payload: pack::snapshot::NativeSnapshotInput<'_>, control: &mut semio_framework_value::NativeDecodeControl<'_>) -> Result<Self, semio_framework_value::ValueError> {
            store::decode_native_snapshot_record(payload, <Self as pack::snapshot::ArtifactDsl>::envelope_id(), Nest2dSnapshotDsl::__dsl_spec_producer(), |record, native| construct(record, native, usize::MAX), control)
        }

        fn encode_native_snapshot(&self, encoding: pack::snapshot::NativeSnapshotEncoding, control: &mut semio_framework_value::NativeEncodeControl<'_>) -> Result<store::io_schema::IoPayload, semio_framework_value::ValueError> {
            store::encode_native_snapshot_record(encoding, <Self as pack::snapshot::ArtifactDsl>::envelope_id(), Nest2dSnapshotDsl::__dsl_spec_producer(), |native| project(self, native), control)
        }
    }

    impl pack::snapshot::ArtifactPack for Nest2dSnapshot {
        fn encode_pack_with(&self, options: &store::PackEncodeOptions) -> Result<Vec<u8>, store::PackError> {
            let twin = to_dsl(self).map_err(store::PackError::from)?;
            <Nest2dSnapshotDsl as pack::snapshot::ArtifactPack>::encode_pack_with(&twin, options)
        }

        fn decode_pack_with(bytes: &[u8], options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
            let parsed = <Nest2dSnapshotDsl as pack::snapshot::ArtifactPack>::decode_pack_with(bytes, options)?;
            from_dsl(parsed).map_err(store::PackError::from)
        }

        fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
            Self::decode_pack_from_source_owned(source, options)
        }

        fn record_spec() -> Option<semio_framework_dsl_record::RecordSpec> {
            <Nest2dSnapshotDsl as pack::snapshot::ArtifactPack>::record_spec()
        }
    }

    impl semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for Nest2dSnapshot {
        fn reference_snapshot_codec() -> Option<semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>> {
            Some(semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())
        }

        fn sqlite_snapshot_codec() -> Option<store::os_store::serialization::ArtifactSqliteSnapshotCodec> {
            Some(<Self as store::os_store::ArtifactSqliteSnapshotOperations>::sqlite_codec())
        }
    }
}
