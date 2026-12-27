//! 🚦️ Engine submit pipeline: planning, committing, history transition refusal and `submit`. See [`super`].

use super::*;

/// 🪪️ Whether `resent` is the edit `applied` records. A resend is re-stamped with its socket's actor and clock, and an
/// envelope rebuilt from a history text names no target, so neither difference makes it another edit.
fn is_same_edit(applied: &protocol::MutationEnvelope, resent: &protocol::MutationEnvelope) -> bool {
    applied.diff == resent.diff && applied.inverse == resent.inverse && applied.dependencies == resent.dependencies && applied.line == resent.line && (resent.target.is_empty() || applied.target == resent.target)
}

/// 🧾️ The per-operation answer for `envelopes`: those named in `committed` were applied by this submit.
fn operation_receipts(envelopes: &[protocol::MutationEnvelope], committed: &HashSet<&str>) -> Vec<OperationReceipt> {
    envelopes.iter().map(|envelope| OperationReceipt { mutation_id: envelope.mutation_id.clone(), outcome: if committed.contains(envelope.mutation_id.0.as_str()) { OperationOutcome::Applied } else { OperationOutcome::AlreadyApplied } }).collect()
}

//#region 🔖️Ids
//#region 🔖️Engine
impl ArtifactEngine {
    /// 🧭️ Plans `envelope` against this engine and the batch so far without applying anything: `None` when it is
    /// already applied (the per-envelope half of the dedupe law), else its decoded entries — values encoded as the state
    /// stores them — with the regions it touches and the conflicts it meets. Refuses an envelope whose dependency is
    /// neither applied, nor earlier in `batch_ids`, nor folded by a durable group decision.
    pub(super) async fn plan_one(&self, envelope: &protocol::MutationEnvelope, batch_ids: &HashSet<String>, written: &mut HashMap<String, protocol::MutationId>) -> Result<Option<PlannedEntries>, DbError> {
        if self.applied.contains_key(&envelope.mutation_id.0) {
            return Ok(None);
        }
        for dependency in &envelope.dependencies {
            if !self.applied.contains_key(&dependency.0) && !batch_ids.contains(&dependency.0) && !self.names_durable_group_operation(&dependency.0) {
                return Err(DbError::InvalidArgument(format!("operation {} depends on unseen operation {}", envelope.mutation_id.0, dependency.0)));
            }
        }
        let entries = diff_entries(&envelope.diff).await?;
        check_len(entries.len() as u64, self.config.limits.max_batch_commands as u64, "db_artifact::diff_entries")?;
        let (touched, conflicts) = self.state.plan_entries(&envelope.mutation_id, &envelope.dependencies, &entries, written)?;
        let entries = entries.into_iter().map(|(path, value)| (path, value.map(|value| store::pack_rt::encode_wire_value(&value)))).collect();
        Ok(Some(PlannedEntries { entries, touched, conflicts }))
    }

    /// ✍️ Applies one planned envelope to the document state and records it as applied.
    pub(super) async fn commit_one(&mut self, envelope: &protocol::MutationEnvelope, entries: Vec<(String, Option<Vec<u8>>)>) -> Result<(), DbError> {
        self.state.apply_entries(&envelope.mutation_id, entries).await?;
        self.applied.insert(envelope.mutation_id.0.clone(), envelope.clone());
        *self.actor_seq.entry(envelope.actor.0.as_str().to_owned()).or_insert(0) += 1;
        Ok(())
    }

    /// 🪪️ The event log's twin of `protocol::fold_history`'s admission, so the log never holds a history transition every
    /// replica refuses: refused before the WAL, whatever the merge policy, with one typed message.
    /// - A payload that does not decode: [`MALFORMED_HISTORY_TRANSITION_CODE`].
    /// - An undo belongs to its author: a `Revert` or `Reinstate` naming an operation this document's log (or an envelope of
    ///   the same batch) records under another actor: [`FOREIGN_HISTORY_TRANSITION_CODE`]. An operation the log does not
    ///   know belongs to anyone (the replicas' fold says the same).
    /// - A `Supersede` has no ownership rule: editing history is non-destructive and reversible, and write permission is the
    ///   security gate's. It must depend on exactly its targets ([`MALFORMED_HISTORY_TRANSITION_CODE`]), and every target
    ///   must be committed, `earlier` in its batch, or folded by a durable group decision ([`UNKNOWN_SUPERSEDE_TARGET_CODE`]).
    ///
    /// 📋️ `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️30/NON-DESTRUCTIVE-HISTORY-EDITING/📋️design.md` §2, §9.1.
    fn history_transition_refusal(&self, envelope: &protocol::MutationEnvelope, batch: &[protocol::MutationEnvelope], earlier: &HashSet<String>) -> Option<protocol::MutationMessage> {
        let transition = match protocol::history_transition_from_envelope(envelope) {
            Ok(Some(transition)) => transition,
            Ok(None) => return None,
            Err(_) => return Some(protocol::MutationMessage::error(MALFORMED_HISTORY_TRANSITION_CODE, MALFORMED_HISTORY_TRANSITION_MESSAGE)),
        };
        match transition {
            protocol::HistoryTransition::Revert { mutation_ids } | protocol::HistoryTransition::Reinstate { mutation_ids } => {
                let author = |id: &protocol::MutationId| self.applied.get(&id.0).map(|applied| &applied.actor).or_else(|| batch.iter().find(|earlier| &earlier.mutation_id == id).map(|earlier| &earlier.actor));
                mutation_ids.iter().any(|id| author(id).is_some_and(|actor| actor != &envelope.actor)).then(|| protocol::MutationMessage::error(FOREIGN_HISTORY_TRANSITION_CODE, FOREIGN_HISTORY_TRANSITION_MESSAGE))
            }
            protocol::HistoryTransition::Supersede(supersede) => {
                let targets = supersede.targets();
                if envelope.dependencies != targets {
                    return Some(protocol::MutationMessage::error(MALFORMED_HISTORY_TRANSITION_CODE, MALFORMED_HISTORY_TRANSITION_MESSAGE));
                }
                targets
                    .into_iter()
                    .find(|target| !self.applied.contains_key(&target.0) && !earlier.contains(&target.0) && !self.names_durable_group_operation(&target.0))
                    .map(|target| protocol::MutationMessage::error(UNKNOWN_SUPERSEDE_TARGET_CODE, UNKNOWN_SUPERSEDE_TARGET_MESSAGE).at([target.0]))
            }
            protocol::HistoryTransition::Commit(_) | protocol::HistoryTransition::Branch { .. } | protocol::HistoryTransition::Checkout { .. } | protocol::HistoryTransition::Repin { .. } | protocol::HistoryTransition::Load(_) | protocol::HistoryTransition::Members { .. } => None,
        }
    }

    /// 👁️ Whether `dependency` names an operation a committed durable group decision folded: the
    /// decision's edit itself, or `<edit>#<position>`.
    fn names_durable_group_operation(&self, dependency: &str) -> bool {
        self.durable_group_edit_ids.contains(dependency) || dependency.rsplit_once('#').is_some_and(|(edit, position)| !position.is_empty() && position.bytes().all(|byte| byte.is_ascii_digit()) && self.durable_group_edit_ids.contains(edit))
    }

    /// 🎯️ Keeps `envelope`'s declared target while its touch is in the recent commit window, so a later
    /// concurrent write can be graded against it; targets that left the window are dropped with it.
    pub(super) fn remember_target(&mut self, envelope: &protocol::MutationEnvelope) {
        if self.recent_targets.len() >= MAX_RECENT_TOUCHES {
            let window: HashSet<&str> = self.recent_touches.iter().map(|touch| touch.command_id.0.as_str()).collect();
            self.recent_targets.retain(|command, _| window.contains(command.as_str()));
        }
        self.recent_targets.insert(envelope.mutation_id.0.clone(), envelope.target.clone());
    }

    /// 🚦️ The full command pipeline: admit → dedupe → base-resolve/deps → authz → validate →
    /// conflict → execute → WAL append → durability → publish → project →
    /// preview-reconcile → live-query notify → receipt.
    ///
    /// Every operation is judged by its own id: a committed one is acknowledged and not applied again, however the rest of
    /// its batch looks, and [`CommandReceipt::operations`] says which was which. A refusal commits nothing of the batch.
    #[allow(clippy::needless_pass_by_value)]
    pub async fn submit(&mut self, batch: CommandBatch, options: SubmitOptions, now_ms: u64) -> Result<CommandReceipt, DbError> {
        check_len(batch.envelopes.len() as u64, self.config.limits.max_batch_commands as u64, "db_artifact::batch_commands")?;
        for envelope in &batch.envelopes {
            if envelope.document_id != self.protocol_document {
                return Err(DbError::InvalidArgument(format!("envelope targets document {:?} but this actor owns {:?}", envelope.document_id, self.protocol_document)));
            }
        }
        let command_id = batch.envelopes.last().expect("CommandBatch::new guarantees at least one envelope").mutation_id.clone();

        let mut named: HashSet<&str> = HashSet::with_capacity(batch.envelopes.len());
        for envelope in &batch.envelopes {
            if !named.insert(envelope.mutation_id.0.as_str()) {
                return Err(DbError::Conflict(format!("mutation id {} appears twice in one batch", envelope.mutation_id.0)));
            }
            if let Some(applied) = self.applied.get(&envelope.mutation_id.0) {
                if !is_same_edit(applied, envelope) {
                    return Err(DbError::Conflict(format!("mutation id {} is already committed with different content", envelope.mutation_id.0)));
                }
            }
        }

        if let Some(group) = batch.atomic_edit() {
            if !group.admits(&batch.envelopes) || batch.envelopes.iter().any(|row| row.diff.schema.0 == DB_PATHMAP_SCHEMA || row.inverse.schema.0 == DB_PATHMAP_SCHEMA) ||
                !matches!(options.durability, DurabilityClass::Fsync | DurabilityClass::Quorum(_)) {
                return Err(DbError::InvalidArgument("original media requires one durable grouped commit".into()));
            }
            let committed = batch.envelopes.iter().filter(|row| self.applied.contains_key(&row.mutation_id.0)).count();
            if let Some(prior) = self.committed_atomic_edits.get(&group.edit_id) {
                if committed != batch.envelopes.len() ||
                    !prior.iter().eq(batch.envelopes.iter().map(|row| &row.mutation_id)) ||
                    batch.envelopes.iter().any(|row| self.applied.get(&row.mutation_id.0) != Some(row)) {
                    return Err(DbError::Conflict("original media edit identity was committed with different rows".into()));
                }
            } else if committed != 0 {
                return Err(DbError::Conflict("original media overlaps an established edit".into()));
            }
        } else if batch.envelopes.iter().any(|row| row.transaction.as_ref().is_some_and(|tx| protocol::atomic_group::is_atomic_backbone_tool(&tx.tool))) {
            return Err(DbError::InvalidArgument("original media rows require authenticated atomic admission".into()));
        }
        if batch.envelopes.iter().all(|envelope| self.applied.contains_key(&envelope.mutation_id.0)) {
            if let Some(cached) = self.applied_receipts.get(&command_id.0) {
                let answered: HashSet<&str> = cached.operations.iter().map(|operation| operation.mutation_id.0.as_str()).collect();
                if named.iter().all(|id| answered.contains(id)) {
                    return Ok(CommandReceipt { operations: operation_receipts(&batch.envelopes, &HashSet::new()), ..cached.clone() });
                }
            }
        }

        if self.index_backlog.pending() > INDEX_BACKLOG_ENTRIES_MAX {
            if let Err(error) = self.maintain_index().await {
                return Err(DbError::Unavailable(format!("index backlog of {} entries cannot be written: {error}", self.index_backlog.pending())));
            }
        }

        let fresh = batch.envelopes.iter().filter(|envelope| !self.applied.contains_key(&envelope.mutation_id.0)).count();
        if fresh != 0 && (self.applied.len() + fresh) as u64 > self.config.limits.max_document_operations {
            return Err(DbError::Rejected { policy: options.policy, worst: semio_framework_diagnostic::Severity::Error, messages: vec![protocol::MutationMessage::error("history.hub-full", "the document holds as many operations as a replica can")] });
        }

        let mut batch_ids: HashSet<String> = HashSet::new();
        let mut written: HashMap<String, protocol::MutationId> = HashMap::new();
        let mut planned: Vec<(&protocol::MutationEnvelope, PlannedEntries)> = Vec::new();
        let mut commands: Vec<Vec<u8>> = Vec::new();
        for envelope in &batch.envelopes {
            if self.applied.contains_key(&envelope.mutation_id.0) {
                batch_ids.insert(envelope.mutation_id.0.clone());
                continue;
            }

            let principal = db_security::Principal::new(envelope.actor.clone(), db_security::TenantId::from("default"), vec!["member".to_string()]);
            self.config.security.admit_commands(&principal, &db_security::TenantId::from("default"), &envelope.document_id, &db_security::DocumentLane::Root { parent: envelope.document_id.clone() }, None, &envelope.diff.schema.0, &[(&envelope.actor, &envelope.mutation_id)], now_ms).await?;
            if let Some(refusal) = self.history_transition_refusal(envelope, &batch.envelopes, &batch_ids) {
                return Err(DbError::Rejected { policy: options.policy, worst: semio_framework_diagnostic::Severity::Error, messages: vec![refusal] });
            }

            let mut envelope_bytes = Vec::new();
            protocol::encode_envelope(envelope, &mut envelope_bytes);
            check_len(envelope_bytes.len() as u64, self.config.limits.max_command_bytes, "db_artifact::envelope_bytes")?;

            let plan = self.plan_one(envelope, &batch_ids, &mut written).await?;
            batch_ids.insert(envelope.mutation_id.0.clone());
            if let Some(plan) = plan {
                planned.push((envelope, plan));
                commands.push(envelope_bytes);
            }
        }

        if batch.atomic_edit().is_some() && !planned.is_empty() && planned.len() != batch.envelopes.len() {
            return Err(DbError::Conflict("original media cannot publish a partial edit".into()));
        }
        if planned.is_empty() {
            let operations = operation_receipts(&batch.envelopes, &HashSet::new());
            return Ok(CommandReceipt { command_id, frontier: self.frontier.clone(), durability: options.durability, conflicts: Vec::new(), state_hash: Some(self.state.content_hash().await?), messages: Vec::new(), operations });
        }

        let batch_touches: Vec<db_conflict::CommandTouch> = planned.iter().map(|(envelope, plan)| command_touch(envelope, &plan.touched)).collect();
        let mut messages: Vec<protocol::MutationMessage> = Vec::new();
        for (index, (envelope, _)) in planned.iter().enumerate() {
            for unseen in unseen_concurrent_writes(&self.recent_touches, &batch_touches[..index], &batch_touches[index], envelope) {
                let unseen_target = self.recent_targets.get(&unseen.command_id.0).map(Vec::as_slice).or_else(|| planned[..index].iter().find(|(earlier, _)| earlier.mutation_id == unseen.command_id).map(|(earlier, _)| earlier.target.as_slice())).unwrap_or(&[]);
                messages.extend(grade_concurrent_write(&batch_touches[index], &envelope.target, unseen, unseen_target).await);
            }
        }
        if let Some(worst) = protocol::worst_level(&messages) {
            if options.policy.rejects(worst) {
                return Err(DbError::Rejected { policy: options.policy, worst, messages });
            }
        }

        let head_seq = self.frontier.head_seq.checked_add(planned.len() as u64).ok_or(DbError::LimitExceeded("db_artifact::head_seq"))?;
        let mut records = db_wal_log::WalRecordBatch::new();
        if let Some(group) = batch.atomic_edit() {
            let body = group.encode().map_err(|message| DbError::InvalidArgument(message.into()))?;
            let cancelled = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
            let mut control = db_wal_log::WalCursorControl::new(cancelled, std::time::Instant::now() + std::time::Duration::from_secs(30), 4096)?;
            let descriptor = admit_wal_bytes(body, protocol::atomic_hub::MAX_ATOMIC_WAL_DESCRIPTOR_BYTES as u64, &mut control).await?;
            push_wal_record(&mut records, db_wal_log::WalRecord::Outbox(descriptor), &mut control).await?;
        }
        let _ = records.push(db_wal_log::WalRecord::Frontier(Frontier { document: self.document.clone(), head_seq, commit_seq: self.frontier.commit_seq + 1, chain_hash: [0; 32], epoch: self.frontier.epoch }));
        if let Err(error) = self.wal.preflight_submit(&commands, &records) {
            close_wal_record_batch(&mut records).await?;
            return Err(error);
        }
        let _ = records.close_step()?;
        let wal_facet = self.storage.wal().await;
        let writable = self.wal.begin_write(&wal_facet).await;
        drop(wal_facet);
        if let Err(error) = writable {
            close_wal_record_batch(&mut records).await?;
            return Err(error);
        }

        let mut touched_all = db_state::TouchedSet::new();
        let mut conflicts_all: Vec<ConflictRecord> = Vec::new();
        let mut applied_actor_seqs: Vec<u64> = Vec::with_capacity(planned.len());
        let mut newly_applied: Vec<(&protocol::MutationEnvelope, db_state::TouchedSet)> = Vec::with_capacity(planned.len());
        let grouped = batch.atomic_edit().is_some();
        for (envelope, plan) in planned {
            if grouped {
                if !plan.entries.is_empty() {
                    close_wal_record_batch(&mut records).await?;
                    return Err(DbError::Internal("original media may only stage registered semantic rows".into()));
                }
            } else {
                self.commit_one(envelope, plan.entries).await?;
                applied_actor_seqs.push(*self.actor_seq.get(envelope.actor.0.as_str()).unwrap_or(&0));
            }
            for region in &plan.touched.regions {
                touched_all.record(region.clone());
            }
            conflicts_all.extend(plan.conflicts);
            newly_applied.push((envelope, plan.touched));
        }

        let state_hash = match self.state.content_hash().await {
            Ok(hash) => hash,
            Err(error) => {
                close_wal_record_batch(&mut records).await?;
                return Err(error);
            }
        };
        let new_frontier = Frontier { document: self.document.clone(), head_seq, commit_seq: self.frontier.commit_seq + 1, chain_hash: state_hash.0, epoch: self.frontier.epoch };
        let _ = records.push(db_wal_log::WalRecord::Frontier(new_frontier.clone()));

        let wal_facet = self.storage.wal().await;
        let appended = self.wal.submit(&wal_facet, &commands, &records, options.durability, now_ms).await;
        drop(wal_facet);
        close_wal_record_batch(&mut records).await?;
        let appended = appended?;
        if grouped {
            for (envelope, _) in &newly_applied {
                self.applied.insert(envelope.mutation_id.0.clone(), (*envelope).clone());
                let ordinal = self.actor_seq.entry(envelope.actor.0.as_str().to_owned()).or_insert(0);
                *ordinal += 1;
                applied_actor_seqs.push(*ordinal);
            }
            let group = batch.atomic_edit().expect("admitted original semantic group");
            self.committed_atomic_edits.insert(group.edit_id.clone(), batch.envelopes.iter().map(|row| row.mutation_id.clone()).collect());
            self.head_edit_id = Some(protocol::MutationId(group.edit_id.clone()));
        }
        for (envelope, _) in &newly_applied {
            self.remember_target(envelope);
        }
        for touch in batch_touches {
            remember_recent_touch(&mut self.recent_touches, touch);
        }
        for (envelope, _) in &newly_applied {
            self.config.security.record_committed(&db_security::DocumentLane::Root { parent: envelope.document_id.clone() }, None, &[(&envelope.actor, &envelope.mutation_id)], now_ms);
        }
        drop(records);
        self.frontier = new_frontier.clone();

        let base_seq = self.frontier.head_seq - newly_applied.len() as u64;
        let queued = ArtifactIndexWatermarks::default();
        for (offset, ((envelope, _), actor_seq)) in newly_applied.iter().zip(&applied_actor_seqs).enumerate() {
            let seq = base_seq + offset as u64 + 1;
            let location = db_index::RecordLocation { segment: appended.segment_index, offset: seq, len: 1 };
            self.index_backlog.queue_command(&queued, seq, location, to_core_actor_id(&envelope.actor).await, *actor_seq);
        }
        self.index_backlog.queue_frontier(&queued, &new_frontier);

        let projection_classes = (self.config.projections)();
        if !projection_classes.is_empty() && !grouped {
            let index_facet = self.storage.index().await;
            let engine = db_projection::ProjectionEngine::new(&index_facet, self.document.clone(), projection_classes).await?;
            for (offset, (envelope, touched)) in newly_applied.iter().enumerate() {
                engine.apply_envelope(base_seq + offset as u64 + 1, envelope, touched).await?;
            }
        }

        self.previews.reconcile_with(&db_preview::LandedCommand { frontier: new_frontier.clone(), touched: touched_all }, &db_preview::DbConflictOracle::default());
        let committed: HashSet<&str> = newly_applied.iter().map(|(envelope, _)| envelope.mutation_id.0.as_str()).collect();
        if !grouped {
            self.head_edit_id = newly_applied.last().map(|(envelope, _)| envelope.mutation_id.clone());
        }

        let _ = self.refresh_live_queries().await;

        let operations = operation_receipts(&batch.envelopes, &committed);
        let commits_command = committed.contains(command_id.0.as_str());
        let receipt = CommandReceipt { command_id, frontier: new_frontier, durability: options.durability, conflicts: conflicts_all, state_hash: Some(state_hash), messages, operations };
        if commits_command {
            self.remember_receipt(&receipt);
        }
        Ok(receipt)
    }

}
//#endregion 🔖️Engine
//#endregion 🔖️Ids
