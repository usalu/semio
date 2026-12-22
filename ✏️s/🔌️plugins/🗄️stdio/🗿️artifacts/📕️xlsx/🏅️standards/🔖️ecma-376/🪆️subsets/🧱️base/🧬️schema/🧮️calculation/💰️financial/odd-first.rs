//! 🎟️ Short odd-first-period price and yield.

use super::coupons::odd_first_short;
use super::super::{date_time::financial_days, finite, Calc, Eval, Expr, Fail, Val, NUM, VALUE};

struct ShortFirst { count: usize, total: f64, accrued: f64, remaining: f64, coupon: f64, redemption: f64, frequency: f64 }

impl Calc<'_> {
    fn odd_first_price(&self, terms: &ShortFirst, yield_rate: f64) -> Eval<f64> {
        let log = (yield_rate / terms.frequency).ln_1p();
        let mut value = terms.coupon * terms.total * (-terms.remaining * log).exp();
        for index in 1..terms.count {
            self.spend(1)?;
            value += terms.coupon * (-(index as f64 + terms.remaining) * log).exp();
        }
        value += terms.redemption * (-((terms.count - 1) as f64 + terms.remaining) * log).exp();
        value -= terms.coupon * terms.accrued;
        if value.is_finite() { Ok(value) } else { Err(NUM) }
    }

    pub(in super::super) fn odd_first(&self, home: usize, name: &str, arguments: &[Option<Expr>]) -> Eval<Val> {
        if !(8..=9).contains(&arguments.len()) { return Err(VALUE); }
        let settlement = self.argument(home, arguments, 0)?.number()?.trunc();
        let maturity = self.argument(home, arguments, 1)?.number()?.trunc();
        let issue = self.argument(home, arguments, 2)?.number()?.trunc();
        let first = self.argument(home, arguments, 3)?.number()?.trunc();
        let rate = self.argument(home, arguments, 4)?.number()?;
        let price_or_yield = self.argument(home, arguments, 5)?.number()?;
        let redemption = self.argument(home, arguments, 6)?.number()?;
        let frequency = self.argument(home, arguments, 7)?.number()?.trunc();
        let basis = if arguments.get(8).is_some_and(Option::is_some) { self.argument(home, arguments, 8)?.number()?.trunc() } else { 0.0 };
        if !rate.is_finite() || !price_or_yield.is_finite() || !redemption.is_finite() || rate < 0.0 || redemption <= 0.0 || !matches!(frequency, 1.0 | 2.0 | 4.0) || !(0.0..=4.0).contains(&basis) { return Err(NUM); }
        if name == "ODDFPRICE" && price_or_yield < 0.0 || name == "ODDFYIELD" && price_or_yield <= 0.0 { return Err(NUM); }
        let epoch = self.workbook.date_1904;
        for date in [issue, settlement, first, maturity] { financial_days(date, date, epoch, basis)?; }
        if !(issue < settlement && settlement < first && first < maturity) { return Err(NUM); }
        if !epoch && issue < 61.0 && maturity >= 61.0 { return Err(Fail::Unsupported); }
        let (count, total, accrued, remaining) = odd_first_short(settlement, maturity, issue, first, frequency, basis, epoch)?.ok_or(Fail::Unsupported)?;
        let terms = ShortFirst { count, total, accrued, remaining, coupon: 100.0 * rate / frequency, redemption, frequency };
        if name == "ODDFPRICE" { return finite(self.odd_first_price(&terms, price_or_yield)?); }
        if name != "ODDFYIELD" { return Err(Fail::Unsupported); }
        let zero = self.odd_first_price(&terms, 0.0)?;
        if price_or_yield > zero { return Err(Fail::Unsupported); }
        if price_or_yield == zero { return Ok(Val::Num(0.0)); }
        let (mut low, mut high) = (0.0, 0.1);
        let mut bracketed = false;
        for _ in 0..64 {
            if self.odd_first_price(&terms, high)? <= price_or_yield { bracketed = true; break; }
            high *= 2.0;
        }
        if !bracketed { return Err(Fail::Unsupported); }
        for _ in 0..100 {
            let middle = low + (high - low) / 2.0;
            let price = self.odd_first_price(&terms, middle)?;
            if (price - price_or_yield).abs() <= price_or_yield * 1e-12 || middle == low || middle == high { return finite(middle); }
            if price > price_or_yield { low = middle; } else { high = middle; }
        }
        Err(Fail::Unsupported)
    }
}
