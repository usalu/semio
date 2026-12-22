//! 🔗 Evaluates the display value of a worksheet hyperlink formula.

use super::{Calc, Eval, Expr, Val, VALUE};
use super::super::Fail;

/// 🏷️ Preserves the friendly value while leaving navigation to the viewer.
pub(super) fn display(calc: &Calc<'_>, home: usize, arguments: &[Option<Expr>]) -> Eval<Val> {
    if !(1..=2).contains(&arguments.len()) || arguments[0].is_none() { return Err(VALUE); }
    let target = calc.argument(home, arguments, 0)?;
    if arguments.len() == 1 { return Ok(Val::Text(target.text())); }
    match calc.argument(home, arguments, 1)? {
        Val::Empty => Ok(Val::Num(0.0)),
        Val::Bool(_) => Err(Fail::Unsupported),
        value => Ok(value),
    }
}
