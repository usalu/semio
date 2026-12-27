//! 🚦️ Cursor admission, dispatch and apply batch: the cursor close admission, the structural owner checks, the dispatch of commands, the apply batch, the transition installs and the inner dispatch. See [`super`].

use super::*;
use semio_os_spr::ColdMutation;

impl<P, Mutation> ArtifactStore<P, Mutation>
where
    P: semio_os_spr::StoreState,
    Mutation: semio_os_spr::StoreMutationFor<P>,
{
    pub(super) fn close_structural_owners_terminal_is_empty(&self) -> bool {
        let envelope_shell_is_empty = self.log.envelope_detached
            || (self.log.envelope.conflicts.is_empty()
                && self.log.envelope.transitions.is_empty()
                && self.log.envelope.vcs.edits.is_empty()
                && self.log.envelope.vcs.changes.is_empty()
                && self.log.envelope.vcs.checkpoints.is_empty()
                && self.log.envelope.vcs.alternatives.is_empty()
                && self.log.envelope.edit_messages.is_empty()
                && self.log.envelope.lanes.is_empty());
        let runtime_shell_is_empty = self.wire.backbone.is_none()
            && self.wire.member_inbox.capacity() == 0
            && self.wire.member_inbound.is_none()
            && self.replay.pending_report.is_idle()
            && self.live.supersessions.is_empty()
            && self.live.prefix_ring.is_empty();
        envelope_shell_is_empty && runtime_shell_is_empty && self.wire.durable_group_root.is_none() && self.log.dag.terminal_is_empty() && self.owners.displaced_retirements.terminal_is_empty()
    }

    pub fn owned_roots_terminal_is_empty(&self) -> bool {
        self.live.current_detached
            && self.log.envelope_detached
            && self.wire.durable_group_root.is_none()
            && self.live.tail_undo_cache.is_none()
            && self.live.prefix_ring.is_empty()
            && self.snapshot_read_leases_terminal_is_empty()
            && self.close_structural_owners_terminal_is_empty()
    }

    pub fn advance_apply_batch(&mut self, publication: &mut ArtifactStoreBatchPublication<P, Mutation>,  body:usize, grant: ArtifactStoreOneItemGrant, receiving:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>) -> Result<ArtifactStoreOneItemAdvance, VcsError>
    where
        P: Sync,
    {
        self.advance_apply_batch_with_turn_ceiling(publication, body, grant, grant.retained_grant(), receiving)
    }

    /// 📏️ Supplies the whole issued turn for admission and the spendable remainder for effects.
    pub fn advance_apply_batch_with_turn_ceiling(
        &mut self, publication: &mut ArtifactStoreBatchPublication<P, Mutation>, body: usize,
        grant: ArtifactStoreOneItemGrant, turn_ceiling: semio_framework_value::RetainedCloneGrant,
        receiving: &mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,
    ) -> Result<ArtifactStoreOneItemAdvance, VcsError> {
        semio_os_store_engine_bundle::advance_apply_batch(&mut self.parts(), publication, body, grant, turn_ceiling, receiving)
    }
}

impl<P, Mutation> ArtifactStore<P, Mutation>
where
    P: semio_os_spr::StoreState,
    Mutation: semio_os_spr::StoreMutationFor<P>,
{
    pub async fn fold_history<I, S>(envelope: &ArtifactEnvelope<P, Mutation>, applied_edit_ids: I, supersessions: &EffectiveSupersessions) -> Result<P, VcsError>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    Mutation: semio_os_spr::ColdMutation<P>, {
        fold_history(envelope, applied_edit_ids, supersessions).await
    }

    /// 🪞️ Delegates to [`semio_os_store_engine_bundle::edits_for_ids`]: the strict id-to-edit resolution of the merge.
    #[inline]
    pub fn edits_for_ids(ids: &[String], edits: &HashMap<String, Edit<Mutation>>) -> Result<Vec<Edit<Mutation>>, VcsError> {
        semio_os_store_engine_bundle::edits_for_ids(ids, edits)
    }

    /// 🌀️ The unawaited future borrows `command`, which is then moved into `dispatch_inner`
    /// below — awaited immediately instead of deferred to avoid a move-while-borrowed (E0505).
    ///
    /// Undo/redo shrink `applied_edit_ids`; Apply/AppendTransaction append past `before`; a merge that
    /// rebased mid-history overrides this tail-diff guess via `PendingCommandReport::declare_edit_ids`.
    pub async fn dispatch(&mut self, command: ArtifactCommand<Mutation>, identity: &mut EntityIdentityAuthority<'_>) -> Result<CommandReceipt, VcsError>
    where
        P:  Clone + Sync,
     Mutation: ColdMutation<P> ,
    {
        self.ensure_durable_group_idle()?;
        self.pump().await?;
        let projection_cause = command.projection_cause().await;
        let before = self.log.applied_edit_ids.len();
        self.begin_command_report().await?;
        self.dispatch_inner(command, identity).await?;
        self.cursor.last_projection_cause = projection_cause;
        let _queued = self.flush_outbound().await;
        let (edit_ids, messages, worst) = self.replay.pending_report.take_receipt(|| if self.log.applied_edit_ids.len() >= before { self.log.applied_edit_ids.cloned_from(before) } else { Vec::new() });
        Ok(CommandReceipt { edit_ids, generation: self.generation(), messages, worst })
    }

    /// 🧷️ Commits this document's share of a composed checkpoint: its pending edits, or a baseline over the current head when only other documents of the composition changed, so every document has a position to go back to.
    pub async fn dispatch_composed_checkpoint(&mut self, message: Option<String>, authors: Vec<Author>, identity: &mut EntityIdentityAuthority<'_>) -> Result<CommandReceipt, VcsError>
    where
        P:  Clone + Sync,
     Mutation: ColdMutation<P> ,
    {
        let pending = semio_os_store_engine_core::lifted_document_materialize::uncommitted_edit_ids(&self.log.envelope, &*self.log.applied_edit_ids).await;
        if !pending.is_empty() || self.log.envelope.open_transaction.is_some() || self.local_step_pending() {
            return self.dispatch(ArtifactCommand::CommitCheckpoint { message, authors }, identity).await;
        }
        self.ensure_durable_group_idle()?;
        self.pump().await?;
        self.begin_command_report().await?;
        self.commit_baseline_checkpoint(message, authors, identity).await?;
        self.cursor.last_projection_cause = Some(ArtifactProjectionCause::Checkpoint);
        let _queued = self.flush_outbound().await;
        let (edit_ids, messages, worst) = self.replay.pending_report.take_receipt(Vec::new);
        Ok(CommandReceipt { edit_ids, generation: self.generation(), messages, worst })
    }

    pub async fn dispatch_apply_exact(&mut self, mutations: Vec<Mutation>, identity: &mut EntityIdentityAuthority<'_>) -> Result<CommandReceipt, VcsError>
    where
        P:  Clone + Sync,
     Mutation: ColdMutation<P> ,
    {
        self.ensure_durable_group_idle()?;
        self.pump().await?;
        let before = self.log.applied_edit_ids.len();
        self.begin_command_report().await?;
        self.apply_command(mutations, HistoryLane::Document, None, identity).await?;
        self.cursor.last_projection_cause = Some(ArtifactProjectionCause::Apply);
        let _queued = self.flush_outbound().await;
        let (edit_ids, messages, worst) = self.replay.pending_report.take_receipt(|| self.log.applied_edit_ids.cloned_from(before));
        Ok(CommandReceipt { edit_ids, generation: self.generation(), messages, worst })
    }

}

impl<P, Mutation> ArtifactStore<P, Mutation>
where
    P: semio_os_spr::StoreState,
    Mutation: semio_os_spr::StoreMutationFor<P>,
{
    /// 🪞️ Delegates to [`semio_os_store_engine_bundle::advance_apply_batch`]: advances at most one preparation, fold, cursor, preflight or atomic move-publication unit of the batched publication.
    #[inline]



    pub async fn apply_one(&mut self, expected_generation: u64, mutation: Mutation, lane: HistoryLane, identity: &mut EntityIdentityAuthority<'_>) -> Result<(CommandReceipt, LaneItemReceipt), VcsError>
    where
        P: Sync,
         Mutation: ColdMutation<P>,
{
        self.ensure_durable_group_idle()?;
        self.pump().await?;
        if self.cursor.generation != expected_generation {
            return Err(VcsError::ValidationFailed("one-item publication generation is stale".to_string()));
        }
        let generation_before = self.cursor.generation;
        self.begin_command_report().await?;
        let before = self.log.applied_edit_ids.len();
        self.apply_command(vec![mutation], lane, None, identity).await?;
        self.cursor.last_projection_cause = Some(ArtifactProjectionCause::Apply);
        let _queued = self.flush_outbound().await;
        let (edit_ids, messages, worst) = self.replay.pending_report.take_receipt(|| self.log.applied_edit_ids.cloned_from(before));
        let receipt = CommandReceipt { edit_ids, generation: self.cursor.generation, messages, worst };
        Ok((receipt, LaneItemReceipt { generation_before, generation_after: self.cursor.generation }))
    }

    /// 🧾️ Opens a command's report. Events an attached backbone has not taken yet move into it, so a connection shortage
    /// delays them without losing them.
    async fn begin_command_report(&mut self) -> Result<(), VcsError> {
        let _queued = self.flush_outbound().await;
        let unsent = if self.wire.backbone.is_some() { self.replay.pending_report.take_outbound() } else { Vec::new() };
        self.replace_pending_report_retained(PendingCommandReport::default())?;
        self.replay.pending_report.author_outbound(unsent);
        Ok(())
    }

    /// ⏸️ Takes the backbone away, so the events authored until [`Self::release_announcements`] leave in one batch.
    pub fn hold_announcements(&mut self) -> Option<Backbones> {
        self.wire.backbone.take()
    }

    /// ▶️ Returns the backbone [`Self::hold_announcements`] took.
    pub fn release_announcements(&mut self, held: Option<Backbones>) -> Result<(), VcsError> {
        match held {
            Some(backbone) => self.replace_backbone_retained(Some(backbone)),
            None => Ok(()),
        }
    }

    /// 🪆️ Records what the composed members gained in one gesture as one transition of this log and queues it for the
    /// next announcement. The fold ignores it, so the projection, its revision and the tail steps stay as they are.
    pub fn record_member_events(&mut self, members: Vec<semio_os_spr::MemberEvent>) -> Result<Option<MutationId>, VcsError> {
        if members.is_empty() {
            return Ok(None);
        }
        let mut timestamp = self.log.clock;
        timestamp.tick(now_ms());
        let envelope = self.transition_envelope(&semio_os_spr::HistoryTransition::Members { members }, Vec::new(), Vec::new(), timestamp);
        self.log.admit_history_shape(std::slice::from_ref(&envelope))?;
        let identity = envelope.mutation_id.clone();
        let frontier = self.live.fold_frontier.map(|frontier| frontier.max(envelope.timestamp.cmp_key()));
        self.insert_transition(envelope.clone());
        self.live.fold_frontier = frontier;
        self.log.dag.seed_applied(identity.clone()).map_err(|error| VcsError::ValidationFailed(error.to_string()))?;
        self.log.clock = timestamp;
        self.replay.pending_report.author_outbound([envelope]);
        Ok(Some(identity))
    }

    /// 📤️ Hands the events this store authored and has not announced to a caller that owns the transport: the composed
    /// member half of [`Self::flush_outbound`], for undo and redo of a member.
    pub fn take_unsent_events(&mut self) -> Vec<u8> {
        let unsent = self.replay.pending_report.take_outbound();
        if unsent.is_empty() { Vec::new() } else { semio_os_spr::encode_envelopes(&unsent) }
    }

    /// 🖋️ Authors one local history transition: stamps it on this replica's clock, records it
    /// in the event log, and materializes the projection through the same fold remote transitions
    /// take. The caller's dispatch announces it outbound with every other new event.
    pub(super) async fn commit_transition(&mut self, transition: semio_os_spr::HistoryTransition, dependencies: Vec<MutationId>) -> Result<(), VcsError> where Mutation: semio_os_spr::ColdMutation<P> {
        let listed = match &transition {
            semio_os_spr::HistoryTransition::Revert { mutation_ids } | semio_os_spr::HistoryTransition::Reinstate { mutation_ids } => mutation_ids.len(),
            semio_os_spr::HistoryTransition::Commit(checkpoint) => checkpoint.mutation_ids.len(),
            semio_os_spr::HistoryTransition::Supersede(supersede) => supersede.inputs.len(),
            _ => 0,
        };
        if listed.max(dependencies.len()) > semio_os_spr::ProtocolLimits::default().max_op_count_per_edit as usize {
            return Err(VcsError::ValidationFailed("EN This history step names more changes than a saved document can hold. Nothing was changed. / DE Dieser Verlaufsschritt nennt mehr Änderungen, als ein gespeichertes Dokument aufnehmen kann. Nichts wurde geändert.".to_string()));
        }
        let mut timestamp = self.log.clock;
        timestamp.tick(now_ms());
        let envelope = self.transition_envelope(&transition, dependencies, Vec::new(), timestamp);
        self.install_transitions(vec![envelope], timestamp, None).await
    }

    /// 🏗️ Records locally authored transition envelopes and materializes the projection once — adopting `replayed` when it
    /// is the Report replay of exactly the resulting log, replaying otherwise (under [`Self::defer_local_replays`] a replay
    /// longer than one budget waits for later turns). All of them leave in this dispatch's outbound batch, or none is
    /// recorded.
    pub(super) async fn install_transitions(&mut self, envelopes: Vec<semio_os_spr::MutationEnvelope>, clock: HybridLogicalTimestamp, replayed: Option<EditReplayResult<P, Mutation>>) -> Result<(), VcsError> where P: Clone, Mutation: ColdMutation<P> {
        if let Err(error) = self.admit_history_shape(&envelopes).and_then(|()| self.log.admit_transition_room(envelopes.len())) {
            if let Some(replayed) = replayed {
                let _ = self.retire_replay_result(replayed);
            }
            return Err(error);
        }
        if let (None, [envelope]) = (&replayed, envelopes.as_slice()) {
            if let Some(step) = self.tail_step(envelope) {
                let envelope = envelopes.into_iter().next().expect("one tail-step envelope");
                return self.adopt_tail_step(step, envelope, clock);
            }
        }
        let envelopes = match replayed {
            Some(_) => envelopes,
            None => match self.defer_local_step(PendingLocalStep { envelopes, head: self.viewer_head_now(), finalizing: false }, clock).await? {
                Some(step) => step.envelopes,
                None => return Ok(()),
            },
        };
        let identities: Vec<MutationId> = envelopes.iter().map(|envelope| envelope.mutation_id.clone()).collect();
        for envelope in &envelopes {
            self.insert_transition(envelope.clone());
        }
        let projected = match replayed {
            Some(result) => self.reproject_replayed(result),
            None => self.reproject().await,
        };
        if let Err(error) = projected {
            drop(self.log.envelope.transitions.extract_if(|known|identities.contains(&known.mutation_id)).map_err(|_|VcsError::HistoryReplaying)?);
            return Err(error);
        }
        for identity in identities {
            self.log.dag.seed_applied(identity).map_err(|error| VcsError::ValidationFailed(error.to_string()))?;
        }
        self.log.clock = clock;
        self.replay.pending_report.author_outbound(envelopes);
        self.bump()
    }

    /// ⚡️ Adopts a tail step ([`Self::tail_step`]) without folding the log: projects through the tail snapshot or the nearest
    /// retained prefix folded forward (undo), or the edit's effective forwards folded onto the head (redo), records `envelope`,
    /// moves the edit between the stacks and keeps the prefixes it folded through. The edit's inverse and messages stand — its
    /// base is the projection it was last replayed on — and the announcement leaves in this dispatch's outbound batch.
    fn adopt_tail_step(&mut self, step: TailStep, envelope: semio_os_spr::MutationEnvelope, clock: HybridLogicalTimestamp) -> Result<(), VcsError> where P: Clone, Mutation: ColdMutation<P> {
        let key = envelope.timestamp.cmp_key();
        let (projection, tail, recorded) = match step {
            TailStep::Undo => {
                let (base, recorded) = self.live_prefix_state(self.log.applied_edit_ids.len() - 1)?;
                (base, None, recorded)
            }
            TailStep::Redo => {
                let edit_id = self.log.redo_edit_ids.last().expect("a redo tail step names the redo top").clone();
                let edit = self.log.envelope.vcs.edits.find_near(|edit| edit.id == edit_id).ok_or_else(|| VcsError::UnknownEdit(edit_id.clone()))?;
                let pre = Arc::clone(&*self.live.current);
                let mut next = Arc::clone(&pre);
                fold_effective_edit(&mut next, edit, &self.log.envelope.schema, &self.live.supersessions, usize::MAX);
                (next, Some((edit_id, pre)), Vec::new())
            }
        };
        if let Err(error) = self.owners.displaced_retirements.reserve(REPROJECTION_OWNER_SLOTS + 2 * recorded.len()) {
            retire_shared_projection::<P, Mutation>(projection);
            if let Some((_, snapshot)) = tail {
                retire_shared_projection::<P, Mutation>(snapshot);
            }
            for (_, _, snapshot) in recorded {
                retire_shared_projection::<P, Mutation>(snapshot);
            }
            return Err(error);
        }
        match step {
            TailStep::Undo => {
                self.replace_current_retained(projection)?;
                self.replace_tail_undo_cache_retained(tail)?;
                let edit_id = self.pop_applied_edit_id().expect("an undo tail step pops the applied tail");
                self.push_redo_edit_id(edit_id);
            }
            TailStep::Redo => {
                self.replace_tail_undo_cache_retained(tail)?;
                self.replace_current_retained(projection)?;
                let edit_id = self.pop_redo_edit_id().expect("a redo tail step pops the redo top");
                self.push_applied_edit_id(edit_id);
            }
        }
        self.admit_prefix_snapshots(recorded)?;
        self.insert_transition(envelope.clone());
        self.live.fold_frontier = Some(key);
        self.log.dag.seed_applied(envelope.mutation_id.clone()).map_err(|error| VcsError::ValidationFailed(error.to_string()))?;
        self.log.clock = clock;
        self.replay.pending_report.author_outbound(std::iter::once(envelope));
        self.bump()?;
        self.live.tail_step_generation = Some(self.cursor.generation);
        Ok(())
    }

    /// 🛤️ Same edit-recording path as `Apply`, tagging the fresh edit into `lane` instead of
    /// the implicit `Document` default — see `HistoryLane`'s doc.
    pub(super) async fn dispatch_inner(&mut self, command: ArtifactCommand<Mutation>, identity: &mut EntityIdentityAuthority<'_>) -> Result<(), VcsError>
    where
        P:  Clone + Sync,
     Mutation: ColdMutation<P> ,
    {
        let shape = self.log.envelope.history_shape;
        if let Some(kind) = command.history_transition_kinds().iter().copied().find(|kind| !shape.admits(*kind)) {
            if let ArtifactCommand::Supersede { inputs, .. } | ArtifactCommand::CreateAlternativeWithSupersede { inputs, .. } = command {
                retire_supersede_inputs::<P, Mutation>(inputs);
            }
            return Err(VcsError::HistoryShape { shape, kind });
        }
        if let Some(open) = self.log.envelope.open_transaction.as_ref() {
            let admitted = match &command {
                ArtifactCommand::AppendTransaction { transaction, .. } => transaction.id == open.transaction.id,
                ArtifactCommand::CommitTransaction { .. } | ArtifactCommand::AbortTransaction { .. } | ArtifactCommand::IngestRemote { .. } | ArtifactCommand::SetMergePolicy { .. } => true,
                _ => false,
            };
            if !admitted {
                let transaction_id = open.transaction.id.clone();
                retire_command::<P, Mutation>(command);
                return Err(VcsError::TransactionOpen { transaction_id });
            }
        }
        if command.moves_history() && self.local_step_pending() {
            retire_command::<P, Mutation>(command);
            return Err(VcsError::HistoryReplaying);
        }
        match command {
            ArtifactCommand::Undo => self.undo_with_policy(UndoPolicy::TransformAgainstConcurrent, None, identity).await,
            ArtifactCommand::UndoWithPolicy { policy, semantic_command } => self.undo_with_policy(policy, semantic_command, identity).await,
            ArtifactCommand::Redo => {
                let position = self.redo_position(|lane| lane == HistoryLane::Document).ok_or(VcsError::NothingToRedo)?;
                self.redo_lane_position(position).await
            }
            ArtifactCommand::UndoInLane { lane } => {
                let position = self.log.applied_edit_ids.iter().rposition(|id| self.edit_is_local(id) && self.edit_lane(id) == lane).ok_or(VcsError::NothingToUndo)?;
                self.undo_lane_position(position).await
            }
            ArtifactCommand::RedoInLane { lane } => {
                let position = self.redo_position(|edit_lane| edit_lane == lane).ok_or(VcsError::NothingToRedo)?;
                self.redo_lane_position(position).await
            }
            ArtifactCommand::CommitCheckpoint { message, authors } => self.commit_pending_checkpoint(message, authors, identity).await,
            ArtifactCommand::CreateAlternative { name } => {
                if self.log.envelope.vcs.checkpoints.is_empty() {
                    if semio_os_store_engine_core::lifted_document_materialize::uncommitted_edit_ids(&self.log.envelope, &*self.log.applied_edit_ids).await.is_empty() {
                        self.commit_baseline_checkpoint(None, Vec::new(), identity).await?;
                    } else {
                        self.commit_pending_checkpoint(None, Vec::new(), identity).await?;
                    }
                }
                let checkpoint_id = (*self.log.current_checkpoint_id).clone().or_else(|| self.log.envelope.vcs.checkpoints.last().map(|checkpoint| checkpoint.id.clone())).ok_or(VcsError::NoCheckpoint)?;
                let alternative_id = identity.encode(|control|mint_alternative_id(&name, std::slice::from_ref(&checkpoint_id), control))?;
                if self.log.envelope.vcs.alternatives.iter().any(|alternative| alternative.id == alternative_id) {
                    return Err(VcsError::ValidationFailed(format!("alternative {alternative_id} already exists")));
                }
                let dependencies = self.checkpoint_origin(&checkpoint_id).into_iter().collect();
                self.commit_transition(semio_os_spr::HistoryTransition::Branch { alternative_id: alternative_id.clone(), name, checkpoint_id }, dependencies).await?;
                self.log.envelope.active_alternative_id = Some(alternative_id);
                self.log.envelope.viewer_checkpoint_id = None;
                self.reproject().await?;
                self.bump()
            }
            ArtifactCommand::SwitchAlternative { alternative_id } => self.switch_local_alternative(alternative_id).await,
            ArtifactCommand::CheckoutCheckpoint { checkpoint_id } => self.checkout_local_checkpoint(checkpoint_id).await,
            ArtifactCommand::Apply { mutations, transaction } => self.apply_command(mutations, HistoryLane::Document, transaction, identity).await,
            ArtifactCommand::ApplyInLane { mutations, lane, transaction } => self.apply_command(mutations, lane, transaction, identity).await,
            ArtifactCommand::IngestRemote { envelope } => {
                let report = self.ingest_remote(envelope).await?;
                self.absorb_merge_report(&report);
                Ok(())
            }
            ArtifactCommand::PruneDrafts => Err(VcsError::ValidationFailed("draft pruning is not implemented by ArtifactStore; no draft history was removed".to_string())),
            ArtifactCommand::SetMergePolicy { policy } => {
                self.log.merge_policy = policy;
                Ok(())
            }
            ArtifactCommand::ResolveConflict { conflict_id, resolution } => {
                let report = self.resolve_conflict(&conflict_id, resolution).await?;
                self.absorb_merge_report(&report);
                Ok(())
            }
            ArtifactCommand::Supersede { scope, inputs } => self.supersede_command(scope, inputs, identity).await,
            ArtifactCommand::CreateAlternativeWithSupersede { name, inputs } => self.create_alternative_with_supersede(name, inputs, identity).await,
            ArtifactCommand::AppendTransaction { mutations, transaction } => self.append_transaction(mutations, transaction, identity).await,
            ArtifactCommand::CommitTransaction { transaction_id } => self.commit_open_transaction(&transaction_id),
            ArtifactCommand::AbortTransaction { transaction_id } => self.abort_open_transaction(&transaction_id),
        }
    }

}
