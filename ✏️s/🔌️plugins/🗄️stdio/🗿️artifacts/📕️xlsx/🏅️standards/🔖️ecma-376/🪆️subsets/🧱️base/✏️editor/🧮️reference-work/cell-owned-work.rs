//! 🔖 Drives original cell revision authoring and reverse-order parent return.

use super::cell_owned_revision::{
    birth::{OwnedFutureCandidate, OwnedRevisionBirth},
    driver::OwnedRevisionDriver,
    CellRevisionParentSlots, CellRevisionParents, OwnedCellRevisionOutput,
};
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_plugin::retained_command::__job::{receive_original_retained_work, OriginalTurnFailure, StepContext};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::revision::{
    RevisionHashStream, RevisionPollTurn,
};
use semio_s_artifact_stdio_xlsx_base_worksheet_source::{
    control::{clone_control, clone_control_demand, ControlBirth, ControlClose},
    revision::WorksheetRevisionStep,
};
use std::{mem::size_of, sync::{Arc, Mutex}};

type Control = Arc<Mutex<RevisionPollTurn>>;
type HashResult = Result<RevisionHashStream, &'static str>;

enum Forward {
    ReceiveControl, BuildControl, TakeControl, AliasControl, TakeParents,
    Allocate, Publish, TakeFuture, ReadFuture, Poll, Ready,
}

#[derive(PartialEq)]
enum Return {
    RecoverBirth, CancelBirth, TakeFuture, ReadFuture, RecoverDriver, RecoverPoll,
    BeginClose, Poll, RetireFuture, ReturnAlias, RetireDriver, SplitOutput, RetireHash,
    RecoverControl, TakeControl, CloseControl, RetireControl, CancelControl, ReturnParents, Done,
}

/// 🧵 Owns the suspended revision future and its exact parent witnesses.
#[derive(Default)]
pub struct OwnedCellRevisionWork {
    control_birth: Option<ControlBirth>,
    control: Option<Control>,
    alias: Option<Control>,
    control_close: Option<ControlClose>,
    parents: Option<CellRevisionParents>,
    birth: OwnedRevisionBirth,
    candidate: Option<OwnedFutureCandidate>,
    driver: Option<OwnedRevisionDriver>,
    output: Option<OwnedCellRevisionOutput>,
    hash: Option<HashResult>,
}

impl OwnedCellRevisionWork {
    fn forward(&self) -> Forward {
        if self.output.is_some() { Forward::Ready }
        else if self.driver.is_some() { Forward::Poll }
        else if self.candidate.is_some() { Forward::ReadFuture }
        else if self.birth.is_published() { Forward::TakeFuture }
        else if self.birth.is_vacant() { Forward::Publish }
        else if self.parents.is_some() { Forward::Allocate }
        else if self.alias.is_some() { Forward::TakeParents }
        else if self.control.is_some() { Forward::AliasControl }
        else if self.control_birth.as_ref().is_some_and(ControlBirth::is_published) { Forward::TakeControl }
        else if self.control_birth.is_some() { Forward::BuildControl }
        else { Forward::ReceiveControl }
    }

    /// 📏 Quotes the next selected original revision action.
    pub fn demand(&self) -> Result<RetirementDemand, ValueError> {
        Ok(match self.forward() {
            Forward::ReceiveControl => ControlBirth::birth_demand(),
            Forward::BuildControl => self.control_birth.as_ref().unwrap().demand()?.0,
            Forward::TakeControl => ControlBirth::output_demand(),
            Forward::AliasControl => clone_control_demand(),
            Forward::TakeParents => CellRevisionParents::transfer_demand(),
            Forward::Allocate => OwnedRevisionBirth::allocation_demand(),
            Forward::Publish => self.birth.publication_demand()?,
            Forward::TakeFuture => OwnedRevisionBirth::output_demand(),
            Forward::ReadFuture => OwnedRevisionDriver::receive_demand(),
            Forward::Poll => self.driver.as_ref().unwrap().demand()?,
            Forward::Ready => RetirementDemand::default(),
        })
    }

    /// ⏭ Performs one paid control, parent transfer, or revision action.
    pub fn advance(&mut self, slots: CellRevisionParentSlots<'_>, generation: u64, revision: [u8; 32], cx: &mut StepContext<'_>) -> Result<WorksheetRevisionStep, OriginalTurnFailure> {
        use WorksheetRevisionStep as Step;
        if cx.is_cancelled() { return Ok(Step::CloseRequired); }
        match self.forward() {
            Forward::Ready => return Ok(Step::Complete),
            Forward::Poll => return self.driver.as_mut().unwrap().step(&mut self.output, cx),
            Forward::ReadFuture => { OwnedRevisionDriver::receive(&mut self.candidate, &mut self.alias, &mut self.driver, cx)?; }
            Forward::TakeFuture => { self.birth.take_output(&mut self.candidate, cx)?; }
            Forward::Publish => { self.birth.publish(&mut self.parents, &mut self.control, cx)?; }
            Forward::Allocate => { self.birth.allocate(&self.parents, &self.control, cx)?; }
            Forward::TakeParents => { CellRevisionParents::receive(slots, generation, revision, &mut self.parents, cx)?; }
            action => {
                let proof = slots.proof.as_ref().ok_or_else(missing_proof)?;
                let owner = slots.owner.as_ref().ok_or_else(|| ValueError::invariant("array cache revision workbook missing"))?;
                let read = proof.authenticated_read(generation, revision, owner, cx)?;
                match action {
                    Forward::ReceiveControl => { ControlBirth::receive(read, &mut self.control_birth, cx)?; }
                    Forward::BuildControl => { self.control_birth.as_mut().unwrap().step(read, cx)?; }
                    Forward::TakeControl => { self.control_birth.as_mut().unwrap().take_output(read, cx, &mut self.control)?; }
                    Forward::AliasControl => { clone_control(self.control_birth.as_ref().unwrap(), read, self.control.as_ref().unwrap(), &mut self.alias, cx)?; }
                    _ => unreachable!("selected control action"),
                }
            }
        }
        Ok(Step::Progress)
    }

    /// 🔐 Borrows a published revision until the cache has been authored.
    pub fn proof(&self) -> Option<&OwnedCellRevisionOutput> { self.output.as_ref().filter(|output| output.published) }

    fn next_return(&self) -> Return {
        if self.birth.recovery_demand().copy_bytes != 0 { return Return::RecoverBirth; }
        if self.birth.is_published() { return Return::TakeFuture; }
        if self.birth.is_vacant() { return Return::CancelBirth; }
        if self.candidate.is_some() { return Return::ReadFuture; }
        if let Some(driver) = &self.driver {
            return if driver.needs_metadata_recovery() { Return::RecoverDriver }
                else if driver.recovery_demand().copy_bytes != 0 { Return::RecoverPoll }
                else if self.output.is_none() {
                    if driver.is_closing() { Return::Poll } else { Return::BeginClose }
                } else if driver.has_future() { Return::RetireFuture }
                else if driver.has_control() { Return::ReturnAlias }
                else { Return::RetireDriver };
        }
        if self.output.is_some() { return Return::SplitOutput; }
        if self.hash.is_some() { return Return::RetireHash; }
        if self.control_close.as_ref().is_some_and(|close| !close.is_empty()) { return Return::RetireControl; }
        if let Some(birth) = &self.control_birth {
            if birth.recovery_demand().copy_bytes != 0 { return Return::RecoverControl; }
            if birth.is_published() { return Return::TakeControl; }
            if self.control.is_some() { return Return::CloseControl; }
            if !birth.is_empty() { return Return::CancelControl; }
        }
        if self.parents.is_some() { Return::ReturnParents } else { Return::Done }
    }

    /// 📉 Quotes the next exact return of a revision or one of its original parents.
    pub fn close_demand(&self) -> Result<RetirementDemand, ValueError> {
        Ok(match self.next_return() {
            Return::RecoverBirth => self.birth.recovery_demand(),
            Return::CancelBirth => self.birth.cancel_demand()?,
            Return::TakeFuture => OwnedRevisionBirth::output_demand(),
            Return::ReadFuture => OwnedRevisionDriver::receive_demand(),
            Return::RecoverDriver => OwnedRevisionDriver::metadata_recovery_demand(),
            Return::RecoverPoll => self.driver.as_ref().unwrap().recovery_demand(),
            Return::BeginClose => OwnedRevisionDriver::begin_close_demand(),
            Return::Poll => self.driver.as_ref().unwrap().demand()?,
            Return::RetireFuture => self.driver.as_ref().unwrap().future_close_demand(),
            Return::ReturnAlias => OwnedRevisionDriver::control_return_demand(),
            Return::RetireDriver => OwnedRevisionDriver::retirement_demand(),
            Return::SplitOutput => OwnedCellRevisionOutput::split_demand(),
            Return::RetireHash => Self::hash_retirement_demand(),
            Return::RecoverControl => self.control_birth.as_ref().unwrap().recovery_demand(),
            Return::TakeControl => ControlBirth::output_demand(),
            Return::CloseControl => ControlClose::receive_demand(),
            Return::RetireControl => self.control_close.as_ref().unwrap().demand(),
            Return::CancelControl => self.control_birth.as_ref().unwrap().close_demand()?,
            Return::ReturnParents => CellRevisionParents::transfer_demand(),
            Return::Done => RetirementDemand::default(),
        })
    }

    /// ♻️ Returns one owner under the original Source, including after a cancelled poll.
    pub fn close(&mut self, slots: CellRevisionParentSlots<'_>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        match self.next_return() {
            Return::RecoverBirth => { self.birth.recover_for_close(&mut self.candidate, cx)?; }
            Return::CancelBirth => { self.birth.cancel(cx)?; }
            Return::TakeFuture => { self.birth.take_output(&mut self.candidate, cx)?; }
            Return::ReadFuture => { OwnedRevisionDriver::receive(&mut self.candidate, &mut self.alias, &mut self.driver, cx)?; }
            Return::RecoverDriver => { self.driver.as_mut().unwrap().recover_metadata_for_close(&self.output, &self.alias, cx)?; }
            Return::RecoverPoll => { self.driver.as_mut().unwrap().recover_poll_for_close(cx)?; }
            Return::BeginClose => { self.driver.as_mut().unwrap().begin_close(cx)?; }
            Return::Poll => { self.driver.as_mut().unwrap().close_step(&mut self.output, cx)?; }
            Return::RetireFuture => { self.driver.as_mut().unwrap().close_future(&self.output, cx)?; }
            Return::ReturnAlias => { self.driver.as_mut().unwrap().take_control(&mut self.alias, cx)?; }
            Return::RetireDriver => { OwnedRevisionDriver::retire(&mut self.driver, cx)?; }
            Return::SplitOutput => { OwnedCellRevisionOutput::split(&mut self.output, &mut self.parents, &mut self.control, &mut self.hash, cx)?; }
            Return::RetireHash => self.retire_hash(cx)?,
            Return::RecoverControl => { self.control_birth.as_mut().unwrap().recover_for_close(cx)?; }
            Return::TakeControl => {
                let read = slots.proof.as_ref().ok_or_else(missing_proof)?.retirement_read(cx)?;
                self.control_birth.as_mut().unwrap().take_output_for_close(read, cx, &mut self.control)?;
            }
            Return::CloseControl => {
                let read = match &self.parents {
                    Some(parents) => parents.original_retirement_read(cx)?,
                    None => slots.proof.as_ref().ok_or_else(missing_proof)?.retirement_read(cx)?,
                };
                ControlClose::receive(self.control_birth.as_mut().unwrap(), read, &mut self.control, &mut self.alias, &mut self.control_close, cx)?;
            }
            Return::RetireControl => { self.control_close.as_mut().unwrap().step(cx)?; }
            Return::CancelControl => { self.control_birth.as_mut().unwrap().close_step(cx)?; }
            Return::ReturnParents => { CellRevisionParents::handback(&mut self.parents, slots, cx)?; }
            Return::Done => return Ok(true),
        }
        Ok(self.is_empty())
    }

    /// ✅ Reports that the original revision work has returned all of its owners.
    pub fn is_empty(&self) -> bool { self.next_return() == Return::Done }

    fn hash_retirement_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<HashResult>>(), depth: 1, ..Default::default() }
    }

    fn retire_hash(&mut self, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        self.parents.as_ref().ok_or_else(missing_proof)?.original_retirement_read(cx)?;
        let demand = Self::hash_retirement_demand();
        if cx.retirement_should_yield() || !cx.admit_work_step(demand)? { return Ok(()); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            self.hash = None;
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })? else { return Ok(()); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        Ok(())
    }
}

fn missing_proof() -> ValueError { ValueError::invariant("array cache revision original insertion proof missing") }
