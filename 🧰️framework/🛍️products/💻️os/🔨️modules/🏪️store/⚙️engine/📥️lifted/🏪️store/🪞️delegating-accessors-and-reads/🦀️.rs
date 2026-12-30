//! 🪞️ Delegating accessors and reads: the store accessors that delegate to the wire, cursor, log, owners and live components. See [`super`].

use super::*;
use semio_os_spr::ColdMutation;

impl<P, Mutation> ArtifactStore<P, Mutation>
where
    P: semio_os_spr::StoreState,
    Mutation: semio_os_spr::StoreMutationFor<P>,
{


    read_delegates! {
        StoreWire wire {
            artifact_revision(log): ArtifactRevision;
            applied_edit_ids(log): &semio_os_vcs::HistoryPageStack<String>;
            redo_edit_ids(log): &semio_os_vcs::HistoryPageStack<String>;
            close_displaced_witness(owners): String;
            ensure_durable_group_idle(): Result<(), VcsError>;
        }
        StoreCursor cursor {
            generation_now(wire): u64;
            content_revision_now(wire): [u8; 32];
            projection_stamp(log, wire): ArtifactProjectionStamp;
            last_projection_invalidation(log, wire): Option<ArtifactProjectionInvalidation>;
            generation(wire): u64;
            content_revision(wire): [u8; 32];
        }
        StoreLog log {
            clock_now(): HybridLogicalTimestamp;
            envelope(): &ArtifactEnvelope<P, Mutation>;
            envelope_view(): ArtifactEnvelopeView<'_, P, Mutation>;
            current_checkpoint_id(): Option<&str>;
            authoring_verb(): Option<&str>;
            open_transaction(): Option<&OpenToolTransaction>;
            edit_mutations(): Option<(&[Mutation], &semio_framework_value_persistent::list::PagedList<Mutation, {usize::MAX}>, &[MutationMeta])>;
            operation_wire(): Option<ArtifactOperationWire<Mutation>>;
            conflicts(): &[semio_os_spr::Conflict];
            open_conflicts(): impl Iterator<Item = &semio_os_spr::Conflict>;
            merge_policy(): semio_os_spr::MergePolicy;
            trunk_alternative_id(): String;
            active_line_id(): String;
            replay_edits(): &ArtifactHistoryLedger<Edit<Mutation>>;
            local_actor_id(): &ActorId;
        }
        StoreLive live {
            snapshot_ref(wire): &P;
            derived_snapshot_head(owners, wire, cursor): ArtifactDerivedSnapshot<P>;
            snapshot_owner(wire): Arc<P>;
            snapshot_root(wire): Arc<P>;
            supersessions(): &EffectiveSupersessions;
        }
        StoreOwners owners {
            owned_snapshot_retirement_factory(): Result<&Arc<dyn ArtifactOwnedValueRetirementFactory<P>>,ValueError>;
            owned_mutation_retirement_factory(): Result<&Arc<dyn ArtifactOwnedValueRetirementFactory<Mutation>>,ValueError>;
            owned_mutation_retirement_birth_bytes(): Result<usize,ValueError>;
            owned_disposer_installed(): bool;
            maintenance_retirements_terminal_is_empty(): bool;
            maintenance_retirements_under_pressure(): bool;
            close_owned_phase_witness(): String;
            snapshot_read_retirement_demand(): semio_framework_value::RetirementDemand;
            snapshot_read_leases_terminal_is_empty(): bool;
            snapshot_read_leases_await_return(): bool;
            returned_snapshot_reads_under_pressure(): bool;
            returned_snapshot_read_count(): usize;
            outstanding_snapshot_read_count(): usize;
        }
    }








    /// 🪞️ [`StoreReplay::invalidate_after_replay`].
    #[inline] pub fn invalidate_after_replay(&mut self) -> Result<ArtifactProjectionInvalidation, VcsError> { self.replay.invalidate_after_replay(&mut self.log, &mut self.owners, &mut self.wire, &mut self.cursor, &mut self.live) }

    /// 🪞️ [`StoreReplay::invalidate_after_policy_change`].
    #[inline] pub fn invalidate_after_policy_change(&mut self) -> Result<ArtifactProjectionInvalidation, VcsError> { self.replay.invalidate_after_policy_change(&mut self.log, &mut self.owners, &mut self.wire, &mut self.cursor, &mut self.live) }

    /// 🪞️ [`StoreReplay::invalidate_after_external_resource_change`].
    #[inline] pub fn invalidate_after_external_resource_change(&mut self) -> Result<ArtifactProjectionInvalidation, VcsError> { self.replay.invalidate_after_external_resource_change(&mut self.log, &mut self.owners, &mut self.wire, &mut self.cursor, &mut self.live) }

    /// 🪞️ [`StoreReplay::invalidate_projections`].
    #[inline] pub fn invalidate_projections(&mut self, cause: ArtifactProjectionCause) -> Result<ArtifactProjectionInvalidation, VcsError> { self.replay.invalidate_projections(&mut self.log, &mut self.owners, &mut self.wire, &mut self.cursor, &mut self.live, cause) }

    /// 🪞️ [`StoreCursor::accept_projection_result`].
    #[inline] pub fn accept_projection_result<Output, Diff>(&self, result: ArtifactProjectionResult<Output, Diff>) -> Result<AcceptedArtifactProjection<Output, Diff>, StaleArtifactProjection> { self.cursor.accept_projection_result::<Output, Diff>(&self.log, &self.wire, result) }








    /// 🪞️ [`StoreLog::set_authoring_verb`].
    #[inline] pub fn set_authoring_verb(&mut self, verb: Option<String>) { self.log.set_authoring_verb(verb) }



    /// 🪞️ [`StoreLog::history_columns`].
    #[inline] pub async fn history_columns(&self) -> Vec<HistoryColumn> { self.log.history_columns().await }

    /// 🪞️ [`StoreLive::snapshot`].
    #[inline] pub fn snapshot(&self) -> Result<P, VcsError> where P: Clone { self.live.snapshot(&self.wire) }



    /// 🪞️ [`StoreCursor::snapshot_read_derived`].
    #[inline] pub fn snapshot_read_derived(&self, source: &ArtifactDerivedSnapshot<P>) -> Result<ErasedSnapshotRead, VcsError> where P: Sync, { self.cursor.snapshot_read_derived(&self.owners, &self.wire, source) }



    /// 🪞️ [`StoreLive::derived_snapshot_before`].
    #[inline] pub fn derived_snapshot_before(&mut self, target: &MutationId, drafts: &protocol::HistoryInputDrafts) -> Result<ArtifactDerivedSnapshot<P>, VcsError>  where P: Clone, Mutation: ColdMutation<P> { self.live.derived_snapshot_before(&mut self.log, &mut self.owners, &mut self.wire, &mut self.cursor, target, drafts) }



    /// 🪞️ [`StoreOwners::prepare_history_read_retirement`].
    #[inline] pub fn prepare_history_read_retirement(&self,grant:RetainedCloneGrant)->Result<Option<(PreparedHistoryReadRetirement<P,Mutation>,RetainedCloneProgress)>,ValueError> where P:Sync { self.owners.prepare_history_read_retirement(grant) }



    /// 🪞️ [`StoreOwners::retire_finished_history_replay`].
    #[inline] pub fn retire_finished_history_replay(&self, owner: &mut Option<EditReplayResult<P, Mutation>>,grant:RetainedCloneGrant) -> Result<Option<(Box<dyn ErasedSnapshotRetirement>,RetainedCloneProgress)>, ValueError> where P: Sync { self.owners.retire_finished_history_replay(owner, grant) }


    /// 🪞️ [`StoreCursor::finish_derived_history_preview`].
    #[inline] pub fn finish_derived_history_preview(&self, owner: &mut Option<ArtifactDerivedHistoryPreview<P, Mutation>>) -> Result<ArtifactDerivedSnapshot<P>, VcsError> { self.cursor.finish_derived_history_preview(&self.owners, &self.wire, owner) }




    #[inline] pub fn finish_derived_report_replay(&self, owner: &mut Option<ArtifactDerivedReplay<P, Mutation>>) -> Result<(EditReplayResult<P, Mutation>, Option<ArtifactDerivedSnapshot<P>>), VcsError> { self.cursor.finish_derived_report_replay(&self.owners, &self.wire, owner) }

    /// 🪞️ [`StoreLive::snapshot_read`].
    #[inline] pub fn snapshot_read(&self) -> Result<SnapshotRead<P>, VcsError> where P: Sync, { self.live.snapshot_read(&self.owners, &self.wire, &self.cursor) }
    /// 🎟️ Preserves the exact original read issuer and native refusal without constructing an owned error message.
    #[inline] pub fn snapshot_read_original(&self) -> Result<SnapshotRead<P>, semio_framework_value::ValueError> where P: Sync, { self.live.snapshot_read_original(&self.owners,&self.wire,&self.cursor) }







    /// 🪞️ [`StoreLog::history_read_retirement_birth_bytes`].
    #[inline] pub fn history_read_retirement_birth_bytes()->usize { StoreLog::<P,Mutation>::history_read_retirement_birth_bytes() }

    /// 🪞️ [`StoreLog::snapshot_alias_retirement_birth_bytes`].
    #[inline] pub fn snapshot_alias_retirement_birth_bytes()->usize { StoreLog::<P,Mutation>::snapshot_alias_retirement_birth_bytes() }

    /// 🪞️ [`StoreOwners::retire_owned_mutation`].
    #[inline] pub fn retire_owned_mutation(&self,owner:&mut Option<Mutation>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<Option<(Box<dyn ErasedSnapshotRetirement>,RetainedCloneProgress)>,ValueError> { self.owners.retire_owned_mutation(owner, effect) }

    /// 🪞️ [`StoreOwners::install_document_store_owners_exact`].
    #[inline] pub fn install_document_store_owners_exact(&mut self, mut owners: DocumentStoreOwners<P, Mutation>) -> Result<(), (ValueError, DocumentStoreOwners<P, Mutation>)> { self.owners.install_document_store_owners_exact(&mut self.log, owners) }

    /// 🪞️ [`StoreLog::install_operation_wire`].
    #[inline] pub fn install_operation_wire(&mut self, wire: ArtifactOperationWire<Mutation>) { self.log.install_operation_wire(wire) }



    /// 🪞️ [`StoreLive::replace_current_retained`].
    #[inline] pub fn replace_current_retained(&mut self, next: Arc<P>) -> Result<(), VcsError> { self.live.replace_current_retained(&mut self.log, &mut self.owners, next) }

    /// 🪞️ [`StoreLive::prepare_document_root_commit`].
    #[inline] pub(super) fn prepare_document_root_commit(&mut self, additional_displaced_owners: usize) -> Result<ArtifactStoreDocumentRootCommitAuthority<P, Mutation>, VcsError> { self.live.prepare_document_root_commit(&mut self.owners, additional_displaced_owners) }

    /// 🪞️ [`StoreLive::commit_document_roots_retained`].
    #[inline] pub(super) fn commit_document_roots_retained( &mut self, next_envelope: ArtifactEnvelope<P, Mutation>, next_current: Arc<P>, next_dag: semio_os_spr::MutationDag, next_tail: Option<(String, Arc<P>)>, authority: ArtifactStoreDocumentRootCommitAuthority<P, Mutation>, ) { self.live.commit_document_roots_retained(&mut self.log, &mut self.owners, next_envelope, next_current, next_dag, next_tail, authority) }

    /// 🪞️ [`StoreCursor::push_revision_replacement_reserved`].
    #[inline] pub fn push_revision_replacement_reserved(&mut self, next: CursorRevisionAccumulator) { self.cursor.push_revision_replacement_reserved(&mut self.owners, next) }

    /// 🪞️ [`StoreLive::replace_applied_edit_ids_retained`].
    #[inline] pub fn replace_applied_edit_ids_retained(&mut self, next: Vec<String>) -> Result<(), VcsError> { self.live.replace_applied_edit_ids_retained(&mut self.log, &mut self.owners, &mut self.cursor, next) }

    /// 🪞️ [`StoreLive::replace_redo_edit_ids_retained`].
    #[inline] pub fn replace_redo_edit_ids_retained(&mut self, next: Vec<String>) -> Result<(), VcsError> { self.live.replace_redo_edit_ids_retained(&mut self.log, &mut self.owners, &mut self.cursor, next) }

    /// 🪞️ [`StoreReplay::replace_pending_report_retained`].
    #[inline] pub(super) fn replace_pending_report_retained(&mut self, next: PendingCommandReport) -> Result<(), VcsError> { self.replay.replace_pending_report_retained(&mut self.owners, next) }

    /// 🪞️ [`StoreWire::replace_backbone_retained`].
    #[inline] pub fn replace_backbone_retained(&mut self, next: Option<Backbones>) -> Result<(), VcsError> { self.wire.replace_backbone_retained(&mut self.owners, next) }

    /// 🪞️ [`StoreOwners::replace_causal_dag_retained`].
    #[inline] fn replace_causal_dag_retained(&mut self, next: semio_os_spr::MutationDag) -> Result<(), VcsError> { self.owners.replace_causal_dag_retained(&mut self.log, next) }

    /// 🪞️ [`StoreOwners::reserve_edit_history_slot`].
    #[inline] pub fn reserve_edit_history_slot(&mut self) -> Result<ArtifactStoreHistoryCommitReservation, VcsError> { self.owners.reserve_edit_history_slot(&mut self.log) }

    /// 🪞️ [`StoreLive::insert_reserved_edit_history`].
    #[inline] pub fn insert_reserved_edit_history(&mut self, mut reservation: ArtifactStoreHistoryCommitReservation, edit: Edit<Mutation>) -> Result<ArtifactHistoryKey, VcsError> { self.live.insert_reserved_edit_history(&mut self.log, &mut self.owners, reservation, edit) }

    /// 🪞️ [`StoreLive::replace_tail_undo_cache_retained`].
    #[inline] pub fn replace_tail_undo_cache_retained(&mut self, next: Option<(String, Arc<P>)>) -> Result<(), VcsError> { self.live.replace_tail_undo_cache_retained(&mut self.log, &mut self.owners, next) }

    /// 🪞️ [`StoreOwners::maintenance_retirements_step`].
    #[inline] pub fn maintenance_retirements_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll { self.owners.maintenance_retirements_step(effect) }

    /// 🪞️ [`StoreOwners::handoff_batch_publication_close`].
    #[inline] pub fn handoff_batch_publication_close(&mut self, publication: &mut Option<ArtifactStoreBatchPublication<P, Mutation>>) -> Result<bool, VcsError> where P: Sync, { self.owners.handoff_batch_publication_close(publication) }


    /// 📭️ Reports queued displaced owners that live maintenance can advance.
    #[inline] pub fn has_pending_maintenance_retirements(&self) -> bool { self.owners.displaced_retirements.has_queued_owners() }

    /// 🪞️ [`StoreOwners::maintenance_retirements_demands`].
    #[inline] pub fn maintenance_retirements_demands(&self, copy: usize) -> Result<semio_framework_value::RetirementDemand, ValueError> { self.owners.maintenance_retirements_demands(copy) }




    /// 🪞️ [`StoreOwners::close_one_factory_alias`].
    #[inline] pub(super) fn close_one_factory_alias(&mut self) { self.owners.close_one_factory_alias() }

    /// 🪞️ [`StoreOwners::retire_snapshot_alias`].
    #[inline] pub fn retire_snapshot_alias(&self,alias:&mut Option<Arc<P>>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<Option<(Box<dyn ErasedSnapshotRetirement>,RetainedCloneProgress)>,ValueError> where P:Sync { self.owners.retire_snapshot_alias(alias, effect) }


    /// 🪞️ [`StoreOwners::returned_snapshot_read_retirement_demand`].
    #[inline] pub fn returned_snapshot_read_retirement_demand(&self) -> Result<semio_framework_value::RetirementDemand, ValueError> where P: Sync, { self.owners.returned_snapshot_read_retirement_demand() }

    /// 🪞️ [`StoreOwners::take_returned_snapshot_read_retirement`].
    #[inline] pub fn take_returned_snapshot_read_retirement(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<(Option<Box<dyn ErasedSnapshotRetirement>>, RetainedCloneProgress), ValueError> where P: Sync, { self.owners.take_returned_snapshot_read_retirement(effect) }

    /// 🪞️ [`StoreLive::close_cursor_demands`].
    #[inline] pub fn close_cursor_demands(&self, phase: ArtifactStoreCursorDisposerPhase, body: usize) -> Result<semio_framework_value::RetirementDemand, ValueError> { self.live.close_cursor_demands(&self.log, &self.owners, &self.wire, phase, body) }

    /// 🪞️ [`StoreWire::close_take_backbone_retirement`].
    #[inline] pub fn close_take_backbone_retirement(&mut self, grant: RetainedCloneGrant) -> Result<(Option<Box<dyn ErasedSnapshotRetirement>>, RetainedCloneProgress), ValueError> { self.wire.close_take_backbone_retirement(grant) }

    /// 🚫️ Revokes the commit authority of every snapshot read lease of this Store, which a displaced Store does before it retires.
    #[inline] pub fn revoke_snapshot_read_authority(&self) { self.owners.snapshot_read_leases.revoke_authority() }

    #[inline] pub fn snapshot_reads_need_pump(&self, allowance: usize) -> bool { self.owners.snapshot_reads_need_pump(allowance) }
    #[inline] pub fn snapshot_read_headroom(&self) -> bool { self.owners.snapshot_read_headroom() }



    /// 🪞️ [`StoreLive::fold_current`].
    #[inline] pub async fn fold_current(&self) -> Result<P, VcsError> where P: Clone, Mutation: semio_os_spr::ColdMutation<P> { self.live.fold_current(&self.log).await }

    /// 🪞️ [`StoreReplay::replay_suffix_partitioned`].
    #[inline] pub fn replay_suffix_partitioned( base: Arc<P>, order: &[String], k: usize, edits: &impl ReplayEdits<Mutation>, schema: &str, supersessions: &EffectiveSupersessions, policy: semio_os_spr::MergePolicy, ) -> Result<EditReplayResult<P, Mutation>, VcsError> { StoreReplay::<P, Mutation>::replay_suffix_partitioned(base, order, k, edits, schema, supersessions, policy) }

    /// 🪞️ [`StoreLog::ensure_open_conflict_capacity`].
    #[inline] fn ensure_open_conflict_capacity(&self, additional_open: usize) -> Result<(), VcsError> { self.log.ensure_open_conflict_capacity(additional_open) }

    /// 🪞️ [`StoreOwners::prune_resolved_conflicts`].
    #[inline] pub fn prune_resolved_conflicts(&mut self) -> Result<(), VcsError> { self.owners.prune_resolved_conflicts(&mut self.log) }




    /// 🪞️ [`StoreLog::set_merge_policy`].
    #[inline] pub fn set_merge_policy(&mut self, policy: semio_os_spr::MergePolicy) { self.log.set_merge_policy(policy) }

    /// 🪞️ [`StoreLog::messages_for_edit`].
    #[inline] pub fn messages_for_edit(&self, edit_id: &str) -> &[semio_os_spr::MutationMessage] { self.log.messages_for_edit(edit_id) }





}

impl<P, Mutation> ArtifactStore<P, Mutation>
where
    P: semio_os_spr::StoreState,
    Mutation: semio_os_spr::StoreMutationFor<P>,
{



}

impl<P, Mutation> ArtifactStore<P, Mutation>
where
    P: semio_os_spr::StoreState,
    Mutation: semio_os_spr::StoreMutationFor<P>,
{
    /// 🪞️ [`StoreCursor::finish_derived_report_replay`].
    /// 🎁️ Moves the completed original result while preserving all typed source and recipient identity.
    #[inline] pub fn take_derived_report_result(&self,owner:&mut Option<ArtifactDerivedReplay<P,Mutation>>)->Result<EditReplayResult<P,Mutation>,VcsError>{self.cursor.take_derived_report_result(&self.owners,&self.wire,owner)}
}
