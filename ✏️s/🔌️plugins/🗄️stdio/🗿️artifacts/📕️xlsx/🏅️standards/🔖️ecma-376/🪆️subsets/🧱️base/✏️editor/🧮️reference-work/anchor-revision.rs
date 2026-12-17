//! 🔖 Drives proof of the original staged worksheet insertion in bounded Store turns.

use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_plugin::retained_command::{ArtifactCommandSnapshotRead, __job::{OriginalTurnFailure, StepContext, receive_original_retained_work}};
use semio_s_artifact_stdio_xlsx_base_commands::{
    retained_source::{
        anchor_original::OriginalAnchorStaging,
        control::{ControlBirth, ControlClose, clone_control, clone_control_demand},
        insertion_revision::{
            InsertionRevisionHandback, InsertionRevisionIdentity, InsertionRevisionOutput, InsertionRevisionParts, InsertionRevisionTarget,
            restore_insertion_handback_demand,
            birth::{InsertionFutureBirth, InsertionFutureCandidate},
            driver::{InsertionRevisionDriver, InsertionRevisionOwners},
        },
        revision::WorksheetRevisionStep,
    },
    worksheet_work::ArrayWorksheetWork,
};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{
    snapshot::XlsxSnapshot, vocabulary::revision::RevisionPollTurn,
};
use std::sync::{Arc, Mutex};

type Control = Arc<Mutex<RevisionPollTurn>>;

enum ForwardAction {
    AdmitControl, BuildControl, TakeControl, AliasControl,
    BirthFuture, TakeFuture, AdmitDriver, Poll,
}

#[derive(PartialEq)]
enum CloseAction {
    Complete, RetireControl, RecoverFuture, CancelFuture, TakeFuture, AdmitDriver,
    RecoverMetadata, RecoverPoll, BeginClose, Poll, TakeOwners, RecoverOwners,
    RetireFuture, ReturnControl, TakeResult, Restore, RecoverControlBirth,
    TakeControl, AdmitControlClose, RetireControlBirth,
}

/// 🚦 Reports the revision driver's next host action.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ArrayAnchorRevisionStep {
    Pending,
    Proved,
    CloseRequired,
}

/// 🧵 Holds the original control, future and authenticated revision until handback.
#[derive(Default)]
pub struct ArrayAnchorRevision {
    control_birth: Option<ControlBirth>,
    control: Option<Control>,
    future_control: Option<Control>,
    birth: InsertionFutureBirth,
    candidate: Option<InsertionFutureCandidate>,
    driver: Option<InsertionRevisionDriver>,
    result: Option<InsertionRevisionOutput>,
    proof_loan: Option<InsertionRevisionIdentity>,
    owners: Option<InsertionRevisionOwners>,
    handback: Option<InsertionRevisionParts>,
    control_close: Option<ControlClose>,
}

impl ArrayAnchorRevision {
    /// ⏭ Performs one paid birth, ownership transfer or revision poll.
    pub fn advance(
        &mut self,
        worker: &mut ArrayWorksheetWork,
        target: &mut Option<InsertionRevisionTarget>,
        staging: &mut OriginalAnchorStaging,
        source: &ArtifactCommandSnapshotRead<'_, XlsxSnapshot>,
        snapshot: &Arc<XlsxSnapshot>,
        cx: &mut StepContext<'_>,
    ) -> Result<ArrayAnchorRevisionStep, OriginalTurnFailure> {
        if self.proof_loan.is_some() { return Err(ValueError::invariant("anchor revision proof remains on loan").into()); }
        if cx.is_cancelled() {
            return Ok(ArrayAnchorRevisionStep::CloseRequired);
        }
        use ForwardAction as Action;
        let action = self.forward_action();
        match action {
            Action::Poll => {
                let driver = self.driver.as_mut().expect("selected original revision driver");
                let step = driver.step(
                    source.operation.generation,
                    source.operation.canonical_base_revision,
                    snapshot,
                    &mut self.result,
                    cx,
                )?;
                return Ok(match step {
                    WorksheetRevisionStep::Complete => ArrayAnchorRevisionStep::Proved,
                    WorksheetRevisionStep::CloseRequired => ArrayAnchorRevisionStep::CloseRequired,
                    _ => ArrayAnchorRevisionStep::Pending,
                });
            }
            Action::AdmitDriver => {
                InsertionRevisionDriver::receive(&mut self.candidate, &mut self.control, &mut self.driver, cx)?;
            }
            Action::TakeFuture => {
                self.birth.take_output(&mut self.candidate, cx)?;
            }
            Action::BirthFuture => {
                worker.advance_insertion_birth(&mut self.birth, target, staging, &mut self.future_control, source, snapshot, cx)?;
            }
            _ => {
                let read = worker.original_read().ok_or_else(missing_handback_read)?;
                match action {
                    Action::AliasControl => {
                        let birth = self.control_birth.as_ref().expect("selected original control birth");
                        let control = self.control.as_ref().expect("selected original control");
                        clone_control(birth, read, control, &mut self.future_control, cx)?;
                    }
                    Action::TakeControl => {
                        self.control_birth.as_mut().expect("selected original control birth").take_output(read, cx, &mut self.control)?;
                    }
                    Action::BuildControl => {
                        self.control_birth.as_mut().expect("selected original control birth").step(read, cx)?;
                    }
                    Action::AdmitControl => {
                        ControlBirth::receive(read, &mut self.control_birth, cx)?;
                    }
                    _ => unreachable!("selected control action"),
                }
            }
        }
        Ok(ArrayAnchorRevisionStep::Pending)
    }

    /// 📏 Quotes the same resident action used by the forward revision loop.
    pub fn demand(&self) -> Result<RetirementDemand, ValueError> {
        if self.proof_loan.is_some() { return Err(ValueError::invariant("anchor revision proof remains on loan")); }
        use ForwardAction as Action;
        Ok(match self.forward_action() {
            Action::Poll => self.driver.as_ref().expect("selected original revision driver").demand()?,
            Action::AdmitDriver => InsertionRevisionDriver::receive_demand(),
            Action::TakeFuture => InsertionFutureBirth::output_demand(),
            Action::BirthFuture if self.birth.is_vacant() => self.birth.publication_demand()?,
            Action::BirthFuture => InsertionFutureBirth::allocation_demand(),
            Action::AliasControl => clone_control_demand(),
            Action::TakeControl => ControlBirth::output_demand(),
            Action::BuildControl => self.control_birth.as_ref().expect("selected original control birth").demand()?.0,
            Action::AdmitControl => ControlBirth::birth_demand(),
        })
    }

    fn forward_action(&self) -> ForwardAction {
        use ForwardAction as Action;
        if self.driver.is_some() {
            Action::Poll
        } else if self.candidate.is_some() {
            Action::AdmitDriver
        } else if self.birth.is_published() {
            Action::TakeFuture
        } else if self.future_control.is_some() {
            Action::BirthFuture
        } else if self.control.is_some() {
            Action::AliasControl
        } else if self.control_birth.as_ref().is_some_and(ControlBirth::is_published) {
            Action::TakeControl
        } else if self.control_birth.is_some() {
            Action::BuildControl
        } else {
            Action::AdmitControl
        }
    }

    /// 🔎 Reports whether the revision has entered original control custody.
    pub fn has_started(&self) -> bool { self.control_birth.is_some() }

    /// ✅ Reports that no revision allocation or original owner is still held.
    pub fn is_retired(&self) -> bool { self.proof_loan.is_none() && self.close_action() == CloseAction::Complete }

    /// 🔎 Borrows the published revision for source-bound command authoring.
    pub fn proof(&self) -> Option<&InsertionRevisionOutput> {
        self.result.as_ref().filter(|proof| proof.is_published())
    }

    /// 📏 Quotes movement of the exact insertion proof and its loan identity.
    pub fn proof_loan_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: 2 * std::mem::size_of::<Option<InsertionRevisionOutput>>() + std::mem::size_of::<Option<InsertionRevisionIdentity>>(), depth: 1, ..Default::default() }
    }

    /// 📤 Lends the published original insertion proof to a dependent movable owner.
    pub fn lend_proof(&mut self, generation: u64, revision: [u8; 32], owner: &Arc<XlsxSnapshot>, output: &mut Option<InsertionRevisionOutput>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let proof = self.proof().ok_or_else(|| ValueError::invariant("anchor revision proof missing"))?;
        proof.authenticated_read(generation, revision, owner, cx)?;
        let identity = proof.identity().ok_or_else(|| ValueError::invariant("anchor revision identity missing"))?;
        if self.proof_loan.is_some() || output.is_some() { return Err(ValueError::invariant("anchor revision proof loan occupied").into()); }
        let demand = Self::proof_loan_demand();
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |cx, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let proof = self.result.as_ref().expect("proof checked");
            proof.authenticated_read(generation, revision, owner, cx)?;
            if proof.identity() != Some(identity) { return Err(ValueError::invariant("anchor revision identity changed")); }
            *output = self.result.take(); self.proof_loan = Some(identity);
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        Ok(output.is_some())
    }

    /// ♻️ Returns the same proof under its original stale-safe retirement issuer.
    pub fn return_proof(&mut self, input: &mut Option<InsertionRevisionOutput>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let identity = self.proof_loan.ok_or_else(|| ValueError::invariant("anchor revision proof loan missing"))?;
        let proof = input.as_ref().ok_or_else(|| ValueError::invariant("anchor revision proof return missing"))?;
        proof.retirement_read(cx)?;
        if self.result.is_some() || proof.identity() != Some(identity) { return Err(ValueError::invariant("anchor revision proof return changed").into()); }
        let demand = Self::proof_loan_demand();
        if cx.retirement_should_yield() || !cx.admit_work_step(demand)? { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            self.result = input.take(); self.proof_loan = None;
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        Ok(input.is_none())
    }

    /// ♻️ Returns the early or completed revision without releasing its original read or box.
    pub fn close(
        &mut self,
        worker: &mut ArrayWorksheetWork,
        target: &mut Option<InsertionRevisionTarget>,
        staging: &mut OriginalAnchorStaging,
        cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        use CloseAction as Action;
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if self.proof_loan.is_some() { return Err(ValueError::invariant("anchor revision proof remains on loan").into()); }
        if !cx.original_retirement_active() {
            return Err(ValueError::invariant("anchor revision close requires original retirement").into());
        }
        match self.close_action() {
            Action::Complete => return Ok(true),
            Action::RetireControl => return self.control_close.as_mut().expect("selected control retirement").step(cx),
            Action::RecoverFuture => { self.birth.recover_for_close(self.candidate.as_ref(), cx)?; }
            Action::CancelFuture => { self.birth.cancel(cx)?; }
            Action::TakeFuture => { self.birth.take_output(&mut self.candidate, cx)?; }
            Action::AdmitDriver => { InsertionRevisionDriver::receive(&mut self.candidate, &mut self.control, &mut self.driver, cx)?; }
            Action::RecoverMetadata => {
                self.driver.as_mut().expect("selected revision driver").recover_metadata_for_close(&self.result, cx)?;
            }
            Action::RecoverPoll => { self.driver.as_mut().expect("selected revision driver").recover_poll_for_close(cx)?; }
            Action::BeginClose => { self.driver.as_mut().expect("selected revision driver").begin_close(cx)?; }
            Action::Poll => { self.driver.as_mut().expect("selected revision driver").close_step(&mut self.result, cx)?; }
            Action::TakeOwners => {
                self.driver.as_mut().expect("selected revision driver").take_parts(&self.result, &mut self.owners, cx)?;
            }
            Action::RecoverOwners => {
                self.owners.as_mut().expect("selected revision owners").recover_for_close(&self.control, cx)?;
            }
            Action::RetireFuture => { self.owners.as_mut().expect("selected revision owners").close_future(cx)?; }
            Action::ReturnControl => { self.owners.as_mut().expect("selected revision owners").take_control(&mut self.control, cx)?; }
            Action::TakeResult => { InsertionRevisionOutput::handback(&mut self.result, &mut self.handback, cx)?; }
            Action::Restore => {
                worker.restore_insertion_handback(
                    &mut self.handback, staging,
                    InsertionRevisionHandback { target, control: &mut self.future_control }, cx,
                )?;
            }
            Action::RecoverControlBirth => {
                self.control_birth.as_mut().expect("selected control birth").recover_for_close(cx)?;
            }
            Action::TakeControl => {
                let read = worker.original_read().ok_or_else(missing_handback_read)?;
                self.control_birth.as_mut().expect("selected control birth").take_output_for_close(read, cx, &mut self.control)?;
            }
            Action::AdmitControlClose => { self.receive_control_close(worker, cx)?; }
            Action::RetireControlBirth => return self.control_birth.as_mut().expect("selected control birth").close_step(cx),
        }
        Ok(false)
    }

    /// 📉 Quotes the same resident action used by revision cancellation and handback.
    pub fn close_demand(&self) -> Result<RetirementDemand, ValueError> {
        if self.proof_loan.is_some() { return Err(ValueError::invariant("anchor revision proof remains on loan")); }
        use CloseAction as Action;
        Ok(match self.close_action() {
            Action::Complete => RetirementDemand::default(),
            Action::RetireControl => self.control_close.as_ref().expect("selected control retirement").demand(),
            Action::RecoverFuture => self.birth.recovery_demand(),
            Action::CancelFuture => self.birth.cancel_demand()?,
            Action::TakeFuture => InsertionFutureBirth::output_demand(),
            Action::AdmitDriver => InsertionRevisionDriver::receive_demand(),
            Action::RecoverMetadata => InsertionRevisionDriver::metadata_recovery_demand(),
            Action::RecoverPoll => self.driver.as_ref().expect("selected revision driver").recovery_demand(),
            Action::BeginClose => InsertionRevisionDriver::begin_close_demand(),
            Action::Poll => self.driver.as_ref().expect("selected revision driver").demand()?,
            Action::TakeOwners => InsertionRevisionDriver::take_parts_demand(),
            Action::RecoverOwners => self.owners.as_ref().expect("selected revision owners").recovery_demand(),
            Action::RetireFuture => self.owners.as_ref().expect("selected revision owners").future_close_demand(),
            Action::ReturnControl => InsertionRevisionOwners::take_control_demand(),
            Action::TakeResult => InsertionRevisionOutput::handback_demand(),
            Action::Restore => restore_insertion_handback_demand(),
            Action::RecoverControlBirth => self.control_birth.as_ref().expect("selected control birth").recovery_demand(),
            Action::TakeControl => ControlBirth::output_demand(),
            Action::AdmitControlClose => ControlClose::receive_demand(),
            Action::RetireControlBirth => self.control_birth.as_ref().expect("selected control birth").close_demand()?,
        })
    }

    fn close_action(&self) -> CloseAction {
        use CloseAction as Action;
        if let Some(close) = self.control_close.as_ref() {
            return if close.is_empty() { Action::Complete } else { Action::RetireControl };
        }
        if self.birth.recovery_demand().copy_bytes != 0 { return Action::RecoverFuture; }
        if let Some(driver) = self.driver.as_ref() {
            if driver.needs_metadata_recovery() { return Action::RecoverMetadata; }
            if driver.recovery_demand().copy_bytes != 0 { return Action::RecoverPoll; }
            if let Some(owners) = self.owners.as_ref() {
                return if owners.recovery_demand().copy_bytes != 0 { Action::RecoverOwners }
                    else if !owners.future_is_empty() { Action::RetireFuture }
                    else if !owners.is_empty() { Action::ReturnControl }
                    else if self.result.is_some() { Action::TakeResult }
                    else if self.handback.is_some() { Action::Restore }
                    else { Action::AdmitControlClose };
            }
            return if self.result.is_some() { Action::TakeOwners }
                else if driver.is_closing() { Action::Poll } else { Action::BeginClose };
        }
        if self.candidate.is_some() { return Action::AdmitDriver; }
        if self.birth.is_published() { return Action::TakeFuture; }
        if self.birth.is_vacant() { return Action::CancelFuture; }
        let Some(birth) = self.control_birth.as_ref() else { return Action::Complete; };
        if birth.recovery_demand().copy_bytes != 0 { Action::RecoverControlBirth }
        else if birth.is_published() { Action::TakeControl }
        else if self.control.is_some() { Action::AdmitControlClose }
        else if !birth.is_empty() { Action::RetireControlBirth }
        else { Action::Complete }
    }

    fn receive_control_close(&mut self, worker: &ArrayWorksheetWork, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let read = worker.original_read().ok_or_else(missing_handback_read)?;
        let birth = self.control_birth.as_mut().ok_or_else(|| ValueError::invariant("anchor revision control birth is absent"))?;
        ControlClose::receive(birth, read, &mut self.control, &mut self.future_control, &mut self.control_close, cx)
    }
}

fn missing_handback_read() -> ValueError {
    ValueError::invariant("anchor revision original read handback is absent")
}
