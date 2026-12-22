//! 🧮 Computes SUBTOTAL only for authored numeric constants.

use super::{finite, Calc, Eval, Expr, Val, DIV0, VALUE};
use super::super::{literal_value, Fail};

impl Calc<'_> {
    pub(in super::super) fn subtotal_scalar(&self, home: usize, arguments: &[Option<Expr>]) -> Eval<Val> {
        if arguments.len() < 2 || arguments.len() > 255 { return Err(VALUE); }
        let kind = self.argument(home, arguments, 0)?.number()?;
        if !matches!(kind, 1.0 | 9.0 | 101.0 | 109.0) { return Err(Fail::Unsupported); }
        let mut sum = 0.0; let mut count = 0usize;
        for argument in &arguments[1..] {
            match argument {
                Some(Expr::Num(value)) => { self.spend(1)?; sum += value; count += 1; },
                Some(Expr::Array { values, .. }) => {
                    if count.saturating_add(values.len()) > 100_000 { return Err(Fail::Unsupported); }
                    self.spend(values.len())?;
                    for value in values {
                        let Val::Num(value) = literal_value(value)? else { return Err(Fail::Unsupported); };
                        sum += value; count += 1;
                    }
                }
                _ => return Err(Fail::Unsupported),
            }
        }
        if matches!(kind, 1.0 | 101.0) { if count == 0 { return Err(DIV0); } sum /= count as f64; }
        finite(sum)
    }
}
