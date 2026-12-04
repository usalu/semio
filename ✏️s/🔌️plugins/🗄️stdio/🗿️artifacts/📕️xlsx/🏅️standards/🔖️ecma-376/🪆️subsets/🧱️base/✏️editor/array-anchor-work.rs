//! 🧷 Assembles a worksheet insertion from its retained numeric preview.

use semio_framework_value::{RetirementDemand, ValueError};
use semio_plugin::retained_command::__job::{OriginalTurnFailure, StepContext};
use semio_s_artifact_stdio_xlsx_base_commands::{
    array_preview::{NumericPreview, formula_loan::ArrayAnchorFormulaLoan},
    retained_source::{
        OriginalWorksheetRead, anchor_original::OriginalAnchorStaging,
        anchor_retirement::ArrayAnchorPayloadClose,
        insertion_revision::InsertionRevisionTarget,
    },
};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{
    snapshot::XlsxSnapshot,
    vocabulary::{array_anchor::ArrayAnchorParts, array_anchor_input::ArrayAnchorInput, revision::XmlNode},
};
use std::sync::Arc;

/// 🗂 Holds the original worksheet placement and the funded XML inputs across Store turns.
#[derive(Default)]
pub struct ArrayAnchorWork {
    target: Option<InsertionRevisionTarget>,
    staging: OriginalAnchorStaging,
    row_input: Option<ArrayAnchorInput>,
    cell_input: Option<ArrayAnchorInput>,
    parts: Option<ArrayAnchorParts>,
    row: Option<XmlNode>,
    payload: ArrayAnchorPayloadClose,
}

type InsertionSlots<'a> = (
    &'a mut OriginalAnchorStaging,
    &'a mut Option<InsertionRevisionTarget>,
    &'a mut Option<ArrayAnchorParts>,
    &'a mut Option<XmlNode>,
);

impl ArrayAnchorWork {
    /// 📏 Quotes the current target, formula, XML input or staging action.
    pub fn demand(&self, numeric: &NumericPreview, read: &OriginalWorksheetRead) -> Result<RetirementDemand, ValueError> {
        let Some(target) = self.target.as_ref() else { return Ok(InsertionRevisionTarget::demand()); };
        if !self.staging.is_admitted() { return Ok(OriginalAnchorStaging::receive_demand()); }
        if self.staging.has_started() || self.parts.is_some() {
            return Ok(self.staging.demand()?.unwrap_or_default());
        }
        if !numeric.has_anchor_formula() { return Ok(NumericPreview::anchor_formula_demand()); }
        if !numeric.has_anchor_assembly() { return Ok(NumericPreview::anchor_assembly_demand()); }
        let row = target.creates_row() && self.row.is_none();
        let input = if row { &self.row_input } else { &self.cell_input };
        Ok(match input {
            Some(input) if input.is_ready() && row => ArrayAnchorFormulaLoan::take_row_demand(),
            Some(input) if input.is_ready() => ArrayAnchorFormulaLoan::take_demand(),
            Some(input) => numeric.anchor_input_demand(read, input)?,
            None => ArrayAnchorFormulaLoan::input_demand(),
        })
    }

    /// 📉 Quotes the next XML unwind or original formula return.
    pub fn close_demand(&self, numeric: &NumericPreview, copy: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(demand) = self.staging.close_demand()? { return Ok(demand); }
        if let Some(demand) = [&self.cell_input, &self.row_input].into_iter().flatten()
            .map(ArrayAnchorFormulaLoan::close_input_demand).find(|demand| demand.copy_bytes != 0)
        {
            return Ok(demand);
        }
        if numeric.has_anchor_formula() { return Ok(NumericPreview::anchor_formula_demand()); }
        if self.parts.as_ref().is_some_and(|parts| !parts.expression.is_empty()) {
            return Ok(ArrayAnchorPayloadClose::formula_demand());
        }
        if self.payload.has_formula_handback() { return Ok(self.payload.return_formula_demand()); }
        Ok(self.payload.demand(&self.parts, &self.row, copy)?.unwrap_or_default())
    }

    /// ⏭ Pays for a single forward action and reports when the original XML node is staged.
    pub fn advance(
        &mut self,
        numeric: &mut NumericPreview,
        read: &OriginalWorksheetRead,
        generation: u64,
        revision: [u8; 32],
        owner: &Arc<XlsxSnapshot>,
        cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        let Some(target) = self.target.as_ref() else {
            numeric.receive_insertion_target(read, generation, revision, owner, &mut self.target, cx)?;
            return Ok(false);
        };
        if !self.staging.is_admitted() {
            self.staging.receive(target, read, cx)?;
            return Ok(false);
        }
        if self.staging.has_started() || self.parts.is_some() {
            return self.staging.advance(read, &mut self.parts, &mut self.row, cx);
        }
        if !numeric.has_anchor_formula() {
            numeric.take_anchor_formula(read, generation, revision, owner, cx)?;
            return Ok(false);
        }
        if !numeric.has_anchor_assembly() {
            numeric.prepare_anchor_assembly(read, generation, revision, owner, cx)?;
            return Ok(false);
        }
        let mut loan = numeric.anchor_assembly(read, generation, revision, owner, cx)?;
        if target.creates_row() && self.row.is_none() {
            match &mut self.row_input {
                Some(input) if input.is_ready() => loan.take_row(input, &mut self.row, cx)?,
                Some(input) => loan.advance_input(input, cx)?,
                None => loan.begin_row_input(&mut self.row_input, cx)?,
            };
        } else {
            match &mut self.cell_input {
                Some(input) if input.is_ready() => loan.take_parts(input, &mut self.parts, cx)?,
                Some(input) => loan.advance_input(input, cx)?,
                None => loan.begin_input(&mut self.cell_input, cx)?,
            };
        }
        Ok(false)
    }

    /// ♻️ Returns the original formula before releasing the XML owners, one action per turn.
    pub fn close(
        &mut self,
        numeric: &mut NumericPreview,
        read: &OriginalWorksheetRead,
        cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !cx.original_retirement_active() || !read.matches_turn(cx) {
            return Err(ValueError::invariant("array anchor close requires its original retirement turn").into());
        }
        if self.staging.close_demand()?.is_some() {
            self.staging.close(read, &mut self.parts, &mut self.row, cx)?;
            return Ok(false);
        }
        if let Some(input) = [&mut self.cell_input, &mut self.row_input].into_iter()
            .filter_map(Option::as_mut)
            .find(|input| input.close_demand().copy_bytes != 0)
        {
            numeric.anchor_assembly_for_close(read, cx)?.close_input(input, cx)?;
            return Ok(false);
        }
        if numeric.has_anchor_formula() {
            numeric.restore_anchor_formula(read, cx)?;
            return Ok(false);
        }
        let Some(target) = self.target.as_ref() else { return Ok(true); };
        if let Some(parts) = self.parts.as_mut().filter(|parts| !parts.expression.is_empty()) {
            self.payload.take_formula(target, read, parts, cx)?;
            return Ok(false);
        }
        if self.payload.has_formula_handback() {
            numeric.restore_anchor_payload(read, target, &mut self.payload, cx)?;
            return Ok(false);
        }
        if self.payload.demand(&self.parts, &self.row, cx.retained_grant().maximum_copy_bytes)?.is_some() {
            self.payload.close(target, read, &mut self.parts, &mut self.row, cx)?;
            return Ok(false);
        }
        Ok(true)
    }

    /// 🧱 Reports a target admitted for the original anchor.
    pub fn has_target(&self) -> bool { self.target.is_some() }

    /// 📍 Reports that the original XML node can enter revision proof.
    pub fn is_staged(&self) -> bool { self.staging.staged_node().is_some() }

    /// ✅ Reports whether the anchor's XML and temporary builders have returned.
    pub fn is_retired(&self) -> bool {
        !self.staging.is_admitted() && self.parts.is_none() && self.row.is_none()
            && self.payload.is_empty()
            && [&self.cell_input, &self.row_input].into_iter().flatten().all(|input| input.close_demand().copy_bytes == 0)
    }

    /// 📤 Borrows the resident insertion and payload slots after the XML node is staged.
    pub fn insertion_slots(&mut self) -> InsertionSlots<'_> {
        (&mut self.staging, &mut self.target, &mut self.parts, &mut self.row)
    }
}
