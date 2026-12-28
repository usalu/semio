//! 🧮 Original-bound per-worksheet formula and table absence gate.
use super::{sheet_target::WorksheetTarget, OriginalWorksheetRead};
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_plugin::retained_command::__job::{receive_original_retained_work, OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_s_artifact_stdio_xlsx_base_workbook_selection::sheet_inert::SheetInertScan;
use std::mem::size_of;

/// 🚦 A positive decision covers this worksheet only, not the workbook roster.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SheetInertStep { Waiting, Progress, Eligible, Ineligible }

/// 📍 Evidence is borrowed from the held gate and is not a workbook-coverage certificate.
pub struct SheetInertEvidence<'a> { pub sheet_index: usize, pub part_index: usize, pub path: &'a [u8], pub eligible: bool }

#[derive(Clone, Copy, PartialEq, Eq)]
enum TargetAdmission { Borrowed(u64), Detached(super::worksheet_detached_target::DetachedWorksheetIdentity) }

#[derive(Clone, Copy, PartialEq, Eq)]
struct TargetIdentity { admission: TargetAdmission, sheet: usize, part: usize, root: usize, lease: (usize, u16, u64) }

/// 🔐 Reborrows a movable target and its exact path and source for one cursor turn.
#[derive(Clone, Copy)]
pub struct DetachedWorksheetView<'a, 'b> {
    target: &'a super::worksheet_detached_target::DetachedWorksheetTarget,
    path: &'a super::worksheet_path_owner::WorksheetPathOwner<'b>,
    source: &'a super::workbook_source::WorkbookSource<'b>,
}
impl<'a, 'b> DetachedWorksheetView<'a, 'b> {
    /// 🧷 Creates a temporary view whose authority is checked on every use.
    pub fn new(target: &'a super::worksheet_detached_target::DetachedWorksheetTarget, path: &'a super::worksheet_path_owner::WorksheetPathOwner<'b>, source: &'a super::workbook_source::WorkbookSource<'b>) -> Self { Self { target, path, source } }
    pub(super) fn source(&self) -> &'a super::workbook_source::WorkbookSource<'b> { self.source }
}
#[derive(Clone, Copy)]
enum TargetView<'a, 'b, 'c> { Borrowed(&'a WorksheetTarget<'b, 'c>), Detached(DetachedWorksheetView<'a, 'c>) }
impl<'a, 'b, 'c> TargetView<'a, 'b, 'c> {
    fn sheet(self, read: &OriginalWorksheetRead, cx: &StepContext<'_>) -> Result<Option<super::sheet_target::WorksheetTargetRef<'a>>, ValueError> {
        match self { Self::Borrowed(target) => target.target(cx), Self::Detached(view) => view.target.target(view.path, view.source, read, cx) }
    }
    fn retirement(self, read: &OriginalWorksheetRead, cx: &StepContext<'_>) -> Result<TargetAdmission, ValueError> {
        match self { Self::Borrowed(target) => Ok(TargetAdmission::Borrowed(target.retirement_admission_identity(cx)?)), Self::Detached(view) => Ok(TargetAdmission::Detached(view.target.retirement_identity(view.path, view.source, read, cx)?)) }
    }
}
fn selected_view(target: TargetView<'_, '_, '_>, read: &OriginalWorksheetRead, cx: &StepContext<'_>) -> Result<TargetIdentity, ValueError> {
    match target {
        TargetView::Borrowed(value) => selected(value, read, cx),
        TargetView::Detached(view) => {
            let admission = view.target.identity(view.path, view.source, read, cx)?;
            let sheet = view.target.target(view.path, view.source, read, cx)?.ok_or_else(fault)?;
            if view.source.is_insertion_root(sheet.root, cx)? { return Err(fault()); }
            let root = read.snapshot().xml_parts.get(sheet.part_index).and_then(|part| part.document.root.as_ref()).ok_or_else(fault)?;
            if !std::ptr::eq(sheet.root, root) { return Err(fault()); }
            Ok(TargetIdentity { admission: TargetAdmission::Detached(admission), sheet: sheet.sheet_index, part: sheet.part_index, root: std::ptr::from_ref(root) as usize, lease: read.lease().ok_or_else(fault)? })
        },
    }
}

/// 🧭 A move-safe gate cursor whose target and read are reborrowed on every turn.
pub struct SheetInertCursor {
    binding: OriginalSourceBinding,
    identity: TargetIdentity,
    scan: SheetInertScan,
    settled: bool,
    retired: bool,
}
impl Drop for SheetInertCursor {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.retired, "worksheet eligibility cursor requires original retirement"); }
}
impl SheetInertCursor {
    /// 📏 Quotes custody and retirement of the allocation-free cursor.
    pub fn birth_demand() -> RetirementDemand { fixed(2 * size_of::<Option<Self>>() + size_of::<bool>()) }
    /// 🎟️ Binds metadata from the ready target without retaining a reference to it.
    fn receive_view(target: TargetView<'_, '_, '_>, read: &OriginalWorksheetRead, output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if output.is_some() { return Err(fault().into()); }
        let identity = selected_view(target, read, cx)?; let binding = OriginalSourceBinding::borrow(cx); let demand = Self::birth_demand();
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 { return Ok(false); }
        cx.admit_supply(demand)?; if !cx.admit_work_step(demand)? { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |cx, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let mark = progress(demand);
            if !binding.matches(cx) || selected_view(target, read, cx).map_err(|error| error.with_retained_progress(mark))? != identity { return Err(fault().with_retained_progress(mark)); }
            *output = Some(Self { binding, identity, scan: SheetInertScan::default(), settled: false, retired: false });
            Ok(RetainedCloneStep::Complete(mark))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        if let Some(cursor) = output.as_mut() { cursor.settled = true; }
        Ok(output.is_some())
    }
    fn current_view(&self, target: TargetView<'_, '_, '_>, read: &OriginalWorksheetRead, cx: &StepContext<'_>) -> Result<(), ValueError> {
        if !self.settled || !self.binding.matches(cx) || selected_view(target, read, cx)? != self.identity { return Err(fault()); }
        Ok(())
    }
    /// 📐 Quotes one bounded XML, namespace or cell/formula cursor transition.
    pub fn demand() -> RetirementDemand { fixed(2 * size_of::<SheetInertScan>() + size_of::<bool>() + 1) }
    /// ⏭️ Reborrows the exact admitted worksheet for one paid transition.
    fn advance_view(&mut self, target: TargetView<'_, '_, '_>, read: &OriginalWorksheetRead, cx: &mut StepContext<'_>) -> Result<SheetInertStep, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?; self.current_view(target, read, cx)?;
        if let Some(eligible) = self.scan.decision() { return Ok(if eligible { SheetInertStep::Eligible } else { SheetInertStep::Ineligible }); }
        let demand = Self::demand();
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 { return Ok(SheetInertStep::Waiting); }
        cx.admit_supply(demand)?; if !cx.admit_work_step(demand)? { return Ok(SheetInertStep::Waiting); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |cx, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            self.settled = false; let mark = progress(demand);
            if !self.binding.matches(cx) || selected_view(target, read, cx).map_err(|error| error.with_retained_progress(mark))? != self.identity { return Err(fault().with_retained_progress(mark)); }
            let root = read.snapshot().xml_parts.get(self.identity.part).and_then(|part| part.document.root.as_ref()).ok_or_else(|| fault().with_retained_progress(mark))?;
            self.scan.advance(root).map_err(|error| ValueError::invariant(error).with_retained_progress(mark))?;
            Ok(RetainedCloneStep::Complete(mark))
        })? else { return Ok(SheetInertStep::Waiting); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?; self.settled = true;
        Ok(match self.scan.decision() { Some(true) => SheetInertStep::Eligible, Some(false) => SheetInertStep::Ineligible, None => SheetInertStep::Progress })
    }
    /// ✅ Rechecks the same admitted target and original read for a completed decision.
    fn decision_view(&self, target: TargetView<'_, '_, '_>, read: &OriginalWorksheetRead, cx: &StepContext<'_>) -> Result<Option<bool>, ValueError> {
        self.current_view(target, read, cx)?; Ok(self.scan.decision())
    }
    /// 📍 Borrows the current worksheet identity after checking the exact admission.
    fn evidence_view<'t>(&self, target: TargetView<'t, '_, '_>, read: &OriginalWorksheetRead, cx: &StepContext<'_>) -> Result<Option<SheetInertEvidence<'t>>, ValueError> {
        let Some(eligible) = self.decision_view(target, read, cx)? else { return Ok(None); };
        let sheet = target.sheet(read, cx)?.ok_or_else(fault)?;
        Ok(Some(SheetInertEvidence { sheet_index: sheet.sheet_index, part_index: sheet.part_index, path: sheet.path, eligible }))
    }
    fn retirement_check_view(&self, target: TargetView<'_, '_, '_>, read: &OriginalWorksheetRead, cx: &StepContext<'_>) -> Result<(), ValueError> {
        if !self.binding.matches(cx) || target.retirement(read, cx)? != self.identity.admission { return Err(fault()); }
        read.scratch_issuer(cx)?;
        if read.lease() != Some(self.identity.lease) { return Err(fault()); }
        let root = read.snapshot().xml_parts.get(self.identity.part).and_then(|part| part.document.root.as_ref()).ok_or_else(fault)?;
        if std::ptr::from_ref(root) as usize != self.identity.root { return Err(fault()); }
        Ok(())
    }
    /// ♻️ Returns the cursor on its original retirement issuer, even after source staleness.
    fn close_view(output: &mut Option<Self>, target: TargetView<'_, '_, '_>, read: &OriginalWorksheetRead, cx: &mut StepContext<'_>, normal: bool) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let Some(value) = output.as_ref() else { return Ok(true); };
        if normal { if value.decision_view(target, read, cx)?.is_none() { return Err(fault().into()); } } else if !cx.original_retirement_active() { return Err(fault().into()); } value.retirement_check_view(target, read, cx)?;
        let demand = Self::birth_demand();
        if cx.retirement_should_yield() || !cx.admit_work_step(demand)? { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |cx, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let mark = progress(demand); output.as_ref().expect("cursor checked").retirement_check_view(target, read, cx).map_err(|error| error.with_retained_progress(mark))?;
            output.as_mut().expect("cursor checked").retired = true; *output = None;
            Ok(RetainedCloneStep::Complete(mark))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?; Ok(output.is_none())
    }
    /// 🎟️ Binds the cursor to an existing borrowed target.
    pub fn receive(target: &WorksheetTarget<'_, '_>, read: &OriginalWorksheetRead, output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> { Self::receive_view(TargetView::Borrowed(target), read, output, cx) }
    fn current(&self, target: &WorksheetTarget<'_, '_>, read: &OriginalWorksheetRead, cx: &StepContext<'_>) -> Result<(), ValueError> { self.current_view(TargetView::Borrowed(target), read, cx) }
    /// ⏭️ Advances the existing borrowed target.
    pub fn advance(&mut self, target: &WorksheetTarget<'_, '_>, read: &OriginalWorksheetRead, cx: &mut StepContext<'_>) -> Result<SheetInertStep, OriginalTurnFailure> { self.advance_view(TargetView::Borrowed(target), read, cx) }
    /// ✅ Returns the borrowed target decision.
    pub fn decision(&self, target: &WorksheetTarget<'_, '_>, read: &OriginalWorksheetRead, cx: &StepContext<'_>) -> Result<Option<bool>, ValueError> { self.decision_view(TargetView::Borrowed(target), read, cx) }
    /// 📍 Returns evidence for the borrowed target.
    pub fn evidence<'t>(&self, target: &'t WorksheetTarget<'_, '_>, read: &OriginalWorksheetRead, cx: &StepContext<'_>) -> Result<Option<SheetInertEvidence<'t>>, ValueError> { self.evidence_view(TargetView::Borrowed(target), read, cx) }
    /// 📚 Borrows evidence only for the target's exact held workbook entry source.
    pub fn evidence_for_source<'t>(&self, target: &'t WorksheetTarget<'_, '_>, source: &super::workbook_source::WorkbookSource<'_>, read: &OriginalWorksheetRead, cx: &StepContext<'_>) -> Result<Option<SheetInertEvidence<'t>>, ValueError> {
        self.current(target, read, cx)?; if !target.matches_source(source, cx)? { return Err(fault()); } self.evidence(target, read, cx)
    }
    fn retirement_check(&self, target: &WorksheetTarget<'_, '_>, read: &OriginalWorksheetRead, cx: &StepContext<'_>) -> Result<(), ValueError> { self.retirement_check_view(TargetView::Borrowed(target), read, cx) }
    /// ♻️ Returns a cursor bound to the borrowed target.
    pub fn close(output: &mut Option<Self>, target: &WorksheetTarget<'_, '_>, read: &OriginalWorksheetRead, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> { Self::close_view(output, TargetView::Borrowed(target), read, cx, false) }
    /// 🎟️ Binds to an authenticated movable target and path.
    pub fn receive_detached(view: DetachedWorksheetView<'_, '_>, read: &OriginalWorksheetRead, output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> { Self::receive_view(TargetView::Detached(view), read, output, cx) }
    /// ⏭️ Advances the same eligibility scan through a reborrowed movable target.
    pub fn advance_detached(&mut self, view: DetachedWorksheetView<'_, '_>, read: &OriginalWorksheetRead, cx: &mut StepContext<'_>) -> Result<SheetInertStep, OriginalTurnFailure> { self.advance_view(TargetView::Detached(view), read, cx) }
    /// ✅ Returns the movable target decision after reauthentication.
    pub fn decision_detached(&self, view: DetachedWorksheetView<'_, '_>, read: &OriginalWorksheetRead, cx: &StepContext<'_>) -> Result<Option<bool>, ValueError> { self.decision_view(TargetView::Detached(view), read, cx) }
    /// 📍 Returns evidence from the exact reborrowed source and worksheet.
    pub fn evidence_detached<'t>(&self, view: DetachedWorksheetView<'t, '_>, read: &OriginalWorksheetRead, cx: &StepContext<'_>) -> Result<Option<SheetInertEvidence<'t>>, ValueError> { self.evidence_view(TargetView::Detached(view), read, cx) }
    pub(super) fn finish_detached(output: &mut Option<Self>, view: DetachedWorksheetView<'_, '_>, read: &OriginalWorksheetRead, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> { Self::close_view(output, TargetView::Detached(view), read, cx, true) }
    /// ♻️ Returns a cursor bound to the same movable target and issuer.
    pub fn close_detached(output: &mut Option<Self>, view: DetachedWorksheetView<'_, '_>, read: &OriginalWorksheetRead, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> { Self::close_view(output, TargetView::Detached(view), read, cx, false) }
}

/// 🧷 Borrowing facade retained for the existing workbook aggregation integration.
pub struct SheetInertGate<'a, 'b, 'c> {
    target: &'a WorksheetTarget<'b, 'c>,
    read: &'a OriginalWorksheetRead,
    cursor: SheetInertCursor,
    retired: bool,
}
impl Drop for SheetInertGate<'_, '_, '_> {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.retired, "worksheet eligibility gate requires original retirement"); }
}
impl<'a, 'b, 'c> SheetInertGate<'a, 'b, 'c> {
    /// 📏 Quotes the borrowed facade and its cursor.
    pub fn birth_demand() -> RetirementDemand { fixed(2 * size_of::<Option<Self>>() + size_of::<bool>()) }
    /// 🎟️ Binds the existing borrowing facade to a ready worksheet target.
    pub fn receive(target: &'a WorksheetTarget<'b, 'c>, read: &'a OriginalWorksheetRead, output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if output.is_some() { return Err(fault().into()); }
        let identity = selected(target, read, cx)?; let binding = OriginalSourceBinding::borrow(cx); let demand = Self::birth_demand();
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 { return Ok(false); }
        cx.admit_supply(demand)?; if !cx.admit_work_step(demand)? { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |cx, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let mark = progress(demand);
            if !binding.matches(cx) || selected(target, read, cx).map_err(|error| error.with_retained_progress(mark))? != identity { return Err(fault().with_retained_progress(mark)); }
            *output = Some(Self { target, read, cursor: SheetInertCursor { binding, identity, scan: SheetInertScan::default(), settled: false, retired: false }, retired: false });
            Ok(RetainedCloneStep::Complete(mark))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        if let Some(gate) = output.as_mut() { gate.cursor.settled = true; }
        Ok(output.is_some())
    }
    /// 📐 Quotes one bounded XML, namespace or cell/formula cursor transition.
    pub fn demand() -> RetirementDemand { SheetInertCursor::demand() }
    /// ⏭️ Advances the shared cursor through the held target.
    pub fn advance(&mut self, cx: &mut StepContext<'_>) -> Result<SheetInertStep, OriginalTurnFailure> { self.cursor.advance(self.target, self.read, cx) }
    /// ✅ Rechecks the original worksheet when reading a completed decision.
    pub fn decision(&self, cx: &StepContext<'_>) -> Result<Option<bool>, ValueError> { self.cursor.decision(self.target, self.read, cx) }
    /// 📍 Borrows the completed decision and exact worksheet identity.
    pub fn evidence<'q>(&'q self, cx: &StepContext<'_>) -> Result<Option<SheetInertEvidence<'q>>, ValueError> { self.cursor.evidence(self.target, self.read, cx) }
    /// 🔐 Matches only the same held target and read on the issuing original source.
    pub fn matches_target(&self, target: &WorksheetTarget<'_, '_>, read: &OriginalWorksheetRead, cx: &StepContext<'_>) -> Result<bool, ValueError> {
        self.cursor.current(self.target, self.read, cx)?;
        Ok(std::ptr::eq(self.target as *const _ as *const (), target as *const _ as *const ()) && std::ptr::eq(self.read, read))
    }
    /// 📚 Borrows evidence only for the exact held workbook entry source and read.
    pub fn evidence_for_source<'q>(&'q self, source: &super::workbook_source::WorkbookSource<'_>, read: &OriginalWorksheetRead, cx: &StepContext<'_>) -> Result<Option<SheetInertEvidence<'q>>, ValueError> {
        if !std::ptr::eq(self.read, read) { return Err(fault()); }
        self.cursor.evidence_for_source(self.target, source, read, cx)
    }
    /// ♻️ Returns both borrowed frames on their original retirement issuer.
    pub fn close(output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let Some(value) = output.as_ref() else { return Ok(true); };
        if !cx.original_retirement_active() { return Err(fault().into()); } value.cursor.retirement_check(value.target, value.read, cx)?;
        let demand = Self::birth_demand(); if cx.retirement_should_yield() || !cx.admit_work_step(demand)? { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |cx, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let mark = progress(demand); let value = output.as_ref().expect("gate checked");
            value.cursor.retirement_check(value.target, value.read, cx).map_err(|error| error.with_retained_progress(mark))?;
            let value = output.as_mut().expect("gate checked"); value.cursor.retired = true; value.retired = true; *output = None;
            Ok(RetainedCloneStep::Complete(mark))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?; Ok(output.is_none())
    }
}
fn selected(target: &WorksheetTarget<'_, '_>, read: &OriginalWorksheetRead, cx: &StepContext<'_>) -> Result<TargetIdentity, ValueError> {
    if !target.matches_read(read, cx)? || target.insertion_view(cx)?.is_some() { return Err(fault()); }
    let sheet = target.target(cx)?.ok_or_else(fault)?;
    let root = read.snapshot().xml_parts.get(sheet.part_index).and_then(|part| part.document.root.as_ref()).ok_or_else(fault)?;
    if !std::ptr::eq(sheet.root, root) { return Err(fault()); }
    Ok(TargetIdentity { admission: TargetAdmission::Borrowed(target.admission_identity(cx)?), sheet: sheet.sheet_index, part: sheet.part_index, root: std::ptr::from_ref(root) as usize, lease: read.lease().ok_or_else(fault)? })
}
fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn progress(demand: RetirementDemand) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() } }
fn fault() -> ValueError { ValueError::invariant("worksheet eligibility source or state changed") }

