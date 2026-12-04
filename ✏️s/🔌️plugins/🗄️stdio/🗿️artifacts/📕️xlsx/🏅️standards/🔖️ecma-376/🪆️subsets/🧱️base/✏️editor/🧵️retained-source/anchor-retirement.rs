//! ♻️ Returns the original formula before retiring temporary anchor XML fields.
use super::{OriginalWorksheetRead,insertion_revision::InsertionRevisionTarget};
use semio_framework_value::{ErasedSnapshotRetirement,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,RetirementDemand,ValueError};
use semio_os_kernel::os_store::snapshot_read::{artifact_retirement_admit_owned,artifact_retirement_box_close_step,artifact_retirement_box_demands,artifact_retirement_owned_birth_demands};
use semio_plugin::retained_command::__job::{close_original_source_effect_step,receive_original_retained_work,InteractiveJobCloseStep,OriginalTurnFailure,StepContext};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{
    array_anchor::ArrayAnchorParts,revision::XmlNode,
};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::recalculation::ArrayCreationPreview;
use std::mem::{size_of,take};

type FormulaStorage = (usize,usize,usize);

/// 🫴 Retains the exact expression and retires the remaining Store-owned fields separately.
#[derive(Default)]
pub struct ArrayAnchorPayloadClose {
    formula: Option<String>,
    origin: Option<FormulaStorage>,
    child: Option<Box<dyn ErasedSnapshotRetirement>>,
}

impl Drop for ArrayAnchorPayloadClose {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.is_empty(), "anchor payload requires paid formula handback and retirement");
    }
}

impl ArrayAnchorPayloadClose {
    /// ✅ Reports that the original formula and detached XML owners have returned.
    pub fn is_empty(&self) -> bool { self.formula.is_none() && self.origin.is_none() && self.child.is_none() }

    /// 🫴 Reports a return whose original formula or receipt is still outstanding.
    pub fn has_formula_handback(&self) -> bool { self.origin.is_some() }

    /// 📏 Quotes moving the original formula from the unwound XML fields to its handback slot.
    pub fn formula_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<String>() + size_of::<Option<String>>() + size_of::<Option<FormulaStorage>>(), depth: 1, ..Default::default() }
    }

    /// 📤 Transfers the original expression under the retirement issuer, without reallocating it.
    pub fn take_formula(&mut self, target: &InsertionRevisionTarget, read: &OriginalWorksheetRead, parts: &mut ArrayAnchorParts, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        Self::authenticate(target, read, cx)?;
        if self.origin.is_some() || self.child.is_some() || parts.expression.is_empty() {
            return Err(ValueError::invariant("anchor formula handback requires the original unwound XML").into());
        }
        let demand = Self::formula_demand();
        if cx.retirement_should_yield() || !cx.admit_work_step(demand)? { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            let expression = take(&mut parts.expression);
            self.origin = Some((expression.as_ptr() as usize, expression.len(), expression.capacity()));
            self.formula = Some(expression);
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress {
                copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default()
            }))
        })? else { return Ok(false); };
        receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
        Ok(self.formula.is_some())
    }

    /// 📏 Quotes returning the exact formula or settling its outstanding receipt.
    pub fn return_formula_demand(&self) -> RetirementDemand {
        RetirementDemand {
            copy_bytes: size_of::<Option<FormulaStorage>>() + if self.formula.is_some() { size_of::<Option<FormulaStorage>>() + 2 * size_of::<Option<String>>() } else { 0 },
            depth: 1, ..Default::default()
        }
    }

    /// 🔄 Restores the same formula allocation and settles its handback before releasing XML.
    pub fn return_formula(&mut self, target: &InsertionRevisionTarget, read: &OriginalWorksheetRead, preview: &mut ArrayCreationPreview, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        Self::authenticate(target, read, cx)?;
        let origin = self.origin.ok_or_else(|| ValueError::invariant("anchor payload has no original formula handback"))?;
        if !preview.matches_snapshot_ref(read.snapshot()) ||
            !self.formula.as_ref().map_or_else(|| preview.holds_anchor_formula_storage(origin), |formula| preview.matches_transferred_anchor_formula(formula)) {
            return Err(ValueError::invariant("anchor payload handback changed the original preview").into());
        }
        let demand = self.return_formula_demand();
        if cx.retirement_should_yield() || !cx.admit_work_step(demand)? { return Ok(false); }
        let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| -> Result<RetainedCloneStep, ValueError> {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            if self.formula.is_some() { preview.restore_anchor_formula(&mut self.formula).map_err(ValueError::invariant)?; }
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress {
                copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default()
            }))
        })? else { return Ok(false); };
        let complete = matches!(receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?, RetainedCloneStep::Complete(_));
        if complete { self.origin = None; }
        Ok(complete)
    }

    /// 📉 Quotes retirement of one residual XML owner after the original expression returns.
    pub fn demand(&self, parts: &Option<ArrayAnchorParts>, row: &Option<XmlNode>, copy: usize) -> Result<Option<RetirementDemand>, ValueError> {
        if self.origin.is_some() || parts.as_ref().is_some_and(|parts| parts.expression.capacity() != 0) {
            return Err(ValueError::invariant("return the original formula before retiring its temporary XML"));
        }
        if let Some(child) = self.child.as_ref() { return artifact_retirement_box_demands(child, copy).map(Some); }
        if parts.is_some() { return artifact_retirement_owned_birth_demands(parts).map(Some); }
        if row.is_some() { return artifact_retirement_owned_birth_demands(row).map(Some); }
        Ok(None)
    }

    /// 🧹 Releases at most one retirement child action under the original Store issuer.
    pub fn close(&mut self, target: &InsertionRevisionTarget, read: &OriginalWorksheetRead, parts: &mut Option<ArrayAnchorParts>, row: &mut Option<XmlNode>, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        Self::authenticate(target, read, cx)?;
        let copy = cx.retained_grant().maximum_copy_bytes;
        let Some(demand) = self.demand(parts, row, copy)? else { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }); };
        close_original_source_effect_step(cx, demand, |effect| {
            if self.child.is_some() { return artifact_retirement_box_close_step(&mut self.child, copy, effect); }
            let turn = if parts.is_some() { artifact_retirement_admit_owned(parts, &mut self.child, effect) }
                else { artifact_retirement_admit_owned(row, &mut self.child, effect) };
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result: turn.result.map_err(Into::into), work: turn.work })
        })
    }

    fn authenticate(target: &InsertionRevisionTarget, read: &OriginalWorksheetRead, cx: &StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !cx.original_retirement_active() || !target.assembly_issuer(read, cx) {
            return Err(ValueError::invariant("anchor payload requires its original retirement issuer").into());
        }
        Ok(())
    }
}
