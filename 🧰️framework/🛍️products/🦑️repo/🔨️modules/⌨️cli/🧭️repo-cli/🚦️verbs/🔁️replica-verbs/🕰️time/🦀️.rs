//! 🕰️ Reads the `--since` and `--until` times: epoch milliseconds, or an ISO 8601 date or date and time with an optional offset (a time without offset counts as UTC).
//! @see ../🧬️schema/🔣️.json `Time`

fn digits(text: &str, width: usize) -> Option<i64> { (text.len() == width && text.bytes().all(|byte| byte.is_ascii_digit())).then(|| text.parse().ok()).flatten() }

fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let of_year = year - era * 400;
    let of_day = (153 * (if month > 2 { month - 3 } else { month + 9 }) + 2) / 5 + day - 1;
    era * 146_097 + of_year * 365 + of_year / 4 - of_year / 100 + of_day - 719_468
}

fn month_length(year: i64, month: i64) -> i64 { match month { 2 => if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) { 29 } else { 28 }, 4 | 6 | 9 | 11 => 30, _ => 31 } }

fn offset_of(text: &str) -> Option<i64> {
    if text == "Z" || text.is_empty() { return Some(0); }
    let sign = match text.as_bytes()[0] { b'+' => 1, b'-' => -1, _ => return None };
    let body = &text[1..];
    let (hours, minutes) = match body.len() { 5 if body.as_bytes()[2] == b':' => (digits(&body[..2], 2)?, digits(&body[3..], 2)?), 4 => (digits(&body[..2], 2)?, digits(&body[2..], 2)?), _ => return None };
    (hours < 24 && minutes < 60).then_some(sign * (hours * 60 + minutes) * 60_000)
}

fn iso(text: &str) -> Option<i64> {
    if text.len() < 10 || !text.is_char_boundary(10) { return None; }
    let (date, rest) = text.split_at(10);
    let bytes = date.as_bytes();
    if bytes[4] != b'-' || bytes[7] != b'-' { return None; }
    let (year, month, day) = (digits(&date[..4], 4)?, digits(&date[5..7], 2)?, digits(&date[8..], 2)?);
    if !(1..=12).contains(&month) || day < 1 || day > month_length(year, month) { return None; }
    let (mut clock, mut zone) = (0, 0);
    if !rest.is_empty() {
        let body = rest.strip_prefix('T').or_else(|| rest.strip_prefix(' '))?;
        let split = body.find(['Z', '+', '-']).unwrap_or(body.len());
        let (time, offset) = body.split_at(split);
        let (clock_part, fraction) = time.split_once('.').map_or((time, ""), |(left, right)| (left, right));
        let fields: Vec<&str> = clock_part.split(':').collect();
        if !(2..=3).contains(&fields.len()) || (!fraction.is_empty() && (fields.len() < 3 || !fraction.bytes().all(|byte| byte.is_ascii_digit()))) { return None; }
        let (hours, minutes) = (digits(fields[0], 2)?, digits(fields[1], 2)?);
        let seconds = if fields.len() == 3 { digits(fields[2], 2)? } else { 0 };
        if hours > 23 || minutes > 59 || seconds > 59 { return None; }
        let millis = if fraction.is_empty() { 0 } else { format!("{:0<3}", &fraction[..fraction.len().min(3)]).parse::<i64>().ok()? };
        clock = ((hours * 60 + minutes) * 60 + seconds) * 1000 + millis;
        zone = offset_of(offset)?;
    }
    Some(days_from_civil(year, month, day) * 86_400_000 + clock - zone)
}

/// 🧮️ The milliseconds since the epoch of a time text, `None` when it is neither digits nor ISO 8601 or lies before the epoch.
pub fn parse_time(text: &str) -> Option<u64> {
    let limit = super::declared("Time")["maximumMilliseconds"].as_u64()?;
    if !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit()) { return text.parse::<u64>().ok().filter(|value| *value <= limit); }
    iso(text).and_then(|value| u64::try_from(value).ok()).filter(|value| *value <= limit)
}

/// 🕰️ The ISO 8601 UTC text of an epoch time in milliseconds, the inverse of [`parse_time`].
pub fn format_time(ms: u64) -> String {
    let (days, rest) = ((ms / 86_400_000) as i64, ms % 86_400_000);
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted.rem_euclid(146_097);
    let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_part = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_part + 2) / 5 + 1;
    let month = if month_part < 10 { month_part + 3 } else { month_part - 9 };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{:03}Z", rest / 3_600_000, rest / 60_000 % 60, rest / 1000 % 60, rest % 1000)
}
