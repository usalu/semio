//! 📝️ Reads explicit spreadsheet date and time text independently of the host locale.

use super::{calendar_serial, month_length, Calc, Eval, Expr, Fail, Val, VALUE};

const MAX_DATE_TEXT: usize = 128;

fn digits(text: &str) -> Option<i64> {
    if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) { return None; }
    text.parse().ok()
}

fn year(text: &str) -> Option<i64> {
    let value = digits(text)?;
    match text.len() {
        2 if value < 30 => Some(value + 2000),
        2 => Some(value + 1900),
        4 => Some(value),
        _ => None,
    }
}

fn month_name(text: &str) -> Option<i64> {
    const MONTHS: &[&[&str]] = &[
        &["jan", "january", "januar"], &["feb", "february", "februar"],
        &["mar", "march", "mär", "märz"], &["apr", "april"],
        &["may", "mai"], &["jun", "june", "juni"], &["jul", "july", "juli"],
        &["aug", "august"], &["sep", "sept", "september"],
        &["oct", "october", "okt", "oktober"], &["nov", "november"],
        &["dec", "december", "dez", "dezember"],
    ];
    let name = text.trim_end_matches('.').to_lowercase();
    MONTHS.iter().position(|month| month.contains(&name.as_str())).map(|index| 1 + index as i64)
}

fn date_fields(text: &str) -> Eval<(i64, i64, i64)> {
    let separator = if text.contains(char::is_whitespace) { None }
        else { ['-', '/', '.'].into_iter().find(|separator| text.contains(*separator)) };
    let mut fields = [""; 3];
    let mut count = 0;
    for field in text.split(|ch: char| separator.map_or(ch.is_whitespace(), |sep| ch == sep)) {
        if field.is_empty() && separator.is_none() { continue; }
        if count == fields.len() || field.is_empty() { return Err(VALUE); }
        fields[count] = field;
        count += 1;
    }
    if count == 2 { return Err(Fail::Unsupported); }
    if count != 3 { return Err(VALUE); }
    let [first, middle, last] = fields;
    if let Some(year) = digits(first).filter(|_| first.len() == 4 && separator == Some('-')) {
        return Ok((year, digits(middle).ok_or(VALUE)?, digits(last).ok_or(VALUE)?));
    }
    let year = year(last).ok_or(VALUE)?;
    if let Some(month) = month_name(middle) {
        return Ok((year, month, digits(first.trim_end_matches('.')).ok_or(VALUE)?));
    }
    if let Some(month) = month_name(first) {
        return Ok((year, month, digits(middle.trim_end_matches(',')).ok_or(VALUE)?));
    }
    let (a, b) = (digits(first).ok_or(VALUE)?, digits(middle).ok_or(VALUE)?);
    let (month, day) = match separator {
        Some('.') => (b, a),
        Some('/') | Some('-') if a == b || b > 12 => (a, b),
        Some('/') | Some('-') if a > 12 => (b, a),
        Some('/') | Some('-') => return Err(Fail::Unsupported),
        _ => return Err(VALUE),
    };
    Ok((year, month, day))
}

fn read_date(text: &str, epoch: bool) -> Eval<i64> {
    let (year, month, day) = date_fields(text)?;
    let first_year = if epoch { 1904 } else { 1900 };
    if !(first_year..=9999).contains(&year) || !(1..=12).contains(&month) ||
        !(1..=month_length(year, month, epoch)).contains(&day) {
        return Err(VALUE);
    }
    Ok(calendar_serial(year, month, day, epoch))
}

fn read_time(text: &str) -> Eval<f64> {
    let mut fields = text.split_whitespace();
    let clock = fields.next().ok_or(VALUE)?;
    let meridiem = fields.next();
    if fields.next().is_some() { return Err(VALUE); }
    let mut clock = clock.split(':');
    let mut hour = clock.next().and_then(digits).ok_or(VALUE)?;
    let minute = clock.next().and_then(digits).filter(|minute| *minute < 60).ok_or(VALUE)?;
    let seconds = clock.next().map_or(Ok(0.0), |field| {
        let (whole, fraction) = field.split_once(['.', ',']).unwrap_or((field, ""));
        let whole = digits(whole).filter(|whole| *whole < 60).ok_or(VALUE)?;
        if fraction.len() > 9 { return Err(VALUE); }
        let fraction = if fraction.is_empty() {
            if field != field.trim_end_matches(['.', ',']) { return Err(VALUE); }
            0.0
        } else {
            digits(fraction).ok_or(VALUE)? as f64 / 10.0_f64.powi(fraction.len() as i32)
        };
        Ok(whole as f64 + fraction)
    })?;
    if clock.next().is_some() { return Err(VALUE); }
    if let Some(meridiem) = meridiem {
        if !(1..=12).contains(&hour) { return Err(VALUE); }
        hour %= 12;
        if meridiem.eq_ignore_ascii_case("PM") { hour += 12; }
        else if !meridiem.eq_ignore_ascii_case("AM") { return Err(VALUE); }
    } else if hour > 23 { return Err(VALUE); }
    Ok(((hour * 3600 + minute * 60) as f64 + seconds) / 86_400.0)
}

fn date_and_time(text: &str) -> (&str, Option<&str>) {
    let Some(colon) = text.find(':') else { return (text, None); };
    let boundary = text[..colon].char_indices().rev().find(|(index, ch)| ch.is_whitespace() || *index == 10 && *ch == 'T');
    match boundary {
        Some((index, separator)) => (text[..index].trim_end(), Some(&text[index + separator.len_utf8()..])),
        None => ("", Some(text)),
    }
}

impl Calc<'_> {
    pub(in super::super) fn date_time_text(&self, home: usize, name: &str, arguments: &[Option<Expr>]) -> Eval<Val> {
        if arguments.len() != 1 { return Err(VALUE); }
        let Val::Text(text) = self.argument(home, arguments, 0)? else { return Err(VALUE); };
        if text.len() > MAX_DATE_TEXT { return Err(Fail::Unsupported); }
        self.spend(1 + text.len())?;
        let epoch = self.workbook.date_1904;
        let (date, time) = date_and_time(text.trim());
        if name == "DATEVALUE" {
            if let Some(time) = time { read_time(time)?; }
            return Ok(Val::Num(read_date(date, epoch)? as f64));
        }
        let time = time.ok_or(VALUE)?;
        if !date.is_empty() { read_date(date, epoch)?; }
        Ok(Val::Num(read_time(time)?))
    }
}
