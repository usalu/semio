//! 📅️ Counts working days and locates calendar offsets across numeric Excel dates.

use super::{monday_index, Calc, Eval, Expr, Fail, Val, NUM, VALUE};

const MAX_HOLIDAYS: usize = 16_384;
const WEEKEND_DAYS: u8 = 0b110_0000;

impl Calc<'_> {
    pub(in super::super) fn business_days(&self, home: usize, name: &str, arguments: &[Option<Expr>]) -> Eval<Val> {
        let custom = name.ends_with(".INTL");
        let shifts = name.starts_with("WORKDAY");
        let final_argument = 2 + usize::from(custom);
        if !(2..=final_argument + 1).contains(&arguments.len()) {
            return Err(VALUE);
        }
        let epoch = self.workbook.date_1904;
        let maximum = if epoch { 2_957_003 } else { 2_958_465 };
        let start = serial(self.time_number(home, arguments, 0)?, maximum)?;
        let second = self.time_number(home, arguments, 1)?;
        let weekend = if custom && arguments.get(2).is_some_and(Option::is_some) {
            weekend_mask(self.argument(home, arguments, 2)?)?
        } else {
            WEEKEND_DAYS
        };
        if shifts && weekend == 0x7f {
            return Err(VALUE);
        }
        let mut holidays = if let Some(Some(_)) = arguments.get(final_argument) {
            self.fold_numbers(home, &arguments[final_argument..=final_argument], Ok(Vec::new()), |days, value| {
                let mut days: Vec<i64> = days?;
                if days.len() == MAX_HOLIDAYS {
                    return Err(Fail::Unsupported);
                }
                days.push(serial(value, maximum)?);
                Ok(days)
            })??
        } else {
            Vec::new()
        };
        holidays.retain(|&day| is_workday(epoch, weekend, day));
        holidays.sort_unstable();
        holidays.dedup();

        let count = |first, last| count_days(epoch, weekend, &holidays, first, last);
        if !shifts {
            let end = serial(second, maximum)?;
            let days = if start <= end { count(start, end) } else { -count(end, start) };
            return Ok(Val::Num(days as f64));
        }
        let days = second.trunc();
        if !(-maximum as f64..=maximum as f64).contains(&days) {
            return Err(NUM);
        }
        if days == 0.0 {
            return Ok(Val::Num(start as f64));
        }
        let forward = days > 0.0;
        let wanted = days.abs() as i64;
        let available = |distance| if forward { count(start + 1, start + distance) } else { count(start - distance, start - 1) };
        let mut low = 1;
        let mut high = if forward { maximum - start } else { start };
        if high < low || available(high) < wanted {
            return Err(NUM);
        }
        while low < high {
            self.spend(1)?;
            let middle = low + (high - low) / 2;
            if available(middle) < wanted {
                low = middle + 1;
            } else {
                high = middle;
            }
        }
        Ok(Val::Num((if forward { start + low } else { start - low }) as f64))
    }
}

fn serial(value: f64, maximum: i64) -> Eval<i64> {
    let day = value.trunc();
    if value < 0.0 || !(0.0..=maximum as f64).contains(&day) { return Err(NUM); }
    Ok(day as i64)
}

fn weekend_mask(value: Val) -> Eval<u8> {
    if let Val::Text(text) = value {
        if text.len() != 7 { return Err(VALUE); }
        return text.bytes().enumerate().try_fold(0, |mask, (day, byte)| match byte {
            b'0' => Ok(mask),
            b'1' => Ok(mask | (1 << day)),
            _ => Err(VALUE),
        });
    }
    let code = value.number()?;
    match code.trunc() as i32 {
        1..=7 => {
            let first = ((code as u8) + 4) % 7;
            Ok((1 << first) | (1 << ((first + 1) % 7)))
        }
        11..=17 => Ok(1 << (((code as u8) + 2) % 7)),
        _ => Err(NUM),
    }
}

fn is_workday(epoch: bool, weekend: u8, day: i64) -> bool {
    weekend & (1 << monday_index(day, epoch)) == 0
}

fn count_days(epoch: bool, weekend: u8, holidays: &[i64], first: i64, last: i64) -> i64 {
    let length = last - first + 1;
    let full_weeks = length / 7 * i64::from(7 - weekend.count_ones());
    let partial = (0..length % 7).filter(|offset| is_workday(epoch, weekend, first + offset)).count();
    let excluded = holidays.partition_point(|&day| day <= last) - holidays.partition_point(|&day| day < first);
    full_weeks + partial as i64 - excluded as i64
}
