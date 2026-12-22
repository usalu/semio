//! 📐️ Evaluates workbook date intervals with calendar-specific day-count rules.

use super::{calendar_serial, civil_day, xlsx_date_from_serial, Calc, Eval, Expr, Val, NUM, VALUE};

#[derive(Clone, Copy)]
struct Date {
    serial: i64,
    year: i64,
    month: i64,
    day: i64,
}

impl Date {
    fn from_serial(value: f64, epoch: bool) -> Eval<Self> {
        let serial = value.trunc();
        if value < 0.0 || !(0.0..=3_000_000.0).contains(&serial) { return Err(NUM); }
        let (year, month, day) = xlsx_date_from_serial(serial as u64, epoch).ok_or(NUM)?;
        Ok(Self { serial: serial as i64, year: i64::from(year), month: i64::from(month), day: i64::from(day) })
    }

    fn days_in_month(self, epoch: bool) -> i64 {
        month_length(self.year, self.month, epoch)
    }
}

pub(in super::super) fn month_length(year: i64, month: i64, epoch: bool) -> i64 {
    let (year_after, month_after) = if month == 12 { (year + 1, 1) } else { (year, month + 1) };
    if !epoch && (year, month) == (1900, 2) {
        return 29;
    }
    civil_day(year_after, month_after) - civil_day(year, month)
}

fn thirty_day_convention(start: Date, end: Date, epoch: bool, european: bool) -> i64 {
    let (first, last) = if european {
        (start.day.min(30), end.day.min(30))
    } else {
        let first = if start.day == start.days_in_month(epoch) { 30 } else { start.day };
        let last = if end.day == end.days_in_month(epoch) { if first < 30 { 31 } else { 30 } } else { end.day };
        (first, last)
    };
    (end.year - start.year) * 360 + (end.month - start.month) * 30 + last - first
}

/// 📅 Days of `YEARFRAC` basis 0, which keeps a final February end date unless the start is one too.
fn year_fraction_us_days(start: Date, end: Date, epoch: bool) -> i64 {
    let february_end = |date: Date| date.month == 2 && date.day == date.days_in_month(epoch);
    let first = if february_end(start) { 30 } else { start.day.min(30) };
    let last = if february_end(start) && february_end(end) { 30 } else if first == 30 { end.day.min(30) } else { end.day };
    (end.year - start.year) * 360 + (end.month - start.month) * 30 + last - first
}

fn datedif(start: Date, end: Date, epoch: bool, unit: &str) -> Eval<Val> {
    if start.serial > end.serial { return Err(NUM); }
    let complete_months = (end.year - start.year) * 12 + end.month - start.month - i64::from(end.day < start.day);
    let count = match unit.to_ascii_uppercase().as_str() {
        "D" => end.serial - start.serial,
        "M" => complete_months,
        "Y" => complete_months / 12,
        "YM" => complete_months % 12,
        "MD" => {
            let previous_year = if end.month == 1 { end.year - 1 } else { end.year };
            let previous_month = if end.month == 1 { 12 } else { end.month - 1 };
            end.day - start.day + if end.day < start.day { month_length(previous_year, previous_month, epoch) } else { 0 }
        }
        "YD" => {
            let year = end.year - i64::from((end.month, end.day) < (start.month, start.day));
            end.serial - calendar_serial(year, start.month, start.day, epoch)
        }
        _ => return Err(NUM),
    };
    Ok(Val::Num(count as f64))
}

fn actual_year(start: Date, end: Date, epoch: bool) -> f64 {
    let at = |year| calendar_serial(year, 1, 1, epoch);
    let span = end.year - start.year;
    if span == 0 {
        return (at(start.year + 1) - at(start.year)) as f64;
    }
    if span == 1 && (end.month, end.day) <= (start.month, start.day) {
        let includes_leap = [start.year, end.year].into_iter().any(|year| {
            let leap_day = calendar_serial(year, 2, 29, epoch);
            month_length(year, 2, epoch) == 29 && (start.serial..=end.serial).contains(&leap_day)
        });
        return 365.0 + f64::from(u8::from(includes_leap));
    }
    (at(end.year + 1) - at(start.year)) as f64 / (span + 1) as f64
}

fn day_count(start: Date, end: Date, epoch: bool, basis: f64) -> Eval<(f64, f64)> {
    let actual = (end.serial - start.serial) as f64;
    match basis {
        0.0 => Ok((thirty_day_convention(start, end, epoch, false) as f64, 360.0)),
        1.0 => Ok((actual, actual_year(start, end, epoch))),
        2.0 => Ok((actual, 360.0)),
        3.0 => Ok((actual, 365.0)),
        4.0 => Ok((thirty_day_convention(start, end, epoch, true) as f64, 360.0)),
        _ => Err(NUM),
    }
}

fn year_fraction(start: Date, end: Date, epoch: bool, basis: f64) -> Eval<f64> {
    let (days, year) = day_count(start, end, epoch, basis)?;
    Ok(days / year)
}

pub(in super::super) fn financial_days(start: f64, end: f64, epoch: bool, basis: f64) -> Eval<(f64, f64)> {
    let start = Date::from_serial(start, epoch).map_err(|_| VALUE)?;
    let end = Date::from_serial(end, epoch).map_err(|_| VALUE)?;
    if start.serial > end.serial { return Err(NUM); }
    day_count(start, end, epoch, basis.trunc())
}

pub(in super::super) fn security_term(settlement: f64, maturity: f64, epoch: bool, basis: Option<f64>) -> Eval<f64> {
    let start = Date::from_serial(settlement, epoch).map_err(|_| VALUE)?;
    let end = Date::from_serial(maturity, epoch).map_err(|_| VALUE)?;
    if start.serial >= end.serial { return Err(NUM); }
    if let Some(basis) = basis { return year_fraction(start, end, epoch, basis.trunc()); }
    let next_day = start.day.min(month_length(start.year + 1, start.month, epoch));
    let anniversary = calendar_serial(start.year + 1, start.month, next_day, epoch);
    if end.serial > anniversary { return Err(NUM); }
    Ok((end.serial - start.serial) as f64)
}

impl Calc<'_> {
    pub(in super::super) fn date_interval(&self, home: usize, name: &str, arguments: &[Option<Expr>]) -> Eval<Val> {
        let arity = if name == "DATEDIF" { 3..=3 } else { 2..=3 };
        if !arity.contains(&arguments.len()) {
            return Err(VALUE);
        }
        let epoch = self.workbook.date_1904;
        let mut start = Date::from_serial(self.time_number(home, arguments, 0)?, epoch)?;
        let mut end = Date::from_serial(self.time_number(home, arguments, 1)?, epoch)?;
        let optional = arguments.get(2).and_then(Option::as_ref);
        match name {
            "DATEDIF" => {
                let Val::Text(unit) = self.argument(home, arguments, 2)? else { return Err(NUM) };
                datedif(start, end, epoch, &unit)
            }
            "DAYS360" => {
                let european = optional.map(|arg| self.scalar(home, arg)?.boolean()).transpose()?.unwrap_or(false);
                Ok(Val::Num(thirty_day_convention(start, end, epoch, european) as f64))
            }
            "YEARFRAC" => {
                if start.serial > end.serial { std::mem::swap(&mut start, &mut end); }
                let basis = optional.map(|arg| self.scalar(home, arg)?.number()).transpose()?.unwrap_or(0.0).trunc();
                Ok(Val::Num(if basis == 0.0 { year_fraction_us_days(start, end, epoch) as f64 / 360.0 } else { year_fraction(start, end, epoch, basis)? }))
            }
            _ => Err(VALUE),
        }
    }
}
