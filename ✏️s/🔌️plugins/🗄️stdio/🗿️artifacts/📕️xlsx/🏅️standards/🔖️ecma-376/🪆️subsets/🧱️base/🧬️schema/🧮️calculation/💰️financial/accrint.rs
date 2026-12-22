//! 💵️ Accrued interest within the first coupon period.

use super::coupons::accrint_first_period;
use super::super::{date_time::financial_days, finite, Calc, Eval, Expr, Fail, Val, NUM, VALUE};

impl Calc<'_> {
    pub(in super::super) fn accrint(&self, home: usize, arguments: &[Option<Expr>]) -> Eval<Val> {
        if !(6..=8).contains(&arguments.len()) { return Err(VALUE); }
        let issue = self.argument(home, arguments, 0)?.number()?.trunc();
        let first = self.argument(home, arguments, 1)?.number()?.trunc();
        let settlement = self.argument(home, arguments, 2)?.number()?.trunc();
        let rate = self.argument(home, arguments, 3)?.number()?;
        let par = if arguments.get(4).is_some_and(Option::is_some) { self.argument(home, arguments, 4)?.number()? } else { 1000.0 };
        let frequency = self.argument(home, arguments, 5)?.number()?.trunc();
        let basis = if arguments.get(6).is_some_and(Option::is_some) { self.argument(home, arguments, 6)?.number()?.trunc() } else { 0.0 };
        if arguments.get(7).is_some_and(Option::is_some) { self.argument(home, arguments, 7)?.boolean()?; }
        if !rate.is_finite() || !par.is_finite() || rate <= 0.0 || par <= 0.0 || !matches!(frequency, 1.0 | 2.0 | 4.0) || !(0.0..=4.0).contains(&basis) { return Err(NUM); }
        let epoch = self.workbook.date_1904;
        for date in [issue, first, settlement] { financial_days(date, date, epoch, basis)?; }
        if issue >= settlement { return Err(NUM); }
        if !epoch && issue < 61.0 && first >= 61.0 { return Err(Fail::Unsupported); }
        let fraction = accrint_first_period(issue, first, settlement, frequency, basis, epoch)?.ok_or(Fail::Unsupported)?;
        finite(par * rate * fraction)
    }
}
