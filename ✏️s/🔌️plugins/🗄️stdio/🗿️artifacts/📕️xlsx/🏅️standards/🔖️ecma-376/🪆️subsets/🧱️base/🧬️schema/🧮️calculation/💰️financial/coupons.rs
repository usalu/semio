//! 🎟️ Coupon schedules and day counts across workbook date epochs.

use super::super::{date_time::{calendar_serial, month_length}, Calc, Eval, Expr, Fail, Val, DIV0, NUM, VALUE};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::xlsx_date_from_serial;

#[derive(Clone, Copy)]
struct Date { serial: i64, year: i64, month: i64, day: i64 }

impl Date {
    fn from_serial(value: f64, epoch: bool) -> Eval<Self> {
        if !value.is_finite() || !(0.0..=3_000_000.0).contains(&value) { return Err(VALUE); }
        let serial = value.trunc() as i64;
        let (year, month, day) = xlsx_date_from_serial(serial as u64, epoch).ok_or(VALUE)?;
        Ok(Self { serial, year: i64::from(year), month: i64::from(month), day: i64::from(day) })
    }

    fn shifted(self, months: i64, epoch: bool) -> Eval<Self> {
        let index = self.year.checked_mul(12).and_then(|value| value.checked_add(self.month - 1)).and_then(|value| value.checked_add(months)).ok_or(NUM)?;
        let (year, month) = (index.div_euclid(12), index.rem_euclid(12) + 1);
        if !(1..=9999).contains(&year) { return Err(NUM); }
        let length = month_length(year, month, epoch);
        let day = if self.day == month_length(self.year, self.month, epoch) { length } else { self.day.min(length) };
        let serial = calendar_serial(year, month, day, epoch);
        if serial < 0 || xlsx_date_from_serial(serial as u64, epoch).is_none() { return Err(NUM); }
        Ok(Self { serial, year, month, day })
    }
}

fn days_360(start: Date, end: Date, epoch: bool, european: bool) -> i64 {
    let (mut first, mut last) = (start.day, end.day);
    if european {
        first = first.min(30);
        last = last.min(30);
    } else if first == 31 && last == 31 {
        first = 30; last = 30;
    } else if first == 31 {
        first = 30;
    } else if first == 30 && last == 31 {
        last = 30;
    } else if start.month == 2 && end.month == 2 && first == month_length(start.year, 2, epoch) && last == month_length(end.year, 2, epoch) {
        first = 30; last = 30;
    } else if start.month == 2 && first == month_length(start.year, 2, epoch) {
        first = 30;
    }
    (end.year - start.year) * 360 + (end.month - start.month) * 30 + last - first
}

pub(super) fn odd_last_single_period(last: f64, settlement: f64, maturity: f64, frequency: f64, basis: f64, epoch: bool) -> Eval<Option<(f64, f64, f64)>> {
    let last = Date::from_serial(last, epoch)?;
    let settlement = Date::from_serial(settlement, epoch)?;
    let maturity = Date::from_serial(maturity, epoch)?;
    let next = last.shifted(12 / frequency as i64, epoch)?;
    if maturity.serial > next.serial { return Ok(None); }
    let day = |start: Date, end: Date| if basis == 1.0 { end.serial - start.serial } else { days_360(start, end, epoch, basis == 4.0) } as f64;
    let year = if basis == 1.0 { (next.serial - last.serial) as f64 * frequency } else { 360.0 };
    if year <= 0.0 { return Err(NUM); }
    Ok(Some((day(last, maturity) / year, day(last, settlement) / year, day(settlement, maturity) / year)))
}

pub(super) fn odd_first_short(settlement: f64, maturity: f64, issue: f64, first: f64, frequency: f64, basis: f64, epoch: bool) -> Eval<Option<(usize, f64, f64, f64)>> {
    let settlement = Date::from_serial(settlement, epoch)?;
    let maturity = Date::from_serial(maturity, epoch)?;
    let issue = Date::from_serial(issue, epoch)?;
    let first = Date::from_serial(first, epoch)?;
    let schedule = Schedule::new(settlement, maturity, frequency, basis, epoch)?;
    let first_schedule = Schedule::new(settlement, first, frequency, basis, epoch)?;
    if schedule.next.serial != first.serial || issue.serial < first_schedule.previous.serial { return Ok(None); }
    let day = |start: Date, end: Date| if matches!(basis, 0.0 | 4.0) { days_360(start, end, epoch, basis == 4.0) } else { end.serial - start.serial } as f64;
    let period = first_schedule.period_days;
    let total = day(issue, first);
    if total >= period { return Ok(None); }
    Ok(Some((schedule.count, total / period, day(issue, settlement) / period, day(settlement, first) / period)))
}

pub(super) fn accrint_first_period(issue: f64, first: f64, settlement: f64, frequency: f64, basis: f64, epoch: bool) -> Eval<Option<f64>> {
    let issue = Date::from_serial(issue, epoch)?;
    let first = Date::from_serial(first, epoch)?;
    let settlement = Date::from_serial(settlement, epoch)?;
    let previous = first.shifted(-12 / frequency as i64, epoch)?;
    if issue.serial < previous.serial || settlement.serial >= first.serial { return Ok(None); }
    let days = if matches!(basis, 0.0 | 4.0) { days_360(issue, settlement, epoch, basis == 4.0) } else { settlement.serial - issue.serial } as f64;
    let period = match basis { 1.0 => (first.serial - previous.serial) as f64, 3.0 => 365.0 / frequency, _ => 360.0 / frequency };
    if period <= 0.0 { return Err(NUM); }
    Ok(Some(days / period / frequency))
}

struct Schedule { previous: Date, next: Date, count: usize, before: f64, period_days: f64, remaining: f64 }

impl Schedule {
    fn new(settlement: Date, maturity: Date, frequency: f64, basis: f64, epoch: bool) -> Eval<Self> {
        if settlement.serial >= maturity.serial || !matches!(frequency, 1.0 | 2.0 | 4.0) || !(0.0..=4.0).contains(&basis) { return Err(NUM); }
        let period = 12 / frequency as i64;
        let months = (maturity.year - settlement.year) * 12 + maturity.month - settlement.month;
        let mut steps = months / period;
        let candidate = maturity.shifted(-steps * period, epoch)?;
        if candidate.serial <= settlement.serial { steps -= 1; }
        let next = maturity.shifted(-steps * period, epoch)?;
        let previous = maturity.shifted(-(steps + 1) * period, epoch)?;
        let day_basis = basis as u8;
        let before = if matches!(day_basis, 0 | 4) { days_360(previous, settlement, epoch, day_basis == 4) } else { settlement.serial - previous.serial } as f64;
        let period_days = match day_basis { 1 => (next.serial - previous.serial) as f64, 3 => 365.0 / frequency, _ => 360.0 / frequency };
        let remaining = if matches!(day_basis, 0 | 4) { days_360(settlement, next, epoch, day_basis == 4) as f64 } else { (next.serial - settlement.serial) as f64 };
        let count = usize::try_from(steps + 1).map_err(|_| NUM)?;
        if count == 0 || count > 40_000 || period_days <= 0.0 { return Err(NUM); }
        Ok(Self { previous, next, count, before, period_days, remaining })
    }
}

impl Calc<'_> {
    pub(in super::super) fn coupon_function(&self, home: usize, name: &str, arguments: &[Option<Expr>]) -> Eval<Val> {
        if !(3..=4).contains(&arguments.len()) { return Err(VALUE); }
        let epoch = self.workbook.date_1904;
        let settlement = Date::from_serial(self.argument(home, arguments, 0)?.number()?, epoch)?;
        let maturity = Date::from_serial(self.argument(home, arguments, 1)?.number()?, epoch)?;
        let frequency = self.argument(home, arguments, 2)?.number()?.trunc();
        let basis = if arguments.get(3).is_some_and(Option::is_some) { self.argument(home, arguments, 3)?.number()?.trunc() } else { 0.0 };
        let schedule = Schedule::new(settlement, maturity, frequency, basis, epoch)?;
        let result = match name {
            "COUPDAYBS" => schedule.before,
            "COUPDAYS" => schedule.period_days,
            "COUPDAYSNC" => schedule.remaining,
            "COUPNCD" => schedule.next.serial as f64,
            "COUPPCD" => schedule.previous.serial as f64,
            "COUPNUM" => schedule.count as f64,
            _ => return Err(Fail::Unsupported),
        };
        Ok(Val::Num(result))
    }

    fn price_kernel(&self, schedule: &Schedule, coupon: f64, yield_rate: f64, redemption: f64, frequency: f64) -> Eval<f64> {
        let accrued = coupon * (schedule.before / schedule.period_days);
        if !accrued.is_finite() { return Err(NUM); }
        if schedule.count == 1 {
            self.spend(1)?;
            let remaining = 1.0 - schedule.before / schedule.period_days;
            let denominator = 1.0 + (yield_rate / frequency) * remaining;
            if denominator <= 0.0 { return Err(NUM); }
            let value = (redemption + coupon) / denominator - accrued;
            return if value.is_finite() { Ok(value) } else { Err(NUM) };
        }
        if yield_rate <= -frequency { return Err(NUM); }
        let fraction = schedule.remaining / schedule.period_days;
        let log_discount = (yield_rate / frequency).ln_1p();
        let (mut present, mut error) = (0.0, 0.0);
        for index in 0..schedule.count {
            self.spend(1)?;
            let time = index as f64 + fraction;
            let amount = coupon + if index + 1 == schedule.count { redemption } else { 0.0 };
            let delta = amount * (-time * log_discount).exp() - error;
            let sum = present + delta;
            error = (sum - present) - delta;
            present = sum;
            if !present.is_finite() { return Err(NUM); }
        }
        let value = present - accrued;
        if value.is_finite() { Ok(value) } else { Err(NUM) }
    }

    pub(in super::super) fn coupon_yield(&self, home: usize, arguments: &[Option<Expr>]) -> Eval<Val> {
        if !(6..=7).contains(&arguments.len()) { return Err(VALUE); }
        let epoch = self.workbook.date_1904;
        let settlement = Date::from_serial(self.argument(home, arguments, 0)?.number()?, epoch)?;
        let maturity = Date::from_serial(self.argument(home, arguments, 1)?.number()?, epoch)?;
        let rate = self.argument(home, arguments, 2)?.number()?;
        let price = self.argument(home, arguments, 3)?.number()?;
        let redemption = self.argument(home, arguments, 4)?.number()?;
        let frequency = self.argument(home, arguments, 5)?.number()?.trunc();
        let basis = if arguments.get(6).is_some_and(Option::is_some) { self.argument(home, arguments, 6)?.number()?.trunc() } else { 0.0 };
        if !rate.is_finite() || !price.is_finite() || !redemption.is_finite() || rate < 0.0 || price <= 0.0 || redemption <= 0.0 { return Err(NUM); }
        let schedule = Schedule::new(settlement, maturity, frequency, basis, epoch)?;
        let coupon = rate / frequency * 100.0;
        if !coupon.is_finite() { return Err(NUM); }
        if schedule.count == 1 {
            self.spend(1)?;
            let accrued = coupon * schedule.before / schedule.period_days;
            let remaining = 1.0 - schedule.before / schedule.period_days;
            if remaining == 0.0 || price + accrued == 0.0 { return Err(DIV0); }
            return super::super::finite(frequency * (((redemption + coupon) / (price + accrued)) - 1.0) / remaining);
        }
        let at_zero = self.price_kernel(&schedule, coupon, 0.0, redemption, frequency)?;
        if at_zero == price { return Ok(Val::Num(0.0)); }
        let (mut low, mut high);
        if at_zero > price {
            low = 0.0; high = 0.1;
            let mut found = false;
            for _ in 0..64 {
                if self.price_kernel(&schedule, coupon, high, redemption, frequency)? <= price { found = true; break; }
                high *= 2.0;
            }
            if !found { return Err(Fail::Unsupported); }
        } else {
            high = 0.0; low = -frequency / 2.0;
            let mut found = false;
            for _ in 0..64 {
                match self.price_kernel(&schedule, coupon, low, redemption, frequency) {
                    Ok(value) if value >= price => { found = true; break; }
                    Err(Fail::Excel("#NUM!")) => { found = true; break; }
                    Err(error) => return Err(error),
                    _ => {}
                }
                let next = (low - frequency) / 2.0;
                if next <= -frequency || next == low { break; }
                low = next;
            }
            if !found { return Err(Fail::Unsupported); }
        }
        for _ in 0..100 {
            let middle = low + (high - low) / 2.0;
            if middle == low || middle == high { return super::super::finite(middle); }
            let value = match self.price_kernel(&schedule, coupon, middle, redemption, frequency) {
                Ok(value) => value,
                Err(Fail::Excel("#NUM!")) if middle < 0.0 => f64::INFINITY,
                Err(error) => return Err(error),
            };
            if (value - price).abs() <= price * 1e-12 { return super::super::finite(middle); }
            if value > price { low = middle; } else { high = middle; }
        }
        Err(Fail::Unsupported)
    }

    pub(in super::super) fn coupon_valuation(&self, home: usize, name: &str, arguments: &[Option<Expr>]) -> Eval<Val> {
        let price = name == "PRICE";
        let (minimum, maximum) = if price { (6, 7) } else { (5, 6) };
        if !(minimum..=maximum).contains(&arguments.len()) { return Err(VALUE); }
        let epoch = self.workbook.date_1904;
        let settlement = Date::from_serial(self.argument(home, arguments, 0)?.number()?, epoch)?;
        let maturity = Date::from_serial(self.argument(home, arguments, 1)?.number()?, epoch)?;
        let rate = self.argument(home, arguments, 2)?.number()?;
        let yield_rate = self.argument(home, arguments, 3)?.number()?;
        let redemption = if price { self.argument(home, arguments, 4)?.number()? } else { 100.0 };
        let position = if price { 5 } else { 4 };
        let frequency = self.argument(home, arguments, position)?.number()?.trunc();
        let basis = if arguments.get(position + 1).is_some_and(Option::is_some) { self.argument(home, arguments, position + 1)?.number()?.trunc() } else { 0.0 };
        if !rate.is_finite() || !yield_rate.is_finite() || !redemption.is_finite() || rate < 0.0 || yield_rate < 0.0 || redemption <= 0.0 { return Err(NUM); }
        let schedule = Schedule::new(settlement, maturity, frequency, basis, epoch)?;
        let coupon = (rate / frequency) * 100.0;
        if !coupon.is_finite() { return Err(NUM); }
        if price { return self.price_kernel(&schedule, coupon, yield_rate, redemption, frequency).and_then(super::super::finite); }
        let fraction = (schedule.remaining / schedule.period_days).min(1.0);
        let log_discount = (yield_rate / frequency).ln_1p();
        let mut present = 0.0;
        let mut present_error = 0.0;
        let mut weighted = 0.0;
        let mut weighted_error = 0.0;
        for index in 0..schedule.count {
            self.spend(1)?;
            let time = index as f64 + fraction;
            let discount = (-time * log_discount).exp();
            let amount = coupon + if index + 1 == schedule.count { redemption } else { 0.0 };
            let value = amount * discount;
            let delta = value - present_error;
            let sum = present + delta;
            present_error = (sum - present) - delta;
            present = sum;
            let delta = time * value - weighted_error;
            let sum = weighted + delta;
            weighted_error = (sum - weighted) - delta;
            weighted = sum;
            if !present.is_finite() || !weighted.is_finite() { return Err(NUM); }
        }
        if present == 0.0 { return Err(DIV0); }
        let duration = weighted / present / frequency;
        super::super::finite(if name == "MDURATION" { duration / (1.0 + yield_rate / frequency) } else { duration })
    }
}
