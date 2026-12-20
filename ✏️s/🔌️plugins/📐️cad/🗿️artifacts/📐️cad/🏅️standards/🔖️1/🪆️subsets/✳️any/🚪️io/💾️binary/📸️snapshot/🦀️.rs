//! 🎒️ CAD artifact — the binary document surface: `encode`/`decode` over the derived-record
//! `pack::snapshot::ArtifactPack`, and the law that pack and dsl are two projections of the same `CadSnapshot`.

use crate::snapshot::CadSnapshot;
use store::PackError;

//#region 📡️SemioProtocol
/// 📡️ Normative handcrafted binary protocol for this facet (`dialect protocol`).
pub const COMPONENT_PROTOCOL_SEMIO: &str = include_str!("📡️.protocol.semio");
pub const COMPONENT_PROTOCOL_PATH: &str = concat!(module_path!(), "::📡️.protocol.semio");
//#endregion 📡️SemioProtocol

/// 📦️ Encodes a `CadSnapshot` to its binary pack form.
pub fn encode(document: &CadSnapshot) -> Vec<u8> {
    pack::snapshot::ArtifactPack::encode_pack(document)
}

/// 📖️ Decodes a `CadSnapshot` from its binary pack form.
pub fn decode(bytes: &[u8]) -> Result<CadSnapshot, PackError> {
    <CadSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes)
}

//#region 🧪️Tests
//#endregion 🧪️Tests

#[allow(unused_imports)]
mod snapshot_codec {
use super::*;
use crate::snapshot::*;
use crate::{snapshot::empty_cad_snapshot, snapshot::CadDrawingChild, snapshot::CadModelChild, snapshot::CadNode, snapshot::CadReferenceList};
use framework_schema::ArtifactSchema;
use semio_framework_value_derive::{FromValue, ToValue};
use crate::CadReferenceIndex;
use crate::standards::v1::subsets::any::io::component::text::snapshot::{child_target_at, matches_exact_child, require_exact_children};
use semio_framework_value::{NativeDecodeControl, RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind};
use store::os_store::{serialization::PagedSnapshotReceiver, ValidatedSnapshotRecordReceiving};

fn validate_paged_cad_child(snapshot: &CadSnapshot, index: usize) -> Result<bool, ValueError> {
    let Some((target, subset)) = child_target_at(snapshot, index) else { return Ok(true); };
    if target.is_some_and(|target| !matches_exact_child(target, subset)) {
        return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "CAD snapshot child has a foreign dialect"));
    }
    Ok(false)
}

impl pack::snapshot::ArtifactPack for CadSnapshot {
    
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
        require_exact_children(&snapshot).map_err(|detail| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, detail)))?;
        Ok(snapshot)
    }
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, inner) = store::semio_format::unwrap_binary_source(source).map_err(|e| store::PackError::from(e.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch: expected {}.pack v1, got {}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _report) = store::pack_rt::decode_document_from_source(&inner, &Self::__dsl_spec(), options)?;
        let snapshot = Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)?;
        require_exact_children(&snapshot).map_err(|detail| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, detail)))?;
        Ok(snapshot)
    }
    fn record_spec() -> Option<semio_framework_dsl_record::RecordSpec> {
        Some(Self::__dsl_spec())
    }
}
impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for CadSnapshot {
    fn native_pack_source(&self) -> Option<store::os_store::serialization::OriginalSnapshotPackView<'_>> {
        Some(store::os_store::serialization::OriginalSnapshotPackView {
            source: self,
            spec: <Self as store::os_store::serialization::BorrowedDslRecord>::RECORD,
            envelope: <Self as pack::snapshot::ArtifactDsl>::envelope_id(),
        })
    }

    fn paged_snapshot_birth_demand() -> Result<RetirementDemand, ValueError> {
        Ok(ValidatedSnapshotRecordReceiving::<Self>::box_birth_demand())
    }

    fn admit_paged_snapshot(
        source: &dyn store::RetainedWireByteSource,
        limits: store::PackLimits,
        native: &NativeDecodeControl<'_>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> RetainedWorkOutcome<Option<(Box<dyn PagedSnapshotReceiver<Self>>, RetainedCloneProgress)>, ValueError> {
        let turn = ValidatedSnapshotRecordReceiving::<Self>::admit_box(
            source,
            <Self as pack::snapshot::ArtifactDsl>::envelope_id(),
            limits,
            native,
            effect,
            validate_paged_cad_child,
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

fn sqlite_snapshot_codec() -> Option<store::os_store::serialization::ArtifactSqliteSnapshotCodec> {
        Some(<Self as store::os_store::ArtifactSqliteSnapshotOperations>::sqlite_codec())
    }
}
}
#[cfg(test)] pub use snapshot_codec::*;
#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_test_original_snapshot_owners::{original_grant, with_decoding};
    use semio_framework_value::{NativeDecodeControl, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedWorkPoll};
    use store::os_store::serialization::{ArtifactStoreSnapshot, PagedSnapshotAction};

    #[test]
    fn registered_paged_receiver_restores_the_document_and_checks_child_dialects() {
        let fixture: serde_json::Value = serde_json::from_str(semio_framework_test_fixtures::repo_text!("✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🔬️contract/🪪️document/🔣️.json")).unwrap();
        let authored: CadSnapshot = semio_framework_pack_json::from_json_str(
            &fixture["document"].to_string(),
            semio_framework_pack_json::JsonMemberPolicy::Reject,
        ).unwrap();
        let mut cases = vec![(authored.clone(), true)];
        for row in fixture["invalidDocuments"].as_array().unwrap() {
            let mut snapshot = authored.clone();
            let target = match row["kind"].as_str() {
                Some("shapeSubset") => &mut snapshot.shape_model.as_mut().unwrap().target,
                Some("drawingSubset") => &mut snapshot.drawings.first_mut().unwrap().target,
                _ => continue,
            };
            target.dialect.subset = row["value"].as_str().unwrap().into();
            cases.push((snapshot, false));
        }

        for (snapshot, valid) in cases {
            let view = snapshot.native_pack_source().unwrap();
            assert!(std::ptr::addr_eq(view.source, &snapshot));
            assert_eq!(view.envelope, <CadSnapshot as pack::snapshot::ArtifactDsl>::envelope_id());
            let bytes = encode(&snapshot);
            assert_eq!(decode(&bytes).is_ok(), valid);
            let source = semio_framework_value::paged::PagedBytes::<{isize::MAX as usize}>::try_from_slice(&bytes).unwrap();
            with_decoding(|owner| {
                const BODY: usize = 4096;
                const WORK: u64 = 1 << 20;
                let grant = original_grant();
                let denied = RetainedCloneGrant { maximum_capacity_bytes: 0, ..grant };
                let birth = |native: &NativeDecodeControl<'_>, effect: &mut RetainedAllocationEffect<'_>| {
                    CadSnapshot::admit_paged_snapshot(&source, store::PackLimits::default(), native, effect)
                };
                let denied = owner.native().with_effect(denied, 1, |native, effect| birth(native, effect)).unwrap().unwrap();
                assert!(denied.result.unwrap().is_none());
                assert_eq!(denied.work, 0);
                let turn = owner.native().with_effect(grant, 1, |native, effect| birth(native, effect)).unwrap().unwrap();
                let (mut receiver, progress) = turn.result.unwrap().unwrap();
                owner.record_progress(progress).unwrap();

                let mut refused = false;
                for _ in 0..100_000 {
                    if receiver.is_ready() { break; }
                    let action = receiver.select_advance(&source, BODY, WORK).unwrap();
                    let poll = match action {
                        PagedSnapshotAction::Local { work } => owner.native().with_effect(grant, work, |native, effect| {
                            receiver.step_local(&source, native, BODY, effect)
                        }).unwrap().unwrap(),
                        PagedSnapshotAction::Nested { work, .. } => receiver.step_nested(&source, owner.native(), BODY, work, grant),
                    };
                    if let RetainedWorkPoll::Complete(turn) = poll {
                        match turn.result {
                            Ok(progress) => owner.record_progress(progress).unwrap(),
                            Err(error) => {
                                assert!(!valid, "{error:?}");
                                assert_eq!(error.primary.as_ref().map(|cause| cause.message.as_ref()), Some("CAD snapshot child has a foreign dialect"));
                                refused = true;
                                break;
                            }
                        }
                    }
                }
                let mut output = None;
                assert_eq!(refused, !valid);
                assert_eq!(receiver.is_ready(), valid);
                let progress = receiver.take_into(&mut output, grant).unwrap();
                owner.record_progress(progress).unwrap();
                assert_eq!(output.as_ref(), valid.then_some(&snapshot));

                for _ in 0..100_000 {
                    if receiver.terminal_is_empty() { break; }
                    let poll = owner.native().with_effect(grant, WORK, |_, effect| receiver.close_step(effect)).unwrap().unwrap();
                    if let RetainedWorkPoll::Complete(turn) = poll {
                        owner.record_progress(turn.result.unwrap().progress()).unwrap();
                    }
                }
                assert!(receiver.terminal_is_empty());
                let released_bytes = std::mem::size_of_val(receiver.as_ref());
                let progress = owner.native().with_effect(grant, 1, |_, effect| {
                    assert!(effect.performed(1).unwrap());
                    drop(receiver);
                    RetainedCloneProgress { copied_items: 1, released_bytes, ..Default::default() }
                }).unwrap().unwrap();
                owner.record_progress(progress).unwrap();
            });
        }
    }
}
