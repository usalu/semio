//! 🗺️ Closed codec and admission fence for one durable parent+drawing+value Store decision.
use semio_os_store_one_item_publication::ArtifactStoreOneItemPreparedParts;

use semio_os_store_ledger::CursorRevisionAccumulator;
use pack::snapshot::{ArtifactDsl,ArtifactPack};
use semio_framework_dsl_record::DslField;
use semio_framework_dsl_record::{BorrowedDslRecord,native_encoding::FieldProjectionSource};
use semio_framework_pack_json::ArtifactCanonicalJsonTree;
use semio_framework_value::DslValue;
use semio_framework_dsl_record::FieldValue;
use semio_framework_value::FromValue as ValueFromValue;
use semio_framework_dsl_record::Shape;
use semio_framework_value::ToValue as ValueToValue;
use semio_os_spr::{Edit, HybridLogicalTimestamp, Mutation as StoreMutation};
use semio_os_store_engine::lifted_store::ArtifactStore;
use semio_os_store_one_item_publication::{ArtifactStoreOneItemLiveAuthority, ArtifactStoreOneItemPrepared};
use semio_os_store_envelope::owner::OwnerRef;
use semio_os_pack::{PackDecodeOptions, PackEncodeOptions, PackError, PackVerificationLevel};
use semio_framework_diagnostic::TextError;
use semio_os_pack::pack_rt;
use semio_framework_value_derive::{FromValue, ToValue};
use std::sync::Arc;
use std::mem::size_of;
use semio_framework_value::ErasedSnapshotRetirement as _;
use std::collections::BTreeMap;
pub use semio_os_store_durable_group_wire::lifted_durable_group::{DurableJournalBirthDemandV1, DurableOwnedThreeMemberDecisionV1, ArtifactStoreDurableGroupRootV1, DURABLE_OWNED_GROUP_ANCHOR_SCHEMA_V1, DURABLE_OWNED_GROUP_DECISION_SCHEMA_V1, DURABLE_OWNED_GROUP_EVENT_MAX_BYTES, DURABLE_OWNED_GROUP_ID_MAX_BYTES, DURABLE_OWNED_GROUP_RECOVERY_PACK_MAX_BYTES, DURABLE_OWNED_GROUP_SHAPE_V1, DURABLE_OWNED_GROUP_STRUCTURAL_MAX_BYTES, DurableOwnedGroupAnchorV1, DurableOwnedGroupDecisionError, DurableOwnedGroupJournalAdvanceV1, DurableOwnedGroupJournalCommitV1, DurableOwnedGroupJournalReceiptV1, DurableOwnedGroupJournalSinkV1, DurableOwnedGroupMapFrontiersV1, DurableOwnedGroupMapHandlesV1, DurableOwnedGroupMemberV1, DurableOwnedGroupVerifiedThreeEditsV1, DurableOwnedMapMemberAdmissionV1, DurableOwnedMapRecoveryAdvanceV1, DurableOwnedThreeStoreCommitAdvanceV1, DurableOwnedThreeStoreCommitPhaseV1, DurableOwnedThreeStoreMapAssemblyAdvanceV1, DurableOwnedThreeStoreMapAssemblyFailureV1, DurableOwnedThreeStoreMapAssemblyPhaseV1, DurableOwnedThreeStoreSnapshotV1, DurableStorePreparedOutcomeV1, DurableStorePreparedOutcomesV1, DurableStoreVerifiedOutcomeV1, StagedRootRetirement};
#[cfg(feature = "durable-group-testing")]
use semio_os_store_durable_group_wire::lifted_durable_group::{durable_group_test_bind_member, durable_group_test_member, durable_group_test_outcome, DurableOwnedGroupTestMember};
use semio_os_store_durable_group_wire::lifted_durable_group::{DurablePlanningOutputV1, DRAWING_RECOVERY_SCHEMA, DRAWING_ROLE, DURABLE_OWNED_GROUP_BOUND_OUTCOME_SCHEMA_V1, DurableBoundOneItemOutcomeV1, DurableMemberRecoveryFrontier, DurableOwnedThreeMemberUnsignedV1, DurableUnboundOneItemOutcomeV1, PARENT_RECOVERY_SCHEMA, PARENT_ROLE, VALUE_RECOVERY_SCHEMA, VALUE_ROLE, close_assembly_publication, close_journal_owner, member_identity_matches, member_matches, parse_canonical_json_value, take_assembly_prepared, valid_hash, valid_reference};
use semio_os_store_engine_stage::lifted_durable_group::{DurableStoreBindingPlanV1, DurableStorePreparedOwnerV1, bound_member, prepare_staged_diagnostics, clear_adopted_store_member, prepared_base_matches_store, prepared_member, recovery_frontier, retire_binding_member, retire_unstaged_store_member, stage_store_member, store_member_identity, validate_adopted_store_member, verify_bound_member_edit};
pub use semio_os_store_engine_stage::lifted_durable_group::{DurableStoreBoundOutcomeV1, abort_staged_store_member, adopt_staged_store_member, stage_prebuilt_batch_root};
use semio_os_store_engine_stage::lifted_durable_group::planning;
pub use semio_os_store_durable_group_wire::lifted_durable_group::{close_journal_sink_owner, journal_sink_close_demand, journal_sink_close_work};

/// 🧬️ Capabilities required of a durable Store snapshot.
pub trait DurableStoreSnapshot: ArtifactPack + semio_os_store_text_io::ArtifactStoreSnapshot + semio_os_spr::StoreState {}
impl<T: ArtifactPack + semio_os_store_text_io::ArtifactStoreSnapshot + semio_os_spr::StoreState> DurableStoreSnapshot for T {}

/// 🛠️ Capabilities required of a durable Store mutation.
pub trait DurableStoreMutation<P>: StoreMutation<P> + ArtifactCanonicalJsonTree + ValueToValue + ValueFromValue + Clone + semio_os_spr::ColdMutation<P> + semio_os_spr::OpBinary + semio_os_spr::OpText + Send + 'static + semio_os_spr::StoreMutationFor<P> {}
impl<P, T> DurableStoreMutation<P> for T where T: StoreMutation<P> + ArtifactCanonicalJsonTree + ValueToValue + ValueFromValue + Clone + semio_os_spr::ColdMutation<P> + semio_os_spr::OpBinary + semio_os_spr::OpText + Send + 'static + semio_os_spr::StoreMutationFor<P> {}

#[path = "📒️group-decision-journal-record-and-snapshot-capture/🦀️.rs"]
mod group_decision_journal_record_and_snapshot_capture;
pub use group_decision_journal_record_and_snapshot_capture::{
    capture_store_owned_three_snapshot, DurableOwnedGroupJournalRecordV1,
    DurableOwnedThreeStoreBoundV1,
    DurableOwnedThreeStorePreparedV1, DurableOwnedThreeStoreRecoveryV1,
};

#[path = "🛣️map-commit-recovery-hosts-and-assembly-owners/🦀️.rs"]
mod map_commit_recovery_hosts_and_assembly_owners;
use map_commit_recovery_hosts_and_assembly_owners::{
    DurableOwnedMapCommitOperationV1, DurableOwnedMapRecoveryOperationV1,
    DurableOwnedThreeStoreCommitV1, InvalidJournalReceiptRetirementV1,
};
pub use map_commit_recovery_hosts_and_assembly_owners::{
    DurableOwnedGroupJournalReceiptHandoffV1, DurableOwnedMapCommitHostV1, DurableOwnedMapCommitOwnersV1, DurableOwnedMapRecoveryAdmissionV1,
    DurableOwnedMapRecoveryHostV1, DurableOwnedMapRecoveryOwnersV1,
    DurableOwnedMapRecoveryRejectedV1, DurableOwnedMapRecoveryStartV1,
    DurableOwnedThreeStoreMapAssemblyOwnersV1, DurableOwnedThreeStoreMapAssemblyV1,
};

#[path = "🧱️map-assembly-open-and-recovery-steps/🦀️.rs"]
mod map_assembly_open_and_recovery_steps;

#[path = "🚢️map-assembly-commit-and-publication-steps/🦀️.rs"]
mod map_assembly_commit_and_publication_steps;

#[path = "🛠️map-assembly-recovery-completion/🦀️.rs"]
mod map_assembly_recovery_completion;
pub use map_assembly_recovery_completion::recover_decision_store_owned;

#[cfg(feature = "durable-group-testing")]
#[path = "🪪️three-member-decision-operations-codecs-and-testing/🦀️.rs"]
mod three_member_decision_operations_codecs_and_testing;
#[cfg(feature="durable-group-testing")]
pub use three_member_decision_operations_codecs_and_testing::{
    durable_owned_group_journal_test_record, durable_owned_group_journal_test_record_from_edits,
};


/// 🎟️ Runs one retirement step as one original effect of the caller's receiving turn; `None` means the turn did not admit the quoted work and nothing ran.
pub(crate) fn effect_turn<R>(
    receiving: &mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,
    grant: semio_os_store_one_item::ArtifactStoreOneItemGrant,
    run: impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<R, DurableOwnedGroupDecisionError>,
) -> Result<Option<R>, DurableOwnedGroupDecisionError> {
    receiving.with_effect(grant.retained_grant(), u64::MAX, |_, effect| run(effect)).map_err(DurableOwnedGroupDecisionError::Retirement)?.transpose()
}

/// ⛽️ Runs the selected child effect only after its finite Work quote is admitted.
pub(crate) fn quoted_effect_turn<R>(
    receiving: &mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,
    grant: semio_os_store_one_item::ArtifactStoreOneItemGrant,
    work: u64,
    run: impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<R, DurableOwnedGroupDecisionError>,
) -> Result<Option<R>, DurableOwnedGroupDecisionError> {
    receiving.with_effect(grant.retained_grant(), work, |_, effect| run(effect)).map_err(DurableOwnedGroupDecisionError::Retirement)?.transpose()
}

pub(crate) struct AssemblyEncodingTurn {
    frame: Option<semio_framework_value::native_encoding::NativeEncodingReceiverFrame>,
    call: semio_framework_value_native_owned::native_decoding::NativeCallFailure<Option<semio_framework_value::RetainedCloneProgress>,DurableOwnedGroupDecisionError>,
    allocation_failure: Option<semio_framework_value::retirement::__control::NativeAllocationFailure>,
    refusal: Option<semio_framework_value::ValueError>,
    pending_work: bool,
    pending_construction: bool,
    refused: bool,
}
impl Default for AssemblyEncodingTurn {
    fn default()->Self{Self{frame:None,call:semio_framework_value_native_owned::native_decoding::NativeCallFailure{output:None,operation:None,context:None,receipt_refusal:None},allocation_failure:None,refusal:None,pending_work:false,pending_construction:false,refused:false}}
}
impl AssemblyEncodingTurn {
    fn empty(&self)->bool{self.frame.is_none()&&self.call.output.is_none()&&self.call.operation.is_none()&&self.call.context.is_none()&&self.call.receipt_refusal.is_none()&&self.allocation_failure.is_none()&&self.refusal.is_none()&&!self.pending_work&&!self.pending_construction&&!self.refused}
    fn refused(&self)->bool{self.refused}
    fn witness(&self)->String{format!("frame={} pending_work={} pending_construction={} refused={} call={:?} allocation={:?} refusal={:?}",self.frame.is_some(),self.pending_work,self.pending_construction,self.refused,self.call,self.allocation_failure,self.refusal)}
}

/// 🫴️ Runs the original encoder with the receiver's actual Work and Construction and retains every refused owner.
pub(crate) fn encoding_turn(
    receiving: &mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,
    turn: &mut AssemblyEncodingTurn,
    operation: impl FnOnce(&mut semio_framework_value::NativeEncodeControl<'_>) -> Result<Option<semio_framework_value::RetainedCloneProgress>, DurableOwnedGroupDecisionError>,
) -> Result<Option<semio_framework_value::RetainedCloneProgress>, DurableOwnedGroupDecisionError> {
    use DurableOwnedGroupDecisionError::Retirement;
    use semio_framework_value::{ValueError,ValueRefusalKind};
    let failed=|progress|Retirement(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"assembly binding retains its original encoding refusal").with_retained_progress(progress));
    if turn.refused{return Err(failed(Default::default()))}
    if turn.frame.is_none(){
        let (pending_work,pending_construction)=(&mut turn.pending_work,&mut turn.pending_construction);
        let run=receiving.with_encoding_receiver(&mut turn.frame,&mut turn.call,|room,observer,allocation,work,construction,output,failure|{
            let mut native=semio_framework_value::NativeEncodeControl::new_forwarded(room,observer,allocation);
            let result=work.with_original_work(|original|{let result=native.with_original_work(original,|native|{
                let physical=construction.ok_or_else(||Retirement(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"assembly binding requires original Construction")))?;
                physical.with_original_loan(|loan|{let result=native.with_construction_recipient(loan,operation);*pending_construction=loan.has_live_actions();result}).map_err(Retirement)?
            });*pending_work=original.has_live_actions();result});
            match result{Ok(Ok(value))=>*output=Some(value),Ok(Err(error))=>*failure=Some(error),Err(error)=>*failure=Some(Retirement(error))}
        });
        if let Err(error)=run{turn.refusal=Some(error);}
    }
    if turn.pending_work||turn.pending_construction{turn.refused=true;return Err(failed(turn.call.output.as_ref().and_then(|value|*value).unwrap_or_default()));}
    if let Some(frame)=turn.frame.as_mut(){
        if let Err(error)=frame.settle_pair(){if turn.refusal.is_none(){turn.refusal=Some(error);}turn.refused=true;return Err(failed(turn.call.output.as_ref().and_then(|value|*value).unwrap_or_default()));}
        match frame.take_allocation_failure(){Ok(failure) if failure.is_empty()=>{},Ok(failure)=>turn.allocation_failure=Some(failure),Err(error)=>if turn.refusal.is_none(){turn.refusal=Some(error)}}
        if let Err(error)=receiving.release_encoding_receiver(frame){if turn.refusal.is_none(){turn.refusal=Some(error)}turn.refused=true;return Err(failed(turn.call.output.as_ref().and_then(|value|*value).unwrap_or_default()));}
        drop(turn.frame.take());
    }
    if turn.call.operation.is_some()||turn.call.context.is_some()||turn.call.receipt_refusal.is_some()||turn.allocation_failure.is_some()||turn.refusal.is_some(){turn.refused=true;let progress=turn.call.output.as_ref().and_then(|value|*value).or_else(||match turn.call.operation.as_ref(){Some(Retirement(error))=>Some(error.retained_progress()),_=>None}).unwrap_or_default();return Err(failed(progress));}
    match turn.call.output.take(){Some(output)=>Ok(output),None=>{turn.refused=true;Err(failed(Default::default()))}}
}

/// 🎟️ Runs one close step of a value-level retirement owner inside [`effect_turn`] and answers its progress.
pub(crate) fn close_turn(
    receiving: &mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,
    grant: semio_os_store_one_item::ArtifactStoreOneItemGrant,
    run: impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<semio_framework_value::RetainedCloneProgress, semio_framework_value::ValueError>,
) -> Result<semio_framework_value::RetainedCloneProgress, DurableOwnedGroupDecisionError> {
    Ok(effect_turn(receiving, grant, |effect| run(effect).map_err(DurableOwnedGroupDecisionError::Retirement))?.unwrap_or_default())
}

/// 🧮️ Quotes the selected controlled owner's actual next work before issuing its close effect.
pub(crate) fn close_controlled_turn<T:semio_framework_value::retirement::RetireOwned>(
    receiving:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,
    grant:semio_os_store_one_item::ArtifactStoreOneItemGrant,
    owner:&mut semio_framework_value::retirement::controlled::ControlledRetirement<T>,
)->Result<semio_framework_value::RetainedCloneProgress,DurableOwnedGroupDecisionError>{
    let work=owner.next_computational_work(grant.maximum_copy_bytes).map_err(DurableOwnedGroupDecisionError::Retirement)?;
    let turn=receiving.with_effect(grant.retained_grant(),work,|_,effect|semio_os_store_read::settle_close_poll(owner.step(grant.maximum_copy_bytes,effect))).map_err(DurableOwnedGroupDecisionError::Retirement)?;
    Ok(turn.transpose().map_err(DurableOwnedGroupDecisionError::Retirement)?.map_or(Default::default(),|step|step.progress()))
}

/// 🎫️ Selects and closes one original factory ticket under its captured Work quote.
pub(crate) fn close_factory_turn<T:semio_framework_value::ErasedSnapshotRetirement+?Sized>(
    receiving:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,
    grant:semio_os_store_one_item::ArtifactStoreOneItemGrant,
    owner:&mut Option<Box<T>>,
)->Result<semio_framework_value::RetainedCloneStep,DurableOwnedGroupDecisionError>{
    let selected=semio_framework_value::select_factory_ticket(owner,grant.maximum_copy_bytes).map_err(DurableOwnedGroupDecisionError::Retirement)?;
    let work=selected.work_demand();
    let turn=receiving.with_effect(grant.retained_grant(),work,|_,effect|semio_os_store_read::settle_close_poll(selected.step(effect))).map_err(DurableOwnedGroupDecisionError::Retirement)?;
    Ok(turn.transpose().map_err(DurableOwnedGroupDecisionError::Retirement)?.unwrap_or(semio_framework_value::RetainedCloneStep::Progress(Default::default())))
}

impl<ParentP: Send + Sync + 'static, ParentMutation, DrawingP: Send + Sync + 'static, DrawingMutation, ValueP: Send + Sync + 'static, ValueMutation> std::fmt::Debug for DurableOwnedThreeStorePreparedV1<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { formatter.debug_struct("DurableOwnedThreeStorePreparedV1").field("binding_step", &self.binding_step).finish_non_exhaustive() }
}


impl<ParentP: Send + Sync + 'static, ParentMutation, DrawingP: Send + Sync + 'static, DrawingMutation, ValueP: Send + Sync + 'static, ValueMutation> std::fmt::Debug for DurableOwnedThreeStoreBoundV1<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { formatter.debug_struct("DurableOwnedThreeStoreBoundV1").field("decision_sha256", &self.decision.decision_sha256).finish_non_exhaustive() }
}

#[cfg(test)]
#[path = "🧪️tests/⏱️finite-work/🦀️.rs"]
mod finite_controlled_work_law;




