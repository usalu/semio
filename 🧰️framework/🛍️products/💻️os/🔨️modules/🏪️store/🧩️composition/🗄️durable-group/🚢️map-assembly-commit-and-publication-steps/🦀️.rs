//! 🚢️ Map assembly commit and publication steps: the map assembly operations that commit, publish and verify the three member stores. See [`super`].

use super::*;
use semio_framework_value::{
    RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep,
    RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind,
    native_decoding::{NativeReceivingEffectFailure, NativeReceivingEffectPhase, NativeReceivingEffectPoll},
    retained_clone::retained_clone_grant_admits,
    retirement::controlled::ControlledRetirement,
};
use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;
use semio_os_store_one_item::ArtifactStoreOneItemGrant;
use semio_os_vcs::{ArtifactGroupVisibility, ArtifactGroupVisibilityOwner};

static NEXT_RECEIPT_HANDOFF: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

fn commit_journal_visibility_step(
    receipt: Option<&DurableOwnedGroupJournalReceiptV1>,
    decision_sha256: &str,
    anchor_sha256: Option<&str>,
    visibility: &mut Option<ArtifactGroupVisibilityOwner>,
    phase: &mut DurableOwnedThreeStoreCommitPhaseV1,
    settling: &mut bool,
    invalid: &mut bool,
    effect: &mut RetainedAllocationEffect<'_>,
) -> Result<RetainedCloneStep, ValueError> {
    let demand = RetirementDemand { copy_bytes: size_of::<DurableOwnedThreeStoreCommitPhaseV1>() + 2 * size_of::<bool>() + size_of::<u8>(), depth: 1, ..Default::default() };
    if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 3 || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
    let valid = receipt.zip(anchor_sha256).is_some_and(|(receipt, anchor)| receipt.decision_sha256.len() == 64 && receipt.anchor_sha256.len() == 64 && decision_sha256.len() == 64 && anchor.len() == 64 && receipt.decision_sha256 == decision_sha256 && receipt.anchor_sha256 == anchor);
    if !valid {
        if !effect.performed(1)? { return Err(ValueError::invariant("journal rejection lost its admitted Work")); }
        *invalid = true;
        *settling = true;
        return Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: 2 * size_of::<bool>(), ..Default::default() }));
    }
    if !effect.performed(1)? { return Err(ValueError::invariant("journal visibility lost its admitted Work")); }
    if !visibility.as_mut().is_some_and(ArtifactGroupVisibilityOwner::commit) { *settling = true; return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "journal visibility cannot commit")); }
    if !effect.performed(1)? { *settling = true; return Err(ValueError::invariant("journal phase lost its admitted Work")); }
    *phase = DurableOwnedThreeStoreCommitPhaseV1::PublishingParentLease;
    *settling = true;
    Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
}

fn invalid_receipt_retirement_demand(receipt: &Option<DurableOwnedGroupJournalReceiptV1>, owner: &Option<InvalidJournalReceiptRetirementV1>) -> Result<RetirementDemand, ValueError> {
    let Some(owner) = owner.as_ref() else {
        if receipt.is_none() { return Err(ValueError::invariant("invalid journal receipt lost its original owner")); }
        return Ok(RetirementDemand { copy_bytes: size_of::<Option<DurableOwnedGroupJournalReceiptV1>>() + size_of::<Option<InvalidJournalReceiptRetirementV1>>(), depth: 1, ..Default::default() });
    };
    let Some(receipt) = owner.receipt.as_ref() else {
        return Ok(RetirementDemand { copy_bytes: size_of::<Option<InvalidJournalReceiptRetirementV1>>() + size_of::<bool>(), depth: 1, ..Default::default() });
    };
    let release_bytes = if receipt.anchor_sha256.capacity() != 0 { receipt.anchor_sha256.capacity() } else { receipt.decision_sha256.capacity() };
    let copy_bytes = if release_bytes != 0 { size_of::<String>() } else { size_of::<Option<DurableOwnedGroupJournalReceiptV1>>() };
    Ok(RetirementDemand { copy_bytes, release_bytes, depth: 1, ..Default::default() })
}

fn retire_invalid_receipt_step(receipt: &mut Option<DurableOwnedGroupJournalReceiptV1>, owner: &mut Option<InvalidJournalReceiptRetirementV1>, invalid: &mut bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
    let demand = invalid_receipt_retirement_demand(receipt, owner)?;
    if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
    if owner.is_none() {
        *owner = Some(InvalidJournalReceiptRetirementV1 { receipt: receipt.take() });
    } else if let Some(original) = owner.as_mut().and_then(|owner| owner.receipt.as_mut()) {
        if original.anchor_sha256.capacity() != 0 { drop(std::mem::take(&mut original.anchor_sha256)); }
        else if original.decision_sha256.capacity() != 0 { drop(std::mem::take(&mut original.decision_sha256)); }
        else { owner.as_mut().expect("selected receipt retirement").receipt = None; }
    } else {
        drop(owner.take());
        *invalid = false;
    }
    Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() }))
}

fn publish_lease_step(
    registry: &semio_os_store_read::SnapshotReadLeaseRegistry,
    generation: u64,
    revision: [u8; 32],
    phase: &mut DurableOwnedThreeStoreCommitPhaseV1,
    next: DurableOwnedThreeStoreCommitPhaseV1,
    settling: &mut bool,
    effect: &mut RetainedAllocationEffect<'_>,
) -> Result<RetainedCloneStep, ValueError> {
    let demand = RetirementDemand { copy_bytes: std::mem::size_of_val(phase), depth: 1, ..Default::default() };
    if !retained_clone_grant_admits(effect.grant(), demand) { return Ok(RetainedCloneStep::Progress(Default::default())); }
    if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
    if !registry.publish_authority(generation, revision) { return Ok(RetainedCloneStep::Progress(Default::default())); }
    if !effect.performed(1)? { return Err(ValueError::invariant("lease publication lost its admitted phase Work")); }
    *phase = next;
    *settling = true;
    Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of_val(phase), ..Default::default() }))
}

fn abort_journal_visibility_step(visibility: &mut Option<ArtifactGroupVisibilityOwner>, phase: &mut DurableOwnedThreeStoreCommitPhaseV1, settling: &mut bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
    let demand = RetirementDemand { copy_bytes: size_of::<DurableOwnedThreeStoreCommitPhaseV1>() + 2 * size_of::<bool>() + size_of::<u8>(), depth: 1, ..Default::default() };
    if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 2 || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
    if !visibility.as_mut().is_some_and(ArtifactGroupVisibilityOwner::abort) { *settling = true; return Err(ValueError::invariant("exclusive pending abort visibility changed")); }
    if !effect.performed(1)? { *settling = true; return Err(ValueError::invariant("abort phase lost its admitted Work")); }
    *phase = DurableOwnedThreeStoreCommitPhaseV1::AbortingValue;
    *settling = true;
    Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
}

#[cfg(test)]
#[path = "🧪️tests/🔐️lease-publication/🦀️.rs"]
mod lease_publication_law;

impl<ParentP: Send + Sync + 'static, ParentMutation, DrawingP: Send + Sync + 'static, DrawingMutation, ValueP: Send + Sync + 'static, ValueMutation> DurableOwnedThreeStoreCommitV1<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation>
where
    ParentP: DurableStoreSnapshot,
    ParentMutation: DurableStoreMutation<ParentP>,
    DrawingP: DurableStoreSnapshot,
    DrawingMutation: DurableStoreMutation<DrawingP>,
    ValueP: DurableStoreSnapshot,
    ValueMutation: DurableStoreMutation<ValueP>,
{
    pub fn phase(&self) -> DurableOwnedThreeStoreCommitPhaseV1 {
        self.phase
    }

    pub fn cancel(&mut self) -> bool {
        if self.recovery_committed {
            return false;
        }
        if matches!(
            self.phase,
            DurableOwnedThreeStoreCommitPhaseV1::PublishingParentLease
                | DurableOwnedThreeStoreCommitPhaseV1::PublishingDrawingLease
                | DurableOwnedThreeStoreCommitPhaseV1::PublishingValueLease
                | DurableOwnedThreeStoreCommitPhaseV1::AdoptingParent
                | DurableOwnedThreeStoreCommitPhaseV1::AdoptingDrawing
                | DurableOwnedThreeStoreCommitPhaseV1::AdoptingValue
                | DurableOwnedThreeStoreCommitPhaseV1::ClearingParent
                | DurableOwnedThreeStoreCommitPhaseV1::ClearingDrawing
                | DurableOwnedThreeStoreCommitPhaseV1::ClearingValue
                | DurableOwnedThreeStoreCommitPhaseV1::AwaitingAck
                | DurableOwnedThreeStoreCommitPhaseV1::ClosingJournal
                | DurableOwnedThreeStoreCommitPhaseV1::Complete
        ) {
            return false;
        }
        self.cancel_requested = true;
        true
    }

    /// 🧳️ Transfers the exact compound journal-action refusal for funded caller-owned retirement.
    pub fn take_journal_action_failure(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(NativeReceivingEffectFailure<ValueError>, RetainedCloneProgress)>, ValueError> {
        if self.journal_birth_failure.is_none(){return Ok(None)}
        let copy=std::mem::size_of_val(&self.journal_birth_failure);
        let demand=RetirementDemand{copy_bytes:copy,depth:1,..Default::default()};
        if !retained_clone_grant_admits(effect.grant(),demand)||!effect.performed(1)?{return Ok(None)}
        Ok(Some((self.journal_birth_failure.take().unwrap(),RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()})))
    }

    fn begin_abort(&mut self) -> Result<(), DurableOwnedGroupDecisionError> {
        if !self.visibility_owner.as_mut().is_some_and(ArtifactGroupVisibilityOwner::abort) {
            return Err(DurableOwnedGroupDecisionError::InvalidFrontier);
        }
        self.phase = DurableOwnedThreeStoreCommitPhaseV1::AbortingValue;
        Ok(())
    }

    pub fn visibility(&self) -> Result<Arc<ArtifactGroupVisibility>, DurableOwnedGroupDecisionError> {
        self.visibility.as_ref().map(Arc::clone).ok_or(DurableOwnedGroupDecisionError::InvalidFrontier)
    }

    pub fn acknowledge(&mut self, receipt: &DurableOwnedGroupJournalReceiptV1) -> bool {
        if self.phase != DurableOwnedThreeStoreCommitPhaseV1::AwaitingAck || self.receipt.as_ref() != Some(receipt) {
            return false;
        }
        self.phase = DurableOwnedThreeStoreCommitPhaseV1::ClosingJournal;
        true
    }

    /// 📏️ Quotes acknowledgement and transfer of the exact receipt into its resident destination.
    pub fn acknowledgement_handoff_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<DurableOwnedGroupJournalReceiptHandoffV1>>() + size_of::<DurableOwnedGroupJournalReceiptV1>() + size_of::<Option<DurableOwnedGroupJournalReceiptV1>>() + size_of::<DurableOwnedThreeStoreCommitPhaseV1>(), depth: 1, ..Default::default() }
    }

    /// ✅️ Acknowledges the exact capability and writes its original receipt before the Construction post.
    pub fn acknowledge_handoff_into(&mut self, handoff: &mut Option<DurableOwnedGroupJournalReceiptHandoffV1>, output: &mut Option<DurableOwnedGroupJournalReceiptV1>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if output.is_some() { return Err(ValueError::invariant("acknowledged receipt output remains occupied")); }
        let Some(original) = handoff.as_ref() else { return Ok(None); };
        if self.phase != DurableOwnedThreeStoreCommitPhaseV1::AwaitingAck || self.receipt_handoff != Some(original.identity) { return Err(ValueError::invariant("acknowledgement capability belongs to another original host")); }
        let demand = Self::acknowledgement_handoff_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 || !effect.performed(1)? { return Ok(None); }
        *output = Some(handoff.take().expect("validated journal receipt capability remains resident").receipt);
        self.phase = DurableOwnedThreeStoreCommitPhaseV1::ClosingJournal;
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }

    pub(super) fn acknowledge_original_receipt(&mut self) -> bool {
        if self.phase != DurableOwnedThreeStoreCommitPhaseV1::AwaitingAck || self.receipt.is_none() { return false; }
        self.phase = DurableOwnedThreeStoreCommitPhaseV1::ClosingJournal;
        true
    }

    /// 📏️ Quotes the original receipt move and the coordinator's fixed acknowledgement stamp.
    pub fn acknowledgement_receipt_handoff_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<DurableOwnedGroupJournalReceiptHandoffV1>() + size_of::<Option<DurableOwnedGroupJournalReceiptHandoffV1>>() + size_of::<Option<u64>>(), depth: 1, ..Default::default() }
    }

    /// ⏱️ Quotes the identity reservation and original receipt transfer.
    pub fn acknowledgement_receipt_handoff_work() -> u64 { 2 }

    /// 👁️ Borrows the original receipt while it remains under the coordinator's custody.
    pub fn acknowledgement_receipt(&self) -> Option<&DurableOwnedGroupJournalReceiptV1> {
        (self.phase == DurableOwnedThreeStoreCommitPhaseV1::AwaitingAck).then_some(self.receipt.as_ref()).flatten()
    }

    /// 🧾️ Moves the exact original receipt into a resident caller slot while retaining its authenticated stamp.
    pub fn take_acknowledgement_receipt_into(&mut self, output: &mut Option<DurableOwnedGroupJournalReceiptHandoffV1>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if output.is_some() { return Err(ValueError::invariant("acknowledgement receipt output remains occupied")); }
        if self.phase != DurableOwnedThreeStoreCommitPhaseV1::AwaitingAck || self.receipt.is_none() || self.receipt_handoff.is_some() { return Ok(None); }
        let receipt = self.receipt.as_ref().unwrap();
        let decision = self.decision.as_ref().ok_or_else(|| ValueError::invariant("acknowledgement lost its original decision"))?;
        if receipt.decision_sha256 != decision.decision_sha256 || receipt.anchor_sha256 != decision.anchor_sha256 { return Err(ValueError::invariant("acknowledgement receipt changed its original decision")); }
        let demand = Self::acknowledgement_receipt_handoff_demand();
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < Self::acknowledgement_receipt_handoff_work() || !effect.performed(1)? { return Ok(None); }
        let identity = NEXT_RECEIPT_HANDOFF.load(std::sync::atomic::Ordering::Relaxed);
        let next = identity.checked_add(1).ok_or_else(|| ValueError::invariant("journal receipt handoff identities exhausted"))?;
        if NEXT_RECEIPT_HANDOFF.compare_exchange(identity, next, std::sync::atomic::Ordering::Relaxed, std::sync::atomic::Ordering::Relaxed).is_err() { return Ok(None); }
        if !effect.performed(1)? { return Err(ValueError::invariant("journal receipt transfer lost its admitted Work")); }
        self.receipt_handoff = Some(identity);
        *output = Some(DurableOwnedGroupJournalReceiptHandoffV1 { receipt: self.receipt.take().expect("validated original journal receipt remains resident"), identity });
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.phase == DurableOwnedThreeStoreCommitPhaseV1::Complete
            && self.parent.is_none()
            && self.drawing.is_none()
            && self.value.is_none()
            && self.decision.is_none()
            && self.decision_retirement.is_none() && self.output_retirement.is_none()
            && self.decision_pack.is_none()
            && self.decision_sha256.is_empty()
            && self.visibility_owner.is_none()
            && self.visibility.is_none()
            && self.journal.is_none()
            && self.journal_birth_failure.is_none() && !self.journal_birth_refused
            && !self.lease_publication_settling
            && !self.abort_transition_settling
            && !self.abort_transition_started
            && !self.journal_receipt_started
            && !self.journal_absence_started
            && !self.journal_commit_started && !self.journal_commit_settling
            && self.invalid_receipt_retirement.is_none() && !self.journal_receipt_invalid && !self.invalid_receipt_turn_started
            && self.journal_birth_demand.is_none() && self.journal_birth_work.is_none()
            && self.journal_birth_effect.phase()==NativeReceivingEffectPhase::Empty
            && self.receipt.is_none()
            && self.receipt_handoff.is_none()
    }

    pub fn mount_map(
        self,
        parent: ArtifactStore<ParentP, ParentMutation>,
        drawing: ArtifactStore<DrawingP, DrawingMutation>,
        value: ArtifactStore<ValueP, ValueMutation>,
        sink: Box<dyn DurableOwnedGroupJournalSinkV1>,
    ) -> DurableOwnedMapCommitHostV1<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation> {
        DurableOwnedMapCommitHostV1 {
            operation: std::mem::ManuallyDrop::new(Some(DurableOwnedMapCommitOperationV1 {
                parent: std::mem::ManuallyDrop::new(Some(parent)),
                drawing: std::mem::ManuallyDrop::new(Some(drawing)),
                value: std::mem::ManuallyDrop::new(Some(value)),
                coordinator: std::mem::ManuallyDrop::new(Some(self)),
                sink: std::mem::ManuallyDrop::new(Some(sink)),
            })),
        }
    }

    pub fn advance(
        &mut self,
        parent_store: &mut ArtifactStore<ParentP, ParentMutation>,
        drawing_store: &mut ArtifactStore<DrawingP, DrawingMutation>,
        value_store: &mut ArtifactStore<ValueP, ValueMutation>,
        sink: &mut dyn DurableOwnedGroupJournalSinkV1,
        grant: ArtifactStoreOneItemGrant,
        receiving: &mut NativeDecodeControl<'_>,
    ) -> Result<DurableOwnedThreeStoreCommitAdvanceV1, DurableOwnedGroupDecisionError> {
        self.advance_with_sink(parent_store, drawing_store, value_store, Some(sink), grant, receiving)
    }

    pub(super) fn advance_recovery(
        &mut self,
        parent_store: &mut ArtifactStore<ParentP, ParentMutation>,
        drawing_store: &mut ArtifactStore<DrawingP, DrawingMutation>,
        value_store: &mut ArtifactStore<ValueP, ValueMutation>,
        grant: ArtifactStoreOneItemGrant,
        receiving: &mut NativeDecodeControl<'_>,
    ) -> Result<DurableOwnedThreeStoreCommitAdvanceV1, DurableOwnedGroupDecisionError> {
        self.advance_with_sink(parent_store, drawing_store, value_store, None, grant, receiving)
    }

    fn advance_with_sink(
        &mut self,
        parent_store: &mut ArtifactStore<ParentP, ParentMutation>,
        drawing_store: &mut ArtifactStore<DrawingP, DrawingMutation>,
        value_store: &mut ArtifactStore<ValueP, ValueMutation>,
        sink: Option<&mut dyn DurableOwnedGroupJournalSinkV1>,
        grant: ArtifactStoreOneItemGrant,
        receiving: &mut NativeDecodeControl<'_>,
    ) -> Result<DurableOwnedThreeStoreCommitAdvanceV1, DurableOwnedGroupDecisionError> {
        if self.phase == DurableOwnedThreeStoreCommitPhaseV1::Complete {
            return Ok(DurableOwnedThreeStoreCommitAdvanceV1::Complete);
        }
        if !grant.permits_one() {
            return Ok(DurableOwnedThreeStoreCommitAdvanceV1::Blocked);
        }
        macro_rules! settle_journal_commit {
            ($poll:expr) => {{
                return match $poll {
                    NativeReceivingEffectPoll::Pending { .. } => Ok(DurableOwnedThreeStoreCommitAdvanceV1::Blocked),
                    NativeReceivingEffectPoll::Complete(turn) => {
                        self.journal_birth_demand = None;
                        self.journal_birth_work = None;
                        self.journal_commit_started = false;
                        self.journal_commit_settling = false;
                        match turn.result {
                            Ok(step) => { let receipt = step.progress(); Ok(if receipt == Default::default() { DurableOwnedThreeStoreCommitAdvanceV1::Blocked } else { DurableOwnedThreeStoreCommitAdvanceV1::DiagnosticProgress(self.phase, receipt) }) }
                            Err(failure) => {
                                let exact = failure.producer_refusal.is_none() && failure.work_refusal.is_none() && failure.receiving.is_empty();
                                let reason = failure.child.as_ref().map(|error| error.message.as_ref());
                                if exact && reason == Some("journal receipt identity mismatch") { return Err(DurableOwnedGroupDecisionError::InvalidHash); }
                                if exact && reason == Some("journal visibility cannot commit") { return Err(DurableOwnedGroupDecisionError::InvalidFrontier); }
                                self.journal_birth_refused = true;
                                self.journal_birth_failure = Some(failure);
                                Err(DurableOwnedGroupDecisionError::Retirement(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"journal visibility commit retains its original receiving refusal")))
                            }
                        }
                    }
                };
            }};
        }
        if self.journal_commit_settling {
            let demand = self.journal_birth_demand.expect("resident journal commit demand");
            let poll = receiving.receive_effect(demand, 3, &mut self.journal_birth_effect, |_, _| unreachable!("performed journal commit must only settle")).map_err(DurableOwnedGroupDecisionError::Retirement)?;
            settle_journal_commit!(poll);
        }
        if self.abort_transition_settling {
            let demand = self.journal_birth_demand.expect("resident abort transition demand");
            let poll = receiving.receive_effect(demand, 2, &mut self.journal_birth_effect, |_, _| unreachable!("performed abort transition must only settle")).map_err(DurableOwnedGroupDecisionError::Retirement)?;
            return match poll {
                NativeReceivingEffectPoll::Pending { .. } => Ok(DurableOwnedThreeStoreCommitAdvanceV1::Blocked),
                NativeReceivingEffectPoll::Complete(turn) => {
                    self.journal_birth_demand = None;
                    self.journal_birth_work = None;
                    self.abort_transition_settling = false;
                    self.abort_transition_started = false;
                    match turn.result {
                        Ok(step) => Ok(DurableOwnedThreeStoreCommitAdvanceV1::DiagnosticProgress(self.phase, step.progress())),
                        Err(failure) => {
                            self.journal_birth_refused = true;
                            self.journal_birth_failure = Some(failure);
                            Err(DurableOwnedGroupDecisionError::Retirement(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"abort transition retains its original receiving refusal")))
                        }
                    }
                }
            };
        }
        if matches!(self.phase, DurableOwnedThreeStoreCommitPhaseV1::PublishingParentLease | DurableOwnedThreeStoreCommitPhaseV1::PublishingDrawingLease | DurableOwnedThreeStoreCommitPhaseV1::PublishingValueLease | DurableOwnedThreeStoreCommitPhaseV1::AdoptingParent) {
            if self.journal_birth_refused {
                return Err(DurableOwnedGroupDecisionError::Retirement(ValueError::literal(ValueRefusalKind::UnsupportedOwner, "lease publication retains its original receiving refusal")));
            }
            if self.lease_publication_settling && self.journal_birth_effect.phase() != NativeReceivingEffectPhase::Empty {
                let demand = self.journal_birth_demand.expect("resident lease publication demand");
                let poll = receiving.receive_effect(demand, 2, &mut self.journal_birth_effect, |_, _| unreachable!("resident lease publication must only settle")) .map_err(DurableOwnedGroupDecisionError::Retirement)?;
                return match poll {
                    NativeReceivingEffectPoll::Pending { .. } => Ok(DurableOwnedThreeStoreCommitAdvanceV1::Blocked),
                    NativeReceivingEffectPoll::Complete(turn) => {
                        self.journal_birth_demand = None;
                        self.journal_birth_work = None;
                        self.lease_publication_settling = false;
                        match turn.result {
                            Ok(step) => Ok(DurableOwnedThreeStoreCommitAdvanceV1::DiagnosticProgress(self.phase, step.progress())),
                            Err(failure) => {
                                self.journal_birth_refused = true;
                                self.journal_birth_failure = Some(failure);
                                Err(DurableOwnedGroupDecisionError::Retirement(ValueError::literal(ValueRefusalKind::UnsupportedOwner, "lease publication retains its original receiving refusal")))
                            }
                        }
                    }
                };
            }
        }
        let cancelled_before_journal = self.cancel_requested
            && matches!(self.phase, DurableOwnedThreeStoreCommitPhaseV1::StagingParent | DurableOwnedThreeStoreCommitPhaseV1::StagingDrawing | DurableOwnedThreeStoreCommitPhaseV1::StagingValue | DurableOwnedThreeStoreCommitPhaseV1::StartingJournal)
            && (self.phase != DurableOwnedThreeStoreCommitPhaseV1::StartingJournal || self.abort_transition_started || (self.journal_birth_effect.phase() == NativeReceivingEffectPhase::Empty && self.journal.is_none() && self.journal_birth_failure.is_none() && !self.journal_birth_refused));
        let settled_journal_absence = self.phase == DurableOwnedThreeStoreCommitPhaseV1::Journal
            && self.receipt.is_none() && !self.journal_receipt_invalid && self.invalid_receipt_retirement.is_none()
            && (self.abort_transition_started || (!self.journal_absence_started && self.journal_birth_effect.phase() == NativeReceivingEffectPhase::Empty && self.journal.as_ref().is_some_and(|journal| journal.absence_confirmed())));
        if cancelled_before_journal || settled_journal_absence {
            if self.journal_birth_refused { return Err(DurableOwnedGroupDecisionError::Retirement(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"abort transition retains its original receiving refusal"))); }
            if self.visibility_owner.is_none() || self.visibility.as_ref().is_none_or(|visibility| !visibility.pending()) { return Err(DurableOwnedGroupDecisionError::InvalidFrontier); }
            let demand = RetirementDemand { copy_bytes: size_of::<DurableOwnedThreeStoreCommitPhaseV1>() + 2 * size_of::<bool>() + size_of::<u8>(), depth: 1, ..Default::default() };
            if !retained_clone_grant_admits(grant.retained_grant(), demand) { return Ok(DurableOwnedThreeStoreCommitAdvanceV1::Blocked); }
            self.journal_birth_demand = Some(demand);
            self.journal_birth_work = Some(2);
            self.abort_transition_started = true;
            let poll = receiving.receive_effect(demand, 2, &mut self.journal_birth_effect, |_, effect| {
                let result = abort_journal_visibility_step(&mut self.visibility_owner, &mut self.phase, &mut self.abort_transition_settling, effect);
                RetainedWorkOutcome { result, work: effect.performed_work() }
            }).map_err(DurableOwnedGroupDecisionError::Retirement)?;
            return match poll {
                NativeReceivingEffectPoll::Pending { .. } => Ok(DurableOwnedThreeStoreCommitAdvanceV1::Blocked),
                NativeReceivingEffectPoll::Complete(turn) => {
                    self.journal_birth_demand = None;
                    self.journal_birth_work = None;
                    self.abort_transition_settling = false;
                    self.abort_transition_started = false;
                    match turn.result {
                        Ok(step) => { let receipt = step.progress(); Ok(if receipt == Default::default() { DurableOwnedThreeStoreCommitAdvanceV1::Blocked } else { DurableOwnedThreeStoreCommitAdvanceV1::DiagnosticProgress(self.phase, receipt) }) }
                        Err(failure) => { self.journal_birth_refused = true; self.journal_birth_failure = Some(failure); Err(DurableOwnedGroupDecisionError::Retirement(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"abort transition retains its original receiving refusal"))) }
                    }
                }
            };
        }
        macro_rules! publish_lease {
            ($store:expr, $next:expr) => {{
                let root = $store.wire.durable_group_root.as_ref().ok_or(DurableOwnedGroupDecisionError::InvalidFrontier)?;
                let demand = RetirementDemand { copy_bytes: std::mem::size_of_val(&self.phase), depth: 1, ..Default::default() };
                if !retained_clone_grant_admits(grant.retained_grant(), demand) {
                    return Ok(DurableOwnedThreeStoreCommitAdvanceV1::Blocked);
                }
                self.journal_birth_demand = Some(demand);
                self.journal_birth_work = Some(2);
                let poll = receiving.receive_effect(demand, 2, &mut self.journal_birth_effect, |_, effect| {
                    let result = publish_lease_step(&$store.owners.snapshot_read_leases, root.generation, root.content_revision, &mut self.phase, $next, &mut self.lease_publication_settling, effect);
                    RetainedWorkOutcome { result, work: effect.performed_work() }
                }).map_err(DurableOwnedGroupDecisionError::Retirement)?;
                return match poll {
                    NativeReceivingEffectPoll::Pending { .. } => Ok(DurableOwnedThreeStoreCommitAdvanceV1::Blocked),
                    NativeReceivingEffectPoll::Complete(turn) => {
                        self.journal_birth_demand = None;
                        self.journal_birth_work = None;
                        self.lease_publication_settling = false;
                        match turn.result {
                            Ok(step) => {
                                let receipt = step.progress();
                                Ok(if receipt == Default::default() { DurableOwnedThreeStoreCommitAdvanceV1::Blocked } else { DurableOwnedThreeStoreCommitAdvanceV1::DiagnosticProgress(self.phase, receipt) })
                            }
                            Err(failure) => {
                                self.journal_birth_refused = true;
                                self.journal_birth_failure = Some(failure);
                                Err(DurableOwnedGroupDecisionError::Retirement(ValueError::literal(ValueRefusalKind::UnsupportedOwner, "lease publication retains its original receiving refusal")))
                            }
                        }
                    }
                };
            }};
        }
        match self.phase {
            DurableOwnedThreeStoreCommitPhaseV1::StagingParent => {
                let visibility = self.visibility.as_ref().ok_or(DurableOwnedGroupDecisionError::InvalidFrontier)?;
                let outcome = self.parent.take().ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?;
                match stage_store_member(&mut parent_store.parts(), outcome, visibility, grant) {
                    Ok(()) => self.phase = DurableOwnedThreeStoreCommitPhaseV1::StagingDrawing,
                    Err((error, outcome)) => {
                        self.parent = Some(outcome);
                        if !self.recovery_committed {
                            self.begin_abort()?;
                        }
                        return Err(error);
                    }
                }
            }
            DurableOwnedThreeStoreCommitPhaseV1::StagingDrawing => {
                let visibility = self.visibility.as_ref().ok_or(DurableOwnedGroupDecisionError::InvalidFrontier)?;
                let outcome = self.drawing.take().ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?;
                match stage_store_member(&mut drawing_store.parts(), outcome, visibility, grant) {
                    Ok(()) => self.phase = DurableOwnedThreeStoreCommitPhaseV1::StagingValue,
                    Err((error, outcome)) => {
                        self.drawing = Some(outcome);
                        if !self.recovery_committed {
                            self.begin_abort()?;
                        }
                        return Err(error);
                    }
                }
            }
            DurableOwnedThreeStoreCommitPhaseV1::StagingValue => {
                let visibility = self.visibility.as_ref().ok_or(DurableOwnedGroupDecisionError::InvalidFrontier)?;
                let outcome = self.value.take().ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?;
                match stage_store_member(&mut value_store.parts(), outcome, visibility, grant) {
                    Ok(()) => self.phase = DurableOwnedThreeStoreCommitPhaseV1::StartingJournal,
                    Err((error, outcome)) => {
                        self.value = Some(outcome);
                        if !self.recovery_committed {
                            self.begin_abort()?;
                        }
                        return Err(error);
                    }
                }
            }
            DurableOwnedThreeStoreCommitPhaseV1::StartingJournal => {
                if self.journal_birth_demand.is_none() && self.journal.is_none() && self.journal_birth_failure.is_none() && !self.journal_birth_refused {
                                for stage in [0,1,2]{let(done,receipt)=match stage{0=>{let Some(step)=effect_turn(receiving,grant,|effect|prepare_staged_diagnostics(&mut parent_store.parts(),effect))? else{return Ok(DurableOwnedThreeStoreCommitAdvanceV1::Blocked)};step},1=>{let Some(step)=effect_turn(receiving,grant,|effect|prepare_staged_diagnostics(&mut drawing_store.parts(),effect))? else{return Ok(DurableOwnedThreeStoreCommitAdvanceV1::Blocked)};step},_=>{let Some(step)=effect_turn(receiving,grant,|effect|prepare_staged_diagnostics(&mut value_store.parts(),effect))? else{return Ok(DurableOwnedThreeStoreCommitAdvanceV1::Blocked)};step}};if !done||receipt!=RetainedCloneProgress::default(){return Ok(if receipt==RetainedCloneProgress::default(){DurableOwnedThreeStoreCommitAdvanceV1::Blocked}else{DurableOwnedThreeStoreCommitAdvanceV1::DiagnosticProgress(self.phase,receipt)});}}
                }

if self.recovery_committed {
                    let receipt = self.receipt.as_ref().ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?;
                    if receipt.decision_sha256 != self.decision_sha256 || self.decision.as_ref().is_none_or(|decision| receipt.anchor_sha256 != decision.anchor_sha256) {
                        return Err(DurableOwnedGroupDecisionError::InvalidHash);
                    }
                    if !self.visibility_owner.as_mut().is_some_and(ArtifactGroupVisibilityOwner::commit) {
                        return Err(DurableOwnedGroupDecisionError::InvalidFrontier);
                    }
                    self.phase = DurableOwnedThreeStoreCommitPhaseV1::PublishingParentLease;
                } else {
                    if self.journal_birth_refused { return Err(DurableOwnedGroupDecisionError::Retirement(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"journal birth retains its original receiving refusal"))); }
                    if self.journal.is_some() && self.journal_birth_effect.phase()==NativeReceivingEffectPhase::Empty {
                        self.journal_birth_demand=None;self.journal_birth_work=None;self.phase=DurableOwnedThreeStoreCommitPhaseV1::Journal;
                        return Ok(DurableOwnedThreeStoreCommitAdvanceV1::Progress(self.phase));
                    }
                    let sink=sink.ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?;
                    if self.journal_birth_demand.is_none() {
                        let selected=sink.birth_demand(&self.decision_sha256).map_err(DurableOwnedGroupDecisionError::Retirement)?;
                        let demand=selected.physical().map_err(DurableOwnedGroupDecisionError::Retirement)?;
                        let work=sink.birth_work().map_err(DurableOwnedGroupDecisionError::Retirement)?;
                        self.journal_birth_demand=Some(demand);self.journal_birth_work=Some(work);
                    }
                    let demand=self.journal_birth_demand.expect("resident journal birth demand");
                    let work=self.journal_birth_work.expect("resident journal birth Work");
                    if !retained_clone_grant_admits(grant.retained_grant(),demand){return Ok(DurableOwnedThreeStoreCommitAdvanceV1::Blocked)}
                    let poll=receiving.receive_effect(demand,work,&mut self.journal_birth_effect,|_,effect|{
                        let result=sink.begin_commit_retained(&mut self.decision_pack,&self.decision_sha256,&mut self.journal,effect).map(RetainedCloneStep::Progress);
                        RetainedWorkOutcome{result,work:effect.performed_work()}
                    }).map_err(DurableOwnedGroupDecisionError::Retirement)?;
                    match poll {
                        NativeReceivingEffectPoll::Pending{..}=>return Ok(DurableOwnedThreeStoreCommitAdvanceV1::Blocked),
                        NativeReceivingEffectPoll::Complete(turn)=>{
                            self.journal_birth_demand=None;self.journal_birth_work=None;
                            let receipt=match turn.result{Ok(step)=>step.progress(),Err(failure)=>{self.journal_birth_refused=true;self.journal_birth_failure=Some(failure);return Err(DurableOwnedGroupDecisionError::Retirement(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"journal birth retains its original receiving refusal")))}};
                            if self.journal.is_some(){self.phase=DurableOwnedThreeStoreCommitPhaseV1::Journal;}
                            return Ok(if receipt==Default::default(){DurableOwnedThreeStoreCommitAdvanceV1::Blocked}else{DurableOwnedThreeStoreCommitAdvanceV1::DiagnosticProgress(self.phase,receipt)});
                        }
                    }
                }
            }
            DurableOwnedThreeStoreCommitPhaseV1::Journal => {
                let journal = self.journal.as_mut().ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?;
                if self.journal_birth_refused { return Err(DurableOwnedGroupDecisionError::Retirement(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"journal action retains its original receiving refusal"))); }
                if self.journal_absence_started || (self.journal_birth_effect.phase() == NativeReceivingEffectPhase::Empty && journal.pre_submission_absence_demand().is_some()) {
                    if !self.journal_absence_started {
                        self.journal_birth_demand = journal.pre_submission_absence_demand();
                        self.journal_birth_work = Some(1);
                        self.journal_absence_started = true;
                    }
                    let demand = self.journal_birth_demand.expect("resident pre-submission absence demand");
                    if !retained_clone_grant_admits(grant.retained_grant(), demand) { return Ok(DurableOwnedThreeStoreCommitAdvanceV1::Blocked); }
                    let poll = receiving.receive_effect(demand, 1, &mut self.journal_birth_effect, |_, effect| {
                        let result = journal.confirm_pre_submission_absence(effect).map(|progress| RetainedCloneStep::Progress(progress.unwrap_or_default()));
                        RetainedWorkOutcome { result, work: effect.performed_work() }
                    }).map_err(DurableOwnedGroupDecisionError::Retirement)?;
                    return match poll {
                        NativeReceivingEffectPoll::Pending { .. } => Ok(DurableOwnedThreeStoreCommitAdvanceV1::Blocked),
                        NativeReceivingEffectPoll::Complete(turn) => {
                            self.journal_birth_demand = None;
                            self.journal_birth_work = None;
                            self.journal_absence_started = false;
                            match turn.result {
                                Ok(step) => { let receipt = step.progress(); Ok(if receipt == Default::default() { DurableOwnedThreeStoreCommitAdvanceV1::Blocked } else { DurableOwnedThreeStoreCommitAdvanceV1::DiagnosticProgress(self.phase, receipt) }) }
                                Err(failure) => { self.journal_birth_refused = true; self.journal_birth_failure = Some(failure); Err(DurableOwnedGroupDecisionError::Retirement(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"pre-submission absence retains its original receiving refusal"))) }
                            }
                        }
                    };
                }
                if self.journal_receipt_invalid || self.invalid_receipt_turn_started {
                    if !self.cancel_requested { return Err(DurableOwnedGroupDecisionError::InvalidHash); }
                    if !self.invalid_receipt_turn_started {
                        self.journal_birth_demand = Some(invalid_receipt_retirement_demand(&self.receipt, &self.invalid_receipt_retirement).map_err(DurableOwnedGroupDecisionError::Retirement)?);
                        self.journal_birth_work = Some(1);
                        self.invalid_receipt_turn_started = true;
                    }
                    let demand = self.journal_birth_demand.expect("resident invalid receipt retirement demand");
                    if !retained_clone_grant_admits(grant.retained_grant(), demand) { return Ok(DurableOwnedThreeStoreCommitAdvanceV1::Blocked); }
                    let poll = receiving.receive_effect(demand, 1, &mut self.journal_birth_effect, |_, effect| {
                        let result = retire_invalid_receipt_step(&mut self.receipt, &mut self.invalid_receipt_retirement, &mut self.journal_receipt_invalid, effect);
                        RetainedWorkOutcome { result, work: effect.performed_work() }
                    }).map_err(DurableOwnedGroupDecisionError::Retirement)?;
                    return match poll {
                        NativeReceivingEffectPoll::Pending { .. } => Ok(DurableOwnedThreeStoreCommitAdvanceV1::Blocked),
                        NativeReceivingEffectPoll::Complete(turn) => {
                            self.journal_birth_demand = None;
                            self.journal_birth_work = None;
                            self.invalid_receipt_turn_started = false;
                            match turn.result {
                                Ok(step) => { let receipt = step.progress(); Ok(if receipt == Default::default() { DurableOwnedThreeStoreCommitAdvanceV1::Blocked } else { DurableOwnedThreeStoreCommitAdvanceV1::DiagnosticProgress(self.phase, receipt) }) }
                                Err(failure) => { self.journal_birth_refused = true; self.journal_birth_failure = Some(failure); Err(DurableOwnedGroupDecisionError::Retirement(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"invalid journal receipt retirement retains its original receiving refusal"))) }
                            }
                        }
                    };
                }
                if self.journal_receipt_started || (self.receipt.is_none() && journal.committed_receipt_demand().is_some()) {
                    if !self.journal_receipt_started {
                        self.journal_birth_demand = journal.committed_receipt_demand();
                        self.journal_birth_work = Some(1);
                        self.journal_receipt_started = true;
                    }
                    let demand = self.journal_birth_demand.expect("resident journal receipt demand");
                    if !retained_clone_grant_admits(grant.retained_grant(), demand) { return Ok(DurableOwnedThreeStoreCommitAdvanceV1::Blocked); }
                    let poll = receiving.receive_effect(demand, 1, &mut self.journal_birth_effect, |_, effect| {
                        let result = journal.take_committed_receipt_into(&mut self.receipt, effect).map(|progress| RetainedCloneStep::Progress(progress.unwrap_or_default()));
                        RetainedWorkOutcome { result, work: effect.performed_work() }
                    }).map_err(DurableOwnedGroupDecisionError::Retirement)?;
                    return match poll {
                        NativeReceivingEffectPoll::Pending { .. } => Ok(DurableOwnedThreeStoreCommitAdvanceV1::Blocked),
                        NativeReceivingEffectPoll::Complete(turn) => {
                            self.journal_birth_demand = None;
                            self.journal_birth_work = None;
                            self.journal_receipt_started = false;
                            match turn.result {
                                Ok(step) => { let receipt = step.progress(); Ok(if receipt == Default::default() { DurableOwnedThreeStoreCommitAdvanceV1::Blocked } else { DurableOwnedThreeStoreCommitAdvanceV1::DiagnosticProgress(self.phase, receipt) }) }
                                Err(failure) => { self.journal_birth_refused = true; self.journal_birth_failure = Some(failure); Err(DurableOwnedGroupDecisionError::Retirement(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"journal receipt transfer retains its original receiving refusal"))) }
                            }
                        }
                    };
                }
                if self.receipt.is_some() || self.journal_commit_started {
                    let demand = RetirementDemand { copy_bytes: size_of::<DurableOwnedThreeStoreCommitPhaseV1>() + 2 * size_of::<bool>() + size_of::<u8>(), depth: 1, ..Default::default() };
                    if !retained_clone_grant_admits(grant.retained_grant(), demand) { return Ok(DurableOwnedThreeStoreCommitAdvanceV1::Blocked); }
                    self.journal_birth_demand = Some(demand);
                    self.journal_birth_work = Some(3);
                    self.journal_commit_started = true;
                    let poll = receiving.receive_effect(demand, 3, &mut self.journal_birth_effect, |_, effect| {
                        let result = commit_journal_visibility_step(self.receipt.as_ref(), &self.decision_sha256, self.decision.as_ref().map(|decision| decision.anchor_sha256.as_str()), &mut self.visibility_owner, &mut self.phase, &mut self.journal_commit_settling, &mut self.journal_receipt_invalid, effect);
                        RetainedWorkOutcome { result, work: effect.performed_work() }
                    }).map_err(DurableOwnedGroupDecisionError::Retirement)?;
                    settle_journal_commit!(poll);
                }
                if self.cancel_requested && (!self.cancel_forwarded || self.journal_birth_effect.phase()!=NativeReceivingEffectPhase::Empty) {
                    let flag_bytes=std::mem::size_of::<bool>();
                    if self.journal_birth_demand.is_none(){
                        let mut demand=journal.cancel_demand().map_err(DurableOwnedGroupDecisionError::Retirement)?;
                        demand.copy_bytes=demand.copy_bytes.checked_add(flag_bytes).ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?;
                        let work=journal.cancel_work().map_err(DurableOwnedGroupDecisionError::Retirement)?.checked_add(1).ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?;
                        self.journal_birth_demand=Some(demand);self.journal_birth_work=Some(work);
                    }
                    let demand=self.journal_birth_demand.expect("resident journal cancellation demand");
                    let work=self.journal_birth_work.expect("resident journal cancellation Work");
                    if !retained_clone_grant_admits(grant.retained_grant(),demand){return Ok(DurableOwnedThreeStoreCommitAdvanceV1::Blocked)}
                    let poll=receiving.receive_effect(demand,work,&mut self.journal_birth_effect,|_,effect|{
                        let result=(||->Result<RetainedCloneStep,ValueError>{
                            if !effect.performed(1)?{return Ok(RetainedCloneStep::Progress(Default::default()))}
                            let child=RetainedCloneGrant{maximum_copy_bytes:effect.grant().maximum_copy_bytes-flag_bytes,..effect.grant()};
                            let progress=journal.cancel_retained(&mut effect.nested(child))?;
                            if !progress.fits(child){return Err(ValueError::invariant("journal cancellation exceeded its selected grant").with_retained_progress(progress))}
                            if progress.copied_items==0{return Ok(RetainedCloneStep::Progress(progress))}
                            self.cancel_forwarded=true;
                            Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:progress.copied_bytes+flag_bytes,..progress}))
                        })();
                        RetainedWorkOutcome{result,work:effect.performed_work()}
                    }).map_err(DurableOwnedGroupDecisionError::Retirement)?;
                    match poll {
                        NativeReceivingEffectPoll::Pending{..}=>return Ok(DurableOwnedThreeStoreCommitAdvanceV1::Blocked),
                        NativeReceivingEffectPoll::Complete(turn)=>{
                            self.journal_birth_demand=None;self.journal_birth_work=None;
                            let receipt=match turn.result{Ok(step)=>step.progress(),Err(failure)=>{self.journal_birth_refused=true;self.journal_birth_failure=Some(failure);return Err(DurableOwnedGroupDecisionError::Retirement(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"journal cancellation retains its original receiving refusal")))}};
                            return Ok(if receipt==Default::default(){DurableOwnedThreeStoreCommitAdvanceV1::Blocked}else{DurableOwnedThreeStoreCommitAdvanceV1::DiagnosticProgress(self.phase,receipt)});
                        }
                    }
                }
                match journal.advance(ArtifactStoreOneItemGrant { maximum_items: 1, ..grant }).map_err(DurableOwnedGroupDecisionError::Codec)? {
                    DurableOwnedGroupJournalAdvanceV1::Pending => return Ok(DurableOwnedThreeStoreCommitAdvanceV1::Progress(self.phase)),
                    DurableOwnedGroupJournalAdvanceV1::Absent => {
                        if !journal.absence_confirmed() { return Err(DurableOwnedGroupDecisionError::Retirement(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"journal absence lacks its stable original witness"))); }
                        return Ok(DurableOwnedThreeStoreCommitAdvanceV1::Progress(self.phase));
                    }
                    DurableOwnedGroupJournalAdvanceV1::Rejected(reason) => {
                        self.begin_abort()?;
                        return Err(DurableOwnedGroupDecisionError::Codec(reason));
                    }
                    DurableOwnedGroupJournalAdvanceV1::Committed(receipt) => {
                        self.receipt = Some(receipt);
                        return Ok(DurableOwnedThreeStoreCommitAdvanceV1::Progress(self.phase));
                    }
                }
            }
            DurableOwnedThreeStoreCommitPhaseV1::PublishingParentLease => {
                publish_lease!(parent_store, DurableOwnedThreeStoreCommitPhaseV1::PublishingDrawingLease);
            }
            DurableOwnedThreeStoreCommitPhaseV1::PublishingDrawingLease => {
                publish_lease!(drawing_store, DurableOwnedThreeStoreCommitPhaseV1::PublishingValueLease);
            }
            DurableOwnedThreeStoreCommitPhaseV1::PublishingValueLease => {
                publish_lease!(value_store, DurableOwnedThreeStoreCommitPhaseV1::AdoptingParent);
            }
            DurableOwnedThreeStoreCommitPhaseV1::AdoptingParent => {
                let(done,receipt)=adopt_staged_store_member(&mut parent_store.parts(), &self.visibility()?,grant.retained_grant())?;
                if !done{return Ok(DurableOwnedThreeStoreCommitAdvanceV1::Blocked);}self.phase = DurableOwnedThreeStoreCommitPhaseV1::AdoptingDrawing;

                if receipt!=RetainedCloneProgress::default(){return Ok(DurableOwnedThreeStoreCommitAdvanceV1::DiagnosticProgress(self.phase,receipt));}
            }
            DurableOwnedThreeStoreCommitPhaseV1::AdoptingDrawing => {
                let(done,receipt)=adopt_staged_store_member(&mut drawing_store.parts(), &self.visibility()?,grant.retained_grant())?;
                if !done{return Ok(DurableOwnedThreeStoreCommitAdvanceV1::Blocked);}self.phase = DurableOwnedThreeStoreCommitPhaseV1::AdoptingValue;

                if receipt!=RetainedCloneProgress::default(){return Ok(DurableOwnedThreeStoreCommitAdvanceV1::DiagnosticProgress(self.phase,receipt));}
            }
            DurableOwnedThreeStoreCommitPhaseV1::AdoptingValue => {
                let(done,receipt)=adopt_staged_store_member(&mut value_store.parts(), &self.visibility()?,grant.retained_grant())?;
                if !done{return Ok(DurableOwnedThreeStoreCommitAdvanceV1::Blocked);}self.phase = DurableOwnedThreeStoreCommitPhaseV1::ClearingParent;

                if receipt!=RetainedCloneProgress::default(){return Ok(DurableOwnedThreeStoreCommitAdvanceV1::DiagnosticProgress(self.phase,receipt));}
            }
            DurableOwnedThreeStoreCommitPhaseV1::ClearingParent => {
                validate_adopted_store_member(&parent_store.parts_ref(), &self.visibility()?)?;
                self.phase = DurableOwnedThreeStoreCommitPhaseV1::ClearingDrawing;
            }
            DurableOwnedThreeStoreCommitPhaseV1::ClearingDrawing => {
                validate_adopted_store_member(&drawing_store.parts_ref(), &self.visibility()?)?;
                self.phase = DurableOwnedThreeStoreCommitPhaseV1::ClearingValue;
            }
            DurableOwnedThreeStoreCommitPhaseV1::ClearingValue => {
                let visibility = self.visibility()?;
                validate_adopted_store_member(&value_store.parts_ref(), &visibility)?;
                clear_adopted_store_member(&mut parent_store.parts(), &visibility)?;
                clear_adopted_store_member(&mut drawing_store.parts(), &visibility)?;
                clear_adopted_store_member(&mut value_store.parts(), &visibility)?;
                self.phase = DurableOwnedThreeStoreCommitPhaseV1::AwaitingAck;
            }
            DurableOwnedThreeStoreCommitPhaseV1::AwaitingAck => {
                if self.receipt.is_none() && self.receipt_handoff.is_none() { return Err(DurableOwnedGroupDecisionError::InvalidOutcome); }
                return Ok(DurableOwnedThreeStoreCommitAdvanceV1::AwaitingAck);
            }
            DurableOwnedThreeStoreCommitPhaseV1::AbortingValue => {
                if self.value.is_some() {
                    let Some(receipt)=retire_unstaged_store_member(&mut value_store.parts(), &mut self.value, grant)?else{return Ok(DurableOwnedThreeStoreCommitAdvanceV1::Blocked);};return Ok(DurableOwnedThreeStoreCommitAdvanceV1::DiagnosticProgress(self.phase,receipt));
                } else {
                    abort_staged_store_member(&mut value_store.parts(), &self.visibility()?)?;
                }
                self.phase = DurableOwnedThreeStoreCommitPhaseV1::AbortingDrawing;
            }
            DurableOwnedThreeStoreCommitPhaseV1::AbortingDrawing => {
                if self.drawing.is_some() {
                    let Some(receipt)=retire_unstaged_store_member(&mut drawing_store.parts(), &mut self.drawing, grant)?else{return Ok(DurableOwnedThreeStoreCommitAdvanceV1::Blocked);};return Ok(DurableOwnedThreeStoreCommitAdvanceV1::DiagnosticProgress(self.phase,receipt));
                } else {
                    abort_staged_store_member(&mut drawing_store.parts(), &self.visibility()?)?;
                }
                self.phase = DurableOwnedThreeStoreCommitPhaseV1::AbortingParent;
            }
            DurableOwnedThreeStoreCommitPhaseV1::AbortingParent => {
                if self.parent.is_some() {
                    let Some(receipt)=retire_unstaged_store_member(&mut parent_store.parts(), &mut self.parent, grant)?else{return Ok(DurableOwnedThreeStoreCommitAdvanceV1::Blocked);};return Ok(DurableOwnedThreeStoreCommitAdvanceV1::DiagnosticProgress(self.phase,receipt));
                } else {
                    abort_staged_store_member(&mut parent_store.parts(), &self.visibility()?)?;
                }
                self.phase = DurableOwnedThreeStoreCommitPhaseV1::ClosingJournal;
            }
            DurableOwnedThreeStoreCommitPhaseV1::ClosingJournal => {
                if self.journal_birth_refused { return Err(DurableOwnedGroupDecisionError::Retirement(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"journal close start retains its original receiving refusal"))); }
                if let Some(owner) = self.journal.as_mut() {
                    if !self.journal_close_started || self.journal_birth_effect.phase() != NativeReceivingEffectPhase::Empty {
                        let flag_bytes = std::mem::size_of_val(&self.journal_close_started);
                        if self.journal_birth_demand.is_none() {
                            let mut demand = owner.begin_close_demand().map_err(DurableOwnedGroupDecisionError::Retirement)?;
                            demand.copy_bytes = demand.copy_bytes.checked_add(flag_bytes).ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?;
                            self.journal_birth_work = Some(owner.begin_close_work().map_err(DurableOwnedGroupDecisionError::Retirement)?.checked_add(1).ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?);
                            self.journal_birth_demand = Some(demand);
                        }
                        let demand = self.journal_birth_demand.expect("resident journal close demand");
                        let work = self.journal_birth_work.expect("resident journal close Work");
                        if !retained_clone_grant_admits(grant.retained_grant(), demand) { return Ok(DurableOwnedThreeStoreCommitAdvanceV1::Blocked); }
                        let poll = receiving.receive_effect(demand, work, &mut self.journal_birth_effect, |_, effect| {
                            let result = (|| -> Result<RetainedCloneStep, ValueError> {
                                let child = RetainedCloneGrant { maximum_copy_bytes: effect.grant().maximum_copy_bytes - flag_bytes, ..effect.grant() };
                                let progress = owner.begin_close_retained(&mut effect.nested(child))?;
                                if !progress.fits(child) { return Err(ValueError::invariant("journal close exceeded its selected grant").with_retained_progress(progress)); }
                                if progress.copied_items == 0 { return Ok(RetainedCloneStep::Progress(progress)); }
                                if !effect.performed(1)? { return Err(ValueError::invariant("journal close lost its admitted coordinator Work").with_retained_progress(progress)); }
                                self.journal_close_started = true;
                                Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: progress.copied_bytes + flag_bytes, ..progress }))
                            })();
                            RetainedWorkOutcome { result, work: effect.performed_work() }
                        }).map_err(DurableOwnedGroupDecisionError::Retirement)?;
                        return match poll {
                            NativeReceivingEffectPoll::Pending { .. } => Ok(DurableOwnedThreeStoreCommitAdvanceV1::Blocked),
                            NativeReceivingEffectPoll::Complete(turn) => {
                                self.journal_birth_demand = None;
                                self.journal_birth_work = None;
                                match turn.result {
                                    Ok(step) => { let receipt = step.progress(); Ok(if receipt == Default::default() { DurableOwnedThreeStoreCommitAdvanceV1::Blocked } else { DurableOwnedThreeStoreCommitAdvanceV1::DiagnosticProgress(self.phase, receipt) }) }
                                    Err(failure) => { self.journal_birth_refused = true; self.journal_birth_failure = Some(failure); Err(DurableOwnedGroupDecisionError::Retirement(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"journal close start retains its original receiving refusal"))) }
                                }
                            }
                        };
                    }
                }
                if let Some(owner) = self.journal.as_mut() {
                    if let Some(demand) = owner.transport_retirement_demand() {
                        if !retained_clone_grant_admits(grant.retained_grant(), demand) {
                            return Ok(DurableOwnedThreeStoreCommitAdvanceV1::Blocked);
                        }
                        let pin = sink.as_deref().and_then(DurableOwnedGroupJournalSinkV1::transport_pin).ok_or_else(|| DurableOwnedGroupDecisionError::Retirement(ValueError::literal(ValueRefusalKind::UnsupportedOwner, "journal transport has no original sink pin")))?;
                        let receipt = quoted_effect_turn(receiving, grant, 1, |effect| owner.retire_transport(pin, effect).map_err(DurableOwnedGroupDecisionError::Retirement))?.unwrap_or_default();
                        return Ok(if receipt == Default::default() { DurableOwnedThreeStoreCommitAdvanceV1::Blocked } else { DurableOwnedThreeStoreCommitAdvanceV1::DiagnosticProgress(self.phase, receipt) });
                    }
                }
                if self.journal.is_some() {
                    if grant.maximum_depth == 0 { return Ok(DurableOwnedThreeStoreCommitAdvanceV1::Blocked); }
                    let step = close_factory_turn(receiving, grant, &mut self.journal)?;
                    match step {
                        RetainedCloneStep::Complete(progress) => return Ok(DurableOwnedThreeStoreCommitAdvanceV1::DiagnosticProgress(self.phase,progress)),
                        RetainedCloneStep::Progress(progress) if progress == Default::default() => return Ok(DurableOwnedThreeStoreCommitAdvanceV1::Blocked),
                        RetainedCloneStep::Progress(progress) => return Ok(DurableOwnedThreeStoreCommitAdvanceV1::DiagnosticProgress(self.phase,progress)),
                    }
                }
                if self.receipt_handoff.is_some() || self.journal_birth_demand.is_some() {
                    let demand = RetirementDemand { copy_bytes: size_of::<Option<u64>>(), depth: 1, ..Default::default() };
                    if !retained_clone_grant_admits(grant.retained_grant(), demand) { return Ok(DurableOwnedThreeStoreCommitAdvanceV1::Blocked); }
                    self.journal_birth_demand = Some(demand);
                    self.journal_birth_work = Some(1);
                    let poll = receiving.receive_effect(demand, 1, &mut self.journal_birth_effect, |_, effect| {
                        let result = (|| -> Result<RetainedCloneStep, ValueError> {
                            if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                            self.receipt_handoff = None;
                            Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
                        })();
                        RetainedWorkOutcome { result, work: effect.performed_work() }
                    }).map_err(DurableOwnedGroupDecisionError::Retirement)?;
                    return match poll {
                        NativeReceivingEffectPoll::Pending { .. } => Ok(DurableOwnedThreeStoreCommitAdvanceV1::Blocked),
                        NativeReceivingEffectPoll::Complete(turn) => {
                            self.journal_birth_demand = None;
                            self.journal_birth_work = None;
                            match turn.result {
                                Ok(step) => { let receipt = step.progress(); Ok(if receipt == Default::default() { DurableOwnedThreeStoreCommitAdvanceV1::Blocked } else { DurableOwnedThreeStoreCommitAdvanceV1::DiagnosticProgress(self.phase, receipt) }) }
                                Err(failure) => { self.journal_birth_refused = true; self.journal_birth_failure = Some(failure); Err(DurableOwnedGroupDecisionError::Retirement(ValueError::literal(ValueRefusalKind::UnsupportedOwner,"acknowledgement stamp retirement retains its original receiving refusal"))) }
                            }
                        }
                    };
                }
                if let Some(owner)=self.decision_retirement.as_mut(){let receipt=close_controlled_turn(receiving,grant,owner)?;if owner.terminal_is_empty(){self.decision_retirement=None;}return Ok(DurableOwnedThreeStoreCommitAdvanceV1::DiagnosticProgress(self.phase,receipt));}
                if let Some(owner)=self.output_retirement.as_mut(){let receipt=close_controlled_turn(receiving,grant,owner)?;if owner.terminal_is_empty(){self.output_retirement=None;}return Ok(DurableOwnedThreeStoreCommitAdvanceV1::DiagnosticProgress(self.phase,receipt));}
                let copy=size_of::<Box<DurableOwnedThreeMemberDecisionV1>>()+size_of::<ControlledRetirement<Box<DurableOwnedThreeMemberDecisionV1>>>()+size_of::<DurablePlanningOutputV1>()+size_of::<ControlledRetirement<DurablePlanningOutputV1>>();
                if self.decision.is_some()||self.decision_pack.is_some()||!self.decision_sha256.is_empty()||self.receipt.is_some(){if grant.maximum_copy_bytes<copy{return Ok(DurableOwnedThreeStoreCommitAdvanceV1::Blocked);}if let Some(decision)=self.decision.take(){self.decision_retirement=Some(ControlledRetirement::new(decision).map_err(|(reason,_)|DurableOwnedGroupDecisionError::Retirement(reason))?);}else{self.output_retirement=Some(ControlledRetirement::new(DurablePlanningOutputV1::Commit{pack:self.decision_pack.take(),sha256:std::mem::take(&mut self.decision_sha256),receipt:self.receipt.take()}).map_err(|(reason,_)|DurableOwnedGroupDecisionError::Retirement(reason))?);}return Ok(DurableOwnedThreeStoreCommitAdvanceV1::DiagnosticProgress(self.phase,RetainedCloneProgress{copied_items:1,copied_bytes:copy,..Default::default()}));}
                self.visibility_owner = None;
                self.visibility = None;
                self.receipt = None;
                self.phase = DurableOwnedThreeStoreCommitPhaseV1::Complete;
            }
            DurableOwnedThreeStoreCommitPhaseV1::Complete => return Ok(DurableOwnedThreeStoreCommitAdvanceV1::Complete),
        }
        Ok(DurableOwnedThreeStoreCommitAdvanceV1::Progress(self.phase))
    }
}

impl<ParentP: Send + Sync + 'static, ParentMutation, DrawingP: Send + Sync + 'static, DrawingMutation, ValueP: Send + Sync + 'static, ValueMutation> Drop for DurableOwnedThreeStoreCommitV1<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation> {
    fn drop(&mut self) {
        assert!(
            std::thread::panicking()
                || self.phase == DurableOwnedThreeStoreCommitPhaseV1::Complete
                && self.parent.is_none()
                && self.drawing.is_none()
                && self.value.is_none()
                && self.decision.is_none()
                && self.decision_pack.is_none()
                && self.decision_sha256.is_empty()
                && self.visibility_owner.is_none()
                && self.visibility.is_none()
                && self.journal.is_none()
                && self.receipt.is_none()
                && self.receipt_handoff.is_none()
                && self.invalid_receipt_retirement.is_none()
                && !self.journal_receipt_invalid
                && !self.invalid_receipt_turn_started
                && !self.journal_absence_started,
            "durable owned group coordinator reached Drop before exact terminal emptiness"
        );
    }
}

impl<ParentP: Send + Sync + 'static, ParentMutation, DrawingP: Send + Sync + 'static, DrawingMutation, ValueP: Send + Sync + 'static, ValueMutation> DurableOwnedMapCommitOperationV1<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation>
where
    ParentP: DurableStoreSnapshot,
    ParentMutation: DurableStoreMutation<ParentP>,
    DrawingP: DurableStoreSnapshot,
    DrawingMutation: DurableStoreMutation<DrawingP>,
    ValueP: DurableStoreSnapshot,
    ValueMutation: DurableStoreMutation<ValueP>,
{
    pub fn phase(&self) -> Option<DurableOwnedThreeStoreCommitPhaseV1> {
        self.coordinator.as_ref().map(DurableOwnedThreeStoreCommitV1::phase)
    }

    pub fn capture_snapshot(&self) -> Result<DurableOwnedThreeStoreSnapshotV1<ParentP, DrawingP, ValueP>, DurableOwnedGroupDecisionError> {
        capture_store_owned_three_snapshot(
            self.parent.as_ref().ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?,
            self.drawing.as_ref().ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?,
            self.value.as_ref().ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?,
        )
    }

    pub fn cancel(&mut self) -> bool {
        self.coordinator.as_mut().is_some_and(DurableOwnedThreeStoreCommitV1::cancel)
    }

    pub(super) fn acknowledge_retained(&mut self) -> bool {
        self.coordinator.as_mut().is_some_and(DurableOwnedThreeStoreCommitV1::acknowledge_original_receipt)
    }

    pub fn advance(&mut self, grant: ArtifactStoreOneItemGrant, receiving: &mut NativeDecodeControl<'_>) -> Result<DurableOwnedThreeStoreCommitAdvanceV1, DurableOwnedGroupDecisionError> {
        let coordinator = self.coordinator.as_mut().ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?;
        let parent = self.parent.as_mut().ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?;
        let drawing = self.drawing.as_mut().ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?;
        let value = self.value.as_mut().ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?;
        let sink = self.sink.as_mut().ok_or(DurableOwnedGroupDecisionError::InvalidOutcome)?;
        coordinator.advance(parent, drawing, value, sink.as_mut(), grant, receiving)
    }

    pub fn take_terminal_owners(&mut self) -> Option<DurableOwnedMapCommitOwnersV1<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation>> {
        if !self.coordinator.as_ref().is_some_and(DurableOwnedThreeStoreCommitV1::terminal_is_empty) || self.parent.is_none() || self.drawing.is_none() || self.value.is_none() || self.sink.is_none() {
            return None;
        }
        drop(self.coordinator.take().expect("validated terminal Map coordinator remains owned"));
        Some(DurableOwnedMapCommitOwnersV1 {
            parent: self.parent.take().expect("validated terminal parent Store remains owned"),
            drawing: self.drawing.take().expect("validated terminal drawing Store remains owned"),
            value: self.value.take().expect("validated terminal value Store remains owned"),
            sink: self.sink.take().expect("validated terminal journal sink remains owned"),
        })
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.parent.is_none() && self.drawing.is_none() && self.value.is_none() && self.coordinator.is_none() && self.sink.is_none()
    }
}

impl<ParentP: Send + Sync + 'static, ParentMutation, DrawingP: Send + Sync + 'static, DrawingMutation, ValueP: Send + Sync + 'static, ValueMutation> Drop for DurableOwnedMapCommitOperationV1<ParentP, ParentMutation, DrawingP, DrawingMutation, ValueP, ValueMutation>
where
    ParentP: DurableStoreSnapshot,
    ParentMutation: DurableStoreMutation<ParentP>,
    DrawingP: DurableStoreSnapshot,
    DrawingMutation: DurableStoreMutation<DrawingP>,
    ValueP: DurableStoreSnapshot,
    ValueMutation: DurableStoreMutation<ValueP>,
{
    fn drop(&mut self) {
        assert!(std::thread::panicking() || (self.parent.is_none() && self.drawing.is_none() && self.value.is_none() && self.coordinator.is_none() && self.sink.is_none()), "retained Map commit operation reached Drop before exact terminal owner handoff");
    }
}
