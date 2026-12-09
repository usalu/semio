//! 🚢️ Durable owned-group commit coordinator: the retained three Store commit with its Map host and owners, the effect turns and the three Store snapshot capture, below the assembly, journal record and recovery owners of [`semio_os_store_durable_group`].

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
use semio_os_store_durable_group_wire::lifted_durable_group::{DurableJournalBirthDemandV1, DurableOwnedThreeMemberDecisionV1, ArtifactStoreDurableGroupRootV1, DURABLE_OWNED_GROUP_ANCHOR_SCHEMA_V1, DURABLE_OWNED_GROUP_DECISION_SCHEMA_V1, DURABLE_OWNED_GROUP_EVENT_MAX_BYTES, DURABLE_OWNED_GROUP_ID_MAX_BYTES, DURABLE_OWNED_GROUP_RECOVERY_PACK_MAX_BYTES, DURABLE_OWNED_GROUP_SHAPE_V1, DURABLE_OWNED_GROUP_STRUCTURAL_MAX_BYTES, DurableOwnedGroupAnchorV1, DurableOwnedGroupDecisionError, DurableOwnedGroupJournalAdvanceV1, DurableOwnedGroupJournalCommitV1, DurableOwnedGroupJournalReceiptV1, DurableOwnedGroupJournalSinkV1, DurableOwnedGroupMapFrontiersV1, DurableOwnedGroupMapHandlesV1, DurableOwnedGroupMemberV1, DurableOwnedGroupVerifiedThreeEditsV1, DurableOwnedMapMemberAdmissionV1, DurableOwnedMapRecoveryAdvanceV1, DurableOwnedThreeStoreCommitAdvanceV1, DurableOwnedThreeStoreCommitPhaseV1, DurableOwnedThreeStoreMapAssemblyAdvanceV1, DurableOwnedThreeStoreMapAssemblyFailureV1, DurableOwnedThreeStoreMapAssemblyPhaseV1, DurableOwnedThreeStoreSnapshotV1, DurableStorePreparedOutcomeV1, DurableStorePreparedOutcomesV1, DurableStoreVerifiedOutcomeV1, StagedRootRetirement};
use semio_os_store_durable_group_wire::lifted_durable_group::{DurablePlanningOutputV1, DRAWING_RECOVERY_SCHEMA, DRAWING_ROLE, DURABLE_OWNED_GROUP_BOUND_OUTCOME_SCHEMA_V1, DurableBoundOneItemOutcomeV1, DurableMemberRecoveryFrontier, DurableOwnedThreeMemberUnsignedV1, DurableUnboundOneItemOutcomeV1, PARENT_RECOVERY_SCHEMA, PARENT_ROLE, VALUE_RECOVERY_SCHEMA, VALUE_ROLE, close_assembly_publication, close_journal_owner, member_identity_matches, member_matches, parse_canonical_json_value, take_assembly_prepared, valid_hash, valid_reference};
use semio_os_store_engine_stage::lifted_durable_group::{DurableStoreBindingPlanV1, DurableStorePreparedOwnerV1, bound_member, prepare_staged_diagnostics, clear_adopted_store_member, prepared_base_matches_store, prepared_member, recovery_frontier, retire_binding_member, retire_unstaged_store_member, stage_store_member, store_member_identity, validate_adopted_store_member, verify_bound_member_edit};
use semio_os_store_engine_stage::lifted_durable_group::{DurableStoreBoundOutcomeV1, abort_staged_store_member, adopt_staged_store_member, stage_prebuilt_batch_root};
use semio_os_store_engine_stage::lifted_durable_group::planning;
use semio_os_store_durable_group_wire::lifted_durable_group::{close_journal_sink_owner, journal_sink_close_demand, journal_sink_close_work};

/// 🧬️ Capabilities required of a durable Store snapshot.
pub trait DurableStoreSnapshot: ArtifactPack + semio_os_store_text_io::ArtifactStoreSnapshot + semio_os_spr::StoreState {}
impl<T: ArtifactPack + semio_os_store_text_io::ArtifactStoreSnapshot + semio_os_spr::StoreState> DurableStoreSnapshot for T {}

/// 🛠️ Capabilities required of a durable Store mutation.
pub trait DurableStoreMutation<P>: StoreMutation<P> + ArtifactCanonicalJsonTree + ValueToValue + ValueFromValue + Clone + semio_os_spr::ColdMutation<P> + semio_os_spr::OpBinary + semio_os_spr::OpText + Send + 'static + semio_os_spr::StoreMutationFor<P> {}
impl<P, T> DurableStoreMutation<P> for T where T: StoreMutation<P> + ArtifactCanonicalJsonTree + ValueToValue + ValueFromValue + Clone + semio_os_spr::ColdMutation<P> + semio_os_spr::OpBinary + semio_os_spr::OpText + Send + 'static + semio_os_spr::StoreMutationFor<P> {}

/// 🎟️ Runs one retirement step as one original effect of the caller's receiving turn; `None` means the turn did not admit the quoted work and nothing ran.
pub fn effect_turn<R>(
    receiving: &mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,
    grant: semio_os_store_one_item::ArtifactStoreOneItemGrant,
    run: impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<R, DurableOwnedGroupDecisionError>,
) -> Result<Option<R>, DurableOwnedGroupDecisionError> {
    receiving.with_effect(grant.retained_grant(), u64::MAX, |_, effect| run(effect)).map_err(DurableOwnedGroupDecisionError::Retirement)?.transpose()
}

/// ⛽️ Runs the selected child effect only after its finite Work quote is admitted.
pub fn quoted_effect_turn<R>(
    receiving: &mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,
    grant: semio_os_store_one_item::ArtifactStoreOneItemGrant,
    work: u64,
    run: impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<R, DurableOwnedGroupDecisionError>,
) -> Result<Option<R>, DurableOwnedGroupDecisionError> {
    receiving.with_effect(grant.retained_grant(), work, |_, effect| run(effect)).map_err(DurableOwnedGroupDecisionError::Retirement)?.transpose()
}

/// 🧮️ Quotes the selected controlled owner's actual next work before issuing its close effect.
pub fn close_controlled_turn<T:semio_framework_value::retirement::RetireOwned>(
    receiving:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,
    grant:semio_os_store_one_item::ArtifactStoreOneItemGrant,
    owner:&mut semio_framework_value::retirement::controlled::ControlledRetirement<T>,
)->Result<semio_framework_value::RetainedCloneProgress,DurableOwnedGroupDecisionError>{
    let work=owner.next_computational_work(grant.maximum_copy_bytes).map_err(DurableOwnedGroupDecisionError::Retirement)?;
    let turn=receiving.with_effect(grant.retained_grant(),work,|_,effect|semio_os_store_read::settle_close_poll(owner.step(grant.maximum_copy_bytes,effect))).map_err(DurableOwnedGroupDecisionError::Retirement)?;
    Ok(turn.transpose().map_err(DurableOwnedGroupDecisionError::Retirement)?.map_or(Default::default(),|step|step.progress()))
}

/// 🎫️ Selects and closes one original factory ticket under its captured Work quote.
pub fn close_factory_turn<T:semio_framework_value::ErasedSnapshotRetirement+?Sized>(
    receiving:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,
    grant:semio_os_store_one_item::ArtifactStoreOneItemGrant,
    owner:&mut Option<Box<T>>,
)->Result<semio_framework_value::RetainedCloneStep,DurableOwnedGroupDecisionError>{
    let selected=semio_framework_value::select_factory_ticket(owner,grant.maximum_copy_bytes).map_err(DurableOwnedGroupDecisionError::Retirement)?;
    let work=selected.work_demand();
    let turn=receiving.with_effect(grant.retained_grant(),work,|_,effect|semio_os_store_read::settle_close_poll(selected.step(effect))).map_err(DurableOwnedGroupDecisionError::Retirement)?;
    Ok(turn.transpose().map_err(DurableOwnedGroupDecisionError::Retirement)?.unwrap_or(semio_framework_value::RetainedCloneStep::Progress(Default::default())))
}

fn captured_store_snapshot<P, Mutation>(store: &ArtifactStore<P, Mutation>, visibility: Option<&Arc<semio_os_vcs::ArtifactGroupVisibility>>, committed: bool) -> Result<(Arc<P>, u64, [u8; 32]), DurableOwnedGroupDecisionError>
where
    P: semio_os_spr::StoreState,
    Mutation: Clone + StoreMutation<P> + ValueToValue + ValueFromValue + semio_os_spr::ColdMutation<P> + semio_os_spr::OpBinary + semio_os_spr::OpText + Send + 'static + semio_os_spr::StoreMutationFor<P>,
{
    match store.wire.durable_group_root.as_ref() {
        Some(root) => {
            let expected = visibility.ok_or(DurableOwnedGroupDecisionError::InvalidFrontier)?;
            if !Arc::ptr_eq(&root.visibility, expected) {
                return Err(DurableOwnedGroupDecisionError::InvalidFrontier);
            }
            if committed {
                if root.adopted {
                    validate_adopted_store_member(&store.parts_ref(), expected)?;
                } else {
                    return Ok((Arc::clone(root.current.as_ref().ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?), root.generation, root.content_revision));
                }
            }
        }
        None if committed && visibility.is_some() => return Err(DurableOwnedGroupDecisionError::InvalidFrontier),
        None => {}
    }
    Ok((Arc::clone(&*store.live.current), store.cursor.generation, store.cursor.content_revision))
}

pub fn capture_store_owned_three_snapshot<ParentP: Send + Sync + 'static, ParentMutation, DrawingP: Send + Sync + 'static, DrawingMutation, ValueP: Send + Sync + 'static, ValueMutation>(
    parent_store: &ArtifactStore<ParentP, ParentMutation>,
    drawing_store: &ArtifactStore<DrawingP, DrawingMutation>,
    value_store: &ArtifactStore<ValueP, ValueMutation>,
) -> Result<DurableOwnedThreeStoreSnapshotV1<ParentP, DrawingP, ValueP>, DurableOwnedGroupDecisionError>
where
    ParentP: DurableStoreSnapshot,
    ParentMutation: DurableStoreMutation<ParentP>,
    DrawingP: DurableStoreSnapshot,
    DrawingMutation: DurableStoreMutation<DrawingP>,
    ValueP: DurableStoreSnapshot,
    ValueMutation: DurableStoreMutation<ValueP>,
{
    let roots = [parent_store.wire.durable_group_root.as_ref().map(|root| &root.visibility), drawing_store.wire.durable_group_root.as_ref().map(|root| &root.visibility), value_store.wire.durable_group_root.as_ref().map(|root| &root.visibility)];
    let visibility = roots.iter().flatten().next().copied();
    if visibility.is_some_and(|visibility| roots.iter().flatten().any(|candidate| !Arc::ptr_eq(visibility, candidate))) {
        return Err(DurableOwnedGroupDecisionError::InvalidFrontier);
    }
    let committed = visibility.is_some_and(|visibility| visibility.capture().committed_for(visibility) == Ok(true));
    if committed && roots.iter().any(Option::is_none) {
        return Err(DurableOwnedGroupDecisionError::InvalidFrontier);
    }
    let parent = captured_store_snapshot(parent_store, visibility, committed)?;
    let drawing = captured_store_snapshot(drawing_store, visibility, committed)?;
    let value = captured_store_snapshot(value_store, visibility, committed)?;
    Ok(DurableOwnedThreeStoreSnapshotV1 { parent: parent.0, drawing: drawing.0, value: value.0, generations: [parent.1, drawing.1, value.1], revisions: [parent.2, drawing.2, value.2] })
}

#[path = "🧷️coordinator-types/🦀️.rs"]
mod coordinator_types;
pub use coordinator_types::{DurableOwnedGroupJournalReceiptHandoffV1, DurableOwnedMapCommitHostV1, DurableOwnedMapCommitOwnersV1, DurableOwnedThreeStoreCommitV1};
use coordinator_types::{DurableOwnedMapCommitOperationV1, InvalidJournalReceiptRetirementV1};

#[path = "🏠️commit-host/🦀️.rs"]
mod commit_host;

#[path = "🚢️map-assembly-commit-and-publication-steps/🦀️.rs"]
mod map_assembly_commit_and_publication_steps;
