//! 🏁️ Retirement and finish phases: the history and pack retirement, the envelope close and the finish of the hydration step. See [`super`].

use super::*;


impl<P, M> RetainedPersistedDocumentHydration<P, M>
where
    P: ArtifactPack + semio_os_store_text_io::ArtifactStoreSnapshot + semio_os_spr::StoreState,
    M: semio_os_spr::StoreMutationFor<P>+protocol::OpBinaryReceiving,
{
    /// 🧹 Retires the history runtime.
    pub(super) fn step_retire_history(&mut self, cx: &mut StepContext<'_>, grant: RetainedCloneGrant) -> PersistedDocumentHydrationStep<P, M> {
        if !self.mutation_admission.terminal_is_empty() {
            if let Err(failure) = cx.with_retained_loan(grant, |cx| cx.with_original_retirement(|cx| self.mutation_admission.retire_step(cx))) {
                *self.original_context_failure = Some(failure);
                return self.reject(MemberOpenDiagnostic::Replay);
            }
            return PersistedDocumentHydrationStep::Pending(self.progress());
        }
        macro_rules! retire {
            ($field:ident) => { if self.$field.is_some() { let step = owned_outcome(cx, grant, &mut self.$field, &mut self.active); return self.admitted_step(step.result, cx); } };
        }
        macro_rules! leased {
            ($field:ident) => { if self.$field.is_some() { let mut lease = self.$field.take().map(semio_framework_value::retirement::arc_custody::ArcLease::new); let step = owned_outcome(cx, grant, &mut lease, &mut self.active); *self.$field = lease.and_then(|lease| lease.0); return self.admitted_step(step.result, cx); } };
        }
        leased!(history);
        retire!(mutation_lookup);
        retire!(pin_refs);
        retire!(edit_lookup);
        retire!(fold);
        retire!(archived_parent_id);
        // The Envelope target leaves replay to the replacement Store initializer.
        retire!(replay_ids);
        retire!(replay_order);
        if self.target==PersistedDocumentHydrationTarget::Envelope&&self.actor.0.has_owner(){if !owned_frame_funded::<semio_framework_value::SharedUtf8>(grant){return PersistedDocumentHydrationStep::Pending(self.progress())}let actor=std::mem::take(&mut self.actor.0);if let Err(error)=self.admit_active(actor,cx,grant){return self.reject(error)}return PersistedDocumentHydrationStep::Pending(self.progress())}
        self.phase = Phase::RetirePack;
        cx.consume_fuel(1);
        PersistedDocumentHydrationStep::Pending(self.progress())
    }

    /// 🗑 Retires the pack.
    pub(super) fn step_retire_pack(&mut self, cx: &mut StepContext<'_>, grant: RetainedCloneGrant) -> PersistedDocumentHydrationStep<P, M> {
        if self.pack.is_some() {
            let step = owned_outcome(cx, grant, &mut self.pack, &mut self.active);
            return self.admitted_step(step.result, cx);
        }
        self.phase = if self.target == PersistedDocumentHydrationTarget::Envelope { Phase::CloseEnvelopeRuntime } else { Phase::Finish };
        cx.consume_fuel(1);
        PersistedDocumentHydrationStep::Pending(self.progress())
    }

    /// 🔒 Closes the envelope runtime.
    pub(super) fn step_close_envelope_runtime(&mut self, cx: &mut StepContext<'_>, grant: RetainedCloneGrant) -> PersistedDocumentHydrationStep<P, M> {
        if self.runtime.is_none(){self.phase=Phase::CloseEnvelopeOwners;cx.consume_fuel(1);return PersistedDocumentHydrationStep::Pending(self.progress())}
        let runtime = self.runtime.as_mut().expect("envelope hydration runtime remains retained");
        let owners = self.owners.as_ref().expect("envelope hydration owner catalog remains retained");
        let before = cx.retained_progress();
        let driven = drive_hydration_runtime(runtime, &owners.initial_snapshot_retirement, cx, grant);
        self.note_retired(cx, before);
        self.retirement_unfunded = matches!(driven, Ok(false)) && cx.retained_progress() == before;
        match driven {
            Ok(true) => {
                self.runtime.take();
                self.phase = Phase::CloseEnvelopeOwners;
            }
            Ok(false) => {}
            Err(error) => return self.reject(error),
        }
        PersistedDocumentHydrationStep::Pending(self.progress())
    }

    /// 🏗️ Prepares the original catalog for an intact envelope handoff.
    pub(super) fn step_prepare_envelope_owners(&mut self, cx: &mut StepContext<'_>, grant: RetainedCloneGrant) -> PersistedDocumentHydrationStep<P, M> {
        let owners = self.owners.as_mut().expect("envelope hydration owner catalog remains retained");
        if owners.constructor_is_complete() { return PersistedDocumentHydrationStep::Pending(self.progress()); }
        let demand = match owners.constructor_demands(grant.maximum_copy_bytes) {
            Ok(demand) => demand,
            Err(_) => return self.reject(MemberOpenDiagnostic::Initialization),
        };
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_capacity_bytes < demand.capacity_bytes || grant.maximum_release_bytes < demand.release_bytes || grant.maximum_depth < demand.depth {
            self.retirement_unfunded = true;
            return PersistedDocumentHydrationStep::Pending(self.progress());
        }
        let before = cx.retained_progress();
        let (result, performed) = match cx.with_original_effect(grant, |_, effect| owners.admit_constructor(effect)) {
            Ok(Some(result)) => result,
            Ok(None) => { self.retirement_unfunded = true; return PersistedDocumentHydrationStep::Pending(self.progress()); }
            Err(_) => return self.reject(MemberOpenDiagnostic::Initialization),
        };
        let (progress, failed) = match result { Ok(progress) => (progress, false), Err((_, progress)) => (progress, true) };
        if let Err(diagnostic) = semio_framework_os_store_member_open::record_member_step_performed(cx, progress, performed) { return self.reject(diagnostic); }
        self.note_retired(cx, before);
        self.retirement_unfunded = cx.retained_progress() == before && performed == 0;
        if failed { return self.reject(MemberOpenDiagnostic::Initialization); }
        PersistedDocumentHydrationStep::Pending(self.progress())
    }

    /// 📦️ The prepared envelope and original catalog are available for an owning recipient.
    pub fn envelope_with_owners_ready(&self) -> bool {
        self.target == PersistedDocumentHydrationTarget::Envelope
            && self.phase == Phase::CloseEnvelopeOwners
            && self.envelope.is_some()
            && self.owners.as_ref().is_some_and(|owners| owners.constructor_is_complete())
    }

    /// 📏️ Quotes the fixed source slots and the recipient built from their original owners.
    pub fn envelope_with_owners_handoff_demand<T>(&self) -> RetirementDemand {
        RetirementDemand {
            copy_bytes: std::mem::size_of_val(&self.envelope)
                + std::mem::size_of_val(&self.owners)
                + std::mem::size_of_val(&self.head_applied)
                + std::mem::size_of_val(&self.head_snapshot)
                + std::mem::size_of::<Option<T>>(),
            depth: 1,
            ..Default::default()
        }
    }

    /// 📤️ Transfers the original envelope, catalog and optional saved head into an empty inline recipient.
    pub fn take_envelope_with_owners<T>(
        &mut self,
        cx: &mut StepContext<'_>,
        grant: RetainedCloneGrant,
        recipient: &mut Option<T>,
        place: impl FnOnce(ArtifactEnvelope<P, M>, DocumentStoreOwners<P, M>, Option<(usize, P)>) -> T,
    ) -> Result<RetainedCloneProgress, semio_framework_job::OriginalTurnFailure> {
        let demand = self.envelope_with_owners_handoff_demand::<T>();
        if !self.envelope_with_owners_ready() || cx.should_yield() || cx.is_cancelled()
            || !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand)
        {
            return Ok(RetainedCloneProgress::default());
        }
        if recipient.is_some() || self.check_authority(cx).is_err() {
            return Err(ValueError::invariant("hydrated envelope handoff lost its original recipient").into());
        }
        if self.remaining_owner_for_transfer(true).is_some() || self.head_applied.is_some() != self.head_snapshot.is_some() {
            return Err(ValueError::invariant("hydrated envelope still has ownership outside the handoff").into());
        }
        if !cx.charge_retained_item(demand.copy_bytes, 0, 0)? { return Ok(RetainedCloneProgress::default()); }
        let envelope = self.envelope.take().expect("prepared envelope remains retained");
        let owners = self.owners.take().expect("prepared envelope catalog remains retained");
        let head = self.take_replacement_head();
        *recipient = Some(place(envelope, owners, head));
        self.terminal = true;
        self.phase = Phase::Finish;
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
    }

    /// 🔐 Closes the envelope owners.
    pub(super) fn step_close_envelope_owners(&mut self, cx: &mut StepContext<'_>, grant: RetainedCloneGrant) -> PersistedDocumentHydrationStep<P, M> {
        let owners = self.owners.as_mut().expect("envelope hydration owner catalog remains retained");
        let child = RetainedCloneGrant { maximum_items: grant.maximum_items.min(1), maximum_depth: grant.maximum_depth.saturating_sub(1), ..grant };
        let before = cx.retained_progress();
        let (step, performed) = match cx.with_original_effect(child, |_, effect| owners.close_uninstalled_owners_step(effect)) {
            Ok(Some((Ok(step), performed))) => (step, performed),
            Ok(Some((Err(_), _))) | Err(_) => return self.reject(MemberOpenDiagnostic::Initialization),
            Ok(None) => return PersistedDocumentHydrationStep::Pending(self.progress()),
        };
        if semio_framework_value::retained_clone::admit_retained_clone_close(child, step, owners.uninstalled_owners_terminal_is_empty(), "hydration envelope owner catalog").is_err() { return self.reject(MemberOpenDiagnostic::Initialization); }
        self.note_retired(cx, before);
        match step {
            RetainedCloneStep::Complete(_) => {
                self.owners.take();
                let envelope = self.envelope.take().expect("hydrated envelope remains retained until owner-catalog close");
                assert!(self.runtime.is_none(), "envelope hydration runtime closes before handoff");
                self.terminal = true;
                return PersistedDocumentHydrationStep::Ready(PersistedDocumentHydrationOutput::Envelope(envelope));
            }
            RetainedCloneStep::Progress(progress) => if let Err(diagnostic) = semio_framework_os_store_member_open::record_member_step_performed(cx, progress, performed) { return self.reject(diagnostic); },
        }
        self.retirement_unfunded = cx.retained_progress() == before;
        PersistedDocumentHydrationStep::Pending(self.progress())
    }

    /// 🏆 Finishes the hydration.
    pub(super) fn step_finish(&mut self) -> PersistedDocumentHydrationStep<P, M> {
        let envelope = self.envelope.take().expect("hydrated envelope remains retained");
        let output = match self.target {
            PersistedDocumentHydrationTarget::Store { generation } => {
                let mut runtime = self.runtime.take().expect("hydrated runtime remains retained");
                let cursor = envelope.cursor.as_ref().expect("persisted cursor remains retained");
                runtime.set_current_checkpoint_id(cursor.checkpoint_id.clone());
                let owners = self.owners.take().expect("store hydration owners remain retained");
                PersistedDocumentHydrationOutput::Store(Box::new(ArtifactStore::from_initialized_runtime_with_owners(envelope, runtime, generation, owners)))
            }
            PersistedDocumentHydrationTarget::Envelope => unreachable!("envelope hydration hands off while closing its uninstalled owner catalog"),
        };
        self.terminal = true;
        PersistedDocumentHydrationStep::Ready(output)
    }
}
