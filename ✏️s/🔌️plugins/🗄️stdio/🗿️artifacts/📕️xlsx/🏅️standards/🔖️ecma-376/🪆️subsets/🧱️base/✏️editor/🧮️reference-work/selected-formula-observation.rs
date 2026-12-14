//! 🧷 Selected-cell formula observation on the original Store issuer.
use super::{sheet_cells::{SheetCellView, SheetCellWork}, OriginalWorksheetRead};
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_plugin::retained_command::__job::{receive_original_retained_work, OriginalTurnFailure, StepContext};
use semio_s_artifact_stdio_xlsx_base_workbook_formulas::formula_observation::{FormulaObservation, FormulaNamespace, FormulaObservationWork, FormulaObservationGuard};
use std::mem::size_of;

/// 🧷 Holds the authenticated selected frontier and its exact original read while observing it.
pub struct SelectedFormulaObservation<'a, 'b, 'c, 'd> {
    selection: &'a SheetCellWork<'b, 'c, 'd>,
    read: &'a OriginalWorksheetRead,
    part: usize,
    path: [usize; 3],
    namespace: FormulaNamespace,
    observation: Option<FormulaObservationWork<'a>>,
    settled: bool,
    retired: bool,
}
impl Drop for SelectedFormulaObservation<'_, '_, '_, '_> {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.retired, "selected formula observation requires original retirement"); }
}
impl<'a, 'b, 'c, 'd> SelectedFormulaObservation<'a, 'b, 'c, 'd> {
    /// 📏 Quotes custody of the held selection and original read.
    pub fn birth_demand() -> RetirementDemand { fixed(size_of::<Option<Self>>() + size_of::<bool>()) }
    /// 🎟️ Binds only a held materialized cell; staged and missing views are refused.
    pub fn receive(selection: &'a SheetCellWork<'b, 'c, 'd>, read: &'a OriginalWorksheetRead, namespace: FormulaNamespace, output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if output.is_some() { return Err(fault().into()); }
        let (part, path) = selected(selection, read, cx)?;
        let demand = Self::birth_demand();
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |cx, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let mark = progress(demand);
            if selected(selection, read, cx).map_err(|error| error.with_retained_progress(mark))? != (part, path) { return Err(fault().with_retained_progress(mark)); }
            *output = Some(Self { selection, read, part, path, namespace, observation: None, settled: false, retired: false });
            Ok(RetainedCloneStep::Complete(mark))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        if let Some(value) = output.as_mut() { value.settled = true; }
        Ok(output.is_some())
    }
    fn current(&self, cx: &StepContext<'_>) -> Result<(), ValueError> {
        if !self.settled || selected(self.selection, self.read, cx)? != (self.part, self.path) { return Err(fault()); }
        Ok(())
    }
    /// 📏 Quotes the next inner admission or bounded scan transition.
    pub fn demand(&self) -> RetirementDemand {
        if self.observation.is_none() { FormulaObservationWork::birth_demand() } else { FormulaObservationWork::demand() }
    }
    /// ⏭️ Rechecks the held cell before each paid admission or scan turn.
    pub fn advance(&mut self, cx: &mut StepContext<'_>) -> Result<FormulaObservation, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        self.current(cx)?;
        let guard = SelectionGuard { selection: self.selection, read: self.read, part: self.part, path: self.path };
        if self.observation.is_none() {
            return Ok(if FormulaObservationWork::receive(&guard, self.read, self.part, self.path, self.namespace, &mut self.observation, cx)? { FormulaObservation::Progress } else { FormulaObservation::Waiting });
        }
        self.observation.as_mut().expect("observation checked").advance(&guard, cx)
    }
    /// 📏 Quotes one inner or outer Original retirement step.
    pub fn close_demand(&self) -> RetirementDemand {
        if self.observation.is_some() { FormulaObservationWork::birth_demand() } else { Self::birth_demand() }
    }
    /// ♻️ Retires the inner observation before releasing the held selection and read.
    pub fn close(output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let Some(value) = output.as_mut() else { return Ok(true); };
        if !cx.original_retirement_active() { return Err(fault().into()); }
        value.read.scratch_issuer(cx)?;
        value.selection.retirement_read(cx)?;
        if value.observation.is_some() { FormulaObservationWork::close(&mut value.observation, cx)?; return Ok(false); }
        let demand = Self::birth_demand();
        if cx.retirement_should_yield() || !cx.admit_work_step(demand)? { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            output.as_mut().expect("selected observation checked").retired = true;
            *output = None;
            Ok(RetainedCloneStep::Complete(progress(demand)))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        Ok(output.is_none())
    }
}
fn selected(selection: &SheetCellWork<'_, '_, '_>, read: &OriginalWorksheetRead, cx: &StepContext<'_>) -> Result<(usize, [usize; 3]), ValueError> {
    match selection.materialized_cell(read, cx)? {
        SheetCellView::Materialized(cell) => Ok((cell.part_index, cell.position.path)),
        SheetCellView::Missing | SheetCellView::Staged => Err(fault()),
    }
}
struct SelectionGuard<'a, 'b, 'c, 'd> { selection: &'a SheetCellWork<'b, 'c, 'd>, read: &'a OriginalWorksheetRead, part: usize, path: [usize; 3] }
impl FormulaObservationGuard for SelectionGuard<'_, '_, '_, '_> {
    fn check(&self, cx: &StepContext<'_>) -> Result<(), ValueError> {
        if selected(self.selection, self.read, cx)? != (self.part, self.path) { return Err(fault()); }
        Ok(())
    }
}
fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn progress(demand: RetirementDemand) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() } }
fn fault() -> ValueError { ValueError::invariant("selected formula observation source changed") }
