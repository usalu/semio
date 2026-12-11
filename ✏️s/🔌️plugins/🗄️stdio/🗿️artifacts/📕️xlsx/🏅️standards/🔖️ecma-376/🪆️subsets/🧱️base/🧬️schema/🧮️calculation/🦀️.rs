//! 🧮️ Spreadsheet formula calculation over the projected workbook. The evaluator implements a subset of Excel's formula language.

use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxCellValue, XlsxWorkbook};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::XlsxDefinedName;
use semio_s_artifact_stdio_xlsx_base_vocabulary::{XLSX_MAX_COLUMN, XLSX_MAX_ROW};
use semio_s_artifact_stdio_xlsx_base_vocabulary::formula::{Cell, Expr, ERROR_LITERALS, parse_formula, stable_defined_expression};
use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap, HashSet};

#[path = "📋️array-calculation/🦀️.rs"]
mod array_calculation;
mod cursor;
pub use cursor::{XlsxCalculationCursor, XlsxCalculationIndex, XlsxCalculationStep};
pub use array_calculation::{affected_array_formula_evaluations, evaluate_array_formula_after_edit, MAX_ARRAY_FORMULA_CELLS};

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
}

/// 🧮️ Calculates scalar formulas and identifies array groups requiring atomic invalidation.
pub fn recalculate_after_edit_with_arrays(before: &XlsxWorkbook, workbook: &XlsxWorkbook, old_names: &[XlsxDefinedName], names: &[XlsxDefinedName], arrays: &[XlsxArrayFormulaRange]) -> (Vec<XlsxCacheUpdate>, Vec<usize>, bool) {
    let (updates, affected, incomplete) = recalculate_after_edit_with_refreshed_arrays(before, workbook, old_names, names, arrays, &[]);
    let incomplete = incomplete || !affected.is_empty();
    (updates, affected, incomplete)
}

/// 🎯️ Finds the array groups that require new caches without evaluating unrelated scalar formulas.
pub fn affected_array_formulas(before: &XlsxWorkbook, workbook: &XlsxWorkbook, old_names: &[XlsxDefinedName], names: &[XlsxDefinedName], arrays: &[XlsxArrayFormulaRange]) -> Vec<usize> {
    if arrays.is_empty() { return Vec::new(); }
    Calc::after_edit(before, workbook, old_names, names, arrays, &[]).affected_arrays()
}

/// 🔄️ Recalculates scalar dependents against fully refreshed groups and reports remaining stale groups separately.
pub fn recalculate_after_edit_with_refreshed_arrays(before: &XlsxWorkbook, workbook: &XlsxWorkbook, old_names: &[XlsxDefinedName], names: &[XlsxDefinedName], arrays: &[XlsxArrayFormulaRange], refreshed: &[usize]) -> (Vec<XlsxCacheUpdate>, Vec<usize>, bool) {
    let mut index = XlsxCalculationIndex::new(before, workbook);
    while !index.is_complete() { index.advance(); }
    let mut cursor = XlsxCalculationCursor::after_edit(index, old_names, names, arrays, refreshed, false).expect("completed calculation index");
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
}

impl<'a> Calc<'a> {
    fn new(workbook: &'a XlsxWorkbook) -> Self {
        Self::with_context(workbook, None, &[], false, &[], &[])
    }

    fn after_edit(before: &'a XlsxWorkbook, workbook: &'a XlsxWorkbook, old_names: &[XlsxDefinedName], names: &'a [XlsxDefinedName], arrays: &'a [XlsxArrayFormulaRange], refreshed: &'a [usize]) -> Self {
        let unchanged_bindings = old_names == names && before.sheets.iter().map(|sheet| &sheet.name).eq(workbook.sheets.iter().map(|sheet| &sheet.name));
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
        Self { workbook, before, names, unchanged_bindings, arrays, refreshed, cells, before_cells, memo: RefCell::default(), visiting: RefCell::default(), visiting_names: RefCell::default() }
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
            Expr::Call(name, arguments) => matches!(name.as_str(), "ISBLANK" | "ISNUMBER" | "ISTEXT" | "ISNONTEXT" | "ISLOGICAL" | "ISERROR" | "ISERR" | "ISNA" | "NA" | "MEDIAN" | "LARGE" | "SMALL" | "SUM" | "PRODUCT" | "AVERAGE" | "MIN" | "MAX" | "COUNT" | "COUNTA" | "COUNTBLANK" | "IF" | "IFERROR" | "AND" | "OR" | "NOT" | "ABS" | "ROUND" | "LEN" | "UPPER" | "LOWER" | "CONCAT" | "CONCATENATE") && arguments.iter().flatten().all(|expr| self.unchanged_expr(before, home, expr, visiting, depth + 1)),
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
                Some(parsed) => self.scalar(sheet, &parsed),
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
        if self.array_at(sheet, row, col).is_some() { return self.formula_value(sheet, row, col) }
        Ok(match stored {
            None | Some(XlsxCellValue::Empty) => Val::Empty,
            Some(XlsxCellValue::Number(number)) => Val::Num(*number),
            Some(XlsxCellValue::SharedString(index)) => Val::Text(self.shared(*index)),
            Some(XlsxCellValue::InlineString(text)) => Val::Text(text.clone()),
            Some(XlsxCellValue::Boolean(flag)) => Val::Bool(*flag),
            Some(XlsxCellValue::Error(error)) => return Err(ERROR_LITERALS.into_iter().find(|literal| literal.eq_ignore_ascii_case(error)).map(Fail::Excel).unwrap_or(Fail::Unsupported)),
            Some(XlsxCellValue::Formula { .. }) => return self.formula_value(sheet, row, col),
        })
    }

    fn area_entries<'b>(cells: &'b BTreeMap<(u32, u32), &'a XlsxCellValue>, rows: (u32, u32), cols: (u32, u32)) -> impl Iterator<Item = ((u32, u32), &'a XlsxCellValue)> + 'b {
        cells.range((rows.0, cols.0)..=(rows.1, cols.1)).filter_map(move |(&(row, col), &value)| (cols.0..=cols.1).contains(&col).then_some(((row, col), value)))
    }

    fn area_cells(&self, sheet: usize, rows: (u32, u32), cols: (u32, u32)) -> impl Iterator<Item = (Option<&XlsxCellValue>, Eval<Val>)> + use<'_, 'a> {
        let missing_array_cache = self.arrays.iter().filter(|group| group.sheet == self.workbook.sheets[sheet].name && group.first_row <= rows.1 && rows.0 <= group.last_row && group.first_col <= cols.1 && cols.0 <= group.last_col).any(|group| {
            let first_row = rows.0.max(group.first_row);
            let last_row = rows.1.min(group.last_row);
            let first_col = cols.0.max(group.first_col);
            let last_col = cols.1.min(group.last_col);
            let area = u64::from(last_row - first_row + 1) * u64::from(last_col - first_col + 1);
            !self.array_stable(sheet, group) || (Self::area_entries(&self.cells[sheet], (first_row, last_row), (first_col, last_col)).count() as u64) < area
        });
        Self::area_entries(&self.cells[sheet], rows, cols)
            .map(move |((row, col), stored)| (Some(stored), self.stored_cell_value(sheet, row, col, Some(stored))))
            .chain(missing_array_cache.then_some((None, Err(Fail::Unresolved))))
    }

    fn reference_area(&self, home: usize, expr: &Expr) -> Eval<Area> {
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
        let number = |expr: &Expr| self.scalar(home, expr).and_then(|value| value.number());
        match expr {
            Expr::Num(number) => Ok(Val::Num(*number)),
            Expr::Str(text) => Ok(Val::Text(text.clone())),
            Expr::Bool(flag) => Ok(Val::Bool(*flag)),
            Expr::Error(error) => Err(Fail::Excel(error)),
            Expr::Name(_) | Expr::Cell(_) | Expr::Range(..) | Expr::SheetSpan { .. } => self.operand(home, expr).and_then(|operand| self.value_of(operand)),
            Expr::Neg(inner) => finite(-number(inner)?),
            Expr::Percent(inner) => finite(number(inner)? / 100.0),
            Expr::Binary('&', left, right) => binary_value('&', self.scalar(home, left)?, self.scalar(home, right)?),
            Expr::Binary(operator, left, right) => {
                let left = self.scalar(home, left)?;
                left.number()?;
                binary_value(*operator, left, self.scalar(home, right)?)
            }
            Expr::Compare(operator, left, right) => compare_value(operator, self.scalar(home, left)?, self.scalar(home, right)?),
            Expr::Call(name, arguments) => self.call(home, name, arguments),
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
        for argument in arguments {
            match argument.as_ref().map(|expr| self.operand(home, expr)).transpose()? {
                None => {}
                Some(Operand::Value(value)) => joined += &value.text(),
                Some(Operand::Area(area)) => {
                    for value in self.area_values(area) {
                        joined += &value?.text();
                    }
                }
            }
        }
        Ok(joined)
    }

    fn fold_booleans(&self, home: usize, arguments: &[Option<Expr>], conjunction: bool) -> Eval<Val> {
        let mut result = None;
        let mut include = |flag| {
            let current = result.unwrap_or(conjunction);
            result = Some(if conjunction { current && flag } else { current || flag });
        };
        for argument in arguments {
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
            "ISBLANK" | "ISNUMBER" | "ISTEXT" | "ISNONTEXT" | "ISLOGICAL" | "ISERROR" | "ISERR" | "ISNA" => {
                arity(1, 1)?;
                self.information(home, name, arguments[0].as_ref().ok_or(Fail::Unsupported)?)
            }
            "NA" => { arity(0, 0)?; Err(NA) }
            "SUM" => finite(self.fold_numbers(home, arguments, -0.0, |sum, value| sum + value)?),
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
                let mut numbers = match arguments[0].as_ref().map(|expr| self.operand(home, expr)).transpose()? {
                    Some(Operand::Area(area)) if area.first_sheet == area.last_sheet => self.area_values(area).filter_map(|value| match value { Ok(Val::Num(number)) => Some(Ok(number)), Ok(_) => None, Err(error) => Some(Err(error)) }).collect::<Eval<Vec<_>>>()?,
                    Some(Operand::Area(_)) => return Err(Fail::Unsupported),
                    Some(Operand::Value(Val::Num(number))) => vec![number],
                    _ => return Err(Fail::Unsupported),
                };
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
                if numbers.is_empty() { return Err(NUM); }
                let middle = numbers.len() / 2;
                let odd = numbers.len() % 2 == 1;
                let (lower, right, _) = numbers.select_nth_unstable_by(middle, f64::total_cmp);
                if odd { finite(*right) } else {
                    let left = *lower.iter().max_by(|a, b| a.total_cmp(b)).expect("even median has a lower value");
                    finite(if left.signum() == right.signum() { left + (*right - left) / 2.0 } else { left / 2.0 + *right / 2.0 })
                }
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
            "IFERROR" => {
                arity(2, 2)?;
                match self.argument(home, arguments, 0) {
                    Err(Fail::Excel(_)) => self.argument(home, arguments, 1),
                    other => other,
                }
            }
            "AND" | "OR" => self.fold_booleans(home, arguments, name == "AND"),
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
                Ok(Val::Num(round_half_away(self.argument(home, arguments, 0)?.number()?, self.argument(home, arguments, 1)?.number()?.trunc())))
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
            _ => Err(Fail::Unsupported),
        }
    }
}

fn binary_value(operator: char, left: Val, right: Val) -> Eval<Val> {
    if operator == '&' { return Ok(Val::Text(left.text() + &right.text())) }
    let (left, right) = (left.number()?, right.number()?);
    match operator {
        '+' => finite(left + right),
        '-' => finite(left - right),
        '*' => finite(left * right),
        '/' if right == 0.0 => Err(DIV0),
        '/' => finite(left / right),
        _ if left == 0.0 && right == 0.0 => Err(NUM),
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
    let (left, right) = match (left, right) {
        (Val::Empty, Val::Text(_)) => (Val::Text(String::new()), right.clone()),
        (Val::Text(_), Val::Empty) => (left.clone(), Val::Text(String::new())),
        (Val::Empty, Val::Bool(_)) => (Val::Bool(false), right.clone()),
        (Val::Bool(_), Val::Empty) => (left.clone(), Val::Bool(false)),
        _ => (left.clone(), right.clone()),
    };
    rank(&left).cmp(&rank(&right)).then_with(|| match (&left, &right) {
        (Val::Text(a), Val::Text(b)) => a.to_lowercase().cmp(&b.to_lowercase()),
        (Val::Bool(a), Val::Bool(b)) => a.cmp(b),
        _ => left.number().unwrap_or(0.0).partial_cmp(&right.number().unwrap_or(0.0)).unwrap_or(Ordering::Equal),
    })
}

fn round_half_away(number: f64, digits: f64) -> f64 {
    if number == 0.0 || !number.is_finite() {
        return number;
    }
    let scientific = format!("{:e}", number.abs());
    let (mantissa, exponent) = scientific.split_once('e').unwrap_or((&scientific, "0"));
    let digits_text: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    let point = i128::from(exponent.parse::<i64>().unwrap_or(0)) + 1;
    let keep = point + i128::from(digits as i64);
    if keep >= digits_text.len() as i128 {
        return number;
    }
    let kept: u128 = if keep <= 0 { 0 } else { digits_text[..keep as usize].parse().unwrap_or(0) };
    let up = keep >= 0 && digits_text.as_bytes()[keep as usize] >= b'5';
    let magnitude = format!("{}e{}", kept + u128::from(up), -i128::from(digits as i64)).parse::<f64>().unwrap_or(0.0);
    magnitude.copysign(number)
}
//#endregion 🔖️Evaluation
