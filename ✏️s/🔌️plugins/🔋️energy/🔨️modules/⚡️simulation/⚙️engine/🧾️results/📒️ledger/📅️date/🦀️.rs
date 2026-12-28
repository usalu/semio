/// 🗓️ Calendar date of the zero-based run hour counted from the authored start date.
pub fn date_of(start: (u16, u8, u8), hour: u32) -> (u16, u8, u8) {
    let (mut year, mut month, mut day) = start;
    let mut remaining = hour / 24;
    while remaining > 0 {
        let days_left = u32::from(days_in_month(year, month).saturating_sub(day));
        if remaining <= days_left {
            return (year, month, day + remaining as u8);
        }
        remaining -= days_left + 1;
        day = 1;
        if month == 12 {
            month = 1;
            year += 1;
        } else {
            month += 1;
        }
    }
    (year, month, day)
}

pub fn days_in_month(year: u16, month: u8) -> u8 {
    match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// 🔢️ Decodes a packed start date and verifies that the final hour fits the calendar range.
pub(crate) fn ledger_start(year: u32, month: u32, day: u32, hours: u32) -> Option<(u16, u8, u8)> {
    let (year, month, day) = (u16::try_from(year).ok()?, u8::try_from(month).ok()?, u8::try_from(day).ok()?);
    if year == 0 || !(1..=12).contains(&month) || !(1..=days_in_month(year, month)).contains(&day) {
        return None;
    }
    let through_year = |year: u32| 365 * year + year / 4 - year / 100 + year / 400;
    let through_months = (1..month).map(|month| u32::from(days_in_month(year, month))).sum::<u32>();
    let first_day = through_year(u32::from(year) - 1) + through_months + u32::from(day) - 1;
    let last_day = first_day + hours.saturating_sub(1) / 24;
    (last_day < through_year(u32::from(u16::MAX))).then_some((year, month, day))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
