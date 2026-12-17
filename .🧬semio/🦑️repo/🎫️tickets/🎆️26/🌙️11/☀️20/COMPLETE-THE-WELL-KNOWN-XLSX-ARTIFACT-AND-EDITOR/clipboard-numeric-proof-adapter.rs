//! 🎯️ Source-preserving adapter from a real SetNumericCells mutation to retained numeric proofs.
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::{cell_address::XlsxWorksheetAddress, set_numeric_cells::SetNumericCells, XlsxMutation};
use semio_s_artifact_stdio_xlsx_base_numeric_batch::lexeme::NumericLexemeSource;
use semio_s_artifact_stdio_xlsx_base_numeric_semantic::{coordinate::{NumericCoordinateSource, NumericWorksheetSources, batch::{OriginalBatchCoordinateSelection, OriginalBatchCoordinateMatch}}, worksheet_address::OriginalWorksheetMatch, numeric_value::{OriginalNumericValue, OriginalNumericValueCursor}, sparse_text::{OriginalSparseTextLeaf, OriginalSparseTextPatch, SparseTextSites}, array_coverage::OriginalArrayExclusionProof, patch_coverage::{OriginalNumericPatchCoverage, OriginalNumericPatchReceipt, NumericPatchDecision}};
use std::mem::size_of;

/// 🧳️ Holds the exact native command under the Source lease used by semantic proofs.
#[derive(semio_framework_value::RetireOwned)]
pub struct NumericBatch { command: XlsxMutation }
impl NumericBatch {
 fn numeric(&self) -> &SetNumericCells { match &self.command { XlsxMutation::SetNumericCells(batch) => batch, _ => unreachable!("numeric batch variant is fixed at admission") } }
 /// 📏️ Quotes the original mutation and recipient owner headers only.
 pub fn admission_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<Option<XlsxMutation>>() + size_of::<XlsxMutation>() + size_of::<Option<Self>>(), depth: 1, ..Default::default() } }
 /// 📥️ Moves the original native command without copying its worksheet, strings or members.
 pub fn admit(input: &mut Option<XlsxMutation>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>, ValueError> {
  let before = effect.performed_work(); let result = (|| {
   if output.is_some() { return Err(ValueError::invariant("numeric proof source recipient occupied")); }
   let d = Self::admission_demand(); let g = effect.grant();
   if g.maximum_items == 0 || g.maximum_copy_bytes < d.copy_bytes || g.maximum_depth < d.depth || effect.remaining_work_units()? < 2 { return Ok(None); }
   if !effect.performed(2)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "numeric proof source admission exceeded Work")); }
   let Some(XlsxMutation::SetNumericCells(batch)) = input.as_ref() else { return Err(ValueError::invariant("numeric proof source is not SetNumericCells")); };
   if !(1..=4096).contains(&batch.cells.len()) { return Err(ValueError::invariant("numeric proof source count is invalid")); }
   *output = Some(Self { command: input.take().expect("checked original mutation") });
   Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, ..Default::default() }))
  })(); RetainedWorkOutcome { result, work: effect.performed_work() - before }
 }
 /// 🔍️ Borrows the exact native command for a separately funded output handoff.
 pub fn command(&self) -> &XlsxMutation { &self.command }
}

/// 🪪️ Both returned references are direct constant-work projections of the immutable original.
unsafe impl NumericCoordinateSource for NumericBatch {
 fn worksheet_address(&self) -> &XlsxWorksheetAddress { &self.numeric().worksheet }
 fn coordinate_count(&self) -> usize { self.numeric().cells.len() }
 fn numeric_coordinate(&self, index: usize) -> Option<(u32, u32)> { self.numeric().cells.get(index).map(|cell| (cell.row, cell.column)) }
}
/// 🔤️ The lexeme borrows the same original command member without reconstructing text.
unsafe impl NumericLexemeSource for NumericBatch { fn numeric_lexeme(&self, index: usize) -> Option<&str> { self.numeric().cells.get(index).map(|cell| cell.lexeme.as_str()) } }

/// 📍️ Starts the existing original-coordinate scan for the bound native batch.
pub fn begin_coordinates(sources: &NumericWorksheetSources<'_, NumericBatch>, worksheet: &OriginalWorksheetMatch, output: &mut Option<OriginalBatchCoordinateSelection>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>, ValueError> { OriginalBatchCoordinateSelection::receive(sources, worksheet, output, effect) }
/// 🔎️ Starts the real finite numeric cell proof at a matched physical member.
pub fn begin_value<'a>(sources: &NumericWorksheetSources<'a, NumericBatch>, matched: &OriginalBatchCoordinateMatch, output: &mut Option<OriginalNumericValueCursor<'a>>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>, ValueError> { OriginalNumericValueCursor::receive(sources, matched, output, effect) }
/// 🧩️ Binds the exact authored sparse XML patch to the native batch and original worksheet.
pub fn begin_coverage(sources: &NumericWorksheetSources<'_, NumericBatch>, patch: &SparseTextSites<'_>, output: &mut Option<OriginalNumericPatchCoverage>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>, ValueError> { OriginalNumericPatchCoverage::receive(sources, patch, output, effect) }
/// 📍️ Checks one original numeric member and its matching authored patch leaf.
pub fn observe_coverage<'a>(owner: &mut OriginalNumericPatchCoverage, sources: &NumericWorksheetSources<'a, NumericBatch>, patch: &SparseTextSites<'a>, cell: &OriginalNumericValue<'a>, leaf: Option<&OriginalSparseTextLeaf<'a>>, output: &mut Option<NumericPatchDecision>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>, ValueError> { owner.observe(sources, patch, cell, leaf, output, effect) }
/// 🛡️ Issues the actual native coverage receipt only after source, leaf and array proofs complete.
pub fn finish_coverage(owner: &OriginalNumericPatchCoverage, sources: &NumericWorksheetSources<'_, NumericBatch>, patch: &SparseTextSites<'_>, coordinates: &OriginalBatchCoordinateSelection, scanned: &OriginalSparseTextPatch, exclusion: &OriginalArrayExclusionProof, output: &mut Option<OriginalNumericPatchReceipt>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>, ValueError> { owner.finish(sources, patch, coordinates, scanned, exclusion, output, effect) }

#[cfg(test)]
#[path = "clipboard-numeric-proof-law.rs"]
mod tests;
