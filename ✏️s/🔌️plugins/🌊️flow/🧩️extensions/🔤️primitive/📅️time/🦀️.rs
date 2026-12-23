//! 📅️ Dates, date-times and durations in the proleptic Gregorian calendar, years 0000 to 9999, without any clock.
//! @see https://howardhinnant.github.io/date_algorithms.html
//! @see https://en.wikipedia.org/wiki/ISO_8601

use super::declaration::{declare, invalid, number_default, port, present, schema_text, tagged, text_default};
use flow_extension_sdk::authoring::{number, outputs, read_integer, read_number, read_text, text};
use neural_engine::{Atom, ChannelSpec, Dictionary, EvalError, Registry, Value};

#[path = "📥️parse/🦀️.rs"]
mod parse;

const DAY: i64 = 86_400_000;
const MONTH_LIMIT: i64 = 120_000;
const MILLIS_LIMIT: i64 = 3_660_000 * DAY;

/// 🗓️ Days since 1970-01-01 of a calendar day.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let of_era = year - era * 400;
    let of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    era * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year - 719_468
}

/// 📆️ The calendar day `(year, month, day)` that lies so many days after 1970-01-01.
fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let of_era = shifted - era * 146_097;
    let year = (of_era - of_era / 1_460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year + year / 4 - year / 100);
    let march = (5 * of_year + 2) / 153;
    let month = if march < 10 { march + 3 } else { march - 9 };
    (year + era * 400 + i64::from(month <= 2), month, of_year - (153 * march + 2) / 5 + 1)
}

fn month_length(year: i64, month: i64) -> i64 {
    match month {
        4 | 6 | 9 | 11 => 30,
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        _ => 31,
    }
}

fn calendar_day(year: i64, month: i64, day: i64) -> Result<i64, EvalError> {
    if !(0..=9_999).contains(&year) { return Err(invalid("year must be between 0 and 9999")); }
    if !(1..=12).contains(&month) { return Err(invalid("month must be between 1 and 12")); }
    if !(1..=month_length(year, month)).contains(&day) { return Err(invalid(format!("month {month} of {year} has no day {day}"))); }
    Ok(days_from_civil(year, month, day))
}

fn within_calendar(days: i64) -> Result<i64, EvalError> {
    if (days_from_civil(0, 1, 1)..=days_from_civil(9_999, 12, 31)).contains(&days) { Ok(days) } else { Err(invalid("the date leaves the years 0000 to 9999")) }
}

/// 1️⃣ Monday is 1, Sunday is 7.
fn weekday(days: i64) -> i64 {
    (days + 3).rem_euclid(7) + 1
}

/// 🔖️ The ISO week year and week number of a day.
fn iso_week(days: i64) -> (i64, i64) {
    let thursday = days + 4 - weekday(days);
    let year = civil_from_days(thursday).0;
    (year, (thursday - days_from_civil(year, 1, 1)) / 7 + 1)
}

/// 🕰️ A date-time: its day, its milliseconds since midnight and its offset from UTC in minutes.
#[derive(Clone, Copy)]
struct Moment {
    days: i64,
    millis: i64,
    offset: Option<i64>,
}

/// ⏳️ A duration: calendar months and exact milliseconds of one sign.
#[derive(Clone, Copy)]
struct Span {
    months: i64,
    millis: i64,
}

fn span(months: i64, millis: i64) -> Result<Span, EvalError> {
    if (months > 0 && millis < 0) || (months < 0 && millis > 0) { return Err(invalid("all parts of a duration must have the same sign")); }
    if months.abs() > MONTH_LIMIT || millis.abs() > MILLIS_LIMIT { return Err(invalid("the duration is longer than the calendar")); }
    Ok(Span { months, millis })
}

/// 🗓️ A day written as calendar date, ordinal date or week date, extended or basic.
#[derive(Clone, Copy, PartialEq)]
enum Style {
    Calendar,
    Basic,
    Week,
    Ordinal,
}

fn style(name: &str) -> Result<Style, EvalError> {
    match name {
        "calendar" => Ok(Style::Calendar),
        "basic" => Ok(Style::Basic),
        "week" => Ok(Style::Week),
        "ordinal" => Ok(Style::Ordinal),
        _ => Err(invalid("style expects calendar, week, ordinal or basic")),
    }
}

fn write_date(days: i64, style: Style) -> Result<String, EvalError> {
    let (year, month, day) = civil_from_days(days);
    Ok(match style {
        Style::Calendar => format!("{year:04}-{month:02}-{day:02}"),
        Style::Basic => format!("{year:04}{month:02}{day:02}"),
        Style::Ordinal => format!("{year:04}-{:03}", days - days_from_civil(year, 1, 1) + 1),
        Style::Week => {
            let (week_year, week) = iso_week(days);
            if !(0..=9_999).contains(&week_year) { return Err(invalid("the week year leaves the years 0000 to 9999")); }
            format!("{week_year:04}-W{week:02}-{}", weekday(days))
        }
    })
}

fn write_moment(moment: Moment, style: Style) -> Result<String, EvalError> {
    let separator = if style == Style::Basic { "" } else { ":" };
    let seconds = moment.millis / 1_000;
    let fraction = moment.millis % 1_000;
    let mut written = format!("{}T{:02}{separator}{:02}{separator}{:02}", write_date(moment.days, style)?, seconds / 3_600, seconds / 60 % 60, seconds % 60);
    if fraction != 0 { written.push_str(&format!(".{fraction:03}")); }
    written.push_str(&write_offset(moment.offset, separator));
    Ok(written)
}

fn write_offset(offset: Option<i64>, separator: &str) -> String {
    match offset {
        None => String::new(),
        Some(0) => "Z".into(),
        Some(minutes) => format!("{}{:02}{separator}{:02}", if minutes < 0 { '-' } else { '+' }, minutes.abs() / 60, minutes.abs() % 60),
    }
}

fn write_span(span: Span) -> String {
    if span.months == 0 && span.millis == 0 { return "PT0S".into(); }
    let (months, millis) = (span.months.abs(), span.millis.abs());
    let mut written = String::from(if span.months < 0 || span.millis < 0 { "-P" } else { "P" });
    for (value, designator) in [(months / 12, 'Y'), (months % 12, 'M'), (millis / DAY, 'D')] {
        if value != 0 { written.push_str(&format!("{value}{designator}")); }
    }
    let rest = millis % DAY;
    if rest == 0 { return written; }
    written.push('T');
    if rest / 3_600_000 != 0 { written.push_str(&format!("{}H", rest / 3_600_000)); }
    if rest / 60_000 % 60 != 0 { written.push_str(&format!("{}M", rest / 60_000 % 60)); }
    let millis = rest % 60_000;
    if millis % 1_000 != 0 {
        written.push_str(format!("{}.{:03}", millis / 1_000, millis % 1_000).trim_end_matches('0'));
        written.push('S');
    } else if millis != 0 {
        written.push_str(&format!("{}S", millis / 1_000));
    }
    written
}

fn date_value(days: i64) -> Result<Value, EvalError> {
    Ok(tagged("date", [("value", Atom::String(write_date(within_calendar(days)?, Style::Calendar)?))]))
}

fn moment_value(moment: Moment) -> Result<Value, EvalError> {
    within_calendar(moment.days)?;
    Ok(tagged("dateTime", [("value", Atom::String(write_moment(moment, Style::Calendar)?))]))
}

fn span_value(span: Span) -> Value {
    tagged("duration", [("value", Atom::String(write_span(span)))])
}

fn read_day(input: &Dictionary, key: &str) -> Result<i64, EvalError> {
    parse::date(schema_text(input, key, "date")?)
}

fn read_span(input: &Dictionary, key: &str) -> Result<Span, EvalError> {
    parse::duration(schema_text(input, key, "duration")?)
}

/// ⏱️ A date or a date-time, told apart by the schema of the value or by the time separator.
#[derive(Clone, Copy)]
enum Point {
    Date(i64),
    DateTime(Moment),
}

fn read_point(input: &Dictionary, key: &str) -> Result<Point, EvalError> {
    let value = present(input, key)?;
    let dated = match value.as_dictionary() {
        Some(dictionary) => dictionary.schema() == Some("dateTime"),
        None => value.as_atom().and_then(Atom::as_str).is_some_and(|written| written.contains('T')),
    };
    if dated { parse::date_time(schema_text(input, key, "dateTime")?).map(Point::DateTime) } else { read_day(input, key).map(Point::Date) }
}

fn add(point: Point, span: Span) -> Result<Value, EvalError> {
    let shift = |days: i64| {
        let (year, month, day) = civil_from_days(days);
        let months = year * 12 + month - 1 + span.months;
        let (year, month) = (months.div_euclid(12), months.rem_euclid(12) + 1);
        days_from_civil(year, month, day.min(month_length(year, month)))
    };
    match point {
        Point::Date(days) => {
            if span.millis % DAY != 0 { return Err(invalid("a date moves only by whole days; use a date-time")); }
            date_value(shift(days) + span.millis / DAY)
        }
        Point::DateTime(moment) => {
            let millis = moment.millis + span.millis;
            moment_value(Moment { days: shift(moment.days) + millis.div_euclid(DAY), millis: millis.rem_euclid(DAY), offset: moment.offset })
        }
    }
}

fn difference(from: Point, to: Point) -> Result<i64, EvalError> {
    let instant = |moment: Moment| moment.days * DAY + moment.millis - moment.offset.unwrap_or(0) * 60_000;
    match (from, to) {
        (Point::Date(from), Point::Date(to)) => Ok((to - from) * DAY),
        (Point::DateTime(from), Point::DateTime(to)) if from.offset.is_some() == to.offset.is_some() => Ok(instant(to) - instant(from)),
        (Point::DateTime(_), Point::DateTime(_)) => Err(invalid("one date-time has an offset and the other is local")),
        _ => Err(invalid("from and to must both be dates or both date-times")),
    }
}

/// 🧮️ Turns a decimal amount of a part into whole milliseconds.
fn millis_of(input: &Dictionary, key: &str, factor: i64) -> Result<i64, EvalError> {
    let millis = read_number(input, key)? * factor as f64;
    if millis.abs() > MILLIS_LIMIT as f64 { return Err(invalid("the duration is longer than the calendar")); }
    if (millis - millis.round()).abs() > 1e-6 { return Err(invalid(format!("{key} is finer than a millisecond"))); }
    Ok(millis.round() as i64)
}

fn whole_within(input: &Dictionary, key: &str, low: i64, high: i64) -> Result<i64, EvalError> {
    let value = read_integer(input, key)?;
    if (low..=high).contains(&value) { Ok(value) } else { Err(invalid(format!("{key} must be between {low} and {high}"))) }
}

flow_extension_sdk::immediate_operator!(
    /// 📅️ Builds a date from year, month and day.
    ComposeDate, |input| {
        let value = date_value(calendar_day(read_integer(input, "year")?, read_integer(input, "month")?, read_integer(input, "day")?)?)?;
        Ok(outputs([("date", value)]))
    }
);

flow_extension_sdk::immediate_operator!(
    /// 🕰️ Builds a date-time from a date, a time of day and an offset.
    ComposeDateTime, |input| {
        let days = read_day(input, "date")?;
        let (hour, minute) = (whole_within(input, "hour", 0, 23)?, whole_within(input, "minute", 0, 59)?);
        let seconds = millis_of(input, "second", 1_000)?;
        if !(0..60_000).contains(&seconds) { return Err(invalid("second must be at least 0 and below 60")); }
        let offset = parse::offset(read_text(input, "offset")?)?;
        let value = moment_value(Moment { days, millis: hour * 3_600_000 + minute * 60_000 + seconds, offset })?;
        Ok(outputs([("dateTime", value)]))
    }
);

flow_extension_sdk::immediate_operator!(
    /// ⏳️ Builds a duration from its parts.
    ComposeDuration, |input| {
        let (years, months) = (whole_within(input, "years", -10_000, 10_000)?, whole_within(input, "months", -MONTH_LIMIT, MONTH_LIMIT)?);
        let parts = [millis_of(input, "weeks", 7 * DAY)?, millis_of(input, "days", DAY)?, millis_of(input, "hours", 3_600_000)?, millis_of(input, "minutes", 60_000)?, millis_of(input, "seconds", 1_000)?];
        if parts.iter().any(|part| *part > 0) && parts.iter().any(|part| *part < 0) { return Err(invalid("all parts of a duration must have the same sign")); }
        if (years > 0 && months < 0) || (years < 0 && months > 0) { return Err(invalid("all parts of a duration must have the same sign")); }
        let value = span_value(span(years * 12 + months, parts.iter().sum())?);
        Ok(outputs([("duration", value)]))
    }
);

flow_extension_sdk::immediate_operator!(
    /// 🗓️ Reads an ISO 8601 date.
    ParseDate, |input| { let value = date_value(parse::date(read_text(input, "text")?)?)?; Ok(outputs([("date", value)])) }
);

flow_extension_sdk::immediate_operator!(
    /// 🕓️ Reads an ISO 8601 date-time.
    ParseDateTime, |input| { let value = moment_value(parse::date_time(read_text(input, "text")?)?)?; Ok(outputs([("dateTime", value)])) }
);

flow_extension_sdk::immediate_operator!(
    /// ⌛️ Reads an ISO 8601 duration.
    ParseDuration, |input| { let value = span_value(parse::duration(read_text(input, "text")?)?); Ok(outputs([("duration", value)])) }
);

flow_extension_sdk::immediate_operator!(
    /// 🖨️ Writes a date or date-time in one of the ISO 8601 forms.
    FormatDate, |input| {
        let style = style(read_text(input, "style")?)?;
        let written = match read_point(input, "moment")? {
            Point::Date(days) => write_date(days, style)?,
            Point::DateTime(moment) => write_moment(moment, style)?,
        };
        Ok(outputs([("text", text(written))]))
    }
);

flow_extension_sdk::immediate_operator!(
    /// ➕️ Moves a date or date-time by a duration: months first, clamped to the month end, then exact time.
    AddDuration, |input| {
        let value = add(read_point(input, "start")?, read_span(input, "amount")?)?;
        Ok(outputs([("end", value)]))
    }
);

flow_extension_sdk::immediate_operator!(
    /// ➖️ The exact time from one date or date-time to another.
    DateDifference, |input| {
        let millis = difference(read_point(input, "from")?, read_point(input, "to")?)?;
        let (days, seconds) = (number(millis as f64 / DAY as f64)?, number(millis as f64 / 1_000.0)?);
        Ok(outputs([("duration", span_value(Span { months: 0, millis })), ("days", days), ("seconds", seconds)]))
    }
);

fn day_of(point: Point) -> i64 {
    match point {
        Point::Date(days) => days,
        Point::DateTime(moment) => moment.days,
    }
}

flow_extension_sdk::immediate_operator!(
    /// 📆️ Year, month, day and day of the year.
    DateParts, |input| {
        let days = day_of(read_point(input, "moment")?);
        let (year, month, day) = civil_from_days(days);
        let parts = [number(year as f64)?, number(month as f64)?, number(day as f64)?, number((days - days_from_civil(year, 1, 1) + 1) as f64)?];
        let [year, month, day, day_of_year] = parts;
        Ok(outputs([("year", year), ("month", month), ("day", day), ("dayOfYear", day_of_year)]))
    }
);

flow_extension_sdk::immediate_operator!(
    /// ⏰️ Hour, minute, second and offset of a date-time; a local one has an empty offset.
    TimeParts, |input| {
        let moment = parse::date_time(schema_text(input, "moment", "dateTime")?)?;
        let parts = [number((moment.millis / 3_600_000) as f64)?, number((moment.millis / 60_000 % 60) as f64)?, number((moment.millis % 60_000) as f64 / 1_000.0)?];
        let [hour, minute, second] = parts;
        let offset = if moment.offset.is_some() { text(write_offset(moment.offset, ":")) } else { tagged("empty", []) };
        Ok(outputs([("hour", hour), ("minute", minute), ("second", second), ("offset", offset)]))
    }
);

flow_extension_sdk::immediate_operator!(
    /// 📌️ The weekday of a date, Monday 1 to Sunday 7.
    Weekday, |input| {
        let value = number(weekday(day_of(read_point(input, "moment")?)) as f64)?;
        Ok(outputs([("weekday", value)]))
    }
);

flow_extension_sdk::immediate_operator!(
    /// 🔖️ The ISO 8601 calendar week of a date.
    CalendarWeek, |input| {
        let (year, week) = iso_week(day_of(read_point(input, "moment")?));
        let (week, year) = (number(week as f64)?, number(year as f64)?);
        Ok(outputs([("week", week), ("weekYear", year)]))
    }
);

flow_extension_sdk::immediate_operator!(
    /// ⏱️ Years, months, days, hours, minutes and seconds of a duration.
    DurationParts, |input| {
        let span = read_span(input, "duration")?;
        let parts = [
            number((span.months / 12) as f64)?, number((span.months % 12) as f64)?, number((span.millis / DAY) as f64)?,
            number((span.millis % DAY / 3_600_000) as f64)?, number((span.millis % 3_600_000 / 60_000) as f64)?, number((span.millis % 60_000) as f64 / 1_000.0)?,
        ];
        let [years, months, days, hours, minutes, seconds] = parts;
        Ok(outputs([("years", years), ("months", months), ("days", days), ("hours", hours), ("minutes", minutes), ("seconds", seconds)]))
    }
);

/// 📦️ Registers the date and time operators.
pub(crate) fn register(registry: &mut Registry) {
    let points: &[&str] = &["date", "dateTime"];
    let day = |names: [&str; 4]| -> ChannelSpec { port(names, &["date"]).with_default(tagged("date", [("value", Atom::String("1970-01-01".into()))])) };
    let point = |names: [&str; 4]| -> ChannelSpec { port(names, points).with_default(tagged("date", [("value", Atom::String("1970-01-01".into()))])) };
    let moment_input = || point(["M", "Mom", "moment", "Date or date-time"]);
    let span_input = |names: [&str; 4], default: &str| -> ChannelSpec { port(names, &["duration"]).with_default(tagged("duration", [("value", Atom::String(default.into()))])) };
    let amount = |names: [&str; 4], default: f64| -> ChannelSpec { port(names, &["number"]).with_default(number_default(default)) };
    let written = |names: [&str; 4], default: &str| -> ChannelSpec { port(names, &["text"]).with_default(text_default(default)) };
    let part = |names: [&str; 4]| port(names, &["number"]);
    let date_out = || port(["D", "Date", "date", "Date"], &["date"]);
    let date_time_out = || port(["DT", "DtTm", "dateTime", "Date-time"], &["dateTime"]);
    let duration_out = || port(["DU", "Dur", "duration", "Duration"], &["duration"]);
    let text_in = |default: &str| written(["T", "Txt", "text", "Text"], default);

    declare(registry, ["primitive.date", "Date", "Date", "📅️", "Time", "A date from year, month and day"], vec![amount(["Y", "Year", "year", "Year"], 1970.0), amount(["M", "Mon", "month", "Month"], 1.0), amount(["D", "Day", "day", "Day"], 1.0)], vec![date_out()], ComposeDate);
    declare(registry, ["primitive.dateTime", "Date-Time", "DtTm", "🕰️", "Time", "A date with a time of day and offset"], vec![day(["D", "Date", "date", "Date"]), amount(["H", "Hour", "hour", "Hour"], 0.0), amount(["M", "Min", "minute", "Minute"], 0.0), amount(["S", "Sec", "second", "Second"], 0.0), written(["O", "Ofs", "offset", "UTC offset"], "Z")], vec![date_time_out()], ComposeDateTime);
    declare(registry, ["primitive.duration", "Duration", "Dur", "⏳️", "Time", "A length of time from its parts"], vec![amount(["Y", "Yr", "years", "Years"], 0.0), amount(["MO", "Mon", "months", "Months"], 0.0), amount(["W", "Wk", "weeks", "Weeks"], 0.0), amount(["D", "Day", "days", "Days"], 0.0), amount(["H", "Hr", "hours", "Hours"], 0.0), amount(["MI", "Min", "minutes", "Minutes"], 0.0), amount(["S", "Sec", "seconds", "Seconds"], 0.0)], vec![duration_out()], ComposeDuration);
    declare(registry, ["primitive.parseDate", "Parse Date", "PaD", "🗓️", "Time", "Reads an ISO 8601 date"], vec![text_in("1970-01-01")], vec![date_out()], ParseDate);
    declare(registry, ["primitive.parseDateTime", "Parse Date-Time", "PaDT", "🕓️", "Time", "Reads an ISO 8601 date-time"], vec![text_in("1970-01-01T00:00:00Z")], vec![date_time_out()], ParseDateTime);
    declare(registry, ["primitive.parseDuration", "Parse Duration", "PaDu", "🐌️", "Time", "Reads an ISO 8601 duration"], vec![text_in("PT0S")], vec![duration_out()], ParseDuration);
    declare(registry, ["primitive.formatDate", "Format Date", "Fmt", "🖨️", "Time", "Writes a date in an ISO 8601 form"], vec![moment_input(), written(["ST", "Styl", "style", "Style"], "calendar")], vec![port(["T", "Txt", "text", "Text"], &["text"])], FormatDate);
    declare(registry, ["primitive.addDuration", "Add Duration", "Add", "➕️", "Time", "Moves a date by a duration"], vec![point(["S", "From", "start", "Start"]), span_input(["DU", "Dur", "amount", "Duration to add"], "P1D")], vec![port(["E", "End", "end", "End"], points)], AddDuration);
    declare(registry, ["primitive.dateDifference", "Date Difference", "Diff", "➖️", "Time", "The time between two dates"], vec![point(["F", "From", "from", "From"]), point(["T", "To", "to", "To"])], vec![duration_out(), part(["D", "Days", "days", "Days"]), part(["S", "Sec", "seconds", "Seconds"])], DateDifference);
    declare(registry, ["primitive.dateParts", "Date Parts", "DatP", "🍰️", "Time", "Year, month and day of a date"], vec![moment_input()], vec![part(["Y", "Year", "year", "Year"]), part(["M", "Mon", "month", "Month"]), part(["D", "Day", "day", "Day"]), part(["DY", "DoY", "dayOfYear", "Day of the year"])], DateParts);
    declare(registry, ["primitive.timeParts", "Time Parts", "TimP", "⏰️", "Time", "Hour, minute and second of a date-time"], vec![port(["M", "Mom", "moment", "Date-time"], &["dateTime"]).with_default(tagged("dateTime", [("value", Atom::String("1970-01-01T00:00:00Z".into()))]))], vec![part(["H", "Hour", "hour", "Hour"]), part(["M", "Min", "minute", "Minute"]), part(["S", "Sec", "second", "Second"]), port(["O", "Ofs", "offset", "UTC offset"], &["text", "empty"])], TimeParts);
    declare(registry, ["primitive.weekday", "Weekday", "WkDy", "📌️", "Time", "Weekday of a date, Monday is 1"], vec![moment_input()], vec![part(["WD", "WkDy", "weekday", "Weekday"])], Weekday);
    declare(registry, ["primitive.calendarWeek", "Calendar Week", "Week", "🔖️", "Time", "ISO 8601 calendar week of a date"], vec![moment_input()], vec![part(["W", "Week", "week", "Week"]), part(["WY", "WkYr", "weekYear", "Week year"])], CalendarWeek);
    declare(registry, ["primitive.durationParts", "Duration Parts", "DurP", "⏱️", "Time", "The parts of a duration"], vec![span_input(["DU", "Dur", "duration", "Duration"], "PT0S")], vec![part(["Y", "Yr", "years", "Years"]), part(["MO", "Mon", "months", "Months"]), part(["D", "Day", "days", "Days"]), part(["H", "Hr", "hours", "Hours"]), part(["MI", "Min", "minutes", "Minutes"]), part(["S", "Sec", "seconds", "Seconds"])], DurationParts);
}
