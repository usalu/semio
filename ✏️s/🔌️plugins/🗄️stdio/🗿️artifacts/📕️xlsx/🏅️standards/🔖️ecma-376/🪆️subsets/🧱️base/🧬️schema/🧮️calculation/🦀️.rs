//! 🧮️ Spreadsheet formula calculation over the projected workbook. The evaluator implements a subset of Excel's formula language.

use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxCellValue, XlsxSnapshot, XlsxWorkbook};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::{project_subtotal_rows, SubtotalRowVisibility, SubtotalRows, XlsxDefinedName};
use semio_s_artifact_stdio_xlsx_base_vocabulary::{XLSX_MAX_COLUMN, XLSX_MAX_ROW};
use semio_s_artifact_stdio_xlsx_base_vocabulary::formula::{ArrayLiteral, Cell, Expr, ERROR_LITERALS, parse_formula, stable_defined_expression};
use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap, HashSet};

#[path = "📋️array-calculation/🦀️.rs"]
mod array_calculation;
#[path = "🔎️lookup/🦀️.rs"]
mod lookup;
#[path = "📍️reference/🦀️.rs"]
mod reference;
#[path = "🕰️date-time/🦀️.rs"]
mod date_time;
#[path = "🔍️information/🦀️.rs"]
mod extra_information;
#[path = "🔎️criteria/🦀️.rs"]
mod criteria;
#[path = "🗃️database/🦀️.rs"]
mod database;
mod cursor;
#[path = "🔍️draft-preview/🦀️.rs"]
mod draft_preview;
pub use draft_preview::{evaluate_draft_with_resolver, evaluate_literal_draft, write_draft_answer_with_batch, write_draft_answer_with_resolver, write_literal_draft_answer, preview_draft, XlsxDraftPreview, XlsxLiteralDraft, XlsxDraftCoordinate, XlsxDraftCell, XLSX_DRAFT_PREVIEW_CAPABILITY};
#[path = "🎛️functions/🦀️.rs"]
mod functions;
pub use functions::worksheet_function_names;
#[path = "🔢️numeric/🦀️.rs"]
mod numeric;
#[path = "🔤️text/🦀️.rs"]
mod text;
#[path = "text-format.rs"]
mod text_format;
#[path = "char-code.rs"]
mod char_code;
#[path = "value-to-text.rs"]
mod value_to_text;
#[path = "📈️statistics/🦀️.rs"]
mod statistics;
#[path = "📊️distributions/🦀️.rs"]
mod distributions;
#[path = "💰️financial/🦀️.rs"]
mod financial;
#[path = "📐️paired-statistics/🦀️.rs"]
mod paired_statistics;
#[path = "📈️statistics/variance-tests.rs"]
mod variance_tests;
#[path = "📈️statistics/ets.rs"]
mod ets;
#[path = "📐️matrix/🦀️.rs"]
mod matrix;
#[path = "🧲️complex/🦀️.rs"]
mod complex;
#[path = "⚙️engineering/🦀️.rs"]
mod engineering;
#[path = "🧷️bindings/🦀️.rs"]
mod bindings;
pub use cursor::{XlsxCalculationCursor, XlsxCalculationIndex, XlsxCalculationStep};
pub use array_calculation::{affected_array_formula_evaluations, evaluate_array_formula_after_edit, is_shaped_worksheet_function, plan_existing_spill, plan_spill, XlsxSpillPlan, MAX_ARRAY_FORMULA_CELLS};

//#region 🔖️Result
/// 🧮️ One formula cell whose freshly computed cache differs from the stored one.
#[derive(Clone, Debug, PartialEq)]
pub struct XlsxRecalculatedCell {
    pub sheet: String,
    pub row: u32,
    pub col: u32,
    pub expr: String,
    pub cached: XlsxCellValue,
}

/// 🧮️ A recalculated formula cache, or a cache that must be cleared until Excel can calculate it.
#[derive(Clone, Debug, PartialEq)]
pub struct XlsxCacheUpdate {
    pub sheet: String,
    pub row: u32,
    pub col: u32,
    pub expr: String,
    pub cached: Option<XlsxCellValue>,
}

/// 🧮️ Recalculates supported formulas and invalidates unsupported results whose dependencies may have changed.
pub fn recalculate_after_edit(before: &XlsxWorkbook, workbook: &XlsxWorkbook, old_names: &[XlsxDefinedName], names: &[XlsxDefinedName]) -> (Vec<XlsxCacheUpdate>, bool) {
    let (updates, _, incomplete) = recalculate_after_edit_with_arrays(before, workbook, old_names, names, &[]);
    (updates, incomplete)
}

/// 📐️ A projected array rectangle and whether its original owner still matches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct XlsxArrayFormulaRange {
    pub sheet: String,
    pub first_row: u32,
    pub first_col: u32,
    pub last_row: u32,
    pub last_col: u32,
    pub unchanged: bool,
    pub dynamic: bool,
}

/// 🧮️ Calculates scalar formulas and identifies array groups requiring atomic invalidation.
pub fn recalculate_after_edit_with_arrays(before: &XlsxWorkbook, workbook: &XlsxWorkbook, old_names: &[XlsxDefinedName], names: &[XlsxDefinedName], arrays: &[XlsxArrayFormulaRange]) -> (Vec<XlsxCacheUpdate>, Vec<usize>, bool) {
    let (updates, affected, incomplete) = recalculate_after_edit_with_refreshed_arrays(before, workbook, old_names, names, arrays, &[], None);
    let incomplete = incomplete || !affected.is_empty();
    (updates, affected, incomplete)
}

/// 🎯️ Finds the array groups that require new caches without evaluating unrelated scalar formulas.
pub fn affected_array_formulas(before: &XlsxWorkbook, workbook: &XlsxWorkbook, old_names: &[XlsxDefinedName], names: &[XlsxDefinedName], arrays: &[XlsxArrayFormulaRange]) -> Vec<usize> {
    if arrays.is_empty() { return Vec::new(); }
    Calc::after_edit(before, workbook, old_names, names, arrays, &[]).affected_arrays()
}

/// 🔄️ Recalculates scalar dependents against fully refreshed groups and reports remaining stale groups separately.
pub fn recalculate_after_edit_with_refreshed_arrays(before: &XlsxWorkbook, workbook: &XlsxWorkbook, old_names: &[XlsxDefinedName], names: &[XlsxDefinedName], arrays: &[XlsxArrayFormulaRange], refreshed: &[usize], authored: Option<(&XlsxSnapshot, &XlsxSnapshot)>) -> (Vec<XlsxCacheUpdate>, Vec<usize>, bool) {
    let mut index = XlsxCalculationIndex::new(before, workbook);
    while !index.is_complete() { index.advance(); }
    let mut cursor = XlsxCalculationCursor::after_edit(index, old_names, names, arrays, refreshed, false).expect("completed calculation index");
    cursor.bind_subtotal_sources(authored);
    let affected = cursor.affected_arrays();
    let mut changed = Vec::new();
    let mut incomplete = false;
    loop {
        match cursor.advance() {
            XlsxCalculationStep::Scalar { update, incomplete: missing } => { changed.extend(update); incomplete |= missing; }
            XlsxCalculationStep::Skipped => {},
            XlsxCalculationStep::Complete => break,
            XlsxCalculationStep::Array { .. } => unreachable!("scalar calculation cursor"),
        }
    }
    (changed, affected, incomplete)
}

/// 🧮️ Computes supported formulas without name metadata and returns changed caches in sheet then storage order; unsupported or unresolved formulas are omitted.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn recalculate_workbook(workbook: &XlsxWorkbook) -> Vec<XlsxRecalculatedCell> {
    let calc = Calc::new(workbook);
    let mut changed = Vec::new();
    for (sheet_index, sheet) in workbook.sheets.iter().enumerate() {
        for cell in &sheet.cells {
            let XlsxCellValue::Formula { expr, cached } = &cell.value else { continue };
            let computed = match calc.formula_value(sheet_index, cell.row, cell.col) {
                Ok(value) => value.into_cached(),
                Err(Fail::Excel(error)) => XlsxCellValue::Error(error.into()),
                Err(Fail::Unresolved | Fail::Unsupported) => continue,
            };
            if !calc.same_cache(cached.as_deref(), &computed) {
                changed.push(XlsxRecalculatedCell { sheet: sheet.name.clone(), row: cell.row, col: cell.col, expr: expr.clone(), cached: computed });
            }
        }
    }
    changed
}
//#endregion 🔖️Result

//#region 🔖️Values
#[derive(Clone, Debug, PartialEq)]
enum Val {
    Num(f64),
    Text(String),
    Bool(bool),
    Empty,
}

#[derive(Clone, Debug, PartialEq)]
enum Fail {
    Excel(&'static str),
    Unresolved,
    Unsupported,
}

type Eval<T> = Result<T, Fail>;

fn literal_value(value: &ArrayLiteral) -> Eval<Val> {
    match value {
        ArrayLiteral::Number(number) => Ok(Val::Num(*number)),
        ArrayLiteral::Text(text) => Ok(Val::Text(text.clone())),
        ArrayLiteral::Boolean(flag) => Ok(Val::Bool(*flag)),
        ArrayLiteral::Error(error) => Err(Fail::Excel(*error)),
    }
}

const DIV0: Fail = Fail::Excel("#DIV/0!");
const VALUE: Fail = Fail::Excel("#VALUE!");
const NAME: Fail = Fail::Excel("#NAME?");
const REF: Fail = Fail::Excel("#REF!");
const NUM: Fail = Fail::Excel("#NUM!");
const NA: Fail = Fail::Excel("#N/A");

fn information_result(name: &str, value: Eval<Val>) -> Eval<Val> {
    let result = match value {
        Ok(value) => match name {
            "ISBLANK" | "ISERROR" | "ISERR" | "ISNA" => false,
            "ISNUMBER" => matches!(value, Val::Num(_)),
            "ISTEXT" => matches!(value, Val::Text(_)),
            "ISNONTEXT" => !matches!(value, Val::Text(_)),
            "ISLOGICAL" => matches!(value, Val::Bool(_)),
            _ => return Err(Fail::Unsupported),
        },
        Err(Fail::Excel(error)) => match name {
            "ISERROR" | "ISNONTEXT" => true,
            "ISERR" => error != "#N/A",
            "ISNA" => error == "#N/A",
            _ => false,
        },
        Err(error) => return Err(error),
    };
    Ok(Val::Bool(result))
}

impl Val {
    fn into_cached(self) -> XlsxCellValue {
        match self {
            Val::Num(number) => XlsxCellValue::Number(if number == 0.0 { 0.0 } else { number }),
            Val::Text(text) => XlsxCellValue::InlineString(text),
            Val::Bool(flag) => XlsxCellValue::Boolean(flag),
            Val::Empty => XlsxCellValue::Number(0.0),
        }
    }

    fn number(&self) -> Eval<f64> {
        match self {
            Val::Num(number) => Ok(*number),
            Val::Bool(flag) => Ok(f64::from(u8::from(*flag))),
            Val::Empty => Ok(0.0),
            Val::Text(text) => parse_number(text).ok_or(VALUE),
        }
    }

    fn text(&self) -> String {
        match self {
            Val::Num(number) => format_number(*number),
            Val::Text(text) => text.clone(),
            Val::Bool(flag) => if *flag { "TRUE" } else { "FALSE" }.into(),
            Val::Empty => String::new(),
        }
    }

    fn boolean(&self) -> Eval<bool> {
        match self {
            Val::Num(number) => Ok(*number != 0.0),
            Val::Bool(flag) => Ok(*flag),
            Val::Empty => Ok(false),
            Val::Text(text) if text.eq_ignore_ascii_case("true") => Ok(true),
            Val::Text(text) if text.eq_ignore_ascii_case("false") => Ok(false),
            Val::Text(_) => Err(VALUE),
        }
    }
}

fn parse_number(text: &str) -> Option<f64> {
    let trimmed = text.trim();
    let first = trimmed.chars().next()?;
    if !(first.is_ascii_digit() || matches!(first, '-' | '+' | '.')) {
        return None;
    }
    trimmed.parse::<f64>().ok().filter(|number| number.is_finite())
}

fn format_number(number: f64) -> String {
    format!("{number}")
}

fn finite(number: f64) -> Eval<Val> {
    if number.is_finite() { Ok(Val::Num(number)) } else { Err(NUM) }
}
//#endregion 🔖️Values



//#region 🔖️Evaluation
struct Area {
    first_sheet: usize,
    last_sheet: usize,
    rows: (u32, u32),
    cols: (u32, u32),
}

enum Operand {
    Value(Val),
    Area(Area),
}

fn matching_name(name: &str) -> impl FnMut(&str) -> bool + '_ {
    let ascii = name.is_ascii();
    let mut folded = None;
    move |candidate: &str| candidate.eq_ignore_ascii_case(name) || ((!ascii || !candidate.is_ascii())
        && candidate.to_lowercase() == *folded.get_or_insert_with(|| name.to_lowercase()))
}

struct EvaluationBudget(std::cell::Cell<usize>);

impl EvaluationBudget {
    fn new(units: usize) -> Self {
        Self(std::cell::Cell::new(units))
    }

    fn debit(&self, units: usize) -> Eval<()> {
        let remaining = self.0.get().checked_sub(units).ok_or(Fail::Unsupported)?;
        self.0.set(remaining);
        Ok(())
    }
}

struct SubtotalScope<'a> {
    before: &'a XlsxSnapshot,
    current: &'a XlsxSnapshot,
    old_rows: RefCell<HashMap<usize, Option<SubtotalRows<'a>>>>,
    new_rows: RefCell<HashMap<usize, Option<SubtotalRows<'a>>>>,
}

impl SubtotalScope<'_> {
    fn visibility(&self, sheet: usize, row: u32) -> Eval<SubtotalRowVisibility> {
        let mut sheets = self.new_rows.borrow_mut();
        sheets.entry(sheet).or_insert_with(|| project_subtotal_rows(self.current, sheet).ok())
            .as_ref().map(|rows| rows.visibility(row)).ok_or(Fail::Unsupported)
    }

    fn unchanged(&self, sheet: usize) -> bool {
        let mut old = self.old_rows.borrow_mut();
        let mut new = self.new_rows.borrow_mut();
        match (
            old.entry(sheet).or_insert_with(|| project_subtotal_rows(self.before, sheet).ok()),
            new.entry(sheet).or_insert_with(|| project_subtotal_rows(self.current, sheet).ok()),
        ) {
            (Some(old), Some(new)) => new.same_visibility(old),
            _ => false,
        }
    }
}

struct Calc<'a> {
    workbook: &'a XlsxWorkbook,
    before: Option<&'a XlsxWorkbook>,
    names: &'a [XlsxDefinedName],
    unchanged_bindings: bool,
    arrays: &'a [XlsxArrayFormulaRange],
    refreshed: &'a [usize],
    cells: Vec<BTreeMap<(u32, u32), &'a XlsxCellValue>>,
    before_cells: Vec<BTreeMap<(u32, u32), &'a XlsxCellValue>>,
    memo: RefCell<HashMap<(usize, u32, u32), Eval<Val>>>,
    visiting: RefCell<HashSet<(usize, u32, u32)>>,
    visiting_names: RefCell<HashSet<(usize, String)>>,
    origin: RefCell<Vec<(u32, u32)>>,
    lambda_depth: RefCell<usize>,
    budget: Option<EvaluationBudget>,
    subtotal: Option<SubtotalScope<'a>>,
}

impl<'a> Calc<'a> {
    fn new(workbook: &'a XlsxWorkbook) -> Self {
        Self::with_context(workbook, None, &[], false, &[], &[])
    }

    fn after_edit(before: &'a XlsxWorkbook, workbook: &'a XlsxWorkbook, old_names: &[XlsxDefinedName], names: &'a [XlsxDefinedName], arrays: &'a [XlsxArrayFormulaRange], refreshed: &'a [usize]) -> Self {
        let unchanged_bindings = old_names == names && before.date_1904 == workbook.date_1904 && before.sheets.iter().map(|sheet| &sheet.name).eq(workbook.sheets.iter().map(|sheet| &sheet.name));
        Self::with_context(workbook, Some(before), names, unchanged_bindings, arrays, refreshed)
    }

    fn affected_arrays(&self) -> Vec<usize> {
        self.arrays.iter().enumerate().filter_map(|(index, group)| {
            let stable = self.workbook.sheets.iter().position(|sheet| sheet.name == group.sheet).is_some_and(|sheet| self.array_stable(sheet, group));
            (!stable).then_some(index)
        }).collect()
    }

    fn with_context(workbook: &'a XlsxWorkbook, before: Option<&'a XlsxWorkbook>, names: &'a [XlsxDefinedName], unchanged_bindings: bool, arrays: &'a [XlsxArrayFormulaRange], refreshed: &'a [usize]) -> Self {
        let cells = workbook.sheets.iter().map(|sheet| sheet.cells.iter().map(|cell| ((cell.row, cell.col), &cell.value)).collect()).collect();
        let before_cells = before.map(|book| book.sheets.iter().map(|sheet| sheet.cells.iter().map(|cell| ((cell.row, cell.col), &cell.value)).collect()).collect()).unwrap_or_default();
        Self { workbook, before, names, unchanged_bindings, arrays, refreshed, cells, before_cells, memo: RefCell::default(), visiting: RefCell::default(), visiting_names: RefCell::default(), origin: RefCell::default(), lambda_depth: RefCell::default(), budget: None, subtotal: None }
    }

    fn spend(&self, units: usize) -> Eval<()> {
        self.budget.as_ref().map_or(Ok(()), |budget| budget.debit(units))
    }

    fn shared(&self, index: usize) -> String {
        self.workbook.shared_strings.get(index).cloned().unwrap_or_else(|| format!("#{index}"))
    }

    fn same_cache(&self, stored: Option<&XlsxCellValue>, computed: &XlsxCellValue) -> bool {
        match (stored, computed) {
            (Some(XlsxCellValue::Number(left)), XlsxCellValue::Number(right)) => (left - right).abs() <= 1e-12 * left.abs().max(right.abs()).max(1.0),
            (Some(XlsxCellValue::SharedString(index)), XlsxCellValue::InlineString(text)) => self.shared(*index) == *text,
            (Some(stored), computed) => stored == computed,
            (None, _) => false,
        }
    }

    fn sheet_index(&self, name: &str) -> Eval<usize> {
        let mut matches = matching_name(name);
        self.workbook.sheets.iter().position(|sheet| matches(&sheet.name)).ok_or(REF)
    }

    fn definition(&self, home: usize, name: &str) -> Option<&XlsxDefinedName> {
        let mut matches = matching_name(name);
        self.names.iter().find(|item| item.local_sheet == Some(home) && matches(&item.name)).or_else(|| self.names.iter().find(|item| item.local_sheet.is_none() && matches(&item.name)))
    }

    fn named_operand(&self, home: usize, name: &str) -> Eval<Operand> {
        let definition = self.definition(home, name).ok_or(if self.before.is_some() { NAME } else { Fail::Unsupported })?;
        let key = (home, name.to_lowercase());
        self.spend(1 + definition.expression.len().div_ceil(32))?;
        if self.budget.is_some() && self.visiting_names.borrow().len() >= 64 { return Err(Fail::Unsupported); }
        if !self.visiting_names.borrow_mut().insert(key.clone()) { return Err(Fail::Unresolved) }
        let result = parse_formula(definition.expression.trim_start_matches('=')).filter(stable_defined_expression).ok_or(Fail::Unsupported).and_then(|expr| self.operand(home, &expr));
        self.visiting_names.borrow_mut().remove(&key);
        result
    }

    fn cached_value(&self, value: &XlsxCellValue) -> Eval<Val> {
        match value {
            XlsxCellValue::Empty => Ok(Val::Empty),
            XlsxCellValue::Number(number) => Ok(Val::Num(*number)),
            XlsxCellValue::SharedString(index) => Ok(Val::Text(self.shared(*index))),
            XlsxCellValue::InlineString(text) => Ok(Val::Text(text.clone())),
            XlsxCellValue::IsoDate(text) => semio_s_artifact_stdio_xlsx_base_vocabulary::iso_date::parse_xlsx_iso_date(text).map(|value| Val::Num(value.serial(if self.workbook.date_1904 { semio_s_artifact_stdio_xlsx_base_vocabulary::iso_date::XlsxIsoEpoch::Calendar1904 } else { semio_s_artifact_stdio_xlsx_base_vocabulary::iso_date::XlsxIsoEpoch::Calendar1900 }))).map_err(|_| Fail::Unsupported),
            XlsxCellValue::Boolean(flag) => Ok(Val::Bool(*flag)),
            XlsxCellValue::Error(error) => Err(ERROR_LITERALS.into_iter().find(|literal| literal.eq_ignore_ascii_case(error)).map(Fail::Excel).unwrap_or(Fail::Unsupported)),
            XlsxCellValue::Formula { .. } => Err(Fail::Unsupported),
        }
    }

    fn array_at(&self, sheet: usize, row: u32, col: u32) -> Option<&XlsxArrayFormulaRange> {
        self.arrays.iter().find(|group| group.sheet == self.workbook.sheets[sheet].name && (group.first_row..=group.last_row).contains(&row) && (group.first_col..=group.last_col).contains(&col))
    }

    fn array_stable(&self, sheet: usize, group: &XlsxArrayFormulaRange) -> bool {
        self.refreshed.iter().any(|index| self.arrays.get(*index).is_some_and(|candidate| std::ptr::eq(candidate, group))) || (group.unchanged && self.cache_is_unchanged(sheet, group.first_row, group.first_col))
    }

    fn cache_is_unchanged(&self, sheet: usize, row: u32, col: u32) -> bool {
        self.unchanged_bindings && self.before.is_some_and(|before| self.unchanged_cell(before, sheet, row, col, &mut HashSet::new()))
    }

    fn unchanged_cell(&self, before: &XlsxWorkbook, sheet: usize, row: u32, col: u32, visiting: &mut HashSet<(usize, u32, u32)>) -> bool {
        let key = (sheet, row, col);
        if let Some(group) = self.array_at(sheet, row, col) {
            if !group.unchanged { return false }
            let old = self.before_cells[sheet].get(&(row, col)).copied();
            let new = self.cells[sheet].get(&(row, col)).copied();
            let has_cache = |value: Option<&XlsxCellValue>| match value {
                Some(XlsxCellValue::Formula { cached, .. }) => cached.is_some(),
                Some(XlsxCellValue::Empty) | None => false,
                Some(_) => true,
            };
            if old != new { return false }
            let anchor = (sheet, group.first_row, group.first_col);
            if key == anchor && !has_cache(old) { return false }
            if key != anchor {
                if visiting.contains(&anchor) { return false }
                return self.unchanged_cell(before, sheet, group.first_row, group.first_col, visiting);
            }
        }
        if visiting.contains(&key) { return true }
        if visiting.len() >= 128 { return false }
        visiting.insert(key);
        let old = self.before_cells[sheet].get(&(row, col)).copied();
        let new = self.cells[sheet].get(&(row, col)).copied();
        let equal = match (old, new) {
            (Some(XlsxCellValue::Formula { expr: a, .. }), Some(XlsxCellValue::Formula { expr: b, .. })) if a == b => parse_formula(b).is_some_and(|expr| self.unchanged_expr(before, sheet, &expr, visiting, 0)),
            (Some(XlsxCellValue::SharedString(a)), Some(XlsxCellValue::SharedString(b))) => before.shared_strings.get(*a) == self.workbook.shared_strings.get(*b),
            _ => old == new,
        };
        visiting.remove(&key);
        equal
    }

    fn unchanged_expr(&self, before: &XlsxWorkbook, home: usize, expr: &Expr, visiting: &mut HashSet<(usize, u32, u32)>, depth: usize) -> bool {
        if depth >= 128 { return false }
        match expr {
            Expr::Cell(cell) => cell.sheet.as_deref().map_or(Ok(home), |name| self.sheet_index(name)).is_ok_and(|sheet| self.unchanged_cell(before, sheet, cell.row, cell.col, visiting)),
            Expr::Range(..) | Expr::SheetSpan { .. } => self.reference_area(home, expr).is_ok_and(|area| {
                (area.first_sheet..=area.last_sheet).all(|sheet| self.unchanged_area(before, sheet, area.rows, area.cols, visiting))
            }),
            Expr::Name(name) => self.definition(home, name).and_then(|definition| parse_formula(definition.expression.trim_start_matches('='))).filter(stable_defined_expression).is_some_and(|expr| self.unchanged_expr(before, home, &expr, visiting, depth + 1)),
            Expr::Neg(expr) | Expr::Percent(expr) => self.unchanged_expr(before, home, expr, visiting, depth + 1),
            Expr::Binary(_, left, right) | Expr::Compare(_, left, right) => self.unchanged_expr(before, home, left, visiting, depth + 1) && self.unchanged_expr(before, home, right, visiting, depth + 1),
            Expr::Call(name, _) if matches!(name.as_str(), "OFFSET" | "INDIRECT" | "ANCHORARRAY") => false,
            Expr::Call(name, arguments) if name == "SUBTOTAL" => arguments.iter().flatten().all(|argument| {
                let visibility_unchanged = match argument {
                    Expr::Num(_) | Expr::Array { .. } => true,
                    Expr::Cell(_) | Expr::Range(..) => self.subtotal.as_ref().is_some_and(|subtotal| self.reference_area(home, argument).is_ok_and(|area| subtotal.unchanged(area.first_sheet))),
                    _ => false,
                };
                visibility_unchanged && self.unchanged_expr(before, home, argument, visiting, depth + 1)
            }),
            Expr::Call(name, arguments) => functions::function(name).is_some_and(|entry| entry.stable_cache) && arguments.iter().enumerate().all(|(index, argument)| argument.as_ref().is_none_or(|expr| is_eta_reducer(name, index, expr) || self.unchanged_expr(before, home, expr, visiting, depth + 1))),
            Expr::Invoke(callee, arguments) => self.unchanged_expr(before, home, callee, visiting, depth + 1) && arguments.iter().flatten().all(|expr| self.unchanged_expr(before, home, expr, visiting, depth + 1)),
            _ => true,
        }
    }

    fn unchanged_area(&self, before: &XlsxWorkbook, sheet: usize, rows: (u32, u32), cols: (u32, u32), visiting: &mut HashSet<(usize, u32, u32)>) -> bool {
        let groups_stable = self.arrays.iter().filter(|group| group.sheet == self.workbook.sheets[sheet].name && group.first_row <= rows.1 && rows.0 <= group.last_row && group.first_col <= cols.1 && cols.0 <= group.last_col).all(|group| {
            let anchor = (sheet, group.first_row, group.first_col);
            !visiting.contains(&anchor) && self.unchanged_cell(before, sheet, group.first_row, group.first_col, visiting)
        });
        if !groups_stable { return false; }
        let mut previous = Self::area_entries(&self.before_cells[sheet], rows, cols);
        let mut current = Self::area_entries(&self.cells[sheet], rows, cols);
        loop {
            match (previous.next(), current.next()) {
                (Some((old, _)), Some((new @ (row, col), _))) if old == new && self.unchanged_cell(before, sheet, row, col, visiting) => {},
                (None, None) => return true,
                _ => return false,
            }
        }
    }

    fn formula_value(&self, sheet: usize, row: u32, col: u32) -> Eval<Val> {
        if let Some(group) = self.array_at(sheet, row, col) {
            if !self.array_stable(sheet, group) { return Err(Fail::Unresolved) }
            return match self.cells[sheet].get(&(row, col)) {
                Some(XlsxCellValue::Formula { cached: Some(value), .. }) => self.cached_value(value),
                Some(XlsxCellValue::Empty) => Err(Fail::Unresolved),
                Some(value) => self.cached_value(value),
                None => Err(Fail::Unresolved),
            };
        }
        let key = (sheet, row, col);
        if let Some(done) = self.memo.borrow().get(&key) {
            return done.clone();
        }
        if !self.visiting.borrow_mut().insert(key) {
            return Err(Fail::Unresolved);
        }
        let result = match self.cells[sheet].get(&(row, col)) {
            Some(XlsxCellValue::Formula { expr, cached }) if !expr.trim().is_empty() => match parse_formula(expr) {
                Some(parsed) => {
                    self.origin.borrow_mut().push((row, col));
                    let result = self.scalar(sheet, &parsed);
                    self.origin.borrow_mut().pop();
                    result
                },
                None => Err(Fail::Unsupported),
            }.or_else(|failure| if failure == Fail::Unsupported && self.cache_is_unchanged(sheet, row, col) { cached.as_deref().map_or(Err(failure), |value| self.cached_value(value)) } else { Err(failure) }),
            _ => Err(Fail::Unresolved),
        };
        self.visiting.borrow_mut().remove(&key);
        self.memo.borrow_mut().insert(key, result.clone());
        result
    }

    fn cell_value(&self, sheet: usize, row: u32, col: u32) -> Eval<Val> {
        self.stored_cell_value(sheet, row, col, self.cells[sheet].get(&(row, col)).copied())
    }

    fn stored_cell_value(&self, sheet: usize, row: u32, col: u32, stored: Option<&XlsxCellValue>) -> Eval<Val> {
        self.spend(1)?;
        if self.array_at(sheet, row, col).is_some() { return self.formula_value(sheet, row, col) }
        Ok(match stored {
            None | Some(XlsxCellValue::Empty) => Val::Empty,
            Some(XlsxCellValue::Number(number)) => Val::Num(*number),
            Some(XlsxCellValue::SharedString(index)) => Val::Text(self.shared(*index)),
            Some(XlsxCellValue::InlineString(text)) => Val::Text(text.clone()),
            Some(XlsxCellValue::IsoDate(text)) => return semio_s_artifact_stdio_xlsx_base_vocabulary::iso_date::parse_xlsx_iso_date(text).map(|value| Val::Num(value.serial(if self.workbook.date_1904 { semio_s_artifact_stdio_xlsx_base_vocabulary::iso_date::XlsxIsoEpoch::Calendar1904 } else { semio_s_artifact_stdio_xlsx_base_vocabulary::iso_date::XlsxIsoEpoch::Calendar1900 }))).map_err(|_| Fail::Unsupported),
            Some(XlsxCellValue::Boolean(flag)) => Val::Bool(*flag),
            Some(XlsxCellValue::Error(error)) => return Err(ERROR_LITERALS.into_iter().find(|literal| literal.eq_ignore_ascii_case(error)).map(Fail::Excel).unwrap_or(Fail::Unsupported)),
            Some(XlsxCellValue::Formula { .. }) => return self.formula_value(sheet, row, col),
        })
    }

    fn area_entries<'b>(cells: &'b BTreeMap<(u32, u32), &'a XlsxCellValue>, rows: (u32, u32), cols: (u32, u32)) -> impl DoubleEndedIterator<Item = ((u32, u32), &'a XlsxCellValue)> + 'b {
        cells.range((rows.0, cols.0)..=(rows.1, cols.1)).filter_map(move |(&(row, col), &value)| (cols.0..=cols.1).contains(&col).then_some(((row, col), value)))
    }

    fn area_has_uncertain_array(&self, sheet: usize, rows: (u32, u32), cols: (u32, u32)) -> bool {
        self.arrays.iter().filter(|group| group.sheet == self.workbook.sheets[sheet].name && group.first_row <= rows.1 && rows.0 <= group.last_row && group.first_col <= cols.1 && cols.0 <= group.last_col).any(|group| {
            let first_row = rows.0.max(group.first_row);
            let last_row = rows.1.min(group.last_row);
            let first_col = cols.0.max(group.first_col);
            let last_col = cols.1.min(group.last_col);
            let area = u64::from(last_row - first_row + 1) * u64::from(last_col - first_col + 1);
            !self.array_stable(sheet, group) || (Self::area_entries(&self.cells[sheet], (first_row, last_row), (first_col, last_col)).count() as u64) < area
        })
    }

    fn area_cells(&self, sheet: usize, rows: (u32, u32), cols: (u32, u32)) -> impl Iterator<Item = (Option<&XlsxCellValue>, Eval<Val>)> + use<'_, 'a> {
        let missing_array_cache = self.area_has_uncertain_array(sheet, rows, cols);
        Self::area_entries(&self.cells[sheet], rows, cols)
            .map(move |((row, col), stored)| (Some(stored), self.stored_cell_value(sheet, row, col, Some(stored))))
            .chain(missing_array_cache.then_some((None, Err(Fail::Unresolved))))
    }

    fn reference_area(&self, home: usize, expr: &Expr) -> Eval<Area> {
        self.spend(1)?;
        if let Expr::Call(name, arguments) = expr {
            if matches!(name.as_str(), "OFFSET" | "INDIRECT" | "ANCHORARRAY") { return self.dynamic_reference(home, name, arguments); }
        }
        let local_sheet = |cell: &Cell| cell.sheet.as_deref().map_or(Ok(home), |name| self.sheet_index(name));
        let (first_sheet, last_sheet, first, last) = match expr {
            Expr::Cell(cell) => {
                let sheet = local_sheet(cell)?;
                (sheet, sheet, cell, cell)
            }
            Expr::Range(first, last) => {
                let sheet = local_sheet(first)?;
                (sheet, sheet, first, last)
            }
            Expr::SheetSpan { first_sheet, last_sheet, first, last } => (self.sheet_index(first_sheet)?, self.sheet_index(last_sheet)?, first, last),
            _ => return Err(Fail::Unsupported),
        };
        Ok(Area {
            first_sheet: first_sheet.min(last_sheet),
            last_sheet: first_sheet.max(last_sheet),
            rows: (first.row.min(last.row), first.row.max(last.row)),
            cols: (first.col.min(last.col), first.col.max(last.col)),
        })
    }

    fn operand(&self, home: usize, expr: &Expr) -> Eval<Operand> {
        match expr {
            Expr::Cell(_) | Expr::Range(..) | Expr::SheetSpan { .. } => self.reference_area(home, expr).map(Operand::Area),
            Expr::Call(name, arguments) if matches!(name.as_str(), "OFFSET" | "INDIRECT" | "ANCHORARRAY") => self.dynamic_reference(home, name, arguments).map(Operand::Area),
            Expr::Name(name) => self.named_operand(home, name),
            other => self.scalar(home, other).map(Operand::Value),
        }
    }

    fn value_of(&self, operand: Operand) -> Eval<Val> {
        match operand {
            Operand::Value(value) => Ok(value),
            Operand::Area(Area { first_sheet, last_sheet, rows: (row, last_row), cols: (col, last_col) }) if first_sheet == last_sheet && row == last_row && col == last_col => self.cell_value(first_sheet, row, col),
            Operand::Area(_) => Err(VALUE),
        }
    }

    fn area_values(&self, area: Area) -> impl Iterator<Item = Eval<Val>> + use<'_, 'a> {
        (area.first_sheet..=area.last_sheet).flat_map(move |sheet| self.area_cells(sheet, area.rows, area.cols).map(|(_, value)| value))
    }

    fn scalar(&self, home: usize, expr: &Expr) -> Eval<Val> {
        self.spend(1)?;
        let number = |expr: &Expr| self.scalar(home, expr).and_then(|value| value.number());
        match expr {
            Expr::Num(number) => Ok(Val::Num(*number)),
            Expr::Array { .. } => Err(Fail::Unsupported),
            Expr::Omitted => Err(NA),
            Expr::Str(text) => Ok(Val::Text(text.clone())),
            Expr::Bool(flag) => Ok(Val::Bool(*flag)),
            Expr::Error(error) => Err(Fail::Excel(error)),
            Expr::Name(_) | Expr::Cell(_) | Expr::Range(..) | Expr::SheetSpan { .. } => self.operand(home, expr).and_then(|operand| self.value_of(operand)),
            Expr::Neg(inner) => finite(-number(inner)?),
            Expr::Percent(inner) => finite(number(inner)? / 100.0),
            Expr::Binary('&', left, right) => {
                let left = self.scalar(home, left)?;
                let right = self.scalar(home, right)?;
                if self.budget.is_some() {
                    let bytes = |value: &Val| match value { Val::Text(text) => text.len(), _ => 16 };
                    self.spend((bytes(&left) + bytes(&right)).div_ceil(32))?;
                }
                binary_value('&', left, right)
            },
            Expr::Binary(operator, left, right) => {
                let left = self.scalar(home, left)?;
                left.number()?;
                binary_value(*operator, left, self.scalar(home, right)?)
            }
            Expr::Compare(operator, left, right) => compare_value(operator, self.scalar(home, left)?, self.scalar(home, right)?),
            Expr::Call(name, arguments) => self.call(home, name, arguments),
            Expr::Invoke(callee, arguments) => self.lambda_invoke(home, callee, arguments),
        }
    }

    fn argument(&self, home: usize, arguments: &[Option<Expr>], position: usize) -> Eval<Val> {
        match arguments.get(position) {
            Some(Some(expr)) => self.scalar(home, expr),
            Some(None) => Ok(Val::Empty),
            None => Err(VALUE),
        }
    }

    fn fold_numbers<T>(&self, home: usize, arguments: &[Option<Expr>], mut result: T, mut fold: impl FnMut(T, f64) -> T) -> Eval<T> {
        for argument in arguments {
            if let Some(Expr::Array { values, .. }) = argument {
                self.spend(values.len())?;
                for value in values { if let Val::Num(number) = literal_value(value)? { result = fold(result, number); } }
                continue;
            }
            if let Some(expression @ Expr::Call(..)) = argument.as_ref().filter(|expr| matches!(expr, Expr::Call(name, _) if is_shaped_worksheet_function(name))) {
                let (_, _, values) = array_calculation::worksheet_array_values(self, home, expression)?;
                for value in values {
                    if let Val::Num(number) = value? { result = fold(result, number); }
                }
                continue;
            }
            match argument.as_ref().map(|expr| self.operand(home, expr)).transpose()? {
                None => result = fold(result, 0.0),
                Some(Operand::Value(value)) => result = fold(result, value.number()?),
                Some(Operand::Area(area)) => {
                    for value in self.area_values(area) {
                        if let Val::Num(number) = value? {
                            result = fold(result, number);
                        }
                    }
                }
            }
        }
        Ok(result)
    }

    fn texts(&self, home: usize, arguments: &[Option<Expr>]) -> Eval<String> {
        let mut joined = String::new();
        let mut count = 0;
        let mut append = |value: Val| {
            let text = value.text();
            count += text.chars().count();
            self.spend(1 + text.len().div_ceil(32))?;
            if count > text::MAX_TEXT { return Err(VALUE); }
            joined.push_str(&text);
            Ok(())
        };
        for argument in arguments {
            if let Some(Expr::Array { values, .. }) = argument {
                for value in values { append(literal_value(value)?)?; }
                continue;
            }
            match argument.as_ref().map(|expr| self.operand(home, expr)).transpose()? {
                None => {}
                Some(Operand::Value(value)) => append(value)?,
                Some(Operand::Area(area)) => {
                    for value in self.area_values(area) {
                        append(value?)?;
                    }
                }
            }
        }
        Ok(joined)
    }

    fn fold_booleans(&self, home: usize, arguments: &[Option<Expr>], combine: impl Fn(bool, bool) -> bool) -> Eval<Val> {
        let mut result = None;
        let mut include = |flag| result = Some(result.map_or(flag, |current| combine(current, flag)));
        for argument in arguments {
            if let Some(Expr::Array { values, .. }) = argument {
                self.spend(values.len())?;
                for value in values { match literal_value(value)? { Val::Num(number) => include(number != 0.0), Val::Bool(flag) => include(flag), Val::Text(_) | Val::Empty => {} } }
                continue;
            }
            match argument.as_ref().map(|expr| self.operand(home, expr)).transpose()? {
                None => {}
                Some(Operand::Value(value)) => include(value.boolean()?),
                Some(Operand::Area(area)) => {
                    for value in self.area_values(area) {
                        match value? {
                            Val::Num(number) => include(number != 0.0),
                            Val::Bool(flag) => include(flag),
                            Val::Text(_) | Val::Empty => {}
                        }
                    }
                }
            }
        }
        result.map(Val::Bool).ok_or(VALUE)
    }

    fn count(&self, home: usize, arguments: &[Option<Expr>], all: bool) -> Eval<Val> {
        let mut count = 0usize;
        for argument in arguments {
            if let Some(Expr::Array { values, .. }) = argument {
                self.spend(values.len())?;
                count += values.iter().filter(|value| all || matches!(value, ArrayLiteral::Number(_))).count();
                continue;
            }
            let is_sheet_span = matches!(argument, Some(Expr::SheetSpan { .. }));
            match argument.as_ref().map(|expr| self.operand(home, expr)).transpose() {
                Ok(None) => count += usize::from(all),
                Ok(Some(Operand::Value(value))) => count += usize::from(all || value.number().is_ok()),
                Ok(Some(Operand::Area(area))) => {
                    let mut unsupported = false;
                    for value in self.area_values(area) {
                        count += match value {
                            Ok(Val::Num(_)) => 1,
                            Ok(Val::Empty) => 0,
                            Err(Fail::Unresolved) => return Err(Fail::Unresolved),
                            Err(Fail::Unsupported) => { unsupported = true; 0 }
                            _ => usize::from(all),
                        };
                    }
                    if unsupported { return Err(Fail::Unsupported) }
                }
                Err(error @ Fail::Excel(_)) if is_sheet_span => return Err(error),
                Err(Fail::Excel(_)) => count += usize::from(all),
                Err(Fail::Unresolved) => return Err(Fail::Unresolved),
                Err(Fail::Unsupported) => return Err(Fail::Unsupported),
            }
        }
        Ok(Val::Num(count as f64))
    }

    fn count_blank(&self, home: usize, argument: &Expr) -> Eval<Val> {
        let Operand::Area(area) = self.operand(home, argument)? else { return Err(Fail::Unsupported) };
        if area.first_sheet != area.last_sheet || area.rows.0 == 0 || area.rows.1 > XLSX_MAX_ROW || area.cols.1 > XLSX_MAX_COLUMN { return Err(Fail::Unsupported); }
        let mut blanks = u64::from(area.rows.1 - area.rows.0 + 1) * u64::from(area.cols.1 - area.cols.0 + 1);
        for (stored, value) in self.area_cells(area.first_sheet, area.rows, area.cols) {
            match value {
                Ok(Val::Empty) if !matches!(stored, Some(XlsxCellValue::Formula { .. })) => {},
                Ok(Val::Text(text)) if text.is_empty() => {},
                Ok(_) | Err(Fail::Excel(_)) => blanks -= 1,
                Err(error) => return Err(error),
            }
        }
        Ok(Val::Num(blanks as f64))
    }

    fn information(&self, home: usize, name: &str, expr: &Expr) -> Eval<Val> {
        let observes_error = matches!(name, "ISERROR" | "ISERR" | "ISNA");
        let value = match self.operand(home, expr) {
            Ok(Operand::Area(Area { first_sheet: sheet, last_sheet, rows: (row, last_row), cols: (col, last_col) })) if sheet == last_sheet && row == last_row && col == last_col => {
                let stored = self.cells[sheet].get(&(row, col)).copied();
                if name == "ISBLANK" { return Ok(Val::Bool(self.array_at(sheet, row, col).is_none() && matches!(stored, None | Some(XlsxCellValue::Empty)))); }
                match self.cell_value(sheet, row, col) {
                    Ok(Val::Empty) if matches!(stored, Some(XlsxCellValue::Formula { .. })) && !observes_error => return Err(Fail::Unsupported),
                    value => value,
                }
            }
            Ok(Operand::Area(_)) => return Err(Fail::Unsupported),
            Ok(Operand::Value(Val::Empty)) if name != "ISBLANK" && !observes_error => return Err(Fail::Unsupported),
            Ok(Operand::Value(value)) => Ok(value),
            Err(error) => Err(error),
        };
        information_result(name, value)
    }

    fn call(&self, home: usize, name: &str, arguments: &[Option<Expr>]) -> Eval<Val> {
        let arity = |minimum: usize, maximum: usize| if (minimum..=maximum).contains(&arguments.len()) { Ok(()) } else { Err(VALUE) };
        let text = |position: usize| self.argument(home, arguments, position).map(|value| value.text());
        match name {
            "MDETERM" => array_calculation::matrix_determinant(self, home, arguments),
            "REDUCE" => array_calculation::lambda_reduce(self, home, arguments),
            "OFFSET" | "INDIRECT" | "ANCHORARRAY" => self.dynamic_reference(home, name, arguments).and_then(|area| self.value_of(Operand::Area(area))),
            "AGGREGATE" => self.aggregate_options(home, arguments),
            "SUBTOTAL" => self.subtotal(home, arguments),
            "FORECAST.ETS.STAT" => self.ets_stat(home, arguments),
            "T.TEST" | "TTEST" | "F.TEST" | "FTEST" => self.variance_test(home, name, arguments),
            "CORREL" | "PEARSON" | "COVARIANCE.P" | "COVARIANCE.S" | "COVAR" | "SLOPE" | "INTERCEPT" | "RSQ" | "STEYX" | "FORECAST" | "FORECAST.LINEAR" => self.paired_statistics(home, name, arguments),
            "COMPLEX" | "IMREAL" | "IMAGINARY" | "IMABS" | "IMARGUMENT" | "IMCONJUGATE" | "IMSUM" | "IMSUB" | "IMPRODUCT" | "IMDIV" | "IMEXP" | "IMSQRT" | "IMCOS" | "IMCOSH" | "IMCOT" | "IMCSC" | "IMCSCH" | "IMLN" | "IMLOG10" | "IMLOG2" | "IMPOWER" | "IMSEC" | "IMSECH" | "IMSIN" | "IMSINH" | "IMTAN" => self.complex_function(home, name, arguments),
            "DCOUNT" | "DCOUNTA" | "DSUM" | "DAVERAGE" | "DMAX" | "DMIN" | "DPRODUCT" | "DGET" | "DVAR" | "DVARP" | "DSTDEV" | "DSTDEVP" => self.database(home, name, arguments),
            "CELL" => self.cell_information(home, arguments),
            "ISFORMULA" | "FORMULATEXT" | "ISREF" | "ISODD" | "ISEVEN" | "TYPE" | "N" | "ERROR.TYPE" => self.extra_information(home, name, arguments),
            "NETWORKDAYS" | "NETWORKDAYS.INTL" | "WORKDAY" | "WORKDAY.INTL" => self.business_days(home, name, arguments),
            "DATEDIF" | "DAYS360" | "YEARFRAC" => self.date_interval(home, name, arguments),
            "DATEVALUE" | "TIMEVALUE" => self.date_time_text(home, name, arguments),
            "TIME" | "HOUR" | "MINUTE" | "SECOND" | "DAYS" | "DATE" | "YEAR" | "MONTH" | "DAY" | "EDATE" | "EOMONTH" | "WEEKDAY" | "WEEKNUM" | "ISOWEEKNUM" => self.time_function(home, name, arguments),
            "MATCH" | "VLOOKUP" | "HLOOKUP" => self.exact_lookup(home, name, arguments),
            "LOOKUP" => self.legacy_lookup(home, arguments),
            "SHEET" | "SHEETS" => self.sheet_function(home, name, arguments),
            "INDEX" => self.index_lookup(home, arguments),
            "ROW" | "COLUMN" | "ROWS" | "COLUMNS" | "AREAS" | "ADDRESS" => self.reference_function(home, name, arguments),
            "XMATCH" | "XLOOKUP" => self.modern_lookup(home, name, arguments),
            "ISBLANK" | "ISNUMBER" | "ISTEXT" | "ISNONTEXT" | "ISLOGICAL" | "ISERROR" | "ISERR" | "ISNA" => {
                arity(1, 1)?;
                self.information(home, name, arguments[0].as_ref().ok_or(Fail::Unsupported)?)
            }
            "NA" => { arity(0, 0)?; Err(NA) }
            "TEXT" => self.format_text_function(home, arguments),
            "FIXED" => self.fixed_function(home, arguments),
            "CHAR" | "CODE" => self.char_code_function(home, name, arguments),
            "VALUETOTEXT" => self.value_to_text_function(home, arguments),
            "ARRAYTOTEXT" => self.array_to_text_function(home, arguments),
            "SUM" => finite(self.fold_numbers(home, arguments, -0.0, |sum, value| sum + value)?),
            "COUNTIF" | "COUNTIFS" | "SUMIF" | "SUMIFS" | "AVERAGEIF" | "AVERAGEIFS" | "MAXIFS" | "MINIFS" => self.criteria_aggregate(home, name, arguments),
            "SUMPRODUCT" => self.sum_product(home, arguments),
            "GCD" | "LCM" | "PERCENTOF" | "SERIESSUM" => self.series_function(home, name, arguments),
            "SUMX2MY2" | "SUMX2PY2" | "SUMXMY2" => self.paired_squares(home, name, arguments),
            "PRODUCT" => {
                let product = self.fold_numbers(home, arguments, None, |product, value| Some(product.unwrap_or(1.0) * value))?;
                finite(product.unwrap_or(0.0))
            }
            "AVERAGE" => {
                let (sum, count) = self.fold_numbers(home, arguments, (-0.0, 0usize), |(sum, count), value| (sum + value, count + 1))?;
                if count == 0 { Err(DIV0) } else { finite(sum / count as f64) }
            }
            "LARGE" | "SMALL" => {
                arity(2, 2)?;
                let mut numbers = if let Some(Expr::Array { values, .. }) = &arguments[0] {
                    self.spend(values.len())?;
                    values.iter().filter_map(|value| match literal_value(value) { Ok(Val::Num(number)) => Some(Ok(number)), Ok(_) => None, Err(error) => Some(Err(error)) }).collect::<Eval<Vec<_>>>()?
                } else { match arguments[0].as_ref().map(|expr| self.operand(home, expr)).transpose()? {
                    Some(Operand::Area(area)) if area.first_sheet == area.last_sheet => self.area_values(area).filter_map(|value| match value { Ok(Val::Num(number)) => Some(Ok(number)), Ok(_) => None, Err(error) => Some(Err(error)) }).collect::<Eval<Vec<_>>>()?,
                    Some(Operand::Area(_)) => return Err(Fail::Unsupported),
                    Some(Operand::Value(Val::Num(number))) => vec![number],
                    _ => return Err(Fail::Unsupported),
                } };
                let rank = match self.argument(home, arguments, 1)? {
                    Val::Num(rank) => rank,
                    Val::Empty => 0.0,
                    Val::Text(text) if parse_number(&text).is_none() => return Err(VALUE),
                    _ => return Err(Fail::Unsupported),
                }.trunc();
                if !rank.is_finite() || rank < 1.0 || rank > numbers.len() as f64 { return Err(NUM); }
                let rank = rank as usize - 1;
                let index = if name == "LARGE" { numbers.len() - rank - 1 } else { rank };
                finite(*numbers.select_nth_unstable_by(index, f64::total_cmp).1)
            }
            "MEDIAN" => {
                let mut numbers = self.fold_numbers(home, arguments, Vec::new(), |mut values, value| {
                    values.push(value);
                    values
                })?;
                median_numeric(&mut numbers)
            }
            "MIN" | "MAX" => {
                let select: fn(f64, f64) -> f64 = if name == "MIN" { f64::min } else { f64::max };
                let extreme = self.fold_numbers(home, arguments, None, |extreme, value| Some(extreme.map_or(value, |previous| select(previous, value))))?;
                Ok(Val::Num(extreme.unwrap_or(0.0)))
            }
            "COUNT" => self.count(home, arguments, false),
            "COUNTA" => self.count(home, arguments, true),
            "COUNTBLANK" => {
                arity(1, 1)?;
                self.count_blank(home, arguments[0].as_ref().ok_or(Fail::Unsupported)?)
            }
            "IF" => {
                arity(2, 3)?;
                match (self.argument(home, arguments, 0)?.boolean()?, arguments.get(2)) {
                    (true, _) => self.argument(home, arguments, 1),
                    (false, Some(_)) => self.argument(home, arguments, 2),
                    (false, None) => Ok(Val::Bool(false)),
                }
            }
            "IFERROR" | "IFNA" => {
                arity(2, 2)?;
                match self.argument(home, arguments, 0) {
                    Err(Fail::Excel(error)) if name == "IFERROR" || error == "#N/A" => self.argument(home, arguments, 1),
                    other => other,
                }
            }
            "IFS" => {
                arity(2, 254)?;
                if arguments.len() % 2 != 0 { return Err(VALUE); }
                for condition in (0..arguments.len()).step_by(2) {
                    match self.argument(home, arguments, condition)? {
                        Val::Bool(true) => return self.argument(home, arguments, condition + 1),
                        Val::Bool(false) => {},
                        _ => return Err(VALUE),
                    }
                }
                Err(NA)
            }
            "SWITCH" => {
                arity(3, 254)?;
                let expression = self.argument(home, arguments, 0)?;
                let pairs = (arguments.len() - 1) / 2;
                for pair in 0..pairs {
                    let index = 1 + pair * 2;
                    if compare(&expression, &self.argument(home, arguments, index)?) == Ordering::Equal {
                        return self.argument(home, arguments, index + 1);
                    }
                }
                if arguments.len() % 2 == 0 { self.argument(home, arguments, arguments.len() - 1) } else { Err(NA) }
            }
            "LET" => self.let_function(home, arguments),
            "LAMBDA" => self.lambda_uncalled(arguments),
            "ISOMITTED" => { arity(1, 1)?; Ok(Val::Bool(matches!(arguments[0], Some(Expr::Omitted)))) },
            "CHOOSE" => {
                arity(2, 255)?;
                let position = choice_index(self.argument(home, arguments, 0)?, arguments.len())?;
                self.argument(home, arguments, position)
            }
            "TRUE" | "FALSE" => {
                arity(0, 0)?;
                Ok(Val::Bool(name == "TRUE"))
            }
            "AND" => self.fold_booleans(home, arguments, |left, right| left && right),
            "OR" => self.fold_booleans(home, arguments, |left, right| left || right),
            "XOR" => self.fold_booleans(home, arguments, |left, right| left ^ right),
            "NOT" => {
                arity(1, 1)?;
                Ok(Val::Bool(!self.argument(home, arguments, 0)?.boolean()?))
            }
            "ABS" => {
                arity(1, 1)?;
                Ok(Val::Num(self.argument(home, arguments, 0)?.number()?.abs()))
            }
            "ROUND" => {
                arity(2, 2)?;
                finite(round_half_away(self.argument(home, arguments, 0)?.number()?, self.argument(home, arguments, 1)?.number()?.trunc()))
            }
            "LEN" => {
                arity(1, 1)?;
                Ok(Val::Num(text(0)?.chars().count() as f64))
            }
            "UPPER" => {
                arity(1, 1)?;
                Ok(Val::Text(text(0)?.to_uppercase()))
            }
            "LOWER" => {
                arity(1, 1)?;
                Ok(Val::Text(text(0)?.to_lowercase()))
            }
            "CONCAT" | "CONCATENATE" => self.texts(home, arguments).map(Val::Text),
            "TEXTJOIN" => self.join_text(home, arguments),
            "TEXTBEFORE" | "TEXTAFTER" => self.split_text(home, name, arguments),
            "FILTERXML" => self.filter_xml(home, arguments),
            "REGEXTEST" | "REGEXEXTRACT" | "REGEXREPLACE" => self.regex_function(home, name, arguments),
            "ASC" | "BAHTTEXT" | "CLEAN" | "DBCS" | "ENCODEURL" | "HYPERLINK" | "JIS" | "EXACT" | "FIND" | "ARABIC" | "ROMAN" | "SEARCH" | "NUMBERVALUE" | "LEFT" | "MID" | "PROPER" | "REPLACE" | "REPT" | "RIGHT" | "SUBSTITUTE" | "T" | "TRIM" | "UNICHAR" | "UNICODE" | "VALUE" => self.text_function(home, name, arguments),
            "BASE" | "BESSELI" | "BESSELJ" | "BESSELK" | "BESSELY" | "BIN2DEC" | "BIN2HEX" | "BIN2OCT" | "BITAND" | "BITLSHIFT" | "BITOR" | "BITRSHIFT" | "BITXOR" | "CONVERT" | "DEC2BIN" | "DEC2HEX" | "DEC2OCT" | "DECIMAL" | "DELTA" | "GESTEP" | "HEX2BIN" | "HEX2DEC" | "HEX2OCT" | "OCT2BIN" | "OCT2DEC" | "OCT2HEX" => self.engineering_function(home, name, arguments),
            "EFFECT" | "FV" | "IPMT" | "NOMINAL" | "NPER" | "NPV" | "PDURATION" | "PMT" | "PPMT" | "PV" | "RRI" | "SLN" | "SYD"
            | "FVSCHEDULE" | "ISPMT" | "DB" | "DDB" | "DOLLARDE" | "DOLLARFR" | "CUMIPMT" | "CUMPRINC" | "VDB" => self.financial_function(home, name, arguments),
            "IRR" | "MIRR" | "RATE" | "XIRR" | "XNPV" => self.cash_flow_function(home, name, arguments),
            "COUPDAYBS" | "COUPDAYS" | "COUPDAYSNC" | "COUPNCD" | "COUPNUM" | "COUPPCD" => self.coupon_function(home, name, arguments),
            "PRICE" | "DURATION" | "MDURATION" => self.coupon_valuation(home, name, arguments),
            "YIELD" => self.coupon_yield(home, arguments),
            "PRICEMAT" | "YIELDMAT" => self.maturity_security(home, name, arguments),
            "AMORLINC" | "AMORDEGRC" => self.maturity_depreciation(home, name, arguments),
            "ODDLPRICE" | "ODDLYIELD" => self.odd_last(home, name, arguments),
            "ODDFPRICE" | "ODDFYIELD" => self.odd_first(home, name, arguments),
            "EUROCONVERT" => self.euroconvert(home, arguments),
            "ACCRINT" => self.accrint(home, arguments),
            "ACCRINTM" => self.accrintm(home, arguments),
            "DISC" | "INTRATE" | "PRICEDISC" | "RECEIVED" | "YIELDDISC" | "TBILLEQ" | "TBILLPRICE" | "TBILLYIELD" => self.discount_security(home, name, arguments),
            "AVEDEV" | "DEVSQ" | "GEOMEAN" | "HARMEAN" | "KURT" | "SKEW" | "SKEW.P" | "STDEV" | "STDEV.P" | "STDEV.S" | "STDEVP" | "SUMSQ" | "VAR" | "VAR.P" | "VAR.S" | "VARP"
            | "AVERAGEA" | "MAXA" | "MINA" | "STDEVA" | "STDEVPA" | "VARA" | "VARPA"
            | "MODE" | "MODE.SNGL" | "PERCENTILE" | "PERCENTILE.INC" | "PERCENTILE.EXC"
            | "QUARTILE" | "QUARTILE.INC" | "QUARTILE.EXC" | "RANK" | "RANK.AVG" | "RANK.EQ"
            | "PERCENTRANK" | "PERCENTRANK.INC" | "PERCENTRANK.EXC" | "TRIMMEAN" | "STANDARDIZE" | "FISHER" | "FISHERINV"
                => self.statistic(home, name, arguments),
            "PROB" => self.probability_table(home, arguments),
            "HYPGEOM.DIST" | "HYPGEOMDIST" => self.hypergeometric(home, name, arguments),
            "Z.TEST" | "ZTEST" => self.z_test(home, arguments),
            "CHISQ.TEST" | "CHITEST" => self.chi_square_test(home, arguments),
            "NORM.DIST" | "NORMDIST" | "NORM.S.DIST" | "NORMSDIST" | "NORM.INV" | "NORMINV" | "NORM.S.INV" | "NORMSINV" | "LOGNORM.DIST" | "LOGNORMDIST" | "LOGNORM.INV" | "LOGINV" | "EXPON.DIST" | "EXPONDIST" | "WEIBULL.DIST" | "WEIBULL" | "GAMMA" | "GAMMALN" | "GAMMALN.PRECISE" | "GAMMA.DIST" | "GAMMADIST" | "ERF" | "ERF.PRECISE" | "ERFC" | "ERFC.PRECISE" | "PHI" | "GAUSS" | "POISSON.DIST" | "POISSON" | "CHISQ.DIST" | "CHISQ.DIST.RT" | "CHIDIST" | "BETA.DIST" | "BETADIST" | "BETA.INV" | "BETAINV" | "T.DIST" | "T.DIST.RT" | "T.DIST.2T" | "TDIST" | "T.INV" | "T.INV.2T" | "TINV" | "CONFIDENCE.T" | "CONFIDENCE.NORM" | "CONFIDENCE" | "F.DIST" | "F.DIST.RT" | "FDIST" | "F.INV" | "F.INV.RT" | "FINV" | "BINOM.DIST" | "BINOMDIST" | "BINOM.DIST.RANGE" | "BINOM.INV" | "CRITBINOM" | "GAMMA.INV" | "GAMMAINV" | "CHISQ.INV" | "CHISQ.INV.RT" | "CHIINV" | "NEGBINOM.DIST" | "NEGBINOMDIST" => self.distribution(home, name, arguments),
            "SIGN" | "INT" | "TRUNC" | "ROUNDDOWN" | "ROUNDUP" | "MOD" | "QUOTIENT" | "SQRT" | "POWER" | "EXP" | "LN" | "LOG10" | "LOG" | "PI" | "SIN" | "COS" | "TAN" | "ACOS" | "ACOSH" | "ASIN" | "ASINH" | "ATAN" | "ATAN2" | "ATANH" | "CEILING" | "CEILING.MATH" | "CEILING.PRECISE" | "COMBIN" | "COMBINA" | "COSH" | "COT" | "COTH" | "CSC" | "CSCH" | "DEGREES" | "EVEN" | "FACT" | "FACTDOUBLE" | "FLOOR" | "FLOOR.MATH" | "FLOOR.PRECISE" | "ACOT" | "ACOTH" | "MROUND" | "MULTINOMIAL" | "ISO.CEILING" | "ODD" | "PERMUT" | "PERMUTATIONA" | "RADIANS" | "SEC" | "SECH" | "SINH" | "SQRTPI" | "TANH" => self.numeric_function(home, name, arguments),
            _ => Err(Fail::Unsupported),
        }
    }
}

fn eta_reducer_position(name: &str) -> Option<usize> {
    match name { "GROUPBY" => Some(2), "PIVOTBY" => Some(3), _ => None }
}

fn is_eta_reducer(name: &str, position: usize, argument: &Expr) -> bool {
    eta_reducer_position(name) == Some(position) && matches!(argument,
        Expr::Name(reducer) if ["SUM", "COUNT", "AVERAGE", "MIN", "MAX"].iter().any(|name| reducer.eq_ignore_ascii_case(name)))
}

fn choice_index(selector: Val, argument_count: usize) -> Eval<usize> {
    let choice = selector.number()?.trunc();
    if choice >= 1.0 && choice < argument_count as f64 { Ok(choice as usize) } else { Err(VALUE) }
}

fn binary_value(operator: char, left: Val, right: Val) -> Eval<Val> {
    if operator == '&' {
        let left = left.text();
        let right = right.text();
        if left.chars().count() + right.chars().count() > text::MAX_TEXT { return Err(VALUE); }
        return Ok(Val::Text(left + &right));
    }
    let (left, right) = (left.number()?, right.number()?);
    match operator {
        '+' => finite(left + right),
        '-' => finite(left - right),
        '*' => finite(left * right),
        '/' if right == 0.0 => Err(DIV0),
        '/' => finite(left / right),
        _ if left == 0.0 && right == 0.0 => Err(NUM),
        _ if left == 0.0 && right < 0.0 => Err(DIV0),
        _ => finite(left.powf(right)),
    }
}

/// 🔢 Scalar operands accepted by the retained numeric evaluator.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NumericScalar { Number(f64), Boolean(bool), Empty }

/// 🚦 Preserves the calculator's distinct numeric failure kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NumericScalarFailure { Excel(&'static str), Unresolved, Unsupported }

impl NumericScalar {
    fn calculation_value(self) -> Val { match self { Self::Number(value) => Val::Num(value), Self::Boolean(value) => Val::Bool(value), Self::Empty => Val::Empty } }
}

fn numeric_scalar_result(value: Eval<Val>) -> Result<f64, NumericScalarFailure> {
    match value {
        Ok(Val::Num(value)) => Ok(value),
        Err(Fail::Excel(value)) => Err(NumericScalarFailure::Excel(value)),
        Err(Fail::Unresolved) => Err(NumericScalarFailure::Unresolved),
        Err(Fail::Unsupported) => Err(NumericScalarFailure::Unsupported),
        _ => Err(NumericScalarFailure::Unsupported),
    }
}

/// ➗ Applies the same scalar arithmetic as the workbook calculator.
pub fn numeric_scalar_binary(operator: char, left: NumericScalar, right: NumericScalar) -> Result<f64, NumericScalarFailure> {
    if !matches!(operator, '+' | '-' | '*' | '/' | '^') { return Err(NumericScalarFailure::Unsupported); }
    numeric_scalar_result(binary_value(operator, left.calculation_value(), right.calculation_value()))
}

/// ➖ Applies the calculator's numeric sign or percent conversion.
pub fn numeric_scalar_unary(percent: bool, value: NumericScalar) -> Result<f64, NumericScalarFailure> {
    let number = value.calculation_value().number().map_err(|error| match error { Fail::Excel(value) => NumericScalarFailure::Excel(value), Fail::Unresolved => NumericScalarFailure::Unresolved, Fail::Unsupported => NumericScalarFailure::Unsupported })?;
    numeric_scalar_result(finite(if percent { number / 100.0 } else { -number }))
}

/// 🔢 Applies the workbook calculator's scalar decimal rounding without allocation.
pub(crate) fn numeric_scalar_round(mode: &str, number: f64, digits: f64) -> Result<f64, NumericScalarFailure> {
    let mode = match mode { "ROUND" => numeric::Rounding::Nearest, "ROUNDUP" => numeric::Rounding::AwayFromZero, "ROUNDDOWN" => numeric::Rounding::TowardZero, _ => return Err(NumericScalarFailure::Unsupported) };
    numeric_scalar_result(finite(numeric::decimal_round(number, digits, mode)))
}

/// 🧮️ Applies the workbook calculator's allocation-free scalar functions.
pub(crate) fn numeric_scalar_function(name: &str, values: &[f64]) -> Result<f64, NumericScalarFailure> {
    numeric_scalar_result(if matches!(name, "ERF" | "ERF.PRECISE" | "ERFC" | "ERFC.PRECISE" | "PHI" | "GAUSS") { distributions::error_function(name, values) } else { numeric::scalar_function(name, values) })
}

fn sumsq_step(sum: f64, value: f64) -> f64 { value.mul_add(value, sum) }

fn median_numeric(numbers: &mut [f64]) -> Eval<Val> {
    if numbers.is_empty() { return Err(NUM); }
    let middle = numbers.len() / 2;
    let odd = numbers.len() % 2 == 1;
    let (lower, right, _) = numbers.select_nth_unstable_by(middle, f64::total_cmp);
    if odd { finite(*right) } else {
        let left = *lower.iter().max_by(|a, b| a.total_cmp(b)).expect("even median has a lower value");
        finite(if left.signum() == right.signum() { left + (*right - left) / 2.0 } else { left / 2.0 + *right / 2.0 })
    }
}

/// 🔢 Applies the calculator's fused sum-of-squares step.
pub(crate) fn numeric_scalar_sumsq(sum: f64, value: f64) -> Result<f64, NumericScalarFailure> { numeric_scalar_result(finite(sumsq_step(sum, value))) }

/// 📊️ Selects the calculator's median from caller-owned numbers.
pub(crate) fn numeric_scalar_median(numbers: &mut [f64]) -> Result<f64, NumericScalarFailure> { numeric_scalar_result(median_numeric(numbers)) }

fn compare_value(operator: &str, left: Val, right: Val) -> Eval<Val> {
    let ordering = compare(&left, &right);
    Ok(Val::Bool(match operator {
        "=" => ordering == Ordering::Equal,
        "<>" => ordering != Ordering::Equal,
        "<" => ordering == Ordering::Less,
        ">" => ordering == Ordering::Greater,
        "<=" => ordering != Ordering::Greater,
        _ => ordering != Ordering::Less,
    }))
}

fn compare(left: &Val, right: &Val) -> Ordering {
    let rank = |value: &Val| match value {
        Val::Num(_) | Val::Empty => 0,
        Val::Text(_) => 1,
        Val::Bool(_) => 2,
    };
    match (left, right) {
        (Val::Text(a), Val::Text(b)) if a.is_ascii() && b.is_ascii() => {
            a.bytes().map(|byte| byte.to_ascii_lowercase()).cmp(b.bytes().map(|byte| byte.to_ascii_lowercase()))
        }
        (Val::Text(a), Val::Text(b)) => a.to_lowercase().cmp(&b.to_lowercase()),
        (Val::Empty, Val::Text(b)) => "".cmp(b.as_str()),
        (Val::Text(a), Val::Empty) => a.as_str().cmp(""),
        (Val::Bool(a), Val::Bool(b)) => a.cmp(b),
        (Val::Empty, Val::Bool(b)) => false.cmp(b),
        (Val::Bool(a), Val::Empty) => a.cmp(&false),
        _ => rank(left).cmp(&rank(right)).then_with(|| left.number().unwrap_or(0.0).partial_cmp(&right.number().unwrap_or(0.0)).unwrap_or(Ordering::Equal)),
    }
}

fn round_half_away(number: f64, digits: f64) -> f64 {
    numeric::decimal_round(number, digits, numeric::Rounding::Nearest)
}
//#endregion 🔖️Evaluation
