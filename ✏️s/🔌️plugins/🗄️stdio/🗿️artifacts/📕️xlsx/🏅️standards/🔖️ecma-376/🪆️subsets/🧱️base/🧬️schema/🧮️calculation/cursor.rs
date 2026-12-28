use super::{array_calculation, Calc, Eval, Fail, XlsxArrayFormulaRange, XlsxCacheUpdate};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::XlsxDefinedName;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxCellValue, XlsxWorkbook};
use std::collections::BTreeMap;

type Cells<'a> = Vec<BTreeMap<(u32, u32), &'a XlsxCellValue>>;

/// 🗂️ Builds the per-sheet cell lookup of both workbooks one sheet per step so a caller can yield between sheets.
pub struct XlsxCalculationIndex<'a> {
    before: &'a XlsxWorkbook,
    pub(super) workbook: &'a XlsxWorkbook,
    pub(super) cells: Cells<'a>,
    before_cells: Cells<'a>,
    next: usize,
}

impl<'a> XlsxCalculationIndex<'a> {
    pub fn new(before: &'a XlsxWorkbook, workbook: &'a XlsxWorkbook) -> Self {
        Self { before, workbook, cells: Vec::new(), before_cells: Vec::new(), next: 0 }
    }

    fn sheets(&self) -> usize {
        self.before.sheets.len().max(self.workbook.sheets.len())
    }

    pub fn is_complete(&self) -> bool {
        self.next >= self.sheets()
    }

    pub fn advance(&mut self) {
        if self.is_complete() { return; }
        let lookup = |book: &'a XlsxWorkbook| book.sheets.get(self.next).map(|sheet| sheet.cells.iter().map(|cell| ((cell.row, cell.col), &cell.value)).collect::<BTreeMap<_, _>>());
        if let Some(cells) = lookup(self.workbook) { self.cells.push(cells); }
        if let Some(cells) = lookup(self.before) { self.before_cells.push(cells); }
        self.next += 1;
    }
}

/// 🧮️ One unit of incremental calculation work.
#[derive(Clone, Debug, PartialEq)]
pub enum XlsxCalculationStep {
    Scalar { update: Option<XlsxCacheUpdate>, incomplete: bool },
    Array { index: usize, cache: Option<Vec<XlsxCellValue>> },
    Skipped,
    Complete,
}

/// 🧮️ Walks formula cells (scalar mode) or affected array groups (array mode) one step at a time over a completed index.
pub struct XlsxCalculationCursor<'a> {
    calc: Calc<'a>,
    arrays: bool,
    sheet: usize,
    cell: usize,
}

impl<'a> XlsxCalculationCursor<'a> {
    pub fn after_edit(index: XlsxCalculationIndex<'a>, old_names: &[XlsxDefinedName], names: &'a [XlsxDefinedName], arrays: &'a [XlsxArrayFormulaRange], refreshed: &'a [usize], array_mode: bool) -> Option<Self> {
        if !index.is_complete() { return None; }
        let XlsxCalculationIndex { before, workbook, cells, before_cells, .. } = index;
        let unchanged_bindings = old_names == names && before.date_1904 == workbook.date_1904 && before.sheets.iter().map(|sheet| &sheet.name).eq(workbook.sheets.iter().map(|sheet| &sheet.name));
        let calc = Calc { workbook, before: Some(before), names, unchanged_bindings, arrays, refreshed, cells, before_cells, memo: Default::default(), visiting: Default::default(), visiting_names: Default::default(), origin: Default::default(), lambda_depth: Default::default(), budget: None, subtotal: None };
        Some(Self { calc, arrays: array_mode, sheet: 0, cell: 0 })
    }

    pub(super) fn bind_subtotal_sources(&mut self, authored: Option<(&'a super::XlsxSnapshot, &'a super::XlsxSnapshot)>) {
        self.calc.subtotal = authored.map(|(before, current)| super::SubtotalScope { before, current, old_rows: Default::default(), new_rows: Default::default() });
    }

    pub fn affected_arrays(&self) -> Vec<usize> {
        self.calc.affected_arrays()
    }

    pub fn advance(&mut self) -> XlsxCalculationStep {
        if self.arrays { self.advance_array() } else { self.advance_scalar() }
    }

    fn advance_array(&mut self) -> XlsxCalculationStep {
        let index = self.cell;
        let Some(group) = self.calc.arrays.get(index) else { return XlsxCalculationStep::Complete };
        self.cell += 1;
        let stable = self.calc.workbook.sheets.iter().position(|sheet| sheet.name == group.sheet).is_some_and(|sheet| self.calc.array_stable(sheet, group));
        if stable { return XlsxCalculationStep::Skipped; }
        XlsxCalculationStep::Array { index, cache: array_calculation::evaluate_with_calc(&self.calc, index) }
    }

    fn advance_scalar(&mut self) -> XlsxCalculationStep {
        let workbook = self.calc.workbook;
        let (sheet, cell) = loop {
            let Some(sheet) = workbook.sheets.get(self.sheet) else { return XlsxCalculationStep::Complete };
            match sheet.cells.get(self.cell) {
                Some(cell) => break (sheet, cell),
                None => { self.sheet += 1; self.cell = 0; }
            }
        };
        let sheet_index = self.sheet;
        self.cell += 1;
        let XlsxCellValue::Formula { expr, cached } = &cell.value else { return XlsxCalculationStep::Skipped };
        if self.calc.array_at(sheet_index, cell.row, cell.col).is_some() { return XlsxCalculationStep::Skipped; }
        if cached.is_some() && self.calc.cache_is_unchanged(sheet_index, cell.row, cell.col) { return XlsxCalculationStep::Skipped; }
        let update = |cached: Option<XlsxCellValue>| XlsxCacheUpdate { sheet: sheet.name.clone(), row: cell.row, col: cell.col, expr: expr.clone(), cached };
        let computed: Eval<XlsxCellValue> = self.calc.formula_value(sheet_index, cell.row, cell.col).map(|value| value.into_cached());
        match computed {
            Ok(value) => XlsxCalculationStep::Scalar { update: (!self.calc.same_cache(cached.as_deref(), &value)).then(|| update(Some(value))), incomplete: false },
            Err(Fail::Excel(error)) => {
                let value = XlsxCellValue::Error(error.into());
                XlsxCalculationStep::Scalar { update: (!self.calc.same_cache(cached.as_deref(), &value)).then(|| update(Some(value))), incomplete: false }
            }
            Err(Fail::Unresolved | Fail::Unsupported) => XlsxCalculationStep::Scalar { update: cached.is_some().then(|| update(None)), incomplete: true },
        }
    }
}
