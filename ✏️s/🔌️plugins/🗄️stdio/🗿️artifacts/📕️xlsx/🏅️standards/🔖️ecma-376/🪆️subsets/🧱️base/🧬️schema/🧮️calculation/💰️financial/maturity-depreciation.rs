//! 🪙️ Prorated straight-line and declining depreciation.

use super::super::{finite, Calc, Eval, Expr, Fail, Val, NUM, VALUE};
use super::maturity_security::maturity_days;

impl Calc<'_> {
    pub(in super::super) fn maturity_depreciation(&self, home: usize, name: &str, arguments: &[Option<Expr>]) -> Eval<Val> {
        if !(6..=7).contains(&arguments.len()) { return Err(VALUE); }
        let cost = self.argument(home, arguments, 0)?.number()?;
        let purchase = self.argument(home, arguments, 1)?.number()?.trunc();
        let first = self.argument(home, arguments, 2)?.number()?.trunc();
        let salvage = self.argument(home, arguments, 3)?.number()?;
        let period = self.argument(home, arguments, 4)?.number()?.trunc();
        let rate = self.argument(home, arguments, 5)?.number()?;
        let basis = if arguments.get(6).is_some_and(Option::is_some) { self.argument(home, arguments, 6)?.number()?.trunc() } else { 0.0 };
        if !cost.is_finite() || !salvage.is_finite() || !period.is_finite() || !rate.is_finite() || cost <= 0.0 || salvage < 0.0 || period < 0.0 || rate <= 0.0 || !matches!(basis, 0.0 | 1.0 | 3.0 | 4.0) { return Err(NUM); }
        let (days, year) = maturity_days(purchase, first, self.workbook.date_1904, basis)?;
        let initial = cost * rate * days / year;
        if !initial.is_finite() { return Err(NUM); }
        match name {
            "AMORLINC" => {
                if period == 0.0 { return finite(initial); }
                let annual = cost * rate;
                let remaining = (cost - salvage - initial).max(0.0);
                let before = (period - 1.0) * annual;
                finite((remaining - before).max(0.0).min(annual))
            }
            "AMORDEGRC" => {
                if cost <= salvage { return Err(NUM); }
                let life = (1.0 / rate).ceil();
                let coefficient = if life == 3.0 || life == 4.0 { 1.5 } else if life == 5.0 || life == 6.0 { 2.0 } else if life > 6.0 { 2.5 } else { return Err(NUM); };
                if period >= life { return Ok(Val::Num(0.0)); }
                if period > 40_000.0 { return Err(Fail::Unsupported); }
                let cap = cost - salvage;
                let mut depreciation = (initial * coefficient).min(cap).round();
                let mut total = 0.0;
                for index in 0..period as usize {
                    self.spend(1)?;
                    total += depreciation;
                    if total > cap { return Ok(Val::Num(0.0)); }
                    let step = index as f64 + 3.0;
                    if step < life { depreciation = coefficient * rate * (cost - total); }
                    else if step == life { depreciation = (cost - total) / 2.0; }
                }
                finite(depreciation.round())
            }
            _ => Err(Fail::Unsupported),
        }
    }
}
