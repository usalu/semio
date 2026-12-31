//! 🧱️ binary rep for stdio.json 📸️snapshot

pub const COMPONENT_PROTOCOL_SEMIO: &str = include_str!("📡️.protocol.semio");
pub const COMPONENT_PROTOCOL_PATH: &str = concat!(module_path!(), "::📡️.protocol.semio");

#[allow(unused_imports)]
mod snapshot_codec {
use super::*;
use crate::standards::v1::subsets::any::schema::snapshot::*;
use crate::standards::v1::subsets::any::schema::snapshot::{CalibrationState, GroundControlPoint, MediaStream, ReconstructionParams, ReconstructionResults, RemodelingAssetChild, RemodelingDurableArtifactStore, REMODELING_DOCUMENT_SCHEMA};
use framework_schema::ArtifactSchema;
use semio_framework_value::{NativeDecodeControl, RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError};
use store::os_store::{serialization::PagedSnapshotReceiver, StatefulValidatedSnapshotRecordReceiving};
use semio_framework_value_derive::{FromValue, ToValue};
use std::collections::BTreeMap;

impl pack::snapshot::ArtifactPack for RemodelingSnapshot {
    
    fn encode_pack_with(&self, options: &store::PackEncodeOptions) -> Result<Vec<u8>, store::PackError> {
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
        let snapshot = Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)?;
        snapshot.validate_component_assembly().map_err(|reason| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("invalid component assembly: {reason}"))))?;
        Ok(snapshot)
    }
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, inner) = store::semio_format::unwrap_binary_source(source).map_err(|e| store::PackError::from(e.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch: expected {}.pack v1, got {}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _report) = store::pack_rt::decode_document_from_source(&inner, &Self::__dsl_spec(), options)?;
        let snapshot = Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)?;
        snapshot.validate_component_assembly().map_err(|reason| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("invalid component assembly: {reason}"))))?;
        Ok(snapshot)
    }
    fn record_spec() -> Option<semio_framework_dsl_record::RecordSpec> {
        Some(Self::__dsl_spec())
    }
}
impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for RemodelingSnapshot {
    fn native_pack_source(&self) -> Option<store::os_store::serialization::OriginalSnapshotPackView<'_>> {
        Some(store::os_store::serialization::OriginalSnapshotPackView { source: self, spec: <Self as semio_framework_dsl_record::BorrowedDslRecord>::RECORD, envelope: <Self as pack::snapshot::ArtifactDsl>::envelope_id() })
    }

    fn paged_snapshot_birth_demand() -> Result<RetirementDemand, ValueError> {
        Ok(StatefulValidatedSnapshotRecordReceiving::<Self, AssemblyValidation>::box_birth_demand())
    }

    fn admit_paged_snapshot(
        source: &dyn store::RetainedWireByteSource,
        limits: store::PackLimits,
        native: &NativeDecodeControl<'_>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<(Box<dyn PagedSnapshotReceiver<Self>>, RetainedCloneProgress)>, ValueError> {
        let turn = StatefulValidatedSnapshotRecordReceiving::<Self, AssemblyValidation>::admit_box(
            source,
            <Self as pack::snapshot::ArtifactDsl>::envelope_id(),
            limits,
            native,
            effect,
            (),
        );
        RetainedWorkOutcome {
            result: turn.result.map(|output| output.map(|(owner, progress)| {
                let owner: Box<dyn PagedSnapshotReceiver<Self>> = owner;
                (owner, progress)
            })),
            work: turn.work,
        }
    }

    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}

fn sqlite_snapshot_codec()->Option<store::os_store::serialization::ArtifactSqliteSnapshotCodec>{Some(<Self as store::os_store::ArtifactSqliteSnapshotOperations>::sqlite_codec())}
}
}

/// 🫴️ Declares this owner’s actual controlled native record factories.
impl pack::snapshot::ArtifactNativeSnapshot for crate::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot {
 fn decode_native_snapshot(payload:pack::snapshot::NativeSnapshotInput<'_>,control:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>)->Result<Self,semio_framework_value::ValueError>{store::decode_native_snapshot_record(payload,<Self as pack::snapshot::ArtifactDsl>::envelope_id(),Self::__dsl_spec_producer(),|record,native|Self::__dsl_from_record_controlled(record,native),control)}
 fn encode_native_snapshot(&self,encoding:pack::snapshot::NativeSnapshotEncoding,control:&mut semio_framework_value::NativeEncodeControl<'_>)->Result<store::io_schema::IoPayload,semio_framework_value::ValueError>{store::encode_native_snapshot_record(encoding,<Self as pack::snapshot::ArtifactDsl>::envelope_id(),Self::__dsl_spec_producer(),|native|self.__dsl_to_record_controlled(native),control)}
}
