//! 🧮️ Bounded evaluation of rectangular array formulas.

use super::*;

/// 🔢️ Maximum number of cells evaluated in one synchronous array operation.
pub const MAX_ARRAY_FORMULA_CELLS: usize = 1024;
const MAX_ARRAY_FORMULA_BYTES: usize = 1024;
const MAX_ARRAY_EXPRESSION_NODES: usize = 128;

enum Vector {
    Scalar(Eval<Val>),
    Grid(Vec<Eval<Val>>),
}

impl Vector {
    fn map(self, apply: impl Fn(Eval<Val>) -> Eval<Val>) -> Self {
        match self {
            Self::Scalar(value) => Self::Scalar(apply(value)),
            Self::Grid(values) => Self::Grid(values.into_iter().map(apply).collect()),
        }
    }
}

fn unresolved(value: &Vector) -> bool {
    let missing = |value: &Eval<Val>| matches!(value, Err(Fail::Unresolved | Fail::Unsupported));
    match value {
        Vector::Scalar(value) => missing(value),
        Vector::Grid(values) => values.iter().any(missing),
    }
}

fn map_binary(left: Vector, right: Vector, f: impl Fn(Eval<Val>, Eval<Val>) -> Eval<Val>) -> Vector {
    let apply = |left: Eval<Val>, right: Eval<Val>| f(left, right);
    match (left, right) {
        (Vector::Scalar(left), Vector::Scalar(right)) => Vector::Scalar(apply(left, right)),
        (Vector::Grid(left), Vector::Scalar(right)) => Vector::Grid(left.into_iter().map(|value| apply(value, right.clone())).collect()),
        (Vector::Scalar(left), Vector::Grid(right)) => Vector::Grid(right.into_iter().map(|value| apply(left.clone(), value)).collect()),
        (Vector::Grid(left), Vector::Grid(right)) => Vector::Grid(left.into_iter().zip(right).map(|(left, right)| apply(left, right)).collect()),
    }
}

fn expression(calc: &Calc<'_>, home: usize, target: &XlsxArrayFormulaRange, rows: u32, cols: u32, expr: &Expr, remaining: &mut usize) -> Option<Vector> {
    *remaining = remaining.checked_sub(1)?;
    let in_target = |sheet: usize, first_row: u32, first_col: u32, last_row: u32, last_col: u32| {
        calc.workbook.sheets[sheet].name == target.sheet && first_row <= target.last_row && target.first_row <= last_row && first_col <= target.last_col && target.first_col <= last_col
    };
    Some(match expr {
        Expr::Num(value) => Vector::Scalar(Ok(Val::Num(*value))),
        Expr::Str(value) => Vector::Scalar(Ok(Val::Text(value.clone()))),
        Expr::Bool(value) => Vector::Scalar(Ok(Val::Bool(*value))),
        Expr::Error(error) => Vector::Scalar(Err(Fail::Excel(error))),
        Expr::Cell(cell) => {
            let sheet = cell.sheet.as_deref().map_or(Ok(home), |name| calc.sheet_index(name));
            match sheet {
                Ok(sheet) if in_target(sheet, cell.row, cell.col, cell.row, cell.col) => return None,
                Ok(sheet) => Vector::Scalar(calc.cell_value(sheet, cell.row, cell.col)),
                Err(error) => Vector::Scalar(Err(error)),
            }
        }
        Expr::Range(first, last) => {
            let sheet = first.sheet.as_deref().map_or(Ok(home), |name| calc.sheet_index(name)).ok()?;
            if last.sheet.as_deref().is_some_and(|name| calc.sheet_index(name).ok() != Some(sheet)) { return None }
            let (first_row, last_row) = (first.row.min(last.row), first.row.max(last.row));
            let (first_col, last_col) = (first.col.min(last.col), first.col.max(last.col));
            if in_target(sheet, first_row, first_col, last_row, last_col) { return None }
            let range_rows = last_row - first_row + 1;
            let range_cols = last_col - first_col + 1;
            if range_rows == 1 && range_cols == 1 { Vector::Scalar(calc.cell_value(sheet, first_row, first_col)) }
            else {
                if range_rows != rows || range_cols != cols { return None }
                Vector::Grid((first_row..=last_row).flat_map(|row| (first_col..=last_col).map(move |col| calc.cell_value(sheet, row, col))).collect())
            }
        }
        Expr::Neg(inner) => expression(calc, home, target, rows, cols, inner, remaining)?.map(|value| finite(-value?.number()?)),
        Expr::Percent(inner) => expression(calc, home, target, rows, cols, inner, remaining)?.map(|value| finite(value?.number()? / 100.0)),
        Expr::Binary(operator, left, right) => {
            let left = expression(calc, home, target, rows, cols, left, remaining)?;
            let right = expression(calc, home, target, rows, cols, right, remaining)?;
            if unresolved(&left) || unresolved(&right) { return None }
            map_binary(left, right, |left, right| {
                let left = left?;
                if *operator != '&' { left.number()?; }
                binary_value(*operator, left, right?)
            })
        }
        Expr::Compare(operator, left, right) => {
            let left = expression(calc, home, target, rows, cols, left, remaining)?;
            let right = expression(calc, home, target, rows, cols, right, remaining)?;
            if unresolved(&left) || unresolved(&right) { return None }
            map_binary(left, right, |left, right| compare_value(operator, left?, right?))
        }
        Expr::Call(name, arguments) if name == "NA" && arguments.is_empty() => Vector::Scalar(Err(NA)),
        Expr::Call(name, arguments) if matches!(name.as_str(), "ISERR" | "ISNONTEXT") => {
            let [Some(argument)] = arguments.as_slice() else { return None };
            expression(calc, home, target, rows, cols, argument, remaining)?.map(|value| information_result(name, value))
        }
        Expr::Name(_) | Expr::Call(..) | Expr::SheetSpan { .. } => return None,
    })
}

/// 🧮️ Evaluates affected groups lazily over one shared workbook index.
pub fn affected_array_formula_evaluations<'a>(before: &'a XlsxWorkbook, workbook: &'a XlsxWorkbook, old_names: &[XlsxDefinedName], names: &'a [XlsxDefinedName], arrays: &'a [XlsxArrayFormulaRange]) -> impl Iterator<Item = (usize, Option<Vec<XlsxCellValue>>)> + 'a {
    let mut cursor = if arrays.is_empty() { None } else {
        let mut index = XlsxCalculationIndex::new(before, workbook);
        while !index.is_complete() { index.advance(); }
        Some(XlsxCalculationCursor::after_edit(index, old_names, names, arrays, &[], true).expect("completed calculation index"))
    };
    std::iter::from_fn(move || loop {
        match cursor.as_mut()?.advance() {
            XlsxCalculationStep::Array { index, cache } => return Some((index, cache)),
            XlsxCalculationStep::Skipped => {},
            XlsxCalculationStep::Complete => return None,
            XlsxCalculationStep::Scalar { .. } => unreachable!("array calculation cursor"),
        }
    })
}

/// 🧮️ Evaluates every cell of a supported array group, or returns no partial results.
pub fn evaluate_array_formula_after_edit(before: &XlsxWorkbook, workbook: &XlsxWorkbook, old_names: &[XlsxDefinedName], names: &[XlsxDefinedName], arrays: &[XlsxArrayFormulaRange], index: usize) -> Option<Vec<XlsxCellValue>> {
    arrays.get(index)?;
    evaluate_with_calc(&Calc::after_edit(before, workbook, old_names, names, arrays, &[]), index)
}

pub(super) fn evaluate_with_calc(calc: &Calc<'_>, index: usize) -> Option<Vec<XlsxCellValue>> {
    let target = calc.arrays.get(index)?;
    let workbook = calc.workbook;
    if target.first_row == 0 || target.last_row > XLSX_MAX_ROW || target.last_col > XLSX_MAX_COLUMN { return None }
    let rows = target.last_row.checked_sub(target.first_row)?.checked_add(1)?;
    let cols = target.last_col.checked_sub(target.first_col)?.checked_add(1)?;
    let count = usize::try_from(u64::from(rows) * u64::from(cols)).ok()?;
    if count > MAX_ARRAY_FORMULA_CELLS { return None }
    let home = workbook.sheets.iter().position(|sheet| sheet.name == target.sheet)?;
    let anchor = workbook.sheets[home].cells.iter().find(|cell| cell.row == target.first_row && cell.col == target.first_col)?;
    let XlsxCellValue::Formula { expr, .. } = &anchor.value else { return None };
    if expr.len() > MAX_ARRAY_FORMULA_BYTES { return None }
    let parsed = parse_formula(expr)?;
    let mut remaining = MAX_ARRAY_EXPRESSION_NODES;
    let result = match expression(calc, home, target, rows, cols, &parsed, &mut remaining)? {
        Vector::Scalar(value) => vec![value; count],
        Vector::Grid(values) if values.len() == count => values,
        Vector::Grid(_) => return None,
    };
    result.into_iter().map(|value| match value {
        Ok(value) => Some(value.into_cached()),
        Err(Fail::Excel(error)) => Some(XlsxCellValue::Error(error.into())),
        Err(Fail::Unresolved | Fail::Unsupported) => None,
    }).collect()
}
