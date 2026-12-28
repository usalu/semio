#[path = "literal.rs"]
mod literal;
pub use literal::{evaluate_draft_with_resolver, evaluate_literal_draft, write_draft_answer_with_batch, write_draft_answer_with_resolver, write_literal_draft_answer, XlsxDraftCoordinate, XlsxDraftCell, XlsxLiteralDraft};
use super::{Calc, Fail, XlsxArrayFormulaRange, XlsxCalculationIndex};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::XlsxDefinedName;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxCellValue;

/// 🔍️ A draft result or the reason no value is available.
#[derive(Clone, Debug, PartialEq)]
pub enum XlsxDraftPreview { Value(XlsxCellValue), Unresolved, Unsupported, InvalidIndex }

/// 🔍️ Evaluates a draft against an indexed workbook without modifying it.
pub fn preview_draft(index: &XlsxCalculationIndex<'_>, names: &[XlsxDefinedName], arrays: &[XlsxArrayFormulaRange], sheet: &str, row: u32, col: u32, expression: &str) -> XlsxDraftPreview {
    if !arrays.is_empty() { return XlsxDraftPreview::Unsupported; }
    if !index.is_complete() || row == 0 || row > super::XLSX_MAX_ROW || col > super::XLSX_MAX_COLUMN { return XlsxDraftPreview::InvalidIndex; }
    let Some(sheet_index) = index.workbook.sheets.iter().position(|item| item.name == sheet) else { return XlsxDraftPreview::InvalidIndex };
    let draft = XlsxCellValue::Formula { expr: expression.trim_start_matches('=').into(), cached: None };
    evaluate(index, names, sheet_index, row, col, &draft)
}

fn evaluate<'a>(index: &XlsxCalculationIndex<'a>, names: &'a [XlsxDefinedName], sheet: usize, row: u32, col: u32, draft: &'a XlsxCellValue) -> XlsxDraftPreview {
    let mut cells = index.cells.clone();
    cells[sheet].insert((row, col), draft);
    let calc = Calc { workbook: index.workbook, before: None, names, unchanged_bindings: false, arrays: &[], refreshed: &[], cells, before_cells: Vec::new(), memo: Default::default(), visiting: Default::default(), visiting_names: Default::default(), origin: Default::default(), lambda_depth: Default::default(), budget: Some(super::EvaluationBudget::new(8192)), subtotal: None };
    match calc.formula_value(sheet, row, col) {
        Ok(value) => XlsxDraftPreview::Value(value.into_cached()),
        Err(Fail::Excel(error)) => XlsxDraftPreview::Value(XlsxCellValue::Error(error.into())),
        Err(Fail::Unresolved) => XlsxDraftPreview::Unresolved,
        Err(Fail::Unsupported) => XlsxDraftPreview::Unsupported,
    }
}

/// 📨️ Closed draft-query capability accepted by the workbook actor.
pub const XLSX_DRAFT_PREVIEW_CAPABILITY: &str = "xlsx.formula-preview.v1";
