//! 📚 Bounded original workbook roster eligibility orchestration.
use super::{sheet_inert_owner::{SheetInertOwner, SheetInertOwnerStep}, workbook_continuation::WorkbookEntryContinuation, workbook_inert_gate::{WorkbookEligibilityDecision, WorkbookEligibilityStep, WorkbookInertGate}, workbook_source::WorkbookSourceStep, OriginalWorksheetRead};
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_plugin::retained_command::__job::{receive_original_retained_work, OriginalSourceBinding, OriginalTurnFailure, StepContext};
use std::mem::size_of;

/// 🚦 Reports a bounded workbook turn, path request, or exact eligibility decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkbookInertOwnerStep { Waiting, Progress, NeedPathBytes(usize), Eligible { worksheets: usize }, Ineligible }
/// 🧷 Parks the movable roster and each sheet owner while borrowing the original read.
pub struct WorkbookInertOwner<'a, 'b> {
    binding: OriginalSourceBinding,
    read: &'a OriginalWorksheetRead,
    entries: Option<WorkbookEntryContinuation<'b>>,
    gate: Option<WorkbookInertGate<'a>>,
    sheet: Option<SheetInertOwner<'b>>,
    settled: bool,
    retired: bool,
}
impl Drop for WorkbookInertOwner<'_, '_> {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.retired && self.entries.is_none() && self.gate.is_none() && self.sheet.is_none(), "workbook roster owner requires original retirement"); }
}
impl<'a, 'b> WorkbookInertOwner<'a, 'b> {
    /// 📏 Quotes movement and eventual retirement of the roster frame.
    pub fn birth_demand() -> RetirementDemand { fixed(2 * size_of::<Option<Self>>() + size_of::<Option<WorkbookEntryContinuation<'b>>>() + size_of::<bool>()) }
    /// 🎟️ Takes the original movable continuation before its first acknowledgement.
    pub fn receive(entries: &mut Option<WorkbookEntryContinuation<'b>>, read: &'a OriginalWorksheetRead, output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let source = entries.as_ref().ok_or_else(fault)?.raw_source(cx)?;
        if output.is_some() || !source.matches_read(read, cx)? || source.acknowledged(cx)? != 0 { return Err(fault().into()); }
        let binding = OriginalSourceBinding::borrow(cx); let demand = Self::birth_demand();
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 { return Ok(false); }
        cx.admit_supply(demand)?; if !cx.admit_work_step(demand)? { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |cx, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let mark = progress(demand); let source = entries.as_ref().ok_or_else(|| fault().with_retained_progress(mark))?.raw_source(cx).map_err(|e| e.with_retained_progress(mark))?;
            if !binding.matches(cx) || !source.matches_read(read, cx).map_err(|e| e.with_retained_progress(mark))? || source.acknowledged(cx).map_err(|e| e.with_retained_progress(mark))? != 0 { return Err(fault().with_retained_progress(mark)); }
            *output = Some(Self { binding, read, entries: entries.take(), gate: None, sheet: None, settled: false, retired: false });
            Ok(RetainedCloneStep::Complete(mark))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        if let Some(owner) = output.as_mut() { owner.settled = true; }
        Ok(output.is_some())
    }
    fn current(&self, cx: &StepContext<'_>) -> Result<(), ValueError> {
        if !self.settled || !self.binding.matches(cx) || !self.entries.as_ref().ok_or_else(fault)?.raw_source(cx)?.matches_read(self.read, cx)? { return Err(fault()); } Ok(())
    }
    /// 🔐 Checks this roster is backed by the exact unoverlaid original read.
    pub fn matches_original_read(&self, read: &OriginalWorksheetRead, cx: &StepContext<'_>) -> Result<bool, ValueError> {
        self.current(cx)?; let source = self.entries.as_ref().ok_or_else(fault)?.raw_source(cx)?;
        Ok(std::ptr::eq(self.read, read) && source.is_original_read(cx)? && source.matches_read(read, cx)?)
    }
    /// ✅ Borrows the exact completed workbook decision under the current original read.
    pub fn decision(&self, cx: &StepContext<'_>) -> Result<Option<WorkbookEligibilityDecision>, ValueError> {
        self.current(cx)?; if self.sheet.is_some() { return Ok(None); } match self.gate.as_ref() { Some(gate) => gate.decision(self.read, cx), None => Ok(None) }
    }
    /// 🔗 Borrows the paid normalized original workbook path when discovery has reached it.
    pub fn workbook_path<'q>(&'q self, cx: &StepContext<'_>) -> Result<Option<&'q [u8]>, ValueError> {
        self.current(cx)?; self.entries.as_ref().ok_or_else(fault)?.raw_source(cx)?.workbook_path(cx)
    }
    /// 🔁 Replaces a caller-funded short workbook path during roster discovery.
    pub fn exchange_path(&mut self, next: &mut Option<&'b mut [u8]>, old: &mut Option<&'b mut [u8]>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.current(cx)?; if self.sheet.is_some() { return Err(fault().into()); }
        self.entries.as_mut().expect("entries checked").exchange_path(next, old, cx)
    }
    /// ⏭️ Drives one funded source, worksheet, acknowledgement or sealing step.
    pub fn advance(&mut self, cx: &mut StepContext<'_>) -> Result<WorkbookInertOwnerStep, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?; self.current(cx)?;
        let entries = self.entries.as_mut().expect("entries checked");
        if self.gate.is_none() { return Ok(if WorkbookInertGate::receive(entries.raw_source(cx)?, self.read, &mut self.gate, cx)? { WorkbookInertOwnerStep::Progress } else { WorkbookInertOwnerStep::Waiting }); }
        let gate = self.gate.as_mut().expect("gate checked");
        if let Some(sheet) = self.sheet.as_mut() {
            if gate.needs_acknowledgement(entries.source(cx)?, self.read, cx)? {
                let before = sheet.retirement_stage();
                SheetInertOwner::finish(&mut self.sheet, entries.source(cx)?, self.read, gate, cx)?;
                return Ok(if self.sheet.as_ref().is_none_or(|value| value.retirement_stage() != before) { WorkbookInertOwnerStep::Progress } else { WorkbookInertOwnerStep::Waiting });
            }
            return Ok(match sheet.advance(entries.source(cx)?, self.read, gate, cx)? { SheetInertOwnerStep::Waiting => WorkbookInertOwnerStep::Waiting, _ => WorkbookInertOwnerStep::Progress });
        }
        if let Some(decision) = gate.decision(self.read, cx)? { return Ok(match decision { WorkbookEligibilityDecision::Eligible { worksheets } => WorkbookInertOwnerStep::Eligible { worksheets }, WorkbookEligibilityDecision::Ineligible => WorkbookInertOwnerStep::Ineligible }); }
        if entries.acknowledgement_pending(cx)? || gate.needs_acknowledgement(entries.raw_source(cx)?, self.read, cx)? {
            let before = (entries.acknowledgement_pending(cx)?, entries.raw_source(cx)?.acknowledged(cx)?);
            let complete = entries.acknowledge(cx)?;
            let after = (entries.acknowledgement_pending(cx)?, entries.raw_source(cx)?.acknowledged(cx)?);
            return Ok(if complete || before != after { WorkbookInertOwnerStep::Progress } else { WorkbookInertOwnerStep::Waiting });
        }
        if entries.raw_source(cx)?.is_complete(cx)? {
            return Ok(match gate.seal(entries.raw_source(cx)?, cx)? { WorkbookEligibilityStep::Waiting => WorkbookInertOwnerStep::Waiting, WorkbookEligibilityStep::Eligible => match gate.decision(self.read, cx)? { Some(WorkbookEligibilityDecision::Eligible { worksheets }) => WorkbookInertOwnerStep::Eligible { worksheets }, _ => return Err(fault().into()) }, _ => return Err(fault().into()) });
        }
        match entries.advance(cx)? {
            WorkbookSourceStep::Waiting => Ok(WorkbookInertOwnerStep::Waiting),
            WorkbookSourceStep::Progress => Ok(WorkbookInertOwnerStep::Progress),
            WorkbookSourceStep::NeedPathBytes(need) => Ok(WorkbookInertOwnerStep::NeedPathBytes(need)),
            WorkbookSourceStep::Complete => Ok(WorkbookInertOwnerStep::Progress),
            WorkbookSourceStep::Entry => Ok(if SheetInertOwner::receive(entries.authority(cx)?, entries.source(cx)?, self.read, &mut self.sheet, cx)? { WorkbookInertOwnerStep::Progress } else { WorkbookInertOwnerStep::Waiting }),
        }
    }
    /// ♻️ Returns the sheet, workbook gate, source continuation and frame in reverse order.
    pub fn close(output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?; let Some(owner) = output.as_mut() else { return Ok(true); };
        if !cx.original_retirement_active() || !owner.binding.matches(cx) { return Err(fault().into()); }
        owner.read.scratch_issuer(cx)?;
        if owner.sheet.is_some() { let source = owner.entries.as_ref().ok_or_else(fault)?.retirement_source(cx)?; SheetInertOwner::close(&mut owner.sheet, source, owner.read, cx)?; return Ok(false); }
        if owner.gate.is_some() { WorkbookInertGate::close(&mut owner.gate, cx)?; return Ok(false); }
        if owner.entries.is_some() { WorkbookEntryContinuation::close(&mut owner.entries, cx)?; return Ok(false); }
        let demand = Self::birth_demand(); if cx.retirement_should_yield() || !cx.admit_work_step(demand)? { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |cx, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let mark = progress(demand); let owner = output.as_ref().expect("owner checked");
            if !owner.binding.matches(cx) { return Err(fault().with_retained_progress(mark)); } owner.read.scratch_issuer(cx).map_err(|e| e.with_retained_progress(mark))?;
            output.as_mut().expect("owner checked").retired = true; *output = None; Ok(RetainedCloneStep::Complete(mark))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?; Ok(output.is_none())
    }
}
fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn progress(demand: RetirementDemand) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() } }
fn fault() -> ValueError { ValueError::invariant("workbook roster eligibility source or state changed") }
