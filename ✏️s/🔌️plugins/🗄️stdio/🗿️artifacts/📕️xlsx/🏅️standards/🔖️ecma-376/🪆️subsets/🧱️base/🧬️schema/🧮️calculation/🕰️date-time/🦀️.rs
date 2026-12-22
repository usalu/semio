//! 🕰️ Epoch-independent numeric date and time operations.

use super::*;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::inferences::workbook::xlsx_date_from_serial;


fn civil_day(year: i64, month: i64) -> i64 {
    let previous = year - 1;
    let before_year = 365 * previous + previous / 4 - previous / 100 + previous / 400;
    let offsets = [0,31,59,90,120,151,181,212,243,273,304,334];
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    before_year + offsets[month as usize - 1] + i64::from(leap && month > 2)
}

fn serial_month_day(year: i64, month: i64, day: i64, date_1904: bool) -> Eval<Val> {
    if !(1..=9999).contains(&year) { return Err(NUM); }
    let serial = calendar_serial(year, month, day, date_1904);
    if serial < 0 || xlsx_date_from_serial(serial as u64, date_1904).is_none() { return Err(NUM); }
    Ok(Val::Num(serial as f64))
}

pub(super) fn calendar_serial(year: i64, month: i64, day: i64, date_1904: bool) -> i64 {
    let base = if date_1904 { civil_day(1904, 1) } else { civil_day(1900, 1) - 1 };
    let phantom = !date_1904 && (year, month) >= (1900, 3);
    civil_day(year, month) - base + day - 1 + i64::from(phantom)
}

fn monday_index(serial: i64, date_1904: bool) -> i64 {
    (serial + if date_1904 { 4 } else { -2 }).rem_euclid(7)
}

fn week_value(name: &str, serial: i64, date_1904: bool, mode: i64) -> Eval<Val> {
    let (year, _, _) = xlsx_date_from_serial(serial as u64, date_1904).ok_or(NUM)?;
    let monday = monday_index(serial, date_1904);
    if mode == 21 && name != "WEEKDAY" {
        let thursday = serial + 3 - monday;
        let iso_year = if thursday < 0 {
            if date_1904 { 1903 } else { 1899 }
        } else {
            i64::from(xlsx_date_from_serial(thursday as u64, date_1904).ok_or(NUM)?.0)
        };
        let january = calendar_serial(iso_year, 1, 1, date_1904);
        return finite(((thursday - january).div_euclid(7) + 1) as f64);
    }
    let start = match mode {
        1 => 6,
        2 => 0,
        3 if name == "WEEKDAY" => return finite(monday as f64),
        11..=17 => mode - 11,
        _ => return Err(NUM),
    };
    if name == "WEEKDAY" {
        return finite(((monday - start).rem_euclid(7) + 1) as f64);
    }
    let january = calendar_serial(i64::from(year), 1, 1, date_1904);
    let initial_weekdays = (monday_index(january, date_1904) - start).rem_euclid(7);
    finite(((serial - january + initial_weekdays).div_euclid(7) + 1) as f64)
}

mod business;
mod interval;
pub(super) use interval::{financial_days, month_length, security_term};
#[path = "parse-text.rs"]
mod parse_text;

impl Calc<'_> {
    fn time_number(&self, home: usize, arguments: &[Option<Expr>], position: usize) -> Eval<f64> {
        let value = self.argument(home, arguments, position)?;
        if matches!(&value, Val::Text(text) if parse_number(text).is_none()) { return Err(Fail::Unsupported); }
        value.number()
    }

    pub(super) fn time_function(&self, home: usize, name: &str, arguments: &[Option<Expr>]) -> Eval<Val> {
        let (minimum, maximum) = match name {
            "TIME" | "DATE" => (3, 3),
            "DAYS" | "EDATE" | "EOMONTH" => (2, 2),
            "WEEKDAY" | "WEEKNUM" => (1, 2),
            _ => (1, 1),
        };
        if !(minimum..=maximum).contains(&arguments.len()) { return Err(VALUE); }
        match name {
            "DATE" => {
                let mut year = self.time_number(home, arguments, 0)?.trunc();
                let month = self.time_number(home, arguments, 1)?.trunc();
                let day = self.time_number(home, arguments, 2)?.trunc();
                if !(0.0..=9999.0).contains(&year) || month.abs() > 120000.0 || day.abs() > 4000000.0 { return Err(NUM); }
                if year < 1900.0 { year += 1900.0; }
                let month_index = year as i64 * 12 + month as i64 - 1;
                let (year, month) = (month_index.div_euclid(12), month_index.rem_euclid(12) + 1);
                serial_month_day(year, month, day as i64, self.workbook.date_1904)
            }
            "EDATE" | "EOMONTH" => {
                let serial = self.time_number(home, arguments, 0)?;
                let offset = self.time_number(home, arguments, 1)?.trunc();
                if serial < 0.0 || serial > 3_000_000.0 || offset.abs() > 120000.0 { return Err(NUM); }
                if !self.workbook.date_1904 && serial.trunc() == 60.0 { return Err(VALUE); }
                let (year, month, day) = xlsx_date_from_serial(serial.trunc() as u64, self.workbook.date_1904).ok_or(NUM)?;
                let month_index = i64::from(year) * 12 + i64::from(month) - 1 + offset as i64;
                let (year, month) = (month_index.div_euclid(12), month_index.rem_euclid(12) + 1);
                if !(1..=9999).contains(&year) { return Err(NUM); }
                let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
                let last = [31, if leap { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][month as usize - 1];
                let end_of_month = last + i64::from(!self.workbook.date_1904 && (year, month) == (1900, 2));
                let day = if name == "EOMONTH" { end_of_month } else { i64::from(day).min(last) };
                serial_month_day(year, month, day, self.workbook.date_1904)
            }
            "WEEKDAY" | "WEEKNUM" | "ISOWEEKNUM" => {
                let serial = self.time_number(home, arguments, 0)?;
                if !(0.0..=3_000_000.0).contains(&serial) { return Err(NUM); }
                let mode = if name == "ISOWEEKNUM" {
                    21
                } else if arguments.get(1).is_some_and(Option::is_some) {
                    self.time_number(home, arguments, 1)?.trunc() as i64
                } else {
                    1
                };
                week_value(name, serial.trunc() as i64, self.workbook.date_1904, mode)
            }
            "YEAR" | "MONTH" | "DAY" => {
                let serial = self.time_number(home, arguments, 0)?;
                if serial < 0.0 || serial > 3_000_000.0 { return Err(NUM); }
                let (year, month, day) = xlsx_date_from_serial(serial.trunc() as u64, self.workbook.date_1904).ok_or(NUM)?;
                Ok(Val::Num(f64::from(match name { "YEAR" => year, "MONTH" => month, _ => day })))
            }
            "TIME" => {
                let mut total = 0.0;
                for (index, factor) in [3600.0, 60.0, 1.0].into_iter().enumerate() {
                    let value = self.time_number(home, arguments, index)?.trunc();
                    if value.abs() > 32767.0 { return Err(NUM); }
                    total += value * factor;
                }
                if total < 0.0 { return Err(NUM); }
                Ok(Val::Num((total % 86400.0) / 86400.0))
            }
            "DAYS" => {
                let end = self.time_number(home, arguments, 0)?;
                let start = self.time_number(home, arguments, 1)?;
                if !(0.0..=2958465.0).contains(&end) || !(0.0..=2958465.0).contains(&start) { return Err(NUM); }
                Ok(Val::Num(end.trunc() - start.trunc()))
            }
            "HOUR" | "MINUTE" | "SECOND" => {
                let serial = self.time_number(home, arguments, 0)?;
                if serial < 0.0 { return Err(NUM); }
                let seconds = (serial.fract() * 86400.0 + 1e-7).floor() as u32;
                let value = match name { "HOUR" => seconds / 3600, "MINUTE" => (seconds / 60) % 60, _ => seconds % 60 };
                Ok(Val::Num(f64::from(value)))
            }
            _ => Err(Fail::Unsupported),
        }
    }
}
