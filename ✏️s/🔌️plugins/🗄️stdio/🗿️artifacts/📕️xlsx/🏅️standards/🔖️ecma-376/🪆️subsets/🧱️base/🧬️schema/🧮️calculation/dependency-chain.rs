//! 🔗 Evaluates formula dependency expressions with explicit frames.

use super::{Calc, Cell, Eval, Expr, Fail, Val, XlsxCellValue, parse_formula};

type Position = (usize, u32, u32);

/// 🚪 Decides which later operands a prepared operand admits.
enum Rule {
    Number(Expr),
    Value(Expr),
    Argument(Vec<Option<Expr>>),
    Condition(Vec<Option<Expr>>),
    Recover(Expr),
}

/// 🪜 One pending preparation of an expression's formula dependencies.
enum Step {
    Prepare(Expr),
    Arguments(Vec<Option<Expr>>),
    Gate(Expr, Rule),
}

struct FormulaFrame<'a> {
    key: Position,
    expression: Option<Expr>,
    cached: Option<&'a XlsxCellValue>,
    steps: Vec<Step>,
    queue: Vec<Position>,
}

const DEPENDENCY_FUNCTIONS: &[&str] = &[
    "ISBLANK", "ISNUMBER", "ISTEXT", "ISNONTEXT", "ISLOGICAL", "ISERROR", "ISERR", "ISNA", "SUM", "SUMPRODUCT", "PRODUCT", "AVERAGE", "LARGE", "SMALL", "MEDIAN", "MIN", "MAX",
    "COUNT", "COUNTA", "COUNTBLANK", "COUNTIF", "COUNTIFS", "SUMIF", "AVERAGEIF", "SUMIFS", "AVERAGEIFS", "IF", "IFERROR", "AND", "OR", "NOT", "ABS", "ROUND", "LEN", "UPPER", "LOWER",
    "CONCAT", "CONCATENATE",
];

impl<'a> Calc<'a> {
    /// 🧮 Claims a chain of formula cells before unwinding through the existing evaluator.
    pub(super) fn calculate_formula_chain(&self, key: Position) -> Eval<Val> {
        if !self.visiting.borrow_mut().insert(key) {
            return Err(Fail::Unresolved);
        }
        let Some(mut current) = self.formula_frame(key) else {
            return self.finish_formula(key, Err(Fail::Unresolved));
        };
        let mut pending = Vec::new();
        loop {
            if let Some(next) = current.next_dependency(self) {
                pending.push(current);
                current = next;
                continue;
            }
            let result = self.evaluate_claimed_formula(current);
            let Some(frame) = pending.pop() else { return result };
            current = frame;
        }
    }

    fn next_formula(&self, key: Position) -> Option<FormulaFrame<'a>> {
        if self.memo.borrow().contains_key(&key) || self.visiting.borrow().contains(&key)
            || self.array_at(key.0, key.1, key.2).is_some() {
            return None;
        }
        let frame = self.formula_frame(key)?;
        self.visiting.borrow_mut().insert(key);
        Some(frame)
    }

    fn formula_frame(&self, key: Position) -> Option<FormulaFrame<'a>> {
        let (sheet, row, col) = key;
        let XlsxCellValue::Formula { expr, cached } = self.cells[sheet].get(&(row, col)).copied()? else { return None; };
        if expr.trim().is_empty() { return None; }
        let expression = parse_formula(expr);
        let steps = expression.iter().cloned().map(Step::Prepare).collect();
        Some(FormulaFrame { key, expression, cached: cached.as_deref(), steps, queue: Vec::new() })
    }

    fn evaluate_claimed_formula(&self, FormulaFrame { key, expression, cached, .. }: FormulaFrame<'_>) -> Eval<Val> {
        let (sheet, row, col) = key;
        let result = expression.as_ref().ok_or(Fail::Unsupported).and_then(|parsed| self.scalar(sheet, parsed))
            .or_else(|failure| {
                if failure == Fail::Unsupported && self.cache_is_unchanged(sheet, row, col) {
                    cached.map_or(Err(failure), |value| self.cached_value(value))
                } else { Err(failure) }
            });
        self.finish_formula(key, result)
    }

    fn finish_formula(&self, key: Position, result: Eval<Val>) -> Eval<Val> {
        self.visiting.borrow_mut().remove(&key);
        self.memo.borrow_mut().insert(key, result.clone());
        result
    }

    fn cell_position(&self, home: usize, cell: &Cell) -> Option<Position> {
        let sheet = cell.sheet.as_deref().map_or(Ok(home), |name| self.sheet_index(name)).ok()?;
        Some((sheet, cell.row, cell.col))
    }

    fn formula_positions(&self, home: usize, expression: &Expr) -> Vec<Position> {
        let Ok(area) = self.reference_area(home, expression) else { return Vec::new() };
        let mut positions = Vec::new();
        for sheet in area.first_sheet..=area.last_sheet {
            for ((row, col), value) in Self::area_entries(&self.cells[sheet], area.rows, area.cols) {
                if matches!(value, XlsxCellValue::Formula { .. }) { positions.push((sheet, row, col)); }
            }
        }
        positions.reverse();
        positions
    }

    fn depends(&self, home: usize, expression: &Expr) -> bool {
        match expression {
            Expr::Cell(cell) => self.cell_position(home, cell).is_some_and(|(sheet, row, col)| matches!(self.cells[sheet].get(&(row, col)), Some(XlsxCellValue::Formula { .. }))),
            Expr::Range(..) | Expr::SheetSpan { .. } => !self.formula_positions(home, expression).is_empty(),
            Expr::Name(_) => true,
            Expr::Neg(inner) | Expr::Percent(inner) => self.depends(home, inner),
            Expr::Binary(_, left, right) | Expr::Compare(_, left, right) => self.depends(home, left) || self.depends(home, right),
            Expr::Call(_, arguments) => arguments.iter().flatten().any(|argument| self.depends(home, argument)),
            Expr::Num(_) | Expr::Str(_) | Expr::Bool(_) | Expr::Error(_) => false,
        }
    }

    fn admits(&self, home: usize, gate: &Expr, rule: &Rule) -> Option<Step> {
        match rule {
            Rule::Number(next) => self.scalar(home, gate).and_then(|value| value.number()).ok().map(|_| Step::Prepare(next.clone())),
            Rule::Value(next) => self.scalar(home, gate).ok().map(|_| Step::Prepare(next.clone())),
            Rule::Argument(rest) => self.operand(home, gate).ok().map(|_| Step::Arguments(rest.clone())),
            Rule::Condition(arguments) => {
                let truth = self.scalar(home, gate).and_then(|value| value.boolean()).ok()?;
                arguments.get(if truth { 1 } else { 2 }).cloned().flatten().map(Step::Prepare)
            }
            Rule::Recover(next) => matches!(self.scalar(home, gate), Err(Fail::Excel(_))).then(|| Step::Prepare(next.clone())),
        }
    }
}

impl<'a> FormulaFrame<'a> {
    fn next_dependency(&mut self, calc: &Calc<'a>) -> Option<FormulaFrame<'a>> {
        let home = self.key.0;
        loop {
            while let Some(position) = self.queue.pop() {
                if let Some(frame) = calc.next_formula(position) { return Some(frame); }
            }
            match self.steps.pop()? {
                Step::Prepare(expression) => self.prepare(calc, home, expression),
                Step::Arguments(mut arguments) => {
                    if arguments.is_empty() { continue; }
                    let argument = arguments.remove(0);
                    match argument {
                        Some(expression) => {
                            if arguments.iter().flatten().any(|rest| calc.depends(home, rest)) { self.steps.push(Step::Gate(expression.clone(), Rule::Argument(arguments))); }
                            self.steps.push(Step::Prepare(expression));
                        }
                        None => self.steps.push(Step::Arguments(arguments)),
                    }
                }
                Step::Gate(gate, rule) => self.steps.extend(calc.admits(home, &gate, &rule)),
            }
        }
    }

    fn prepare(&mut self, calc: &Calc<'a>, home: usize, expression: Expr) {
        match expression {
            Expr::Cell(cell) => self.queue.extend(calc.cell_position(home, &cell)),
            Expr::Range(..) | Expr::SheetSpan { .. } => self.queue.extend(calc.formula_positions(home, &expression)),
            Expr::Neg(inner) | Expr::Percent(inner) => self.steps.push(Step::Prepare(*inner)),
            Expr::Binary(operator, left, right) => {
                if calc.depends(home, &right) {
                    let rule = if operator == '&' { Rule::Value(*right) } else { Rule::Number(*right) };
                    self.steps.push(Step::Gate((*left).clone(), rule));
                }
                self.steps.push(Step::Prepare(*left));
            }
            Expr::Compare(_, left, right) => {
                if calc.depends(home, &right) { self.steps.push(Step::Gate((*left).clone(), Rule::Value(*right))); }
                self.steps.push(Step::Prepare(*left));
            }
            Expr::Call(name, arguments) if DEPENDENCY_FUNCTIONS.contains(&name.as_str()) => match (name.as_str(), arguments.first()) {
                ("IF", Some(Some(condition))) if (2..=3).contains(&arguments.len()) => {
                    self.steps.push(Step::Gate(condition.clone(), Rule::Condition(arguments.clone())));
                    self.steps.push(Step::Prepare(condition.clone()));
                }
                ("IFERROR", Some(Some(first))) if arguments.len() == 2 => {
                    if let Some(Some(second)) = arguments.get(1) { self.steps.push(Step::Gate(first.clone(), Rule::Recover(second.clone()))); }
                    self.steps.push(Step::Prepare(first.clone()));
                }
                ("IF" | "IFERROR", _) => {}
                _ => self.steps.push(Step::Arguments(arguments)),
            },
            _ => {}
        }
    }
}
