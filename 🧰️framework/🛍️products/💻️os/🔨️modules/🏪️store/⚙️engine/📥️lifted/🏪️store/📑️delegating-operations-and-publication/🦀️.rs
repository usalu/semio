//! 📑️ Delegating operations and publication: the store operations that delegate to the live, replay, cursor and log components. See [`super`].

use super::*;
use semio_os_spr::ColdMutation;
use semio_framework_value::{RetainedAllocationEffect,RetirementPollExit};

/// 🧾️ A pending exit keeps its owner and reports no progress; a failure collapses to its value error.
fn settled_exit(step:Result<semio_framework_value::RetainedCloneStep,RetirementPollExit>)->Result<RetainedCloneProgress,ValueError>{match step{Ok(step)=>Ok(step.progress()),Err(RetirementPollExit::Pending(_))=>Ok(Default::default()),Err(RetirementPollExit::Failed(failure))=>Err(failure.into_value_error())}}

/// 🧾️ A pending poll keeps its owner and reports no progress; a complete poll settles to its step progress.
fn settled_poll(poll:semio_framework_value::OriginalRetirementPoll)->Result<RetainedCloneProgress,ValueError>{settled_exit(RetirementPollExit::resume(poll))}

/// 📇️ The most mutations a kept history head leaves an opening to replay: one edit may hold a whole import.
const HISTORY_HEAD_MAXIMUM_LATER_MUTATIONS: usize = 64;

impl<P, Mutation> ArtifactStore<P, Mutation>
where
    P: semio_os_spr::StoreState,
    Mutation: semio_os_spr::StoreMutationFor<P>,
{
    read_delegates! {
        StoreLive live {
            mutation_ops(log, wire, cursor): Result<Vec<AppliedMutation<'_, Mutation>>, VcsError>;
            mutation_outcomes(log, wire, cursor): Result<Vec<protocol::MutationReplayOutcome>, VcsError>;
            refuse_blocking_history(log): Result<(), VcsError>;
        }
        StoreReplay replay {
            reprojection_progress(cursor): Option<ReplayProgress>;
            reprojection_operation_preparation_progress(cursor): Option<ArtifactReplayPreparationProgress>;
            local_step_pending(): bool;
        }
        StoreLog log {
            viewer_head_now(): (Option<String>, Option<String>);
            event_log(): Result<Vec<semio_os_spr::MutationEnvelope>, VcsError>;
            event_log_payload(): Result<Vec<u8>, VcsError>;
            backbone_ref(): Option<&ArtifactBackboneRef>;
        }
    }

    /// 🪞️ [`StoreCursor::mutation_position`].
    #[inline] pub fn mutation_position(&self, target: &MutationId) -> Result<(usize, usize), VcsError> { self.cursor.mutation_position(&self.log, &self.wire, target) }

    /// 🪞️ [`StoreLive::applied_mutation`].
    #[inline] pub fn applied_mutation(&self, target: &MutationId) -> Result<AppliedMutation<'_, Mutation>, VcsError> { self.live.applied_mutation(&self.log, &self.wire, &self.cursor, target) }

    /// 🪞️ [`StoreLive::applied_edit_mutations`].
    #[inline] pub fn applied_edit_mutations(&self, position: usize) -> Result<Vec<AppliedMutation<'_, Mutation>>, VcsError> { self.live.applied_edit_mutations(&self.log, &self.wire, &self.cursor, position) }


    /// 🪞️ [`StoreLive::applied_edit_outcomes`].
    #[inline] pub fn applied_edit_outcomes(&self, position: usize) -> Result<Vec<protocol::MutationReplayOutcome>, VcsError> { self.live.applied_edit_outcomes(&self.log, &self.wire, &self.cursor, position) }

    /// 🪞️ [`StoreCursor::applied_edit_position`].
    #[inline] pub fn applied_edit_position(&self, edit_id: &str) -> Option<usize> { self.cursor.applied_edit_position(&self.log, &self.wire, edit_id) }

    /// 🪞️ [`StoreLive::unit_id`].
    #[inline] pub fn unit_id(&self, mutation_id: &MutationId) -> Result<Option<String>, VcsError> { self.live.unit_id(&self.log, &self.wire, &self.cursor, mutation_id) }

    /// 🪞️ [`StoreCursor::unit_operations`].
    #[inline] pub fn unit_operations(&self, mutation_id: &MutationId) -> Result<Vec<MutationId>, VcsError> { self.cursor.unit_operations(&self.log, &self.wire, mutation_id) }

    /// 🪞️ [`StoreLive::state_before`].
    #[inline] pub fn state_before(&mut self, mutation_id: &MutationId, drafts: &protocol::HistoryInputDrafts) -> Result<Arc<P>, VcsError> where P: Clone, Mutation: ColdMutation<P> { self.live.state_before(&mut self.log, &mut self.owners, &mut self.wire, &mut self.cursor, mutation_id, drafts) }

    /// 🪞️ [`StoreLive::begin_report_replay`].
    #[inline] pub fn begin_report_replay(&self, drafts: &protocol::HistoryInputDrafts, from: Option<&MutationId>) -> Result<EditReplay<P, Mutation>, VcsError> { self.live.begin_report_replay(&self.log, &self.wire, &self.cursor, drafts, from) }


    /// 🪞️ [`StoreLive::replay_report`].
    #[inline] pub fn replay_report(&self, result: &EditReplayResult<P, Mutation>) -> Result<protocol::ReplayReport, VcsError> { self.live.replay_report(&self.log, &self.wire, &self.cursor, result) }

    /// 🎟️ Admits a contiguous batch through the original store cursor.
    #[inline] pub fn admit_apply_batch( &self, operation:semio_framework_job::OperationId, expected_generation:u64, expected_revision:[u8;32], actor:&mut Option<semio_framework_value::retirement::controlled::ControlledRetirement<semio_framework_value::SharedUtf8>>, mutations:&mut Vec<Mutation>, lane:HistoryLane, factory:Option<&Arc<dyn ArtifactStoreOneItemPreparationFactory<P,Mutation>>>, transaction:&mut Option<protocol::TransactionRef>, verb:Option<&str>, group:Option<&str>, outbound:bool, grant:RetainedCloneGrant, )->Result<Option<(ArtifactStoreBatchPublication<P,Mutation>,RetainedCloneProgress)>,ValueError> where P:Sync,Mutation:Send { self.admit_apply_batch_with_pages(operation, expected_generation, expected_revision, actor, mutations, &mut None, lane, factory, transaction, verb, group, outbound, grant) }

    /// 📦️ Admits contiguous inputs and owned mutation pages as one typed edit.
    #[inline] pub fn admit_apply_batch_with_pages( &self, operation:semio_framework_job::OperationId, expected_generation:u64, expected_revision:[u8;32], actor:&mut Option<semio_framework_value::retirement::controlled::ControlledRetirement<semio_framework_value::SharedUtf8>>, mutations:&mut Vec<Mutation>, pages:&mut Option<semio_os_store_one_item_publication::ArtifactMutationPages<Mutation>>, lane:HistoryLane, factory:Option<&Arc<dyn ArtifactStoreOneItemPreparationFactory<P,Mutation>>>, transaction:&mut Option<protocol::TransactionRef>, verb:Option<&str>, group:Option<&str>, outbound:bool, grant:RetainedCloneGrant, )->Result<Option<(ArtifactStoreBatchPublication<P,Mutation>,RetainedCloneProgress)>,ValueError> where P:Sync,Mutation:Send { self.cursor.admit_apply_batch_with_pages(&self.log, &self.owners, &self.wire, operation, expected_generation, expected_revision, actor, mutations, pages, lane, factory, transaction, verb, group, outbound, grant) }

    /// 📏️ Quotes the Store's ordinary paged batch birth using the same concrete layout as admission.
    #[inline] pub fn apply_batch_birth_demand(&self,paged:bool,factory:&Arc<dyn ArtifactStoreOneItemPreparationFactory<P,Mutation>>)->Result<semio_framework_value::RetirementDemand,ValueError>{self.cursor.apply_batch_birth_demand(&self.log,paged,factory)}

    /// 🪞️ [`StoreCursor::begin_apply_batch`].
    #[inline] pub fn begin_apply_batch( &self, operation: semio_framework_job::OperationId, expected_generation: u64, expected_revision: [u8; 32], actor: semio_framework_value::SharedUtf8, mutations: Vec<Mutation>, lane: HistoryLane, factory: Option<&Arc<dyn ArtifactStoreOneItemPreparationFactory<P, Mutation>>>, transaction: Option<protocol::TransactionRef>, ) -> Result<ArtifactStoreBatchPublication<P, Mutation>, ArtifactStoreBatchAdmissionRejected<Mutation>> where P: Sync, Mutation: Send, { self.cursor.begin_apply_batch(&self.log, &self.owners, &self.wire, operation, expected_generation, expected_revision, actor, mutations, lane, factory, transaction) }

    /// 🪞️ [`StoreCursor::begin_outbound_apply_batch`].
    #[allow(clippy::too_many_arguments)] #[inline] pub fn begin_outbound_apply_batch( &self, operation: semio_framework_job::OperationId, expected_generation: u64, expected_revision: [u8; 32], actor: semio_framework_value::SharedUtf8, mutations: Vec<Mutation>, factory: Option<&Arc<dyn ArtifactStoreOneItemPreparationFactory<P, Mutation>>>, transaction: Option<protocol::TransactionRef>, ) -> Result<ArtifactStoreBatchPublication<P, Mutation>, ArtifactStoreBatchAdmissionRejected<Mutation>> where P: Sync, Mutation: Send, { self.cursor.begin_outbound_apply_batch(&self.log, &self.owners, &self.wire, operation, expected_generation, expected_revision, actor, mutations, factory, transaction) }

    /// 📤️ Borrows the original queued causal bytes through the Store's actual live ownership.
    pub fn original_outbound_message(&self)->Option<&dyn semio_framework_value::ByteReadSource>{self.wire.original_outbox.front().map(|bytes|bytes as &dyn semio_framework_value::ByteReadSource)}

    /// 🪪️ Borrows the active actor Port identity for one original operation admission.
    pub fn original_actor_binding(&self) -> Result<Option<[u8; 32]>, ValueError> {
        self.wire.backbone.as_ref().map(Backbones::actor_binding_witness).transpose().map(Option::flatten)
    }

    /// 🏁️ Places the completed picker's exact caller behind its already-authored document records.
    pub fn admit_original_backbone_drained(&mut self, operation: u64, admission_generation: u64, binding: [u8; 32], effect: &mut RetainedAllocationEffect<'_>) -> Result<(bool, RetainedCloneProgress), ValueError> {
        let bound = matches!(self.wire.backbone.as_ref(), Some(Backbones::Port(port)) if matches!(port.channel.as_deref(), Some(semio_os_store_backbone::BackboneChannelPorts::Actor(_))));
        if !bound { return Ok((true, RetainedCloneProgress::default())); }
        if self.wire.backbone.as_ref().expect("bound Port exists").actor_binding_witness()? != Some(binding) { return Err(ValueError::invariant("picker fence binding changed")); }
        self.wire.original_outbox.admit_drained(operation, admission_generation, binding, effect)
    }

    /// 📮️ Reports pending document deliveries and the retained outbox pages awaiting release.
    pub fn original_document_outbound_pending(&self) -> bool {
        self.wire.backbone.is_some() && !self.wire.original_outbox.terminal_is_empty()
    }

    /// 📫️ Advances the queued document message through its ordinary or authenticated multipart sender.
    pub fn advance_bound_document_outbound(
        &mut self, binding: [u8; 32],
        delivery: &mut Option<semio_os_store_backbone::atomic_transport::AtomicBackboneDelivery>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<Option<RetainedCloneProgress>, VcsError> {
        if self.wire.original_outbox.has_delivered_retirement() {
            return settled_exit(self.wire.original_outbox.close_delivered_step(effect)).map(Some).map_err(VcsError::InverseRefused);
        }
        let Some(record) = self.wire.original_outbox.front_record() else {
            if delivery.is_some() {
                return Err(VcsError::InverseRefused(ValueError::invariant("original document delivery lost its queued body")));
            }
            return self.advance_original_outbound(effect).map(|step| step.map(|(_, receipt)| receipt)).map_err(VcsError::InverseRefused);
        };
        let current = self.wire.backbone.as_ref().map(Backbones::actor_binding_witness).transpose().map_err(VcsError::InverseRefused)?.flatten();
        if current.is_some() && current != Some(binding) { return Err(VcsError::InverseRefused(ValueError::invariant("original outbound delivery binding changed"))); }
        if !record.origin().admits_binding(current) { return Err(VcsError::InverseRefused(ValueError::invariant("original outbound actor binding changed"))); }
        let original = record.bytes();
        if semio_os_spr::atomic_group::AtomicBackboneSender::matches_prepared(original) {
            return self.advance_bound_atomic_outbound(binding, delivery, effect);
        }
        if let Some(backbone @ Backbones::Port(_)) = self.wire.backbone.as_ref() {
            use semio_os_store_backbone::atomic_transport::AtomicBackboneDelivery;
            let Some(owner) = delivery.as_mut() else {
                let copy_bytes = size_of::<Option<AtomicBackboneDelivery>>();
                let demand = semio_framework_value::RetirementDemand { copy_bytes, depth: 1, ..Default::default() };
                if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand)
                    || !effect.performed(1).map_err(VcsError::InverseRefused)?
                {
                    return Ok(Some(Default::default()));
                }
                *delivery = Some(AtomicBackboneDelivery::begin_actor_message(binding, record.origin()));
                return Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: copy_bytes, ..Default::default() }));
            };
            owner.check_binding(&binding).map_err(VcsError::InverseRefused)?;
            owner.check_origin(record.origin()).map_err(VcsError::InverseRefused)?;
            if owner.actor_message_sent() {
                return self.acknowledge_bound_document_outbound(delivery, effect).map_err(VcsError::InverseRefused);
            }
            return owner.advance_ordinary_wire(original, backbone, effect).map(Some);
        }
        self.advance_original_outbound(effect)
            .map(|step| step.map(|(_, receipt)| receipt))
            .map_err(VcsError::InverseRefused)
    }

    /// 🚇️ Transfers retained intent to the actual attached actor queue without encoding or gathering bytes.
    pub fn advance_original_outbound(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(bool,RetainedCloneProgress)>,ValueError>{
        let current = self.wire.backbone.as_ref().map(Backbones::actor_binding_witness).transpose()?.flatten();
        if self.wire.original_outbox.front_record().is_some_and(|record| !record.origin().admits_binding(current)) { return Err(ValueError::invariant("original outbound actor binding changed")); }
        if self.wire.original_outbox.front().is_none(){if self.wire.original_outbox.terminal_is_empty(){return Ok(None)}let p=settled_exit(self.wire.original_outbox.recycle_step(effect))?;return Ok((p!=Default::default()).then_some((false,p)))}
        if self.wire.original_outbox.front().is_some_and(semio_os_spr::atomic_group::AtomicBackboneSender::matches_prepared) {
            return Ok(None);
        }
        match self.wire.backbone.as_ref(){Some(backbone)=>backbone.send_original(&mut self.wire.original_outbox,effect),None=>Ok(None)}
    }

    /// 🎟️ Advances an authenticated atomic outbox cursor before exposing a physical frame.
    pub fn advance_atomic_outbound(
        &mut self, binding: [u8; 32],
        delivery: &mut Option<semio_os_store_backbone::atomic_transport::AtomicBackboneDelivery>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<Option<RetainedCloneProgress>, ValueError> {
        use semio_os_store_backbone::atomic_transport::AtomicBackboneDelivery;
        use semio_os_spr::atomic_group::AtomicBackboneSender;
        let Some(record) = self.wire.original_outbox.front_record() else { return Ok(None); };
        let original = record.bytes();
        if !AtomicBackboneSender::matches_prepared(original) { return Ok(None); }
        let grant = effect.grant();
        let admits = semio_framework_value::retained_clone::retained_clone_grant_admits;
        let header = size_of::<Option<AtomicBackboneDelivery>>();
        let Some(owner) = delivery.as_mut() else {
            let demand = semio_framework_value::RetirementDemand { copy_bytes: header, depth: 1, ..Default::default() };
            if !admits(grant, demand) || !effect.performed(1)? { return Ok(Some(Default::default())); }
            *delivery = Some(AtomicBackboneDelivery::begin(original, binding, record.origin())?);
            return Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: header, ..Default::default() }));
        };
        owner.check_binding(&binding)?;
        owner.check_origin(record.origin())?;
        if !owner.terminal_is_empty() { return owner.advance(original, effect).map(Some); }
        self.acknowledge_bound_document_outbound(delivery, effect)
    }

    fn acknowledge_bound_document_outbound(
        &mut self,
        delivery: &mut Option<semio_os_store_backbone::atomic_transport::AtomicBackboneDelivery>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let grant = effect.grant();
        let admits = semio_framework_value::retained_clone::retained_clone_grant_admits;
        let header = size_of_val(delivery);
        let mut demand = self.wire.original_outbox.acknowledgement_demands()?;
        demand.copy_bytes += header;
        if !admits(grant, demand) || !effect.performed(1)? { return Ok(Some(Default::default())); }
        let Some(mut receipt) = self.wire.original_outbox.acknowledge_delivered(grant)? else { return Ok(Some(Default::default())); };
        drop(delivery.take());
        receipt.copied_bytes += header;
        Ok(Some(receipt))
    }

    /// 📤️ Advances and donates the exact owned wire to the authenticated actor Port.
    pub fn advance_bound_atomic_outbound(
        &mut self, binding: [u8; 32], delivery: &mut Option<semio_os_store_backbone::atomic_transport::AtomicBackboneDelivery>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<Option<RetainedCloneProgress>, VcsError> {
        if let (Some(port), Some(owner)) = (self.wire.backbone.as_ref(), delivery.as_mut().filter(|owner| owner.needs_actor_wire())) {
            owner.check_binding(&binding).map_err(VcsError::InverseRefused)?;
            let record = self.wire.original_outbox.front_record()
                .ok_or_else(|| VcsError::InverseRefused(ValueError::invariant("original atomic delivery lost its queued body")))?;
            owner.check_origin(record.origin()).map_err(VcsError::InverseRefused)?;
            return owner.advance_actor_wire(port, effect).map(Some);
        }
        self.advance_atomic_outbound(binding, delivery, effect).map_err(VcsError::InverseRefused)
    }

    /// 📥️ Advances one original atomic part from the bound document actor's private ingress.
    pub fn advance_atomic_inbound(
        &self, binding: [u8; 32], actor: &semio_os_spr::ActorId,
        frame: &mut Option<semio_os_spr::CausalPayload>,
        receiver: &mut Option<semio_os_store_backbone::atomic_transport::AtomicBackboneReceive>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<(Option<semio_os_spr::VerifiedAtomicEdit>, RetainedCloneProgress), VcsError> {
        use semio_os_store_backbone::atomic_transport::AtomicBackboneReceive;
        if let Some(owner) = receiver.as_mut() {
            if frame.is_some() {
                let receipt = owner.push(&binding, frame, effect).map_err(VcsError::InverseRefused)?;
                return Ok((None, receipt));
            }
            return owner.seal(&binding, &self.log.envelope.id, actor.0.as_str(), effect);
        }
        let Some(original) = frame.as_ref() else { return Ok((None, Default::default())); };
        let Some((owner, receipt)) = AtomicBackboneReceive::admit(original, binding, effect).map_err(VcsError::InverseRefused)? else {
            return Ok((None, Default::default()));
        };
        *receiver = Some(owner);
        Ok((None, receipt))
    }

    /// 🧲 Extracts only the next authenticated multipart carrier before the ordinary causal pump.
    pub fn take_front_atomic_backbone(&self) -> Result<Option<semio_os_spr::CausalPayload>, VcsError> {
        let Some(backbone) = self.wire.backbone.as_ref() else { return Ok(None); };
        semio_os_store_backbone::atomic_transport::take_atomic_front(backbone)
    }

    /// 🖼️ Admits verified media mutation pages with a transaction minted by the actual Store actor and clock.
    pub fn admit_original_media_batch_with_pages(
        &self, operation: semio_framework_job::OperationId, expected_generation: u64, expected_revision: [u8; 32],
        actor: &mut Option<semio_framework_value::retirement::controlled::ControlledRetirement<semio_framework_value::SharedUtf8>>,
        pages: &mut Option<semio_os_store_one_item_publication::ArtifactMutationPages<Mutation>>,
        factory: Option<&Arc<dyn ArtifactStoreOneItemPreparationFactory<P, Mutation>>>,
        registered_app: &str, verb: Option<&str>, group: Option<&str>, grant: RetainedCloneGrant,
    ) -> Result<Option<(ArtifactStoreBatchPublication<P, Mutation>, RetainedCloneProgress)>, ValueError>
    where P: Sync, Mutation: Send {
        self.cursor.admit_original_media_batch_with_pages(&self.log, &self.owners, &self.wire, operation,
            expected_generation, expected_revision, actor, pages, factory, registered_app, verb, group, grant)
    }

    /// 🛑️ Returns private original causal suffixes through their issuing Store before generic batch teardown.
    pub fn prepare_apply_batch_close(&mut self,publication:&mut ArtifactStoreBatchPublication<P,Mutation>,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
        let grant=effect.grant();
        let Some(stage)=publication.stage.as_mut()else{return Ok(None)};
        if !publication.original_registry.as_ref().is_some_and(|registry|registry.ptr_eq(&self.owners.snapshot_read_leases)){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"batch abort requires its original Store issuer"))}
        let admits=semio_framework_value::retained_clone::retained_clone_grant_admits;
        if let Some(owner)=stage.seed_retiring.as_mut(){let d=if owner.terminal_is_empty(){semio_framework_value::RetirementDemand{copy_bytes:size_of::<Option<semio_framework_value::retirement::controlled::ControlledRetirement<String>>>(),depth:1,..Default::default()}}else{owner.next_demand(grant.maximum_copy_bytes)?};if !admits(grant,d){return Ok(Some(Default::default()))}if !owner.terminal_is_empty(){return settled_poll(owner.step(effect.grant().maximum_copy_bytes,effect)).map(Some)}stage.seed_retiring=None;return Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))}
        if stage.seed_pending.is_some(){let d=semio_framework_value::RetirementDemand{copy_bytes:size_of::<Option<protocol::MutationId>>()+size_of::<semio_framework_value::retirement::controlled::ControlledRetirement<String>>(),depth:1,..Default::default()};if !admits(grant,d){return Ok(Some(Default::default()))}let id=stage.seed_pending.take().unwrap();stage.seed_retiring=Some(semio_framework_value::retirement::controlled::ControlledRetirement::new(id.0).map_err(|(error,_)|error)?);return Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))}
        if let Some(owner)=stage.seed_owner.as_ref(){let d=self.log.dag.original_seed_abort_demands(owner)?;if !admits(grant,d){return Ok(Some(Default::default()))}let Some((id,p))=self.log.dag.abort_original_seed_step(&mut stage.seed_owner,grant)?else{return Ok(Some(Default::default()))};stage.seed_pending=id.map(protocol::MutationId);return Ok(Some(p))}
        if let Some(metadata)=stage.commit_metadata.as_mut(){
            use semio_os_store_read::{ArtifactStoreStringVectorRetirement,ArtifactStoreRevisionAccumulatorRetirement,ArtifactStoreStringRetirement};
            use semio_framework_value::retirement::frame::admit_retirement_frame;
            let error=|message|ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,message);
            if metadata.history.is_some(){let d=semio_framework_value::RetirementDemand{copy_bytes:size_of::<Option<semio_os_store_ledger::ArtifactStoreHistoryCommitReservation>>(),depth:1,..Default::default()};if !admits(grant,d){return Ok(Some(Default::default()))}let original=metadata.history.take().unwrap();if let Err(history)=self.log.envelope.vcs.edits.cancel_reservation(original.history){metadata.history=Some(semio_os_store_ledger::ArtifactStoreHistoryCommitReservation{history,rejected_owner:original.rejected_owner});return Err(error("original metadata abort lost its exact history reservation"))}self.owners.displaced_retirements.release_owner_slots(original.rejected_owner).map_err(|_|error("original metadata abort lost its rejected owner reservation"))?;return Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))}
            if let Some(reservation)=metadata.displaced.as_mut(){
                macro_rules! retire_stack{($field:ident)=>{if metadata.$field.capacity()!=0{let d=semio_framework_value::RetirementDemand{capacity_bytes:size_of::<ArtifactStoreStringVectorRetirement>(),depth:1,..Default::default()};if !admits(grant,d){return Ok(Some(Default::default()))}let original=std::mem::replace(&mut metadata.$field,semio_os_vcs::HistoryPageStack::empty());match admit_retirement_frame(original,grant,ArtifactStoreStringVectorRetirement::new){Ok((owner,p))=>{self.owners.displaced_retirements.push_owner_reserved(reservation,owner).unwrap_or_else(|_|panic!("original metadata retains its exact reserved disposer slot"));return Ok(Some(p))},Err((reason,original))=>{metadata.$field=original;return Err(reason)}}}}}
                retire_stack!(applied);retire_stack!(cursor);
                macro_rules! retire_optional{($field:ident,$kind:ty,$construct:path)=>{if metadata.$field.is_some(){let d=semio_framework_value::RetirementDemand{capacity_bytes:size_of::<$kind>(),depth:1,..Default::default()};if !admits(grant,d){return Ok(Some(Default::default()))}let original=metadata.$field.take().unwrap();match admit_retirement_frame(original,grant,$construct){Ok((owner,p))=>{self.owners.displaced_retirements.push_owner_reserved(reservation,owner).unwrap_or_else(|_|panic!("original metadata retains its exact reserved disposer slot"));return Ok(Some(p))},Err((reason,original))=>{metadata.$field=Some(original);return Err(reason)}}}}}
                retire_optional!(cursor_redo,ArtifactStoreStringVectorRetirement,ArtifactStoreStringVectorRetirement::new);retire_optional!(log_redo,ArtifactStoreStringVectorRetirement,ArtifactStoreStringVectorRetirement::new);
                retire_optional!(revision,ArtifactStoreRevisionAccumulatorRetirement,ArtifactStoreRevisionAccumulatorRetirement::new);retire_optional!(checkpoint,ArtifactStoreStringRetirement,ArtifactStoreStringRetirement::new);
                let d=semio_framework_value::RetirementDemand{copy_bytes:size_of::<Option<semio_os_store_read::ArtifactStoreDisplacedOwnerReservation>>(),depth:1,..Default::default()};if !admits(grant,d){return Ok(Some(Default::default()))}self.owners.displaced_retirements.release_owner_slots(metadata.displaced.take().unwrap()).map_err(|_|error("original metadata abort lost its reserved disposer slots"))?;return Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))
            }
            let d=semio_framework_value::RetirementDemand{copy_bytes:size_of::<Option<semio_framework_os_store_one_item_batch::lifted_member_group::BatchCommitMetadata>>(),depth:1,..Default::default()};if !admits(grant,d){return Ok(Some(Default::default()))}stage.commit_metadata=None;return Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))
        }
        Ok(None)
    }

    /// 🪞️ [`StoreReplay::flush_published_apply_batch`].
    #[inline] pub async fn flush_published_apply_batch(&mut self, publication: &mut ArtifactStoreBatchPublication<P, Mutation>) -> Result<bool, VcsError> { self.replay.flush_published_apply_batch(&mut self.log, &mut self.owners, &mut self.wire, publication).await }

    /// 🪞️ [`StoreCursor::admit_member_apply_batch`].
    #[inline] pub fn admit_member_apply_batch( &self, operation:semio_framework_job::OperationId, expected_generation:u64, expected_revision:[u8;32], actor:&mut Option<semio_framework_value::retirement::controlled::ControlledRetirement<semio_framework_value::SharedUtf8>>, mutations:&mut Vec<Mutation>, transaction:&mut Option<protocol::TransactionRef>, grant:RetainedCloneGrant, )->Result<Option<(ArtifactStoreBatchPublication<P,Mutation>,RetainedCloneProgress)>,ValueError> where P:Sync,Mutation:Send { self.cursor.admit_member_apply_batch(&self.log, &self.owners, &self.wire, operation, expected_generation, expected_revision, actor, mutations, transaction, grant) }

    /// 🪞️ [`StoreCursor::begin_member_apply_batch`].
    #[inline] pub fn begin_member_apply_batch( &self, operation: semio_framework_job::OperationId, expected_generation: u64, expected_revision: [u8; 32], actor: semio_framework_value::SharedUtf8, mutations: Vec<Mutation>, ) -> Result<ArtifactStoreBatchPublication<P, Mutation>, ArtifactStoreBatchAdmissionRejected<Mutation>> where P: Sync, Mutation: Send, { self.cursor.begin_member_apply_batch(&self.log, &self.owners, &self.wire, operation, expected_generation, expected_revision, actor, mutations) }

    /// 🪞️ [`StoreCursor::begin_apply_batch_owned`].
    #[allow(clippy::too_many_arguments)] #[inline] pub fn begin_apply_batch_owned<A>( &self, operation: semio_framework_job::OperationId, expected_generation: u64, expected_revision: [u8; 32], actor: semio_framework_value::SharedUtf8, lane: HistoryLane, group_id: Option<String>, source: ArtifactStoreBatchSourceOf<P, Mutation, A>, outbound: bool, transaction: Option<protocol::TransactionRef>, ) -> Result<ArtifactStoreBatchPublication<P, Mutation>, ArtifactStoreBatchAdmissionRejected<A::Input>> where P: Sync + Send, A: ArtifactStoreBatchItemAuthority<P, Mutation> + 'static, Mutation: 'static, P: 'static, { self.cursor.begin_apply_batch_owned::<A>(&self.log, &self.owners,&self.wire, operation, expected_generation, expected_revision, actor, lane, group_id, source, outbound, transaction) }

    /// 🪞️ [`StoreLive::batch_item_base`].
    #[inline] fn batch_item_base(&self, staged_root: Option<&Arc<P>>) -> Result<SnapshotRead<P>, VcsError> where P: Sync, { self.live.batch_item_base(&self.owners, &self.wire, &self.cursor, staged_root) }

    /// 🪞️ [`StoreLog::batch_amend_target_ref`].
    #[inline] fn batch_amend_target_ref(&self, transaction: Option<&protocol::TransactionRef>) -> Option<&str> { self.log.batch_amend_target_ref(transaction) }

    /// 🪞️ [`StoreLog::batch_amend_target`].
    #[inline] fn batch_amend_target(&self, transaction: Option<&protocol::TransactionRef>) -> Option<String> { self.log.batch_amend_target(transaction) }

    /// 🪞️ [`StoreLive::advance_prepared_foreign_steps`].
    #[inline] pub fn advance_prepared_foreign_steps( &self, publication:&ArtifactStoreBatchPublication<P,Mutation>, output:&mut protocol::ForeignStepsPreparation, grant:RetainedCloneGrant, )->Result<RetainedCloneStep,ValueError> { self.live.advance_prepared_foreign_steps(&self.owners, &self.wire, &self.cursor, publication, output, grant) }

    /// 🪞️ [`StoreLive::advance_prepared_operation_wire`].
    #[inline] pub fn advance_prepared_operation_wire( &self, publication:&ArtifactStoreBatchPublication<P,Mutation>, cursor:&mut ArtifactPreparedOperationCursor,output:&mut[u8],effect:&mut semio_framework_value::RetainedAllocationEffect<'_>, )->Result<ArtifactPreparedOperationProgress,ArtifactPreparedOperationError> { self.live.advance_prepared_operation_wire(&self.owners, &self.wire, &self.cursor, publication, cursor, output, effect) }

    /// 🪞️ [`StoreLog::cancel_apply_batch`].
    #[inline] pub fn cancel_apply_batch(&mut self, publication: &mut ArtifactStoreBatchPublication<P, Mutation>) -> bool { self.log.cancel_apply_batch(publication) }

    /// 🪞️ [`StoreOwners::fold_batch_item`].
    #[inline] fn fold_batch_item(&mut self, publication: &mut ArtifactStoreBatchPublication<P, Mutation>, grant: ArtifactStoreOneItemGrant) -> Result<ArtifactStoreOneItemAdvance, VcsError> { self.owners.fold_batch_item(&mut self.log, publication, grant) }

    /// 🪞️ [`StoreOwners::empty_batch_stage`].
    #[inline] pub fn empty_batch_stage(authority: &Arc<ArtifactStoreOneItemLiveAuthority>) -> ArtifactStoreBatchStage<P, Mutation> { StoreOwners::<P, Mutation>::empty_batch_stage(authority) }

    /// 🪞️ [`StoreOwners::empty_batch_edit`].
    #[inline] pub fn empty_batch_edit(authority: &ArtifactStoreOneItemLiveAuthority) -> Edit<Mutation> { StoreOwners::<P, Mutation>::empty_batch_edit(authority) }

    /// 🪞️ [`StoreLog::edit_mutation_ids`].
    #[inline] pub fn edit_mutation_ids(&self, edit_id: &str) -> Result<Vec<MutationId>, VcsError> { self.log.edit_mutation_ids(edit_id) }

    /// 🪞️ [`StoreLog::checkpoint_origin`].
    #[inline] pub fn checkpoint_origin(&self, checkpoint_id: &str) -> Option<MutationId> { self.log.checkpoint_origin(checkpoint_id) }

    /// 🪞️ [`StoreLog::seed_known_events`].
    #[inline] pub(super) fn seed_known_events(&mut self) -> Result<(), VcsError> { self.log.seed_known_events() }

    /// 🪞️ [`StoreReplay::admit_remote_transitions`].
    #[inline] async fn admit_remote_transitions(&mut self, transitions: Vec<semio_os_spr::MutationEnvelope>) -> Result<Vec<semio_os_spr::EditMessages>, VcsError> where P: Clone, Mutation: ColdMutation<P> { self.replay.admit_remote_transitions(&mut self.log, &mut self.owners, &mut self.wire, &mut self.cursor, &mut self.live, transitions).await }

    /// 🪞️ [`StoreLog::admit_history_shape`].
    #[inline] pub fn admit_history_shape(&self, envelopes: &[semio_os_spr::MutationEnvelope]) -> Result<(), VcsError> { self.log.admit_history_shape(envelopes) }

    /// 🚧️ Delegates to [`StoreLog::admit_edit_room`].
    #[inline] pub fn admit_edit_room(&self, operations: usize) -> Result<(), VcsError> { self.log.admit_edit_room(operations) }

    /// 📊️ Delegates to [`StoreLog::history_full_percent`].
    #[inline] pub fn history_full_percent(&self) -> u32 { self.log.history_full_percent() }

    /// 🔒️ Delegates to [`StoreLog::history_read_only`].
    #[inline] pub fn history_read_only(&self) -> bool { self.log.history_read_only() }

    /// 👥️ Whether this replica misses a peer's change for lack of room.
    #[inline] pub fn peer_changes_refused(&self) -> bool { self.log.dag.peers_refused() }

    /// 🎚️ Lowers how many causal identities this document admits.
    #[cfg(feature = "history-limit")]
    #[inline] pub fn limit_history_identities(&mut self, limit: usize) { self.log.dag.limit_identities(limit) }

    /// 🪞️ [`StoreReplay::withdraw`] with the open tool transaction lifted off; reports what the replay found, `None` when nothing was withdrawn.
    pub(super) async fn withdraw(&mut self, refused: &[String]) -> Result<Option<semio_os_spr::MergeReport>, VcsError> where P: Clone, Mutation: semio_os_spr::ColdMutation<P> {
        let lifted = self.lift_open_transaction().await?;
        let outcome = self.replay.withdraw(&mut self.log, &mut self.owners, &mut self.cursor, &mut self.live, refused).await;
        if let Some((open, edit)) = lifted {
            self.restore_open_transaction(open, edit).await?;
        }
        let (withdrawn, replayed) = outcome?;
        if withdrawn.is_empty() {
            return Ok(None);
        }
        let worst = replayed.iter().flat_map(|edit| edit.messages.iter()).map(|message| message.level).max();
        Ok(Some(semio_os_spr::MergeReport { policy: self.log.merge_policy, accepted: true, insertion_index: self.log.applied_edit_ids.len() as u32, replayed, worst, conflict: None }))
    }

    /// 🪞️ [`StoreLive::insert_transition`].
    #[inline] pub fn insert_transition(&mut self, envelope: semio_os_spr::MutationEnvelope) { self.live.insert_transition(&mut self.log, envelope) }

    /// 🪞️ [`StoreLog::transition_envelope`].
    #[inline] pub fn transition_envelope(&self, transition: &semio_os_spr::HistoryTransition, dependencies: Vec<MutationId>, target: Vec<String>, timestamp: HybridLogicalTimestamp) -> semio_os_spr::MutationEnvelope { self.log.transition_envelope(transition, dependencies, target, timestamp) }

    /// 🪞️ [`StoreLive::reproject`].
    #[inline] pub(super) async fn reproject(&mut self) -> Result<Vec<semio_os_spr::EditMessages>, VcsError>  where P: Clone, Mutation: ColdMutation<P> { self.live.reproject(&mut self.log, &mut self.owners, &mut self.cursor).await }

    /// 🪞️ [`StoreReplay::tail_step`].
    #[inline] pub(super) fn tail_step(&self, envelope: &semio_os_spr::MutationEnvelope) -> Option<TailStep> { self.replay.tail_step(&self.log, &self.cursor, &self.live, envelope) }

    /// 🪞️ [`StoreLive::live_prefix_state`].
    #[inline] pub fn live_prefix_state(&self, length: usize) -> Result<(Arc<P>, Vec<(usize, Option<[u8; 32]>, Arc<P>)>), VcsError> where P: Clone, Mutation: semio_os_spr::ColdMutation<P> { self.live.live_prefix_state(&self.log, &self.cursor, length) }

    /// 🪞️ [`StoreLive::reproject_replayed`].
    #[inline] pub fn reproject_replayed(&mut self, result: EditReplayResult<P, Mutation>) -> Result<Vec<semio_os_spr::EditMessages>, VcsError> where P: Clone, Mutation: ColdMutation<P> { self.live.reproject_replayed(&mut self.log, &mut self.owners, &mut self.cursor, result) }

    /// 🪞️ [`StoreOwners::retire_replay_result`].
    #[inline] pub fn retire_replay_result(&mut self, mut result: EditReplayResult<P, Mutation>) -> Result<(), VcsError> { self.owners.retire_replay_result(result) }

    /// 🪞️ [`StoreOwners::retire_pending_replay`].
    #[inline] pub fn retire_pending_replay(&mut self, replay: Option<([u8; 32], EditReplay<P, Mutation>)>) -> Result<(), VcsError> { self.owners.retire_pending_replay(replay) }

    /// 🪞️ [`StoreLive::replace_supersessions_retained`].
    #[inline] pub fn replace_supersessions_retained(&mut self, next: EffectiveSupersessions) -> Result<(), VcsError> { self.live.replace_supersessions_retained(&mut self.owners, next) }

    /// 🪞️ [`StoreLive::admit_prefix_snapshots`].
    #[inline] pub fn admit_prefix_snapshots(&mut self, snapshots: Vec<(usize, Option<[u8; 32]>, Arc<P>)>) -> Result<(), VcsError> { self.live.admit_prefix_snapshots(&mut self.log, &mut self.owners, snapshots) }

    /// 🪞️ [`StoreLive::clear_prefix_ring`].
    #[inline] pub(super) fn clear_prefix_ring(&mut self) -> Result<(), VcsError> { self.live.clear_prefix_ring(&mut self.owners) }

    /// 🪞️ [`StoreReplay::append_transaction`].
    #[inline] pub(super) async fn append_transaction(&mut self, mutations: Vec<Mutation>, transaction: protocol::TransactionRef, identity: &mut EntityIdentityAuthority<'_>) -> Result<(), VcsError> where P: Clone, Mutation: semio_os_spr::ColdMutation<P> { self.replay.append_transaction(&mut self.log, &mut self.owners, &mut self.cursor, &mut self.live, mutations, transaction, identity).await }

    /// 🪞️ [`StoreReplay::continue_pending_replay_across_append`].
    #[inline] pub fn continue_pending_replay_across_append(&mut self, before: [u8; 32], edit_id: &str, appended: usize) { self.replay.continue_pending_replay_across_append(&mut self.cursor, before, edit_id, appended) }

    /// 🪞️ [`StoreReplay::commit_open_transaction`].
    #[inline] pub fn commit_open_transaction(&mut self, transaction_id: &str) -> Result<(), VcsError> { self.replay.commit_open_transaction(&mut self.log, &mut self.owners, &mut self.cursor, &mut self.live, transaction_id) }

    /// 🪞️ [`StoreReplay::abort_open_transaction`].
    #[inline] pub fn abort_open_transaction(&mut self, transaction_id: &str) -> Result<(), VcsError> where P: Clone, Mutation: semio_os_spr::ColdMutation<P> { self.replay.abort_open_transaction(&mut self.log, &mut self.owners, &mut self.cursor, &mut self.live, transaction_id) }

    /// 🪞️ [`StoreReplay::flush_announcements`].
    #[inline] pub async fn flush_announcements(&mut self) -> Result<(), VcsError> { self.replay.flush_announcements(&mut self.owners, &mut self.wire).await }

    /// 🪞️ [`StoreLive::lift_open_transaction`].
    #[inline] pub(super) async fn lift_open_transaction(&mut self) -> Result<Option<(OpenToolTransaction, Edit<Mutation>)>, VcsError> where P: Clone, Mutation: semio_os_spr::ColdMutation<P> { self.live.lift_open_transaction(&mut self.log, &mut self.owners, &mut self.cursor).await }

    /// 🪞️ [`StoreReplay::restore_open_transaction`].
    #[inline] pub(super) async fn restore_open_transaction(&mut self, open: OpenToolTransaction, mut edit: Edit<Mutation>) -> Result<(), VcsError> where P: Clone, Mutation: semio_os_spr::ColdMutation<P> { self.replay.restore_open_transaction(&mut self.log, &mut self.owners, &mut self.cursor, &mut self.live, open, edit).await }

    /// 🪞️ [`StoreReplay::defer_remote_replays`].
    #[inline] pub fn defer_remote_replays(&mut self, budget: Option<ReplayTurnBudget>) { self.replay.defer_remote_replays(budget) }

    /// 🪞️ [`StoreReplay::defer_local_replays`].
    #[inline] pub fn defer_local_replays(&mut self, budget: Option<ReplayTurnBudget>) { self.replay.defer_local_replays(budget) }



    /// 🪞️ [`StoreReplay::discard_local_step`].
    #[inline] pub fn discard_local_step(&mut self) -> bool { self.replay.discard_local_step(&mut self.owners) }



    /// 🪞️ [`StoreReplay::cancel_reprojection`].
    #[inline] pub fn cancel_reprojection(&mut self) -> bool { self.replay.cancel_reprojection(&mut self.owners) }

    /// 🪞️ [`StoreReplay::step_reprojection`].
    #[inline] pub async fn step_reprojection(&mut self, deadline_us: Option<u64>) -> Result<Option<ReplayProgress>, VcsError> where P: Clone, Mutation: ColdMutation<P> { self.replay.step_reprojection(&mut self.log, &mut self.owners, &mut self.wire, &mut self.cursor, &mut self.live, deadline_us).await }

    /// 🪞️ [`StoreReplay::defer_local_step`].
    #[inline] pub async fn defer_local_step(&mut self, step: PendingLocalStep, clock: HybridLogicalTimestamp) -> Result<Option<PendingLocalStep>, VcsError> where P: Clone, Mutation: ColdMutation<P> { self.replay.defer_local_step(&mut self.log, &mut self.owners, &mut self.wire, &mut self.cursor, &mut self.live, step, clock).await }

    /// 🪞️ [`StoreLog::author_head_alternative`].
    #[inline] pub(super) async fn author_head_alternative(&self, name: String, clock: &mut HybridLogicalTimestamp, envelopes: &mut Vec<semio_os_spr::MutationEnvelope>, identity: &mut EntityIdentityAuthority<'_>) -> Result<String, VcsError> { self.log.author_head_alternative(name, clock, envelopes, identity).await }

    /// 🪞️ [`StoreLog::prospective_fold`].
    #[inline] pub(super) fn prospective_fold(&self, candidates: &[semio_os_spr::MutationEnvelope]) -> Result<semio_os_spr::HistoryFold, VcsError> { self.log.prospective_fold(candidates) }

    /// 🪞️ [`StoreLive::dry_run`].
    #[inline] pub(super) fn dry_run(&self, fold: &semio_os_spr::HistoryFold) -> Result<EditReplayResult<P, Mutation>, VcsError> { self.live.dry_run(&self.log, &self.cursor, fold) }

    /// 🪞️ [`StoreLive::supersede_inputs`].
    #[inline] pub fn supersede_inputs(&self, inputs: Vec<SupersedeInput<Mutation>>) -> Result<(Vec<protocol::SupersededInput>, Vec<String>), VcsError> { self.live.supersede_inputs(&self.log, &self.wire, &self.cursor, inputs) }

    /// 🪞️ [`StoreLive::draft_inputs`].
    #[inline] pub(super) fn draft_inputs(&self, drafts: &protocol::HistoryInputDrafts) -> Result<(Vec<protocol::SupersededInput>, Vec<String>), VcsError> { self.live.draft_inputs(&self.log, &self.wire, &self.cursor, drafts) }

    /// 🪞️ [`StoreReplay::record_replay_report`].
    #[inline] pub fn record_replay_report(&mut self, report: &protocol::ReplayReport) { self.replay.record_replay_report(report) }

    /// 🪞️ [`StoreReplay::absorb_merge_report`].
    #[inline] pub(super) fn absorb_merge_report(&mut self, report: &semio_os_spr::MergeReport) { self.replay.absorb_merge_report(report) }

    /// 🪞️ [`StoreLog::edit_lane`].
    #[inline] pub fn edit_lane(&self, edit_id: &str) -> HistoryLane { self.log.edit_lane(edit_id) }

    /// 🪞️ [`StoreLog::redo_position`].
    #[inline] pub(super) fn redo_position(&self, lane: impl Fn(HistoryLane) -> bool) -> Option<usize> { self.log.redo_position(lane) }

    /// 🪞️ [`StoreReplay::switch_local_alternative`].
    #[inline] pub(super) async fn switch_local_alternative(&mut self, alternative_id: String) -> Result<(), VcsError> where P: Clone, Mutation: ColdMutation<P> { self.replay.switch_local_alternative(&mut self.log, &mut self.owners, &mut self.wire, &mut self.cursor, &mut self.live, alternative_id).await }

    /// 🪞️ [`StoreReplay::checkout_local_checkpoint`].
    #[inline] pub(super) async fn checkout_local_checkpoint(&mut self, checkpoint_id: String) -> Result<(), VcsError> where P: Clone, Mutation: ColdMutation<P> { self.replay.checkout_local_checkpoint(&mut self.log, &mut self.owners, &mut self.wire, &mut self.cursor, &mut self.live, checkpoint_id).await }


    /// 🪞️ [`StoreLog::pending_checkpoint_transition`].
    #[inline] pub async fn pending_checkpoint_transition(&self, message: Option<String>, authors: Vec<Author>, identity: &mut EntityIdentityAuthority<'_>) -> Result<(semio_os_spr::HistoryTransition, Vec<MutationId>, String), VcsError> { self.log.pending_checkpoint_transition(message, authors, identity).await }

    /// 🪞️ [`StoreReplay::apply_command`].
    #[inline] pub(super) async fn apply_command(&mut self, mutations: Vec<Mutation>, lane: HistoryLane, transaction: Option<protocol::TransactionRef>, identity: &mut EntityIdentityAuthority<'_>) -> Result<(), VcsError> where P: Clone, Mutation: semio_os_spr::ColdMutation<P> { self.replay.apply_command(&mut self.log, &mut self.owners, &mut self.cursor, &mut self.live, mutations, lane, transaction, identity).await }

    /// 🪞️ [`StoreOwners::replace_edit_messages`].
    #[inline] pub fn replace_edit_messages(&mut self, edit_id: &str, messages: Vec<semio_os_spr::MutationMessage>) -> Result<(), VcsError> { self.owners.replace_edit_messages(&mut self.log, edit_id, messages) }

    /// 🪞️ [`StoreOwners::authored_operation_bytes`].
    #[inline] pub fn authored_operation_bytes(&mut self,mutations:&[Mutation],identity:&mut EntityIdentityAuthority<'_>)->Result<Vec<Vec<u8>>,VcsError> { self.owners.authored_operation_bytes(&mut self.log, mutations, identity) }

    /// 🪞️ [`StoreOwners::authored_edit_operation_bytes`].
    #[inline] pub fn authored_edit_operation_bytes(&mut self,identity:&mut EntityIdentityAuthority<'_>)->Result<Option<(Vec<Vec<u8>>,Vec<Vec<u8>>)>,VcsError> { self.owners.authored_edit_operation_bytes(&mut self.log, identity) }

    /// 📸️ The whole document as persisted `pack` + `spr` bytes, closed by its history head; a head that cannot be made is left out and never fails the save.
    pub fn snapshot_pack(&self) -> impl std::future::Future<Output = Result<ArtifactPackFiles, VcsError>> + use<'_, P, Mutation> where P: ArtifactPack + semio_os_store_text_io::ArtifactStoreSnapshot {
        let seal = self.history_head_seal();
        let envelope = self.log.envelope();
        async move { semio_os_store_text_io::text_format::print_document_pack_sealed(envelope, seal.as_ref().map(|seal| seal.as_seal())).await }
    }

    /// 🗞️ [`Self::snapshot_pack`] for a save after every change: only events since the last call are appended.
    pub fn saved_pair(&self) -> impl std::future::Future<Output = Result<(Vec<u8>, Vec<u8>), VcsError>> + use<'_, P, Mutation> where P: ArtifactPack + semio_os_store_text_io::ArtifactStoreSnapshot {
        let seal = self.history_head_seal();
        let appends = self.replay.pending_reprojection.is_none() && self.live.supersessions().is_empty();
        let envelope = self.log.envelope();
        let saved = &self.saved;
        async move {
            let mut held = saved.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take().filter(|_| appends);
            let mut spr = semio_os_store_text_io::text_format::print_document_spr_after(&mut held, envelope).await?;
            if let Some(seal) = seal.as_ref() {
                let seal = seal.as_seal();
                if let Ok(Some(head)) = semio_os_spr::history_head_record(&spr, seal.state, seal.edits as u64, seal.transitions as u64).await {
                    spr.extend(head);
                }
            }
            *saved.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = held;
            Ok((envelope.vcs.genesis.pack().to_vec(), spr))
        }
    }

    /// 🌱️ The `pack` and `spr` of a document that starts at the shown state, without events; the store is not touched.
    pub fn fresh_pair(&self) -> impl std::future::Future<Output = Result<(Vec<u8>, Vec<u8>), VcsError>> + use<'_, P, Mutation> where P: ArtifactPack + semio_os_store_text_io::ArtifactStoreSnapshot {
        let snapshot = self.snapshot_ref().encode_pack_with(&Default::default());
        let envelope = self.log.envelope();
        async move {
            let pack = snapshot.map_err(|error| VcsError::Serialize(error.to_string()))?;
            Ok((pack, semio_os_store_text_io::text_format::print_fresh_document_spr(envelope).await?))
        }
    }

    /// 💾️ [`Self::snapshot_pack`] without its text mirror: the `(pack, spr)` pair a save writes and an archive carries.
    pub fn snapshot_pair(&self) -> impl std::future::Future<Output = Result<(Vec<u8>, Vec<u8>), VcsError>> + use<'_, P, Mutation> where P: ArtifactPack {
        let seal = self.history_head_seal();
        let envelope = self.log.envelope();
        async move { semio_os_store_text_io::text_format::print_document_pair_sealed(envelope, seal.as_ref().map(|seal| seal.as_seal())).await }
    }

    /// 📇️ The head state while the history still holds `edits` edits and `transitions` transitions, else `None`. One uncancellable call whose cost grows with the snapshot.
    pub fn history_head_state_at(&self, edits: u64, transitions: u64) -> Option<Vec<u8>> where P: ArtifactPack {
        let envelope = self.log.envelope();
        if envelope.open_transaction.is_some() || envelope.viewer_checkpoint_id.is_some() || self.replay.pending_reprojection.is_some() || !self.live.supersessions().is_empty()
            || envelope.vcs.edits.len() as u64 != edits || envelope.transitions.len() as u64 != transitions
        {
            return None;
        }
        Some(self.fresh_history_head()?.state)
    }

    /// 📇️ A head of the current position; the caller has ruled out every state that has none.
    fn fresh_history_head(&self) -> Option<semio_os_store_text_io::text_format::HistoryHeadSeal> where P: ArtifactPack {
        let envelope = self.log.envelope();
        let snapshot = self.snapshot_ref().encode_pack_with(&Default::default()).ok()?;
        let applied = self.applied_edit_ids().iter().cloned().collect::<Vec<_>>();
        let (through, except, then) = semio_os_store_text_io::text_format::HistoryHeadState::follow(envelope.vcs.edits.iter().map(|edit| edit.id.as_str()), &applied);
        let position = semio_os_store_text_io::text_format::HistoryHeadPosition {
            except,
            then,
            redo: self.redo_edit_ids().iter().cloned().collect(),
            checkpoint: self.current_checkpoint_id().map(str::to_owned),
            alternative: envelope.active_alternative_id.clone(),
            changes: envelope.vcs.changes.iter().cloned().collect(),
            checkpoints: envelope.vcs.checkpoints.iter().cloned().collect(),
            alternatives: envelope.vcs.alternatives.iter().cloned().collect(),
        };
        let redo_is_empty = position.redo.is_empty();
        let position_key = format!("{:?}", (envelope.transitions.iter().last().map(|transition| &transition.mutation_id), &envelope.active_alternative_id, self.current_checkpoint_id(), &envelope.conflicts));
        let state = semio_os_store_text_io::text_format::HistoryHeadState { through, revision: self.content_revision(), position, snapshot }.encode();
        Some(semio_os_store_text_io::text_format::HistoryHeadSeal { state, edits: envelope.vcs.edits.len(), transitions: envelope.transitions.len(), last_edit: envelope.vcs.edits.iter().last().map(|edit| edit.id.clone()), redo_is_empty, position_key })
    }

    /// 📇️ The head the next save carries: made after a transition, past [`HISTORY_HEAD_MAXIMUM_LATER_EDITS`] or [`HISTORY_HEAD_MAXIMUM_LATER_MUTATIONS`], or when the last one cannot be followed; else kept and later edits replayed.
    /// None exists with an open transaction, a pending re-projection, a supersession or a checked-out checkpoint.
    fn history_head_seal(&self) -> Option<semio_os_store_text_io::text_format::HistoryHeadSeal> where P: ArtifactPack {
        let envelope = self.log.envelope();
        let mut kept = self.head.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if envelope.open_transaction.is_some() || envelope.viewer_checkpoint_id.is_some() || self.replay.pending_reprojection.is_some() || !self.live.supersessions().is_empty() {
            *kept = None;
            return None;
        }
        let edits = envelope.vcs.edits.len();
        let transitions = envelope.transitions.len();
        let position_key = format!("{:?}", (envelope.transitions.iter().last().map(|transition| &transition.mutation_id), &envelope.active_alternative_id, self.current_checkpoint_id(), &envelope.conflicts));
        let reusable = kept.as_ref().is_some_and(|head| {
            head.redo_is_empty
                && head.transitions == transitions
                && head.position_key == position_key
                && head.edits <= edits
                && edits - head.edits <= HISTORY_HEAD_MAXIMUM_LATER_EDITS
                && envelope.vcs.edits.iter().skip(head.edits).map(|edit| edit.forwards.len()).sum::<usize>() <= HISTORY_HEAD_MAXIMUM_LATER_MUTATIONS
                && head.last_edit.as_deref() == head.edits.checked_sub(1).and_then(|last| envelope.vcs.edits.iter().nth(last)).map(|edit| edit.id.as_str())
        });
        if !reusable {
            *kept = Some(self.fresh_history_head()?);
        }
        kept.clone()
    }

    /// 🔭️ Reads the projection after the first `length` applied edits, folded from the nearest retained prefix; the live head does not move.
    pub fn read_prefix_state<R>(&mut self, length: usize, read: impl FnOnce(&P) -> R) -> Result<R, VcsError> where P: Clone, Mutation: semio_os_spr::ColdMutation<P> {
        let (state, mut recorded) = self.live_prefix_state(length)?;
        let answer = read(state.as_ref());
        recorded.push((length, None, state));
        self.admit_prefix_snapshots(recorded)?;
        Ok(answer)
    }

    /// 🪪️ Names a store that has recorded no edit yet, so replicas running one create end at one document; `false` once
    /// anything was recorded.
    pub fn claim_document_identity(&mut self, id: &str) -> bool {
        let pristine = self.log.envelope.vcs.edits.is_empty();
        if pristine { self.log.envelope.id = id.to_string(); }
        pristine
    }

    /// 🪞️ [`StoreLive::snapshot_json`].
    #[inline] pub fn snapshot_json(&self) -> Result<String, VcsError> where P: Clone { self.live.snapshot_json(&self.wire) }

    /// 🪞️ [`StoreLog::envelope_json`].
    #[inline] pub fn envelope_json(&self) -> Result<String, VcsError> where P: ToValue, Mutation: ToValue, { self.log.envelope_json() }



    /// 🪞️ [`StoreLog::announce_tail_edit_payload`].
    #[inline] pub fn announce_tail_edit_payload(&mut self) -> Result<Vec<u8>, VcsError> { self.log.announce_tail_edit_payload() }

    /// 🪞️ [`StoreWire::send_member_mutations`].
    #[inline] pub async fn send_member_mutations(&mut self, owner: &str, slot: &str, child_id: &str, envelopes: Vec<u8>) -> Result<(), VcsError> { self.wire.send_member_mutations(&mut self.owners, owner, slot, child_id, envelopes).await }

    /// 🪞️ [`StoreWire::take_member_inbound`].
    #[inline] pub fn take_member_inbound(&mut self) -> Vec<(String, String, String, semio_framework_value::paged::PagedBytes<{ isize::MAX as usize }>)> { self.wire.take_member_inbound() }

    /// 🪞️ [`StoreWire::announce_history`].
    #[inline] pub(super) async fn announce_history(&mut self) -> Result<(), VcsError> { self.wire.announce_history(&mut self.log, &mut self.owners).await }

    /// 🪞️ [`StoreReplay::detach_backbone`].
    #[inline] pub fn detach_backbone(&mut self) -> Result<Option<Backbones>, VcsError> { self.replay.detach_backbone(&mut self.log, &mut self.owners, &mut self.wire, &mut self.cursor, &mut self.live) }


    /// 🪞️ [`StoreOwners::refuse_with_candidate_dag`].
    #[inline] fn refuse_with_candidate_dag<T>(&mut self, candidate_dag: semio_os_spr::MutationDag, error: VcsError) -> Result<T, VcsError> { self.owners.refuse_with_candidate_dag::<T>(candidate_dag, error) }

    /// 🪞️ [`StoreLog::assert_equivalent_remote_envelope`].
    #[inline] fn assert_equivalent_remote_envelope(&self, existing: &Edit<Mutation>, incoming: &semio_os_spr::MutationEnvelope) -> Result<(), VcsError> { self.log.assert_equivalent_remote_envelope(existing, incoming) }

    /// 📐️ Quotes a search for a transition key from this Store and an exact retained incoming row.
    pub fn transition_key_search_demands()->semio_framework_value::RetirementDemand { StoreLog::<P,Mutation>::transition_key_search_demands() }
    /// 🎟️ Binds the search to this Store’s current generation and original transition ledger.
    pub fn begin_transition_key_search<'a>(&self,incoming:&'a semio_os_spr::MutationEnvelope,grant:RetainedCloneGrant,fuel:u64)->semio_framework_value::RetainedWorkOutcome<(Option<RetainedTransitionKeySearch<'a>>,RetainedCloneProgress)> { self.log.begin_transition_key_search(incoming,self.cursor.generation,grant,fuel) }
    /// 🔎️ Advances one visible transition lookup without materializing the history.
    pub fn advance_transition_key_search(&self,search:&mut RetainedTransitionKeySearch<'_>,grant:RetainedCloneGrant,fuel:u64)->semio_framework_value::RetainedWorkOutcome<(Option<ArtifactHistoryKey>,RetainedCloneProgress)> { self.log.advance_transition_key_search(search,self.cursor.generation,grant,fuel) }

    /// 📐️ Quotes a bounded committed edit candidate search.
    pub fn committed_edit_search_demands()->semio_framework_value::RetirementDemand { StoreLog::<P,Mutation>::committed_edit_search_demands() }
    /// 🎟️ Binds the search to this Store and its current generation.
    pub fn begin_committed_edit_search(&self,incoming:&semio_os_spr::MutationEnvelope,grant:RetainedCloneGrant,fuel:u64)->semio_framework_value::RetainedWorkOutcome<(Option<RetainedCommittedEditSearch>,RetainedCloneProgress)> { self.log.begin_committed_edit_search(incoming,self.cursor.generation,grant,fuel) }
    /// 🔎️ Advances one visible committed edit identity lookup.
    pub fn advance_committed_edit_search(&self,search:&mut RetainedCommittedEditSearch,incoming:&semio_os_spr::MutationEnvelope,grant:RetainedCloneGrant,fuel:u64)->semio_framework_value::RetainedWorkOutcome<(Option<(ArtifactHistoryKey,usize)>,RetainedCloneProgress)> { self.log.advance_committed_edit_search(search,incoming,self.cursor.generation,grant,fuel) }

    /// 🗝️ Issues an original read key for the unchanged completed candidate.
    pub fn committed_edit_read_key(&self,search:&RetainedCommittedEditSearch,incoming:&semio_os_spr::MutationEnvelope,grant:RetainedCloneGrant,fuel:u64)->semio_framework_value::RetainedWorkOutcome<(Option<(semio_os_vcs::ArtifactHistoryReadKey,usize)>,RetainedCloneProgress)> { self.log.committed_edit_read_key(search,incoming,self.cursor.generation,grant,fuel) }

    /// ⛽️ Quotes the parent Store causal duplicate lookup.
    pub fn duplicate_readiness_work()->u64 { StoreLog::<P,Mutation>::duplicate_readiness_work() }
    /// 🧭️ Checks the exact parent document against the current settled causal DAG.
    pub fn duplicate_readiness(&self,incoming:&semio_os_spr::MutationEnvelope,fuel:u64)->semio_framework_value::RetainedWorkOutcome<Option<bool>> { self.log.duplicate_readiness(incoming,fuel) }

    /// 🧭️ Rechecks a retained bounded identity on this current parent Store.
    pub fn duplicate_readiness_scoped(&self,document:&str,mutation:&str,fuel:u64)->semio_framework_value::RetainedWorkOutcome<Option<bool>> { self.log.duplicate_readiness_scoped(document,mutation,fuel) }

    /// 📐️ Quotes borrowing this Store’s causal identity frontier.
    pub fn causal_identity_observation_demands()->semio_framework_value::RetirementDemand { StoreLog::<P,Mutation>::causal_identity_observation_demands() }
    /// 🧭️ Observes one retained member identity against this exact Store’s causal DAG.
    pub fn causal_identity_observation<'a>(&'a self,incoming:&'a semio_os_spr::MutationEnvelope,grant:RetainedCloneGrant,fuel:u64)->semio_framework_value::RetainedWorkOutcome<(Option<semio_os_spr::causal::RetainedDagObservation<'a>>,RetainedCloneProgress)> { self.log.causal_identity_observation(incoming,grant,fuel) }

    /// 📐️ Quotes borrowing this Store’s exact visible transition for canonical comparison.
    pub fn committed_transition_comparison_demands()->semio_framework_value::RetirementDemand { StoreLog::<P,Mutation>::committed_transition_comparison_demands() }
    /// 🔎️ Borrows the retained incoming row and a committed transition from this exact Store.
    pub fn committed_transition_comparison<'a>(&'a self,incoming:&'a semio_os_spr::MutationEnvelope,key:ArtifactHistoryKey,grant:RetainedCloneGrant,fuel:u64)->semio_framework_value::RetainedWorkOutcome<(Option<semio_os_spr::causal::RetainedMutationPayloadComparison<'a>>,RetainedCloneProgress)> { self.log.committed_transition_comparison(incoming,key,grant,fuel) }

    /// 🪞️ [`StoreLog::assert_equivalent_remote_mutation`].
    #[inline] fn assert_equivalent_remote_mutation(&self, incoming: &semio_os_spr::MutationEnvelope) -> Result<(), VcsError> { self.log.assert_equivalent_remote_mutation(incoming) }

    /// 🪞️ [`StoreReplay::resolve_conflict`].
    #[inline] pub async fn resolve_conflict(&mut self, conflict_id: &str, resolution: semio_os_spr::ConflictResolution) -> Result<semio_os_spr::MergeReport, VcsError> where P: Clone + Sync, Mutation: ColdMutation<P>, { self.replay.resolve_conflict(&mut self.log, &mut self.owners, &mut self.wire, &mut self.cursor, &mut self.live, conflict_id, resolution).await }

    /// 🪞️ [`StoreLog::verify_genesis`].
    #[inline] pub(super) fn verify_genesis(&self, pack: &[u8]) -> Result<(), VcsError> { self.log.verify_genesis(pack) }

    /// 🪞️ [`StoreReplay::flush_outbound`].
    #[inline] pub async fn flush_outbound(&mut self) -> Result<(), VcsError> { self.replay.flush_outbound(&mut self.owners, &mut self.wire).await }

    /// 🪞️ [`StoreLog::edit_is_local`].
    #[inline] pub fn edit_is_local(&self, edit_id: &str) -> bool { self.log.edit_is_local(edit_id) }

    /// 🪞️ [`StoreCursor::restamp_applied_tail`].
    #[inline] pub fn restamp_applied_tail(&mut self) { self.cursor.restamp_applied_tail(&mut self.log) }

    /// 🪞️ [`StoreCursor::push_applied_edit_id`].
    #[inline] pub fn push_applied_edit_id(&mut self, edit_id: String) { self.cursor.push_applied_edit_id(&mut self.log, edit_id) }

    /// 🪞️ [`StoreLive::pop_applied_edit_id`].
    #[inline] pub(super) fn pop_applied_edit_id(&mut self) -> Option<String> { self.live.pop_applied_edit_id(&mut self.log, &mut self.cursor) }

    /// 🪞️ [`StoreCursor::push_redo_edit_id`].
    #[inline] pub(super) fn push_redo_edit_id(&mut self, edit_id: String) { self.cursor.push_redo_edit_id(&mut self.log, edit_id) }

    /// 🪞️ [`StoreCursor::pop_redo_edit_id`].
    #[inline] pub(super) fn pop_redo_edit_id(&mut self) -> Option<String> { self.cursor.pop_redo_edit_id(&mut self.log) }

    /// 🪞️ [`StoreReplay::bump`].
    #[inline] pub fn bump(&mut self) -> Result<(), VcsError> { self.replay.bump(&mut self.log, &mut self.owners, &mut self.cursor, &mut self.live) }

    /// 🪞️ [`StoreReplay::assert_mirrors_are_live`].
    #[doc(hidden)] #[inline] pub fn assert_mirrors_are_live(&self) { self.replay.assert_mirrors_are_live(&self.log, &self.cursor, &self.live) }
}

impl<P, Mutation> ArtifactStore<P, Mutation>
where
    P: semio_os_spr::StoreState,
    Mutation: semio_os_spr::StoreMutationFor<P>,
{
}
