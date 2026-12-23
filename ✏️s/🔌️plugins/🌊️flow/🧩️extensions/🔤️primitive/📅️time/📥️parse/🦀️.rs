//! 📥️ Strict ISO 8601 readers: a text either has one meaning or is refused.

use super::{calendar_day, days_from_civil, iso_week, span, weekday, Moment, Span, DAY};
use super::super::declaration::invalid;
use neural_engine::EvalError;

fn fixed(text: &str, width: usize) -> Option<i64> {
    (text.len() == width && text.bytes().all(|byte| byte.is_ascii_digit())).then(|| text.parse().ok()).flatten()
}

fn day_in(raw: &str) -> Option<Result<i64, EvalError>> {
    if !raw.is_ascii() { return None; }
    let (year, rest) = raw.split_at_checked(4)?;
    let year = fixed(year, 4)?;
    let extended = rest.starts_with('-');
    let rest = rest.strip_prefix('-').unwrap_or(rest);
    if let Some(week) = rest.strip_prefix('W') {
        let (week, day) = match (extended, week.split_once('-')) {
            (true, Some((week, day))) => (week, day),
            (false, None) => week.split_at_checked(2)?,
            _ => return None,
        };
        let (week, day) = (fixed(week, 2)?, fixed(day, 1)?);
        let fourth = days_from_civil(year, 1, 4);
        let days = fourth - (weekday(fourth) - 1) + (week - 1) * 7 + day - 1;
        let exists = week >= 1 && (1..=7).contains(&day) && iso_week(days) == (year, week);
        return Some(if exists { Ok(days) } else { Err(invalid(format!("\"{raw}\" is not a day of the calendar"))) });
    }
    if rest.len() == 3 {
        let ordinal = fixed(rest, 3)?;
        let days = days_from_civil(year, 1, 1) + ordinal - 1;
        let exists = ordinal >= 1 && days < days_from_civil(year + 1, 1, 1);
        return Some(if exists { Ok(days) } else { Err(invalid(format!("\"{raw}\" is not a day of the calendar"))) });
    }
    let (month, day) = match (extended, rest.split_once('-')) {
        (true, Some(parts)) => parts,
        (false, None) => rest.split_at_checked(2)?,
        _ => return None,
    };
    Some(calendar_day(year, fixed(month, 2)?, fixed(day, 2)?))
}

/// 📅️ Reads a calendar, ordinal or week date.
pub(super) fn date(raw: &str) -> Result<i64, EvalError> {
    let days = day_in(raw.trim()).unwrap_or_else(|| Err(invalid(format!("\"{raw}\" is not an ISO 8601 date"))))?;
    super::within_calendar(days)
}

fn offset_minutes(raw: &str) -> Option<i64> {
    if raw == "Z" { return Some(0); }
    let sign = match raw.bytes().next()? {
        b'+' => 1,
        b'-' => -1,
        _ => return None,
    };
    let rest = raw.get(1..).filter(|rest| rest.is_ascii())?;
    let (hours, minutes) = match rest.len() {
        2 => (rest, "00"),
        4 => rest.split_at(2),
        5 => rest.split_once(':')?,
        _ => return None,
    };
    let (hours, minutes) = (fixed(hours, 2)?, fixed(minutes, 2)?);
    (minutes < 60 && hours * 60 + minutes <= 18 * 60).then_some(sign * (hours * 60 + minutes))
}

/// 🌐️ Reads an offset from UTC; an empty text means local time.
pub(super) fn offset(raw: &str) -> Result<Option<i64>, EvalError> {
    let written = raw.trim();
    if written.is_empty() { return Ok(None); }
    offset_minutes(written).map(Some).ok_or_else(|| invalid(format!("\"{raw}\" is not a UTC offset")))
}

fn seconds_millis(raw: &str) -> Option<i64> {
    let (seconds, fraction) = raw.split_once(['.', ',']).map_or((raw, None), |(seconds, fraction)| (seconds, Some(fraction)));
    let seconds = fixed(seconds, 2)?;
    let millis = match fraction {
        None => 0,
        Some(fraction) if (1..=3).contains(&fraction.len()) => fixed(fraction, fraction.len())? * 10_i64.pow(3 - fraction.len() as u32),
        Some(_) => return None,
    };
    (seconds < 60).then_some(seconds * 1_000 + millis)
}

fn time(raw: &str, extended: bool) -> Option<i64> {
    let (hour, rest) = raw.split_at_checked(2)?;
    let rest = if extended { rest.strip_prefix(':')? } else { rest };
    let (minute, rest) = rest.split_at_checked(2)?;
    let millis = if rest.is_empty() { 0 } else { seconds_millis(if extended { rest.strip_prefix(':')? } else { rest })? };
    let (hour, minute) = (fixed(hour, 2)?, fixed(minute, 2)?);
    (hour < 24 && minute < 60).then_some(hour * 3_600_000 + minute * 60_000 + millis)
}

fn moment_in(raw: &str) -> Option<Result<Moment, EvalError>> {
    if !raw.is_ascii() { return None; }
    let (day, rest) = raw.split_once('T')?;
    let extended = day.len() > 4 && day.as_bytes()[4] == b'-';
    let days = match day_in(day)? {
        Ok(days) => days,
        Err(refusal) => return Some(Err(refusal)),
    };
    let zone = rest.find(['Z', '+', '-']).unwrap_or(rest.len());
    let (clock, zone) = rest.split_at(zone);
    let offset = if zone.is_empty() { None } else { Some(offset_minutes(zone)?) };
    Some(Ok(Moment { days, millis: time(clock, extended)?, offset }))
}

/// 🕰️ Reads a date and a time of day with an optional offset.
pub(super) fn date_time(raw: &str) -> Result<Moment, EvalError> {
    let moment = moment_in(raw.trim()).unwrap_or_else(|| Err(invalid(format!("\"{raw}\" is not an ISO 8601 date-time"))))?;
    super::within_calendar(moment.days)?;
    Ok(moment)
}

/// 🔢️ Reads the digits of one duration part and the milliseconds it stands for.
fn part(digits: &str, factor: i64) -> Option<i64> {
    let (whole, fraction) = digits.split_once(['.', ',']).map_or((digits, None), |(whole, fraction)| (whole, Some(fraction)));
    if whole.is_empty() || whole.len() > 12 || !whole.bytes().all(|byte| byte.is_ascii_digit()) { return None; }
    let whole = whole.parse::<i64>().ok()?.checked_mul(factor)?;
    match fraction {
        None => Some(whole),
        Some(fraction) if factor == 1_000 && (1..=3).contains(&fraction.len()) => whole.checked_add(fixed(fraction, fraction.len())? * 10_i64.pow(3 - fraction.len() as u32)),
        Some(_) => None,
    }
}

fn parts(mut raw: &str, designators: &[(char, i64)], totals: &mut i64) -> Option<usize> {
    let (mut count, mut next) = (0, 0);
    while !raw.is_empty() {
        let end = raw.find(|character: char| character.is_ascii_alphabetic())?;
        let designator = raw[end..].chars().next()?;
        let found = next + designators[next..].iter().position(|(candidate, _)| *candidate == designator)?;
        *totals = totals.checked_add(part(&raw[..end], designators[found].1)?)?;
        (count, next, raw) = (count + 1, found + 1, &raw[end + 1..]);
    }
    Some(count)
}

fn span_in(raw: &str) -> Option<(i64, i64)> {
    let (sign, rest) = match raw.strip_prefix('-') {
        Some(rest) => (-1, rest),
        None => (1, raw.strip_prefix('+').unwrap_or(raw)),
    };
    let rest = rest.strip_prefix('P')?;
    let (calendar, clock) = rest.split_once('T').map_or((rest, None), |(calendar, clock)| (calendar, Some(clock)));
    let (mut months, mut millis) = (0, 0);
    let mut count = 0;
    if let Some(weeks) = calendar.strip_suffix('W') {
        if clock.is_some() { return None; }
        millis = part(weeks, 7 * DAY)?;
        count = 1;
    } else {
        let split = calendar.rfind(['Y', 'M']).map_or(0, |index| index + 1);
        let (long, days) = calendar.split_at(split);
        count += parts(long, &[('Y', 12), ('M', 1)], &mut months)?;
        count += parts(days, &[('D', DAY)], &mut millis)?;
    }
    if let Some(clock) = clock {
        let timed = parts(clock, &[('H', 3_600_000), ('M', 60_000), ('S', 1_000)], &mut millis)?;
        if timed == 0 { return None; }
        count += timed;
    }
    (count > 0).then_some((sign * months, sign * millis))
}

/// ⏳️ Reads a duration such as `P1Y2M3DT4H5M6.5S`, `P2W` or `-PT30M`.
pub(super) fn duration(raw: &str) -> Result<Span, EvalError> {
    let (months, millis) = span_in(raw.trim()).ok_or_else(|| invalid(format!("\"{raw}\" is not an ISO 8601 duration")))?;
    span(months, millis)
}
