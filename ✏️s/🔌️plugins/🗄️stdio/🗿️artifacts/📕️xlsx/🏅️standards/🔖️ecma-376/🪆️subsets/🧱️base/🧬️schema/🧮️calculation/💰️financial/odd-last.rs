//! 🎟️ Odd-last-period security price and yield.

use super::coupons::odd_last_single_period;
use super::super::{date_time::financial_days, finite, Calc, Eval, Expr, Fail, Val, DIV0, NUM, VALUE};

impl Calc<'_> {
    pub(in super::super) fn odd_last(&self, home: usize, name: &str, arguments: &[Option<Expr>]) -> Eval<Val> {
        if !(7..=8).contains(&arguments.len()) { return Err(VALUE); }
        let settlement = self.argument(home, arguments, 0)?.number()?.trunc();
        let maturity = self.argument(home, arguments, 1)?.number()?.trunc();
        let last = self.argument(home, arguments, 2)?.number()?.trunc();
        let rate = self.argument(home, arguments, 3)?.number()?;
        let price_or_yield = self.argument(home, arguments, 4)?.number()?;
        let redemption = self.argument(home, arguments, 5)?.number()?;
        let frequency = self.argument(home, arguments, 6)?.number()?.trunc();
        let basis = if arguments.get(7).is_some_and(Option::is_some) { self.argument(home, arguments, 7)?.number()?.trunc() } else { 0.0 };
        if !rate.is_finite() || !price_or_yield.is_finite() || !redemption.is_finite() || rate < 0.0 || redemption <= 0.0 || !matches!(frequency, 1.0 | 2.0 | 4.0) || !(0.0..=4.0).contains(&basis) { return Err(NUM); }
        if name == "ODDLPRICE" && price_or_yield < 0.0 || name == "ODDLYIELD" && price_or_yield <= 0.0 { return Err(NUM); }
        let epoch = self.workbook.date_1904;
        financial_days(last, last, epoch, basis)?;
        financial_days(settlement, settlement, epoch, basis)?;
        financial_days(maturity, maturity, epoch, basis)?;
        if !(last < settlement && settlement < maturity) { return Err(NUM); }
        if !epoch && last < 61.0 && maturity >= 61.0 { return Err(Fail::Unsupported); }
        let (total, accrued, remaining) = if matches!(basis, 2.0 | 3.0) {
            let year = if basis == 2.0 { 360.0 } else { 365.0 };
            ((maturity - last) / year, (settlement - last) / year, (maturity - settlement) / year)
        } else {
            odd_last_single_period(last, settlement, maturity, frequency, basis, epoch)?.ok_or(Fail::Unsupported)?
        };
        let gross = redemption + 100.0 * rate * total;
        let interest = 100.0 * rate * accrued;
        match name {
            "ODDLPRICE" => finite(gross / (1.0 + price_or_yield * remaining) - interest),
            "ODDLYIELD" => {
                let purchase = price_or_yield + interest;
                if purchase == 0.0 || remaining == 0.0 { return Err(DIV0); }
                finite((gross / purchase - 1.0) / remaining)
            }
            _ => Err(Fail::Unsupported),
        }
    }
}
