//! 📍 Move-safe, original-bound worksheet part and root selection.
use super::{sheet_target::{WorksheetRootScan, WorksheetTargetRef}, worksheet_path_owner::{WorksheetPathIdentity, WorksheetPathOwner}, workbook_source::WorkbookSource, OriginalWorksheetRead};
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_plugin::retained_command::__job::{receive_original_retained_work, OriginalSourceBinding, OriginalTurnFailure, StepContext};
use std::{mem::size_of, sync::atomic::{AtomicU64, Ordering}};

static ADMISSIONS: AtomicU64 = AtomicU64::new(1);
/// 🪪 Names a single paid worksheet-target admission.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DetachedWorksheetIdentity(u64);
/// 🚦 Reports one bounded worksheet part or root transition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DetachedWorksheetStep { Waiting, Progress, Ready }
/// 🧷 Reborrows the exact path and source each turn without retaining movable siblings.
pub struct DetachedWorksheetTarget {
    binding: OriginalSourceBinding,
    path: WorksheetPathIdentity,
    identity: DetachedWorksheetIdentity,
    scan: WorksheetRootScan,
    ready: bool,
    settled: bool,
    retired: bool,
}
impl Drop for DetachedWorksheetTarget {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.retired, "detached worksheet target requires original retirement"); }
}
impl DetachedWorksheetTarget {
    /// 📏 Quotes admission and retirement of the fixed cursor.
    pub fn birth_demand() -> RetirementDemand { fixed(2 * size_of::<Option<Self>>() + size_of::<bool>()) }
    /// 🎟️ Binds to a ready path without borrowing its owner.
    pub fn receive(path: &WorksheetPathOwner<'_>, source: &WorkbookSource<'_>, read: &OriginalWorksheetRead, output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let identity = path.identity(source, read, cx)?;
        if output.is_some() || path.path(source, read, cx)?.is_none() { return Err(fault().into()); }
        let binding = OriginalSourceBinding::borrow(cx); let demand = Self::birth_demand();
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 { return Ok(false); }
        cx.admit_supply(demand)?; if !cx.admit_work_step(demand)? { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |cx, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let mark = progress(demand);
            if !binding.matches(cx) || path.identity(source, read, cx).map_err(|e| e.with_retained_progress(mark))? != identity || path.path(source, read, cx).map_err(|e| e.with_retained_progress(mark))?.is_none() { return Err(fault().with_retained_progress(mark)); }
            let id = ADMISSIONS.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1)).map_err(|_| fault().with_retained_progress(mark))?;
            *output = Some(Self { binding, path: identity, identity: DetachedWorksheetIdentity(id), scan: WorksheetRootScan::default(), ready: false, settled: false, retired: false });
            Ok(RetainedCloneStep::Complete(mark))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        if let Some(value) = output.as_mut() { value.settled = true; }
        Ok(output.is_some())
    }
    fn current(&self, path: &WorksheetPathOwner<'_>, source: &WorkbookSource<'_>, read: &OriginalWorksheetRead, cx: &StepContext<'_>) -> Result<(), ValueError> {
        if !self.settled || !self.binding.matches(cx) || path.identity(source, read, cx)? != self.path || path.path(source, read, cx)?.is_none() { return Err(fault()); } Ok(())
    }
    /// 📏 Quotes one part byte or worksheet root validation unit.
    pub fn demand() -> RetirementDemand { fixed(2 * size_of::<WorksheetRootScan>() + 2 * size_of::<bool>()) }
    /// ⏭️ Resolves the exact part and validates its root under one original-source effect.
    pub fn advance(&mut self, path: &WorksheetPathOwner<'_>, source: &WorkbookSource<'_>, read: &OriginalWorksheetRead, cx: &mut StepContext<'_>) -> Result<DetachedWorksheetStep, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?; self.current(path, source, read, cx)?;
        if self.ready { return Ok(DetachedWorksheetStep::Ready); }
        let demand = Self::demand(); if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 { return Ok(DetachedWorksheetStep::Waiting); }
        cx.admit_supply(demand)?; if !cx.admit_work_step(demand)? { return Ok(DetachedWorksheetStep::Waiting); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |cx, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let mark = progress(demand); self.current(path, source, read, cx).map_err(|e| e.with_retained_progress(mark))?; self.settled = false;
            let snapshot = source.current(cx).map_err(|e| e.with_retained_progress(mark))?;
            let bytes = path.path(source, read, cx).map_err(|e| e.with_retained_progress(mark))?.ok_or_else(|| fault().with_retained_progress(mark))?;
            self.ready = self.scan.advance(snapshot, bytes).map_err(|e| e.with_retained_progress(mark))?;
            Ok(RetainedCloneStep::Complete(mark))
        })? else { return Ok(DetachedWorksheetStep::Waiting); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?; self.settled = true;
        Ok(if self.ready { DetachedWorksheetStep::Ready } else { DetachedWorksheetStep::Progress })
    }
    /// 📍 Borrows the authenticated current worksheet and normalized path.
    pub fn target<'q>(&'q self, path: &'q WorksheetPathOwner<'_>, source: &'q WorkbookSource<'_>, read: &OriginalWorksheetRead, cx: &StepContext<'_>) -> Result<Option<WorksheetTargetRef<'q>>, ValueError> {
        self.current(path, source, read, cx)?; if !self.ready { return Ok(None); }
        let (sheet_index, name, relationship_id) = source.entry(cx)?.ok_or_else(fault)?;
        let part_index = self.scan.part_index().ok_or_else(fault)?;
        let root = source.current(cx)?.xml_parts.get(part_index).and_then(|part| part.document.root.as_ref()).ok_or_else(fault)?;
        let path = path.path(source, read, cx)?.ok_or_else(fault)?;
        Ok(Some(WorksheetTargetRef { sheet_index, name, relationship_id, part_index, path, root }))
    }
    /// 🪪 Returns the target's unique admission while its original source remains current.
    pub fn identity(&self, path: &WorksheetPathOwner<'_>, source: &WorkbookSource<'_>, read: &OriginalWorksheetRead, cx: &StepContext<'_>) -> Result<DetachedWorksheetIdentity, ValueError> { self.current(path, source, read, cx)?; Ok(self.identity) }
    pub(super) fn retirement_identity(&self, path: &WorksheetPathOwner<'_>, source: &WorkbookSource<'_>, read: &OriginalWorksheetRead, cx: &StepContext<'_>) -> Result<DetachedWorksheetIdentity, ValueError> {
        if !self.binding.matches(cx) || path.retirement_identity(source, read, cx)? != self.path { return Err(fault()); } Ok(self.identity)
    }
    /// ♻️ Returns the frame through its original path and issuer, even after source staleness.
    pub fn close(output: &mut Option<Self>, path: &WorksheetPathOwner<'_>, source: &WorkbookSource<'_>, read: &OriginalWorksheetRead, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> { Self::close_inner(output, path, source, read, cx, false) }
    pub(super) fn finish(output: &mut Option<Self>, path: &WorksheetPathOwner<'_>, source: &WorkbookSource<'_>, read: &OriginalWorksheetRead, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> { Self::close_inner(output, path, source, read, cx, true) }
    fn close_inner(output: &mut Option<Self>, path: &WorksheetPathOwner<'_>, source: &WorkbookSource<'_>, read: &OriginalWorksheetRead, cx: &mut StepContext<'_>, normal: bool) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?; let Some(value) = output.as_ref() else { return Ok(true); };
        if normal { value.current(path, source, read, cx)?; if !value.ready { return Err(fault().into()); } }
        if (!normal && !cx.original_retirement_active()) || !value.binding.matches(cx) || path.retirement_identity(source, read, cx)? != value.path { return Err(fault().into()); }
        let demand = Self::birth_demand(); if cx.retirement_should_yield() || !cx.admit_work_step(demand)? { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |cx, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let mark = progress(demand); let value = output.as_mut().expect("target checked");
            if !value.binding.matches(cx) || path.retirement_identity(source, read, cx).map_err(|e| e.with_retained_progress(mark))? != value.path { return Err(fault().with_retained_progress(mark)); }
            value.retired = true; *output = None; Ok(RetainedCloneStep::Complete(mark))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?; Ok(output.is_none())
    }
}
fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn progress(demand: RetirementDemand) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() } }
fn fault() -> ValueError { ValueError::invariant("detached worksheet target source, path or identity changed") }
