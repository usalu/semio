//! 🔐 Original-bound formula-absence certificates for held materialized cells.
use super::{formula_cell::{FormulaCellKind, FormulaCellWork}, sheet_cells::{SheetCellView, SheetCellWork}, OriginalWorksheetRead, OriginalTurnFailure, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, StepContext, ValueError, receive_original_retained_work, size_of};
use semio_plugin::retained_command::__job::OriginalSourceBinding;

/// 🧷 Holds the completed original scan and its selected cell until paid retirement.
pub struct NoFormulaCertificate<'a, 'b, 'c, 'd, 'e> {
    formula: &'a FormulaCellWork<'b, 'c, 'd, 'e>,
    read: &'a OriginalWorksheetRead,
    binding: OriginalSourceBinding,
    part: usize,
    path: [usize; 3],
    settled: bool,
    retired: bool,
}
impl Drop for NoFormulaCertificate<'_, '_, '_, '_, '_> {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.retired, "formula absence certificate requires original retirement"); }
}
impl<'a, 'b, 'c, 'd, 'e> NoFormulaCertificate<'a, 'b, 'c, 'd, 'e> {
    /// 📏 Quotes custody of the held scan and its original read.
    pub fn demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<Option<Self>>() + size_of::<bool>(), depth: 1, ..Default::default() } }
    /// 🎟️ Certifies only a completed scalar scan of the same held materialized cell.
    pub fn receive(formula: &'a FormulaCellWork<'b, 'c, 'd, 'e>, read: &'a OriginalWorksheetRead, output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if output.is_some() { return Err(fault().into()); }
        let (part, path) = absence(formula, read, cx)?;
        let binding = OriginalSourceBinding::borrow(cx);
        let demand = Self::demand();
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |cx, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let mark = progress(demand);
            if absence(formula, read, cx).map_err(|error| error.with_retained_progress(mark))? != (part, path) { return Err(fault().with_retained_progress(mark)); }
            *output = Some(Self { formula, read, binding, part, path, settled: false, retired: false });
            Ok(RetainedCloneStep::Complete(mark))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        if let Some(value) = output.as_mut() { value.settled = true; }
        Ok(output.is_some())
    }
    /// ✅ Authenticates the same held frontier, read, path and still-complete scan.
    pub fn matches_cell(&self, cell: &SheetCellWork<'_, '_, '_>, read: &OriginalWorksheetRead, cx: &StepContext<'_>) -> Result<bool, ValueError> {
        if !self.settled || !self.binding.matches(cx) || !std::ptr::eq(self.read, read)
            || std::ptr::from_ref(self.formula.cell).cast::<()>() != std::ptr::from_ref(cell).cast::<()>() { return Ok(false); }
        Ok(absence(self.formula, read, cx)? == (self.part, self.path))
    }
    /// ♻️ Returns the borrowed certificate frame on its original retirement issuer.
    pub fn close(output: &mut Option<Self>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        let Some(value) = output.as_ref() else { return Ok(true); };
        if !cx.original_retirement_active() || !value.binding.matches(cx) { return Err(fault().into()); }
        value.read.scratch_issuer(cx)?;
        value.formula.cell.retirement_read(cx)?;
        let demand = Self::demand();
        if cx.retirement_should_yield() || !cx.admit_work_step(demand)? { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            output.as_mut().expect("certificate checked").retired = true;
            *output = None;
            Ok(RetainedCloneStep::Complete(progress(demand)))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        Ok(output.is_none())
    }
}
fn absence(formula: &FormulaCellWork<'_, '_, '_, '_>, read: &OriginalWorksheetRead, cx: &StepContext<'_>) -> Result<(usize, [usize; 3]), ValueError> {
    if formula.kind(cx)? != Some(FormulaCellKind::Scalar) { return Err(fault()); }
    match formula.cell.materialized_cell(read, cx)? {
        SheetCellView::Materialized(cell) => Ok((cell.part_index, cell.position.path)),
        SheetCellView::Missing | SheetCellView::Staged => Err(fault()),
    }
}
fn progress(demand: RetirementDemand) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() } }
fn fault() -> ValueError { ValueError::invariant("formula absence original cell changed") }
