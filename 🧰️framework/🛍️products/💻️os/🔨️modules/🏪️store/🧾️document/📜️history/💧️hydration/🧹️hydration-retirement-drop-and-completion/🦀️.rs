//! 🧹️ Hydration retirement, drop and completion: the remaining hydration operations, the erased snapshot retirement, the drop and the completed hydration accessors. See [`super`].

use super::*;

/// 🪙️ Folds one effect-shaped owner poll into the close outcome its caller settles; the typed cause stays with the owner's own failure slot.
fn poll_outcome<T>(poll:semio_framework_value::RetainedWorkPoll<T,semio_framework_value::OriginalRetirementFailure>,step:impl FnOnce(T)->RetainedCloneStep)->semio_framework_value::RetainedWorkOutcome{match poll{semio_framework_value::RetainedWorkPoll::Complete(turn)=>semio_framework_value::RetainedWorkOutcome{result:turn.result.map(step).map_err(|_|ValueError::literal(ValueRefusalKind::InvariantViolated,"hydration owner retirement failed")),work:turn.work},semio_framework_value::RetainedWorkPoll::Pending{work}=>semio_framework_value::RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work}}}
impl<P, M> RetainedPersistedDocumentHydration<P, M>
where
    P: ArtifactPack + semio_os_store_text_io::ArtifactStoreSnapshot + semio_os_spr::StoreState,
    M: semio_os_spr::StoreMutationFor<P>+protocol::OpBinaryReceiving,
{
    pub fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.terminal_is_empty_unbounded() { return Ok(Default::default()); }
        if self.original_failure.is_some()||self.original_context_failure.is_some()||!self.mutation_domain.terminal_is_empty(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"hydration retains its complete unreceived original failure"));}
        if !self.fold_protocol.terminal_is_empty(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"fold protocol cause requires its actual original receiver"))}
        if !self.mutation_admission.terminal_is_empty() {
            if self.mutation_admission.failure_untaken() {
                let demand = self.mutation_admission.take_failure_demand();
                return Ok(RetirementDemand { copy_bytes: demand.copy_bytes, capacity_bytes: demand.capacity_bytes, release_bytes: demand.release_bytes, depth: demand.depth });
            }
            return Ok(self.mutation_admission.close_demand());
        }
        if self.mutation_refusal.is_some()&&self.active.is_none(){return semio_os_store_read::artifact_retirement_owned_birth_demands(&self.mutation_refusal)}
        if !self.fold_output.terminal_is_empty(){return self.fold_output.close_demands(body)}
        if !self.empty_messages.terminal_is_empty(){return self.empty_messages.close_demands(body)}
        if !self.original_meta.terminal_is_empty(){return self.original_meta.close_demands(body)}
        if let Some(cursor)=self.mutation_receiving.as_ref(){if !cursor.terminal_is_empty(){return cursor.close_demands(body)}return Ok(RetirementDemand{copy_bytes:std::mem::size_of_val(&self.mutation_receiving),release_bytes:std::mem::size_of::<M::Receiving>(),depth:1,..Default::default()})}
        if !self.mutation_output.terminal_is_empty(){return self.mutation_output.close_demands(body)}
        if let Some(active) = self.active.as_ref() { return semio_os_store_read::artifact_retirement_box_demands(active, body); }
        if !self.head_cleanup_ready() || self.head.is_some() || self.head_snapshot.is_some() { return self.head_close_demand(body, true); }
        macro_rules! original {
            ($field:ident) => { if self.$field.is_some() { return semio_os_store_read::artifact_retirement_owned_birth_demands(&self.$field); } };
        }
        macro_rules! leased {
            ($field:ident) => { if let Some(alias) = self.$field.as_ref() { return semio_os_store_read::artifact_retirement_owned_birth_demands(&Some(semio_framework_value::retirement::arc_custody::ArcLease::new(std::sync::Arc::clone(alias)))); } };
        }
        let nested = |mut demand: RetirementDemand| -> Result<RetirementDemand, ValueError> { demand.depth = demand.depth.checked_add(1).ok_or_else(|| ValueError::literal(ValueRefusalKind::DepthLimit, "hydration child depth overflow"))?; Ok(demand) };
        let frame = |bytes| RetirementDemand { capacity_bytes: bytes, depth: 2, ..Default::default() };
        if let Some(job)=self.fold_job.as_ref(){if self.target==PersistedDocumentHydrationTarget::Envelope{return job.next_original_close_demand(body)}return semio_os_store_read::retirement_owner_demands(&self.fold_job,body)}
        original!(normalized_conflicts);
        original!(normalized_transitions);
        original!(transition_ledger);
        if self.target_decoder.is_some() { return semio_os_store_read::retirement_owner_demands(&self.target_decoder, body); }
        original!(pending_target);
        original!(target_address);
        leased!(target_source);
        original!(replay_ids);
        original!(replay_order);
        if let Some(catalog) = self.initialization_catalog.as_ref() { return nested(catalog.close_demands()?); }
        if let Some(runtime) = self.runtime.as_ref() { return nested(runtime.initialization_retirement_demands(body)?); }
        if self.pending_edit.is_some() { return Ok(frame(size_of::<semio_os_store_ledger::edit_retirement::ArtifactStoreDecodedEditRetirement<M>>())); }
        if self.pending_messages.is_some() { return Ok(frame(size_of::<semio_os_spr::command::MutationMessageLedgerRetirement>())); }
        if self.replay.is_some() || self.loaded_result.is_some() { return Ok(frame(size_of::<semio_os_store_read::ArtifactHistoryReadRetirement<P, M>>())); }
        if self.envelope.is_some() { return Ok(frame(size_of::<semio_os_store_read::ArtifactStoreEnvelopeRetirement<P, M>>())); }
        if let Some(initial) = self.initial.as_ref() {
            let owners = self.owners.as_ref().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "hydration original projection lost its declared factory"))?;
            return owners.initial_snapshot_retirement_demand(initial);
        }
        leased!(history);
        original!(mutation_lookup);
        original!(pin_refs);
        original!(edit_lookup);
        original!(fold);
        original!(pack);
        original!(expected);
        original!(owner);
        original!(archived_parent_id);
        if self.actor.0.has_owner() {
            let mut demand = semio_framework_value::retirement::controlled::controlled_retirement_birth_demand(&self.actor.0)?;
            demand.depth = demand.depth.checked_add(1).ok_or_else(|| ValueError::literal(ValueRefusalKind::DepthLimit, "hydration actor retirement depth overflow"))?;
            return Ok(demand);
        }
        original!(schema);
        let owners = self.owners.as_ref().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "hydration retained owner catalog is missing"))?;
        nested(owners.uninstalled_owners_demands(body)?)
    }
}

impl<P, M> ErasedSnapshotRetirement for RetainedPersistedDocumentHydration<P, M>
where
    P: ArtifactPack + semio_os_store_text_io::ArtifactStoreSnapshot + semio_os_spr::StoreState,
    M: semio_os_spr::StoreMutationFor<P>+protocol::OpBinaryReceiving,
{
    fn native_header_release(&self)->Option<semio_framework_value::RetirementHeaderRelease>{self.terminal_is_empty().then(||unsafe{semio_framework_value::RetirementHeaderRelease::native(self,0,0)})}
        fn next_demand(&self,body:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{self.close_demands(body)}

fn next_copy_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demands(0)?.copy_bytes) }
    fn next_capacity_byte_demand(&self, body: usize) -> Result<usize, ValueError> { Ok(self.close_demands(body)?.capacity_bytes) }
    fn next_release_byte_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demands(0)?.release_bytes) }
    fn next_depth_demand(&self) -> Result<usize, ValueError> { Ok(self.close_demands(0)?.depth) }

    fn close_step(&mut self, _body: usize, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll {
        let grant = effect.grant();
        let earlier = self.target == PersistedDocumentHydrationTarget::Envelope && self.fold_job.is_some()
            || self.original_failure.is_some() || self.original_context_failure.is_some() || !self.mutation_domain.terminal_is_empty()
            || !self.fold_protocol.terminal_is_empty() || self.mutation_refusal.is_some() && self.active.is_none()
            || !self.fold_output.terminal_is_empty() || !self.empty_messages.terminal_is_empty()
            || !self.original_meta.terminal_is_empty() || self.mutation_receiving.is_some() || !self.mutation_output.terminal_is_empty()
            || self.active.is_some();
        if !earlier && (!self.head_cleanup_ready() || self.head.is_some() || self.head_snapshot.is_some()) {
            return match self.head_close_step(_body, effect, true) {
                semio_framework_value::RetainedWorkPoll::Pending { work } => semio_framework_value::RetainedWorkPoll::Pending { work },
                semio_framework_value::RetainedWorkPoll::Complete(turn) => semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome {
                    result: turn.result.map(|step| RetainedCloneStep::Progress(step.progress())),
                    work: turn.work,
                }),
            };
        }
        let turn = (|| -> semio_framework_value::RetainedWorkOutcome {
        if self.target==PersistedDocumentHydrationTarget::Envelope&&self.fold_job.is_some(){return semio_framework_value::RetainedWorkOutcome{result:Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"original fold retirement requires its actual Source decoder")),work:0}}
        if self.original_failure.is_some()||self.original_context_failure.is_some()||!self.mutation_domain.terminal_is_empty(){return semio_framework_value::RetainedWorkOutcome{result:Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"hydration retains its complete unreceived original failure")),work:0}}
        if !self.fold_protocol.terminal_is_empty(){return semio_framework_value::RetainedWorkOutcome{result:Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"fold protocol cause requires its actual original receiver")),work:0}}
        if self.mutation_refusal.is_some()&&self.active.is_none(){return semio_os_store_read::artifact_retirement_admit_owned(&mut self.mutation_refusal,&mut self.active,effect)}
        if !self.fold_output.terminal_is_empty(){return poll_outcome(self.fold_output.close_step(effect),RetainedCloneStep::Progress)}
        if !self.empty_messages.terminal_is_empty(){return poll_outcome(self.empty_messages.close_step(effect),RetainedCloneStep::Progress)}
        if !self.original_meta.terminal_is_empty(){return poll_outcome(self.original_meta.close_step(effect),RetainedCloneStep::Progress)}
        if let Some(cursor)=self.mutation_receiving.as_mut(){if !cursor.terminal_is_empty(){return poll_outcome(cursor.close_step(effect),|step|RetainedCloneStep::Progress(step.progress()))}let copy=std::mem::size_of_val(&self.mutation_receiving);let release=std::mem::size_of::<M::Receiving>();if grant.maximum_items==0||grant.maximum_copy_bytes<copy||grant.maximum_release_bytes<release||grant.maximum_depth==0{return semio_framework_value::RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(Default::default())),work:0}}self.mutation_receiving.take();return semio_framework_value::RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:copy,released_bytes:release,..Default::default()})),work:1}}
        if !self.mutation_output.terminal_is_empty(){return poll_outcome(self.mutation_output.close_step(effect),RetainedCloneStep::Progress)}
        let result = (|| -> Result<RetainedCloneStep, ValueError> {
        let empty = RetainedCloneProgress::default();
        if self.terminal_is_empty_unbounded() { return Ok(RetainedCloneStep::Complete(empty)); }
        if grant.maximum_items == 0 { return Ok(RetainedCloneStep::Progress(empty)); }
        let demand = self.close_demands(grant.maximum_copy_bytes)?;
        if grant.maximum_depth < demand.depth { return Err(ValueError::literal(ValueRefusalKind::DepthLimit, "hydration closure exceeds supplied depth")); }
        if grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_capacity_bytes < demand.capacity_bytes || grant.maximum_release_bytes < demand.release_bytes { return Ok(RetainedCloneStep::Progress(empty)); }
        self.phase = Phase::Rejected;
        self.diagnostic.get_or_insert(MemberOpenDiagnostic::Cancelled);
        if self.active.is_some() { return semio_os_store_read::settle_close_poll(semio_os_store_read::artifact_retirement_box_close_step(&mut self.active,effect.grant().maximum_copy_bytes,effect)).map(|step| RetainedCloneStep::Progress(step.progress())); }
        if self.fold_job.is_some() { return semio_os_store_read::settle_close_poll(semio_os_store_read::retirement_owner_close(&mut self.fold_job, effect)).map(|step| RetainedCloneStep::Progress(step.progress())); }
        macro_rules! original {
            ($field:ident) => { if self.$field.is_some() { return semio_os_store_read::artifact_retirement_admit_owned(&mut self.$field, &mut self.active, effect).result; } };
        }
        macro_rules! leased {
            ($field:ident) => { if self.$field.is_some() { let mut lease = self.$field.take().map(semio_framework_value::retirement::arc_custody::ArcLease::new); let turn = semio_os_store_read::artifact_retirement_admit_owned(&mut lease, &mut self.active, effect); *self.$field = lease.and_then(|lease| lease.0); return turn.result; } };
        }
        original!(normalized_conflicts);
        original!(normalized_transitions);
        original!(transition_ledger);
        if self.target_decoder.is_some() { return semio_os_store_read::settle_close_poll(semio_os_store_read::retirement_owner_close(&mut self.target_decoder, effect)).map(|step| RetainedCloneStep::Progress(step.progress())); }
        original!(pending_target);
        original!(target_address);
        leased!(target_source);
        original!(replay_ids);
        original!(replay_order);
        let child = RetainedCloneGrant { maximum_items: 1, maximum_depth: grant.maximum_depth - 1, ..grant };
        if let Some(catalog) = self.initialization_catalog.as_mut() {
            let step = catalog.close_step(child)?;
            semio_framework_value::retained_clone::admit_retained_clone_close(child, step, catalog.terminal_is_empty(), "hydration original initialization page catalog")?;
            if catalog.terminal_is_empty() { self.initialization_catalog.take(); }
            return Ok(RetainedCloneStep::Progress(step.progress()));
        }
        if let Some(runtime) = self.runtime.as_mut() {
            let owners = self.owners.as_ref().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "hydration runtime lost its original factory"))?;
            let step = runtime.close_step(&owners.initial_snapshot_retirement, &mut effect.nested(child))?;
            semio_framework_value::retained_clone::admit_retained_clone_close(child, step, runtime.terminal_is_empty(), "hydration inline runtime")?;
            if matches!(step, RetainedCloneStep::Complete(_)) { self.runtime.take(); }
            return Ok(RetainedCloneStep::Progress(step.progress()));
        }
        if self.pending_edit.is_some() {
            let owners = self.owners.as_ref().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "hydration original edit lost its owner catalog"))?;
            let edit = self.pending_edit.take().expect("observed original edit");
            match owners.retire_decoded_edit(edit, child) {
                Ok((owner, progress)) => { *self.active = Some(owner); semio_framework_value::retained_clone::admit_retained_clone_progress(child, progress, "hydration original edit birth")?; if progress.retained_capacity_bytes != demand.capacity_bytes { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "hydration edit birth differs from its original quote")); } return Ok(RetainedCloneStep::Progress(progress)); }
                Err((error, original)) => { *self.pending_edit = Some(original); return Err(error); }
            }
        }
        if let Some(messages) = self.pending_messages.take() {
            match semio_framework_value::retirement::frame::admit_retirement_frame(messages, child, |messages| semio_os_spr::command::MutationMessageLedgerRetirement::new(messages.edit_id, messages.messages)) {
                Ok((owner, progress)) => { *self.active = Some(owner); return Ok(RetainedCloneStep::Progress(progress)); }
                Err((error, original)) => { *self.pending_messages = Some(original); return Err(error); }
            }
        }
        if self.replay.is_some() || self.loaded_result.is_some() {
            let owners = self.owners.as_ref().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "hydration original replay lost its owner catalog"))?;
            let originals = (self.replay.take(), self.loaded_result.take());
            match semio_framework_value::retirement::frame::admit_retirement_frame(originals, child, |(replay, result)| {
                let mut owner = self.loaded_replay_retirement(owners);
                *owner.loaded_replay = replay;
                *owner.finished = result;
                owner
            }) {
                Ok((owner, progress)) => { *self.active = Some(owner); return Ok(RetainedCloneStep::Progress(progress)); }
                Err((error, (replay, result))) => { *self.replay = replay; *self.loaded_result = result; return Err(error); }
            }
        }
        if self.envelope.is_some() {
            let owners = self.owners.as_ref().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "hydration original envelope lost its owner catalog"))?;
            let envelope = self.envelope.take().expect("observed original envelope");
            match owners.retire_decoded_envelope(envelope, child) {
                Ok((owner, progress)) => { *self.active = Some(owner); semio_framework_value::retained_clone::admit_retained_clone_progress(child, progress, "hydration original envelope birth")?; if progress.retained_capacity_bytes != demand.capacity_bytes { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "hydration envelope birth differs from its original quote")); } return Ok(RetainedCloneStep::Progress(progress)); }
                Err((error, original)) => { *self.envelope = Some(original); return Err(error); }
            }
        }
        if self.initial.is_some() {
            let owners = self.owners.as_ref().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "hydration original projection lost its owner catalog"))?;
            let turn = match owners.retire_initial_snapshot_owned(&mut self.initial, &mut effect.nested(child)) {
                semio_framework_value::RetainedWorkPoll::Pending { .. } => return Ok(RetainedCloneStep::Progress(Default::default())),
                semio_framework_value::RetainedWorkPoll::Complete(turn) => turn,
            };
            match turn.result.map_err(semio_framework_value::OriginalRetirementFailure::into_value_error) {
                Ok((owner, progress)) => { *self.active = Some(owner); semio_framework_value::retained_clone::admit_retained_clone_progress(child, progress, "hydration original projection birth")?; if progress.retained_capacity_bytes != demand.capacity_bytes { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "hydration projection birth differs from its original quote")); } return Ok(RetainedCloneStep::Progress(progress)); }
                Err(error) => return Err(error),
            }
        }
        leased!(history);
        original!(mutation_lookup);
        original!(pin_refs);
        original!(edit_lookup);
        original!(fold);
        original!(pack);
        original!(expected);
        original!(owner);
        original!(archived_parent_id);
        if self.actor.0.has_owner() {
            let mut slot = Some(std::mem::take(&mut self.actor.0));
            match semio_framework_value::retirement::admit_owned_retirement(&mut slot, &mut effect.nested(child)).result {
                Ok(None) => { if let Some(original) = slot.take() { self.actor.0 = original; } return Ok(RetainedCloneStep::Progress(Default::default())); }
                Ok(Some((owner, progress))) => { *self.active = Some(owner); semio_framework_value::retained_clone::admit_retained_clone_progress(child, progress, "hydration original actor birth")?; if progress.retained_capacity_bytes != demand.capacity_bytes { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "hydration actor birth differs from its original quote")); } return Ok(RetainedCloneStep::Progress(progress)); }
                Err(error) => { if let Some(original) = slot.take() { self.actor.0 = original; } return Err(error); }
            }
        }
        original!(schema);
        let owners = self.owners.as_mut().expect("hydration final catalog remains original");
        let step = owners.close_uninstalled_owners_step(&mut effect.nested(child))?;
        semio_framework_value::retained_clone::admit_retained_clone_close(child, step, owners.uninstalled_owners_terminal_is_empty(), "hydration final original catalog")?;
        if matches!(step, RetainedCloneStep::Complete(_)) { self.owners.take(); self.terminal = true; return Ok(RetainedCloneStep::Complete(step.progress())); }
        Ok(step)
    })(); let work = u128::from(result.as_ref().is_ok_and(|step| step.progress() != Default::default())); semio_framework_value::RetainedWorkOutcome { result, work } })();
        semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome { result: turn.result.map_err(Into::into), work: u128::from(turn.work).saturating_add(effect.performed_work()) })
    }

    fn terminal_is_empty(&self) -> bool { self.terminal_is_empty_unbounded() }
}

impl<P, M> Drop for RetainedPersistedDocumentHydration<P, M>
where
    P: semio_os_spr::StoreState,
    M: semio_os_spr::StoreMutationFor<P>+protocol::OpBinaryReceiving,
{
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.terminal_is_empty_unbounded(), "persisted document hydration reached Drop before exact handoff or bounded retirement");
    }
}

impl<P, M> RetainedPersistedDocumentHydration<P, M>
where
    P: semio_os_spr::StoreState,
    M: semio_os_spr::StoreMutationFor<P>+protocol::OpBinaryReceiving,
{
    /// 🏗️ Whether the construction of a typed mutation was interrupted; only a turn of its own Source can close it, for every target.
    pub fn requires_construction_close(&self) -> bool {
        self.mutation_constructing || !self.mutation_admission.terminal_is_empty()
    }

    /// 🔎️ Names the first original owner this hydration still retains, or `None` once every currency is terminal.
    pub fn remaining_owner(&self) -> Option<&'static str> {
        self.remaining_owner_for_transfer(false)
    }

    pub(super) fn remaining_owner_for_transfer(&self, transfer_pair: bool) -> Option<&'static str> {
        if !self.mutation_domain.terminal_is_empty(){return Some("mutation_domain")}
        if self.mutation_refusal.is_some(){return Some("mutation_refusal")}
        if self.requires_construction_close(){return Some("mutation_admission")}
        if self.original_failure.is_some(){return Some("original_failure")}
        if self.original_context_failure.is_some(){return Some("original_context_failure")}
        if self.mutation_receiving.is_some(){return Some("mutation_receiving")}
        if !self.mutation_output.terminal_is_empty(){return Some("mutation_output")}
        if !self.fold_protocol.terminal_is_empty(){return Some("fold_protocol")}
        if !self.fold_output.terminal_is_empty(){return Some("fold_output")}
        if !self.empty_messages.terminal_is_empty(){return Some("empty_messages")}
        if !self.original_meta.terminal_is_empty(){return Some("original_meta")}
        if !transfer_pair && !self.terminal { return Some("terminal"); }
        if self.actor.0.has_owner() { return Some("actor"); }
        if self.pack.is_some() { return Some("pack"); }
        if self.initial.is_some() { return Some("initial"); }
        if self.head.is_some() { return Some("head"); }
        if self.rejected_head.is_some() { return Some("rejected_head"); }
        if !transfer_pair && self.head_snapshot.is_some() { return Some("head_snapshot"); }
        if self.head_state_retirement.is_some() { return Some("head_state_retirement"); }
        if self.head_active.is_some() { return Some("head_active"); }
        if self.replay.is_some() { return Some("replay"); }
        if self.loaded_result.is_some() { return Some("loaded_result"); }
        if self.pin_refs.is_some() { return Some("pin_refs"); }
        if self.edit_lookup.is_some() { return Some("edit_lookup"); }
        if self.mutation_lookup.is_some() { return Some("mutation_lookup"); }
        if self.target_source.is_some() { return Some("target_source"); }
        if self.target_decoder.is_some() { return Some("target_decoder"); }
        if self.pending_target.is_some() { return Some("pending_target"); }
        if self.target_address.is_some() { return Some("target_address"); }
        if self.history.is_some() { return Some("history"); }
        if self.fold_job.is_some() { return Some("fold_job"); }
        if self.replay_ids.is_some() { return Some("replay_ids"); }
        if self.replay_order.is_some() { return Some("replay_order"); }
        if self.normalized_transitions.is_some() { return Some("normalized_transitions"); }
        if self.transition_ledger.is_some(){return Some("transition_ledger");}
        if self.normalized_conflicts.is_some() { return Some("normalized_conflicts"); }
        if self.fold.is_some() { return Some("fold"); }
        if self.expected.is_some() { return Some("expected"); }
        if self.owner.is_some() { return Some("owner"); }
        if self.archived_parent_id.is_some() { return Some("archived_parent_id"); }
        if self.schema.is_some() { return Some("schema"); }
        if !transfer_pair && self.envelope.is_some() { return Some("envelope"); }
        if self.runtime.is_some() { return Some("runtime"); }
        if self.initialization_catalog.is_some() { return Some("initialization_catalog"); }
        if !transfer_pair && self.owners.is_some() { return Some("owners"); }
        if self.pending_edit.is_some() { return Some("pending_edit"); }
        if self.pending_messages.is_some() { return Some("pending_messages"); }
        if self.active.is_some() { return Some("active"); }
        None
    }

    pub fn terminal_is_empty_unbounded(&self) -> bool {
        self.remaining_owner().is_none()
    }
}
