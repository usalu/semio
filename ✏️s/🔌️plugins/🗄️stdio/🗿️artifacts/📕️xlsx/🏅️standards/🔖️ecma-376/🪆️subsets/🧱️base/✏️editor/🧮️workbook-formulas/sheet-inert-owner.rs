//! 🧳 Paid per-sheet eligibility orchestration without movable sibling borrows.
use super::{sheet_inert_gate::{DetachedWorksheetView, SheetInertCursor, SheetInertStep}, workbook_inert_gate::{WorkbookEligibilityStep, WorkbookGateIdentity, WorkbookInertGate}, workbook_source::{WorkbookEntryAuthority, WorkbookSource, WorkbookSourceIdentity}, worksheet_detached_target::{DetachedWorksheetStep, DetachedWorksheetTarget}, worksheet_path_owner::{WorksheetPathOwner, WorksheetPathStep}, OriginalWorksheetRead};
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_plugin::retained_command::__job::{receive_original_retained_work, OriginalSourceBinding, OriginalTurnFailure, StepContext};
use std::mem::size_of;

/// 🚦 Reports one bounded sheet turn or its single workbook handoff.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SheetInertOwnerStep { Waiting, Progress, Recorded }
/// 🧷 Parks path, target and scan while their source and read remain external.
pub struct SheetInertOwner<'a> {
    authority: WorkbookEntryAuthority<'a>,
    binding: OriginalSourceBinding,
    source: WorkbookSourceIdentity,
    lease: (usize, u16, u64),
    snapshot: usize,
    path: Option<WorksheetPathOwner<'a>>,
    target: Option<DetachedWorksheetTarget>,
    cursor: Option<SheetInertCursor>,
    recorded: Option<WorkbookGateIdentity>,
    settled: bool,
    retired: bool,
}
impl Drop for SheetInertOwner<'_> {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.retired && self.path.is_none() && self.target.is_none() && self.cursor.is_none(), "sheet eligibility owner requires original retirement"); }
}
impl<'a> SheetInertOwner<'a> {
    /// 📏 Quotes custody and retirement of the fixed orchestration frame.
    pub fn birth_demand() -> RetirementDemand { fixed(2 * size_of::<Option<Self>>() + size_of::<bool>()) }
    /// 🎟️ Binds the held workbook entry and read without retaining either owner.
    pub fn receive(authority: &WorkbookEntryAuthority<'a>, source: &WorkbookSource<'a>, read: &OriginalWorksheetRead, output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if output.is_some() || !authority.matches(source, cx)? || !source.matches_read(read, cx)? { return Err(fault().into()); }
        let source_id = source.admission_identity(cx)?; let lease = read.lease().ok_or_else(fault)?;
        let snapshot = std::ptr::from_ref(read.snapshot()) as usize; let binding = OriginalSourceBinding::borrow(cx); let demand = Self::birth_demand();
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 { return Ok(false); }
        cx.admit_supply(demand)?; if !cx.admit_work_step(demand)? { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |cx, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let mark = progress(demand);
            if !binding.matches(cx) || source.admission_identity(cx).map_err(|e| e.with_retained_progress(mark))? != source_id || read.lease() != Some(lease) || std::ptr::from_ref(read.snapshot()) as usize != snapshot || !authority.matches(source, cx).map_err(|e| e.with_retained_progress(mark))? || !source.matches_read(read, cx).map_err(|e| e.with_retained_progress(mark))? { return Err(fault().with_retained_progress(mark)); }
            *output = Some(Self { authority: *authority, binding, source: source_id, lease, snapshot, path: None, target: None, cursor: None, recorded: None, settled: false, retired: false });
            Ok(RetainedCloneStep::Complete(mark))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        if let Some(owner) = output.as_mut() { owner.settled = true; }
        Ok(output.is_some())
    }
    fn current(&self, source: &WorkbookSource<'a>, read: &OriginalWorksheetRead, cx: &StepContext<'_>) -> Result<(), ValueError> {
        if !self.settled || !self.binding.matches(cx) || source.admission_identity(cx)? != self.source || read.lease() != Some(self.lease) || std::ptr::from_ref(read.snapshot()) as usize != self.snapshot || !self.authority.matches(source, cx)? || !source.matches_read(read, cx)? { return Err(fault()); } Ok(())
    }
    fn retirement(&self, source: &WorkbookSource<'a>, read: &OriginalWorksheetRead, cx: &StepContext<'_>) -> Result<(), ValueError> {
        if !self.binding.matches(cx) || source.retirement_admission_identity(cx)? != self.source || read.lease() != Some(self.lease) { return Err(fault()); }
        self.authority.retirement_read(cx)?; read.scratch_issuer(cx)?;
        if std::ptr::from_ref(read.snapshot()) as usize != self.snapshot { return Err(fault()); } Ok(())
    }
    /// ⏭️ Performs one paid owner transition and records the result once.
    pub fn advance(&mut self, source: &WorkbookSource<'a>, read: &OriginalWorksheetRead, workbook: &mut WorkbookInertGate<'_>, cx: &mut StepContext<'_>) -> Result<SheetInertOwnerStep, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if let Some(receipt) = self.recorded { self.current(source, read, cx)?; workbook.check_recorded(receipt, read, cx)?; return Ok(SheetInertOwnerStep::Recorded); }
        self.current(source, read, cx)?;
        if self.path.is_none() { return Ok(if WorksheetPathOwner::receive(&self.authority, source, read, &mut self.path, cx)? { SheetInertOwnerStep::Progress } else { SheetInertOwnerStep::Waiting }); }
        let path = self.path.as_mut().expect("path checked");
        if path.path(source, read, cx)?.is_none() { return Ok(match path.advance(source, read, cx)? { WorksheetPathStep::Waiting => SheetInertOwnerStep::Waiting, _ => SheetInertOwnerStep::Progress }); }
        if self.target.is_none() { return Ok(if DetachedWorksheetTarget::receive(path, source, read, &mut self.target, cx)? { SheetInertOwnerStep::Progress } else { SheetInertOwnerStep::Waiting }); }
        let target = self.target.as_mut().expect("target checked");
        if target.target(path, source, read, cx)?.is_none() { return Ok(match target.advance(path, source, read, cx)? { DetachedWorksheetStep::Waiting => SheetInertOwnerStep::Waiting, _ => SheetInertOwnerStep::Progress }); }
        let view = DetachedWorksheetView::new(target, path, source);
        if self.cursor.is_none() { return Ok(if SheetInertCursor::receive_detached(view, read, &mut self.cursor, cx)? { SheetInertOwnerStep::Progress } else { SheetInertOwnerStep::Waiting }); }
        let cursor = self.cursor.as_mut().expect("cursor checked");
        if cursor.decision_detached(view, read, cx)?.is_none() { return Ok(match cursor.advance_detached(view, read, cx)? { SheetInertStep::Waiting => SheetInertOwnerStep::Waiting, _ => SheetInertOwnerStep::Progress }); }
        Ok(match workbook.record_detached_once(view, cursor, &mut self.recorded, cx)? { WorkbookEligibilityStep::Waiting => SheetInertOwnerStep::Waiting, _ => SheetInertOwnerStep::Recorded })
    }
    /// ♻️ Returns cursor, target, path and frame in reverse order under the original issuer.
    pub fn close(output: &mut Option<Self>, source: &WorkbookSource<'a>, read: &OriginalWorksheetRead, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> { Self::close_inner(output, source, read, None, cx) }
    pub(super) fn retirement_stage(&self) -> u8 { if self.cursor.is_some() { 3 } else if self.target.is_some() { 2 } else if self.path.is_some() { 1 } else { 0 } }
    /// ✅ Retires a recorded sheet while the original workbook scan continues.
    pub fn finish(output: &mut Option<Self>, source: &WorkbookSource<'a>, read: &OriginalWorksheetRead, workbook: &WorkbookInertGate<'_>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> { Self::close_inner(output, source, read, Some(workbook), cx) }
    fn close_inner(output: &mut Option<Self>, source: &WorkbookSource<'a>, read: &OriginalWorksheetRead, workbook: Option<&WorkbookInertGate<'_>>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?; let Some(owner) = output.as_mut() else { return Ok(true); };
        if let Some(gate) = workbook { owner.current(source, read, cx)?; gate.check_recorded(owner.recorded.ok_or_else(fault)?, read, cx)?; } else { if !cx.original_retirement_active() { return Err(fault().into()); } owner.retirement(source, read, cx)?; }
        if owner.cursor.is_some() { let view = DetachedWorksheetView::new(owner.target.as_ref().ok_or_else(fault)?, owner.path.as_ref().ok_or_else(fault)?, source); if workbook.is_some() { SheetInertCursor::finish_detached(&mut owner.cursor, view, read, cx)?; } else { SheetInertCursor::close_detached(&mut owner.cursor, view, read, cx)?; } return Ok(false); }
        if owner.target.is_some() { if workbook.is_some() { DetachedWorksheetTarget::finish(&mut owner.target, owner.path.as_ref().ok_or_else(fault)?, source, read, cx)?; } else { DetachedWorksheetTarget::close(&mut owner.target, owner.path.as_ref().ok_or_else(fault)?, source, read, cx)?; } return Ok(false); }
        if owner.path.is_some() { if workbook.is_some() { WorksheetPathOwner::finish(&mut owner.path, source, read, cx)?; } else { WorksheetPathOwner::close(&mut owner.path, source, read, cx)?; } return Ok(false); }
        let demand = Self::birth_demand(); if cx.retirement_should_yield() || !cx.admit_work_step(demand)? { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |cx, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let mark = progress(demand); let owner = output.as_ref().expect("owner checked");
            if let Some(gate) = workbook { owner.current(source, read, cx).map_err(|e| e.with_retained_progress(mark))?; gate.check_recorded(owner.recorded.ok_or_else(|| fault().with_retained_progress(mark))?, read, cx).map_err(|e| e.with_retained_progress(mark))?; } else { owner.retirement(source, read, cx).map_err(|e| e.with_retained_progress(mark))?; }
            output.as_mut().expect("owner checked").retired = true; *output = None; Ok(RetainedCloneStep::Complete(mark))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?; Ok(output.is_none())
    }
}
fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn progress(demand: RetirementDemand) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() } }
fn fault() -> ValueError { ValueError::invariant("sheet eligibility owner source or state changed") }
