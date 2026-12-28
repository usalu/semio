//! 🧯️ Close host, drop and pair merge: the close host, the history finalization and supersede scope, the store drop, the merge by id and the pair merge. See [`super`].

use super::*;
use semio_os_spr::ColdMutation;
use semio_os_store_text_io::text_format::{parse_decoded_document_spr, ParsedDocumentText};
use semio_os_store_engine_close::{StoreCloseAdmission as _, StoreCloseWitness as _};

impl<P, Mutation> ArtifactStoreCloseHost<P, Mutation> for ArtifactStore<P, Mutation>
where
    P: semio_os_spr::StoreState,
    Mutation: semio_os_spr::StoreMutationFor<P>,
{
    fn close_host_member_inbox_capacity(&self) -> usize { self.wire.member_inbox.capacity() }
    fn close_host_member_inbound_active(&self) -> bool { self.wire.member_inbound.is_some() }
    fn close_host_backbone_attached(&self) -> bool { self.wire.backbone.is_some()||!self.wire.original_outbox.terminal_is_empty() }
    fn close_host_prefix_ring_is_empty(&self) -> bool { self.live.prefix_ring.is_empty() }
    fn close_host_snapshot_read_leases(&self) -> &SnapshotReadLeaseRegistryOwner { &self.owners.snapshot_read_leases }
    fn close_host_initial_snapshot_retirement_factory(&self) -> Option<&Arc<dyn ArtifactOwnedValueRetirementFactory<P>>> { self.owners.initial_snapshot_retirement_factory.as_ref() }
    fn snapshot_read_leases_terminal_is_empty(&self) -> bool { ArtifactStore::snapshot_read_leases_terminal_is_empty(self) }
    fn maintenance_retirements_terminal_is_empty(&self) -> bool { ArtifactStore::maintenance_retirements_terminal_is_empty(self) }
    fn maintenance_retirements_step(&mut self, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll { ArtifactStore::maintenance_retirements_step(self, effect) }
    fn close_take_backbone_retirement(&mut self, grant: RetainedCloneGrant) -> Result<(Option<Box<dyn ErasedSnapshotRetirement>>, RetainedCloneProgress), ValueError> { ArtifactStore::close_take_backbone_retirement(self, grant) }
    fn close_cursor_admit(&mut self, phase: ArtifactStoreCursorDisposerPhase, grant: RetainedCloneGrant, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<(Option<Box<dyn ErasedSnapshotRetirement>>, RetainedCloneProgress), semio_framework_value::RetirementPollExit> { self.parts().close_cursor_admit(phase, grant, effect) }
    fn close_cursor_demands(&self, phase: ArtifactStoreCursorDisposerPhase, body: usize) -> Result<semio_framework_value::RetirementDemand, ValueError> { ArtifactStore::close_cursor_demands(self, phase, body) }
    fn owned_roots_terminal_is_empty(&self) -> bool { self.parts_ref().owned_roots_terminal_is_empty() }
}

impl<P, Mutation> ArtifactStore<P, Mutation>
where
    P: PartialEq + semio_os_spr::StoreState,
    Mutation: semio_os_spr::StoreMutationFor<P>,
{
    /// Names which owner keeps this displaced Store's roots from terminal-empty.
    pub fn close_owned_roots_witness(&self) -> String { self.parts_ref().owned_roots_witness() }
    /// 🪞️ [`StoreLive::enable_convergence_early_exit`].
    #[inline] pub fn enable_convergence_early_exit(&mut self) { self.live.enable_convergence_early_exit() }
}

/// 🏁️ How a finished replay's drafts are authored: overwrite them in every alternative and checkpoint containing the
/// operations, supersede them within the existing alternative `alternative_id` only (the line the replay was viewed on — the
/// undo or redo of a finalize), or keep the originals and branch a new alternative `name` at the head that supersedes them.
#[derive(Clone, Debug, PartialEq, Eq,semio_framework_value::RetireOwned)]
pub enum HistoryFinalization {
    Overwrite,
    Scope { alternative_id: String },
    Alternative { name: String },
}

/// ✏️ Where an authored supersession applies: every alternative, one existing alternative, or a new alternative branched at
/// the head.
pub enum SupersedeScope {
    Document,
    Alternative(String),
    NewAlternative(String),
}

impl<P, Mutation> ArtifactStore<P, Mutation>
where
    P: semio_os_spr::StoreState,
    Mutation: semio_os_spr::StoreMutationFor<P>,
{
    pub(super) fn resident_backings_terminal_is_empty(&self) -> bool {
        let (report_messages, report_outbound, report_edit_ids) = self.replay.pending_report.resident_backings();
        self.log.dag.backing_is_empty() && self.log.applied_edit_ids.capacity() == 0 && self.log.redo_edit_ids.capacity() == 0 && self.cursor.revision_accumulator.applied.capacity() == 0 && self.cursor.revision_accumulator.redo.capacity() == 0 && self.owners.displaced_retirements.owners.capacity() == 0 && self.live.prefix_ring.capacity() == 0 && self.wire.member_inbox.capacity() == 0 && self.wire.member_inbound.is_none() && report_messages.capacity() == 0 && report_outbound.capacity() == 0 && report_edit_ids.is_none_or(|ids| ids.capacity() == 0) && self.owners.snapshot_read_leases.empty_backing_demands().is_ok_and(|demand| demand.release_bytes == 0)
    }
}

impl<P, Mutation> ArtifactStore<P, Mutation>
where
    P: semio_os_spr::StoreState,
    Mutation: semio_os_spr::StoreMutationFor<P>,
{
    /// 🪞️ [`StoreOwners::factory_aliases_present`].
    #[inline] pub fn factory_aliases_present(&self) -> bool { self.owners.factory_aliases_present() }
}

impl<P, Mutation> Drop for ArtifactStore<P, Mutation>
where
    P: semio_os_spr::StoreState,
    Mutation: semio_os_spr::StoreMutationFor<P>,
{
    /// 🪦️ Exact terminal-empty shallow-shell witness, strict on the ordinary path — the store must
    /// have been retired down to an empty shell before it may be dropped.
    ///
    /// 🪲️ `|| std::thread::panicking()` is not a weakening of that witness: a `Drop` that panics
    /// while an earlier panic is already unwinding is a double panic, which Rust escalates to
    /// `panic in a destructor during cleanup` / `thread caused non-unwinding panic. aborting.` —
    /// killing the whole test process and erasing libtest's summary for every other test in the
    /// binary. Without this guard ANY failing assertion that still holds a live `ArtifactStore`
    /// reports as a `SIGABRT` with no counts instead of as one ordinary test failure. See
    /// `📓️fable-mcp-artifact-quick-recursion.md` §"the amplifier".
    fn drop(&mut self) {
        let terminal = self.log.envelope_detached
            && self.live.current_detached
            && self.wire.backbone.is_none()
            && self.wire.original_outbox.terminal_is_empty()
            && self.log.dag.terminal_is_empty()
            && self.log.applied_edit_ids.is_empty()
            && self.log.redo_edit_ids.is_empty()
            && self.log.current_checkpoint_id.is_none()
            && self.log.local_actor_id.0.is_empty()
            && self.cursor.revision_accumulator.applied.is_empty()
            && self.cursor.revision_accumulator.redo.is_empty()
            && self.cursor.revision_accumulator.mutation_positions.is_empty()
            && self.cursor.revision_accumulator.indexed_edits.is_empty()
            && self.cursor.revision_accumulator.unit_flags.is_empty()
            && self.live.tail_undo_cache.is_none()
            && self.live.supersessions.is_empty()
            && self.live.prefix_ring.is_empty()
            && self.owners.snapshot_read_leases.terminal_is_empty()
            && self.owners.displaced_retirements.terminal_is_empty()
            && self.owners.owned_disposer.is_none()
            && self.owners.owned_disposer_terminal
            && self.resident_backings_terminal_is_empty()
            && self.owners.snapshot_read_leases.closed()
            && !self.factory_aliases_present()
            && self.owners.factory_retirement_tickets.terminal_is_empty()
            && self.replay.pending_report.is_idle()
            && self.wire.durable_group_root.is_none();
        assert!(terminal || std::thread::panicking(), "artifact store reached Drop without its exact terminal-empty shallow-shell witness");
        unsafe {
            drop(std::mem::ManuallyDrop::take(&mut self.wire.backbone));
            drop(std::mem::ManuallyDrop::take(&mut self.log.dag));
            drop(std::mem::ManuallyDrop::take(&mut self.log.applied_edit_ids));
            drop(std::mem::ManuallyDrop::take(&mut self.log.redo_edit_ids));
            drop(std::mem::ManuallyDrop::take(&mut self.log.current_checkpoint_id));
            drop(std::mem::ManuallyDrop::take(&mut self.log.local_actor_id));
            drop(std::mem::ManuallyDrop::take(&mut self.cursor.revision_accumulator));
            drop(std::mem::ManuallyDrop::take(&mut self.live.tail_undo_cache));
            drop(std::mem::ManuallyDrop::take(&mut self.live.supersessions));
            drop(std::mem::ManuallyDrop::take(&mut self.live.prefix_ring));
            drop(std::mem::ManuallyDrop::take(&mut self.owners.snapshot_retirement_factory));
            drop(std::mem::ManuallyDrop::take(&mut self.owners.initial_snapshot_retirement_factory));
            drop(std::mem::ManuallyDrop::take(&mut self.owners.mutation_retirement_factory));
            drop(std::mem::ManuallyDrop::take(&mut self.owners.snapshot_read_leases));
            drop(std::mem::ManuallyDrop::take(&mut self.owners.displaced_retirements));
            drop(std::mem::ManuallyDrop::take(&mut self.owners.owned_disposer));
            drop(std::mem::ManuallyDrop::take(&mut self.owners.one_item_preparation_factory));
            drop(std::mem::ManuallyDrop::take(&mut self.owners.replay_preparation_factory));
            drop(std::mem::ManuallyDrop::take(&mut self.owners.one_item_wire_preparation_factory));
            drop(std::mem::ManuallyDrop::take(&mut self.owners.factory_retirement_tickets));
            drop(std::mem::ManuallyDrop::take(&mut self.replay.pending_report));
            drop(std::mem::ManuallyDrop::take(&mut self.wire.durable_group_root));
        }
    }
}


impl<P, Mutation> ArtifactStore<P, Mutation>
where
    P: ArtifactPack + semio_os_store_text_io::ArtifactStoreSnapshot + semio_os_spr::StoreState,
    Mutation: semio_os_spr::StoreMutationFor<P>,
{
    /// 🫸️ [`Self::merge_persisted_history`] over the pair's undecoded `.spr` bytes.
    pub async fn merge_persisted_pair(&mut self, pack: &[u8], spr: &[u8]) -> Result<PairMerge, VcsError> where P: Clone, Mutation: Clone + ColdMutation<P> {
        let history = semio_os_spr::decode_history(spr, &semio_os_spr::DecodeOptions::default()).await.map_err(|error| VcsError::Deserialize(error.to_string()))?;
        self.merge_persisted_history(pack, history).await
    }

    /// 🪭️ Merges the event log of a persisted pair — the genesis `pack` and its decoded `history`, another writer's copy of
    /// THIS document — into this live store. Every operation and history transition the store lacks is ingested exactly like
    /// a remote event ([`Self::ingest_remote`]): this replica keeps its head, its own edits and whatever replay is in flight,
    /// and the pair's viewer head is never read — only a cold load ([`parse_document_pack`]) stands where a pair says. A pair
    /// of another document (id, schema or genesis) is refused before anything is parsed: replacing a document is a load, not
    /// a merge. An ingest refusal stops the merge; what was taken before it stays, as with any remote batch (every ingest is
    /// atomic).
    pub async fn merge_persisted_history(&mut self, pack: &[u8], history: semio_os_spr::HistoryLog) -> Result<PairMerge, VcsError> where P: Clone, Mutation: Clone + ColdMutation<P> {
        self.ensure_durable_group_idle()?;
        let other = if history.doc_id != self.log.envelope.id {
            Some(format!("holds document {}, not {}", history.doc_id, self.log.envelope.id))
        } else if history.schema != self.log.envelope.schema {
            Some(format!("holds document {} in schema {}, not {}", history.doc_id, history.schema, self.log.envelope.schema))
        } else {
            (artifact_initial_digest_of_pack(pack) != self.log.initial_digest).then(|| format!("holds document {} begun from another first snapshot than the open one", history.doc_id))
        };
        if let Some(other) = other {
            return Err(VcsError::ValidationFailed(format!("the persisted pair {other}: a merge takes this document's own log only")));
        }
        let ParsedDocumentText { envelope: foreign, snapshot } = parse_decoded_document_spr::<P, Mutation>(pack, history, &semio_os_vcs::io::binary::genesis::ArtifactPackGenesisProducer).await.map_err(|error| VcsError::Deserialize(error.to_string()))?;
        retire_shared_projection::<P, Mutation>(snapshot);
        let mut failure = None;
        let mut events = Vec::new();
        for edit in foreign.vcs.edits.iter() {
            match semio_os_spr::mutation_envelopes_from_edit_since::<P, Mutation>(edit, 0, &ArtifactId(foreign.id.clone()), &SchemaId(foreign.schema.clone())) {
                Ok(envelopes) => events.extend(envelopes),
                Err(error) => {
                    failure = Some(VcsError::Serialize(error.to_string()));
                    break;
                }
            }
        }
        events.extend(foreign.transitions.iter().cloned());
        foreign.retire_unadopted();
        if let Some(error) = failure {
            return Err(error);
        }
        let known: HashSet<MutationId> = self.event_log()?.into_iter().map(|event| event.mutation_id).collect();
        let offered: HashSet<MutationId> = events.iter().map(|event| event.mutation_id.clone()).collect();
        let mut merge = PairMerge { merged: 0, ahead: known.iter().filter(|id| !offered.contains(*id)).count() };
        for event in events.into_iter().filter(|event| !known.contains(&event.mutation_id)) {
            if self.ingest_remote(event).await?.accepted {
                merge.merged += 1;
            }
        }
        Ok(merge)
    }
}
