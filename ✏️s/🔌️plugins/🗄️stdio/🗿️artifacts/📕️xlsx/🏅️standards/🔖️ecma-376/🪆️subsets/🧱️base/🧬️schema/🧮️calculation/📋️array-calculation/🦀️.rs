//! 🧮️ Bounded evaluation of rectangular array formulas.

use super::*;

mod shape;

/// 🔢️ Maximum number of cells evaluated in one synchronous array operation.
pub const MAX_ARRAY_FORMULA_CELLS: usize = 1024;
const MAX_ARRAY_FORMULA_BYTES: usize = 1024;
const MAX_ARRAY_EXPRESSION_NODES: usize = 128;
const MAX_SPILL_PLAN_WORK: usize = 98_304;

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
        Expr::Omitted => Vector::Scalar(Err(NA)),
        Expr::Array { rows: literal_rows, cols: literal_cols, values } => {
            if literal_rows.checked_mul(*literal_cols)? != values.len() { return None; }
            if *literal_rows == 1 && *literal_cols == 1 { Vector::Scalar(literal_value(values.first()?)) }
            else {
                if *literal_rows != rows as usize || *literal_cols != cols as usize { return None; }
                calc.spend(values.len()).ok()?;
                Vector::Grid(values.iter().map(literal_value).collect())
            }
        }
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
        Expr::Call(name, arguments) if shape::supported(name) => {
            let context = shape::ShapeContext { calc, home, target, rows, cols };
            match context.evaluate(name, arguments, remaining) {
                Ok(matrix) => Vector::Grid(matrix.fit(rows, cols)?),
                Err(Fail::Excel(error)) => Vector::Scalar(Err(Fail::Excel(error))),
                Err(Fail::Unresolved | Fail::Unsupported) => return None,
            }
        }
        Expr::Call(name, arguments) if name == "NA" && arguments.is_empty() => Vector::Scalar(Err(NA)),
        Expr::Call(name, arguments) if name != "NA" && super::functions::function(name).is_some_and(|entry| entry.array_formula) => {
            let [Some(argument)] = arguments.as_slice() else { return None };
            expression(calc, home, target, rows, cols, argument, remaining)?.map(|value| information_result(name, value))
        }
        Expr::Name(_) | Expr::Call(..) | Expr::Invoke(..) | Expr::SheetSpan { .. } => return None,
    })
}

/// 📐️ A bounded draft array's shape, values, or reason it cannot be planned.
#[derive(Clone, Debug, PartialEq)]
pub enum XlsxSpillPlan {
    Ready { rows: u32, cols: u32, values: Vec<XlsxCellValue> },
    Blocked { cell: Option<(u32, u32)> },
    Error(String),
    NotArray,
    Unsupported,
}

fn definitely_scalar(expr: &Expr, depth: usize) -> bool {
    if depth >= MAX_ARRAY_EXPRESSION_NODES { return false; }
    match expr {
        Expr::Num(_) | Expr::Str(_) | Expr::Bool(_) | Expr::Error(_) | Expr::Cell(_) => true,
        Expr::Neg(inner) | Expr::Percent(inner) => definitely_scalar(inner, depth + 1),
        Expr::Binary(_, left, right) | Expr::Compare(_, left, right) => definitely_scalar(left, depth + 1) && definitely_scalar(right, depth + 1),
        _ => false,
    }
}

struct SpillFootprint<'a, 'book> {
    calc: &'a Calc<'book>,
    home: usize,
    rows: (u32, u32),
    cols: (u32, u32),
}

impl SpillFootprint<'_, '_> {
    fn reference_overlaps(&self, expression: &Expr) -> bool {
        self.calc.reference_area(self.home, expression).map_or(true, |area| {
            area.first_sheet <= self.home && self.home <= area.last_sheet &&
                area.rows.0 <= self.rows.1 && self.rows.0 <= area.rows.1 &&
                area.cols.0 <= self.cols.1 && self.cols.0 <= area.cols.1
        })
    }

    fn overlaps<'expr>(&self, expression: &'expr Expr, depth: usize, locals: &mut Vec<&'expr str>) -> bool {
        if depth >= MAX_ARRAY_EXPRESSION_NODES || self.calc.spend(1).is_err() { return true; }
        let next = depth + 1;
        match expression {
            Expr::Cell(_) | Expr::Range(..) | Expr::SheetSpan { .. } => self.reference_overlaps(expression),
            Expr::Name(name) => {
                if locals.iter().any(|local| local.eq_ignore_ascii_case(name)) { return false; }
                self.calc.definition(self.home, name)
                    .and_then(|definition| parse_formula(definition.expression.trim_start_matches('=')))
                    .map_or(true, |defined| self.overlaps(&defined, next, &mut Vec::new()))
            }
            Expr::Neg(inner) | Expr::Percent(inner) => self.overlaps(inner, next, locals),
            Expr::Binary(_, left, right) | Expr::Compare(_, left, right) => self.overlaps(left, next, locals) || self.overlaps(right, next, locals),
            Expr::Call(name, arguments) if name == "LET" || name == "LAMBDA" => self.bound_call(name, arguments, next, locals),
            Expr::Call(name, arguments) => {
                matches!(name.as_str(), "OFFSET" | "INDIRECT" | "ANCHORARRAY") && self.reference_overlaps(expression) ||
                    arguments.iter().enumerate().any(|(index, argument)| argument.as_ref().is_some_and(|expr| !super::is_eta_reducer(name, index, expr) && self.overlaps(expr, next, locals)))
            }
            Expr::Invoke(callee, arguments) => self.overlaps(callee, next, locals) || arguments.iter().flatten().any(|expr| self.overlaps(expr, next, locals)),
            _ => false,
        }
    }

    fn bound_call<'expr>(&self, name: &str, arguments: &'expr [Option<Expr>], depth: usize, locals: &mut Vec<&'expr str>) -> bool {
        let Some((Some(body), parameters)) = arguments.split_last() else { return true };
        let retained = locals.len();
        let overlaps = if name == "LAMBDA" {
            let invalid = parameters.iter().any(|parameter| match parameter {
                Some(Expr::Name(name)) => { locals.push(name); false }
                _ => true,
            });
            invalid || self.overlaps(body, depth, locals)
        } else {
            let mut bindings = parameters.chunks_exact(2);
            let invalid = !bindings.remainder().is_empty() || bindings.any(|binding| match binding {
                [Some(Expr::Name(name)), Some(init)] if !self.overlaps(init, depth, locals) => { locals.push(name); false }
                _ => true,
            });
            invalid || self.overlaps(body, depth, locals)
        };
        locals.truncate(retained);
        overlaps
    }
}

/// 🔎️ Identifies a call that can produce an explicitly shaped worksheet result.
pub fn is_shaped_worksheet_function(name: &str) -> bool {
    shape::supported(name)
}

/// 🌊 Plans a draft spill against projected cell content; physical vacancy and revision remain authoritative at array creation.
pub fn plan_spill(workbook: &XlsxWorkbook, names: &[XlsxDefinedName], arrays: &[XlsxArrayFormulaRange], sheet: &str, row: u32, col: u32, formula: &str) -> XlsxSpillPlan {
    plan_spill_location(workbook, names, arrays, sheet, row, col, formula, None)
}

/// 📐️ Plans a resized rectangle while reserving the existing dynamic owner and refusing references to its stale members.
pub fn plan_existing_spill(workbook: &XlsxWorkbook, names: &[XlsxDefinedName], group: &XlsxArrayFormulaRange, formula: &str) -> XlsxSpillPlan {
    if !group.dynamic { return XlsxSpillPlan::Unsupported; }
    let mut group = group.clone();
    group.unchanged = false;
    plan_spill_location(workbook, names, std::slice::from_ref(&group), &group.sheet, group.first_row, group.first_col, formula, Some(&group))
}

fn plan_spill_location(workbook: &XlsxWorkbook, names: &[XlsxDefinedName], arrays: &[XlsxArrayFormulaRange], sheet: &str, row: u32, col: u32, formula: &str, replacing: Option<&XlsxArrayFormulaRange>) -> XlsxSpillPlan {
    if row == 0 || row > XLSX_MAX_ROW || col > XLSX_MAX_COLUMN || formula.len() > MAX_ARRAY_FORMULA_BYTES || workbook.sheets.len() > 64 || workbook.sheets.iter().map(|sheet| sheet.cells.len()).sum::<usize>() > 10_000 { return XlsxSpillPlan::Unsupported; }
    let Some(home) = workbook.sheets.iter().position(|candidate| candidate.name.eq_ignore_ascii_case(sheet)) else { return XlsxSpillPlan::Unsupported };
    let Some(expression) = parse_formula(formula.trim_start_matches('=')) else { return XlsxSpillPlan::Unsupported };
    match &expression {
        Expr::Array { .. } => {}
        Expr::Call(name, _) if shape::supported(name) => {}
        other => return if definitely_scalar(other, 0) { XlsxSpillPlan::NotArray } else { XlsxSpillPlan::Unsupported },
    }
    let other_array = |group: &XlsxArrayFormulaRange| !replacing.is_some_and(|owner| std::ptr::eq(owner, group));
    if arrays.iter().any(|group| other_array(group) && group.sheet.eq_ignore_ascii_case(sheet) && group.first_row <= row && row <= group.last_row && group.first_col <= col && col <= group.last_col) { return XlsxSpillPlan::Blocked { cell: Some((row, col)) }; }
    let target = XlsxArrayFormulaRange { sheet: workbook.sheets[home].name.clone(), first_row: row, first_col: col, last_row: row, last_col: col, unchanged: false, dynamic: false };
    let mut calc = if arrays.iter().any(|group| group.unchanged) {
        Calc::after_edit(workbook, workbook, names, names, arrays, &[])
    } else {
        Calc::with_context(workbook, None, names, false, arrays, &[])
    };
    calc.budget = Some(EvaluationBudget::new(MAX_SPILL_PLAN_WORK));
    calc.origin.get_mut().push((row, col));
    let mut remaining = MAX_ARRAY_EXPRESSION_NODES;
    let context = shape::ShapeContext { calc: &calc, home, target: &target, rows: 1, cols: 1 };
    let (rows, cols, values) = match &expression {
        Expr::Array { rows, cols, values } if rows.checked_mul(*cols) == Some(values.len()) && !values.is_empty() => {
            (*rows, *cols, values.iter().map(literal_value).collect())
        }
        Expr::Call(name, arguments) => match context.evaluate(name, arguments, &mut remaining) {
            Ok(matrix) => matrix.into_parts(),
            Err(Fail::Excel(error)) => return XlsxSpillPlan::Error(error.into()),
            Err(Fail::Unresolved | Fail::Unsupported) => return XlsxSpillPlan::Unsupported,
        },
        _ => return XlsxSpillPlan::Unsupported,
    };
    let Some(last_row) = row.checked_add(rows as u32 - 1).filter(|last| *last <= XLSX_MAX_ROW) else { return XlsxSpillPlan::Blocked { cell: None } };
    let Some(last_col) = col.checked_add(cols as u32 - 1).filter(|last| *last <= XLSX_MAX_COLUMN) else { return XlsxSpillPlan::Blocked { cell: None } };
    let footprint = SpillFootprint { calc: &calc, home, rows: (row, last_row), cols: (col, last_col) };
    if footprint.overlaps(&expression, 0, &mut Vec::new()) { return XlsxSpillPlan::Unsupported; }
    if let Some(group) = arrays.iter().find(|group| other_array(group) && group.sheet.eq_ignore_ascii_case(sheet) && group.first_row <= last_row && row <= group.last_row && group.first_col <= last_col && col <= group.last_col) {
        return XlsxSpillPlan::Blocked { cell: Some((row.max(group.first_row), col.max(group.first_col))) };
    }
    for ((cell_row, cell_col), value) in Calc::area_entries(&calc.cells[home], (row, last_row), (col, last_col)) {
        let owned = replacing.is_some_and(|group| cell_row <= group.last_row && cell_col <= group.last_col);
        if !owned && (cell_row, cell_col) != (row, col) && !matches!(value, XlsxCellValue::Empty) { return XlsxSpillPlan::Blocked { cell: Some((cell_row, cell_col)) }; }
    }
    let mut output = Vec::with_capacity(values.len());
    for value in values {
        output.push(match value { Ok(value) => value.into_cached(), Err(Fail::Excel(error)) => XlsxCellValue::Error(error.into()), Err(Fail::Unresolved | Fail::Unsupported) => return XlsxSpillPlan::Unsupported });
    }
    XlsxSpillPlan::Ready { rows: rows as u32, cols: cols as u32, values: output }
}

fn argument_context<'a, 'book>(calc: &'a Calc<'book>, home: usize, target: &'a XlsxArrayFormulaRange) -> shape::ShapeContext<'a, 'book> {
    shape::ShapeContext { calc, home, target, rows: 1, cols: 1 }
}

fn argument_target(calc: &Calc<'_>, home: usize) -> XlsxArrayFormulaRange {
    let (row, col) = calc.origin.borrow().last().copied().unwrap_or((0, 0));
    XlsxArrayFormulaRange { sheet: calc.workbook.sheets[home].name.clone(), first_row: row, first_col: col, last_row: row, last_col: col, unchanged: false, dynamic: false }
}

pub(super) fn worksheet_array_values(calc: &Calc<'_>, home: usize, expression: &Expr) -> Eval<(usize, usize, Vec<Eval<Val>>)> {
    let target = argument_target(calc, home);
    let mut remaining = MAX_ARRAY_EXPRESSION_NODES;
    Ok(argument_context(calc, home, &target).input(expression, &mut remaining)?.into_parts())
}

pub(super) fn lambda_reduce(calc: &Calc<'_>, home: usize, arguments: &[Option<Expr>]) -> Eval<Val> {
    let target = argument_target(calc, home);
    let mut remaining = MAX_ARRAY_EXPRESSION_NODES;
    argument_context(calc, home, &target).reduce(arguments, &mut remaining)
}

pub(super) fn matrix_determinant(calc: &Calc<'_>, home: usize, arguments: &[Option<Expr>]) -> Eval<Val> {
    let target = argument_target(calc, home);
    let mut remaining = MAX_ARRAY_EXPRESSION_NODES;
    argument_context(calc, home, &target).determinant(arguments, &mut remaining)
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
    calc.origin.borrow_mut().push((target.first_row, target.first_col));
    let evaluated = expression(calc, home, target, rows, cols, &parsed, &mut remaining);
    calc.origin.borrow_mut().pop();
    let result = match evaluated? {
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
