//! 🧮 Computes spreadsheet subtotals over values and sparse worksheet references.

use super::super::{Fail, SubtotalRowVisibility, XlsxCellValue, literal_value, parse_formula};
use super::{Calc, DIV0, Eval, Expr, Operand, VALUE, Val, finite, moments};

fn contains_subtotal(expression: &Expr) -> bool {
    match expression {
        Expr::Call(name, arguments) => name == "SUBTOTAL" || arguments.iter().flatten().any(contains_subtotal),
        Expr::Invoke(callee, arguments) => contains_subtotal(callee) || arguments.iter().flatten().any(contains_subtotal),
        Expr::Neg(inner) | Expr::Percent(inner) => contains_subtotal(inner),
        Expr::Binary(_, left, right) | Expr::Compare(_, left, right) => contains_subtotal(left) || contains_subtotal(right),
        _ => false,
    }
}

impl Calc<'_> {
    pub(in super::super) fn subtotal(&self, home: usize, arguments: &[Option<Expr>]) -> Eval<Val> {
        if arguments.len() < 2 || arguments.len() > 255 {
            return Err(VALUE);
        }
        let kind = self.argument(home, arguments, 0)?.number()?;
        let (operation, exclude_hidden) = match kind {
            value if value.fract() == 0.0 && (1.0..=11.0).contains(&value) => (value as u8, false),
            value if value.fract() == 0.0 && (101.0..=111.0).contains(&value) => (value as u8 - 100, true),
            _ => return Err(VALUE),
        };
        let mut numbers = Vec::new();
        let mut populated = 0usize;
        let mut traversed = 0usize;
        let mut charge = || {
            self.spend(1)?;
            traversed += 1;
            if traversed > 100_000 {
                return Err(Fail::Unsupported);
            }
            Ok(())
        };
        let mut add = |value: Eval<Val>| -> Eval<()> {
            match value {
                Ok(Val::Num(number)) => {
                    numbers.push(number);
                    populated += 1;
                }
                Ok(Val::Bool(_) | Val::Text(_)) => populated += 1,
                Ok(Val::Empty) => (),
                Err(Fail::Excel(_)) if operation == 2 => (),
                Err(Fail::Excel(_)) if operation == 3 => populated += 1,
                Err(error) => return Err(error),
            }
            Ok(())
        };
        for expression in arguments[1..].iter().flatten() {
            if let Expr::Array { values, .. } = expression {
                for value in values {
                    charge()?;
                    add(literal_value(value))?;
                }
                continue;
            }
            match self.operand(home, expression)? {
                Operand::Value(value) => {
                    charge()?;
                    add(Ok(value))?;
                }
                Operand::Area(area) => {
                    let sheet = area.first_sheet;
                    if area.last_sheet != sheet {
                        return Err(VALUE);
                    }
                    let source = self.subtotal.as_ref().ok_or(Fail::Unsupported)?;
                    if self.area_has_uncertain_array(sheet, area.rows, area.cols) {
                        return Err(Fail::Unresolved);
                    }
                    let mut visible_row = None;
                    for ((row, col), stored) in Self::area_entries(&self.cells[sheet], area.rows, area.cols) {
                        charge()?;
                        if matches!(stored, XlsxCellValue::Empty) {
                            continue;
                        }
                        if let XlsxCellValue::Formula { expr, .. } = stored {
                            self.spend(expr.len().div_ceil(32))?;
                            if parse_formula(expr).is_some_and(|expression| contains_subtotal(&expression)) {
                                continue;
                            }
                        }
                        if !visible_row.is_some_and(|(previous, _)| previous == row) {
                            let use_row = match source.visibility(sheet, row)? {
                                SubtotalRowVisibility::Visible => true,
                                SubtotalRowVisibility::Hidden => !exclude_hidden,
                                SubtotalRowVisibility::PossiblyFiltered if exclude_hidden => false,
                                SubtotalRowVisibility::PossiblyFiltered => return Err(Fail::Unsupported),
                            };
                            visible_row = Some((row, use_row));
                        }
                        if visible_row.is_some_and(|(_, included)| included) {
                            add(self.stored_cell_value(sheet, row, col, Some(stored)))?;
                        }
                    }
                }
            }
        }
        let result = match operation {
            1 if numbers.is_empty() => return Err(DIV0),
            1 => numbers.iter().map(|number| number / numbers.len() as f64).sum(),
            2 => numbers.len() as f64,
            3 => populated as f64,
            4 => numbers.iter().copied().reduce(f64::max).unwrap_or(0.0),
            5 => numbers.iter().copied().reduce(f64::min).unwrap_or(0.0),
            6 => {
                if numbers.is_empty() {
                    0.0
                } else {
                    numbers.iter().product()
                }
            }
            7 => return moments("STDEV.S", &numbers),
            8 => return moments("STDEV.P", &numbers),
            9 => numbers.iter().sum(),
            10 => return moments("VAR.S", &numbers),
            11 => return moments("VAR.P", &numbers),
            _ => unreachable!("admitted subtotal operation"),
        };
        finite(result)
    }
}
