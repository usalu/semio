//! 📅 Bounded, zone-free SpreadsheetML ISO date and time values.

/// 🗓️ A validated proleptic Gregorian date in the range 0001 through 9999.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct XlsxIsoDate { year: u16, month: u8, day: u8 }
impl XlsxIsoDate {
    /// 📍 Returns the validated year, month and day.
    pub fn fields(self) -> (u16, u8, u8) { (self.year, self.month, self.day) }
}
/// 🕰️ A validated wall-clock time with up to nine fractional-second digits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct XlsxIsoTime { hour: u8, minute: u8, second: u8, nanosecond: u32 }
impl XlsxIsoTime {
    /// 📍 Returns the validated hour, minute, second and nanosecond.
    pub fn fields(self) -> (u8, u8, u8, u32) { (self.hour, self.minute, self.second, self.nanosecond) }
    fn fraction(self) -> f64 {
        let seconds = u64::from(self.hour) * 3600 + u64::from(self.minute) * 60 + u64::from(self.second);
        (seconds * 1_000_000_000 + u64::from(self.nanosecond)) as f64 / 86_400_000_000_000_f64
    }
}
/// 🧮 The workbook epoch for a numerical Excel serial projection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum XlsxIsoEpoch { Calendar1900, Calendar1904 }
/// 🧾 A parsed ISO date, local date-time or local time; the authored text remains caller-owned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum XlsxIsoValue { Date(XlsxIsoDate), DateTime { date: XlsxIsoDate, time: XlsxIsoTime }, Time(XlsxIsoTime) }
impl XlsxIsoValue {
    /// 🔢 Projects the validated value to the workbook's numerical serial without modifying XML.
    pub fn serial(self, epoch: XlsxIsoEpoch) -> f64 {
        let (date, fraction) = match self { Self::Date(date) => (Some(date), 0.0), Self::DateTime { date, time } => (Some(date), time.fraction()), Self::Time(time) => (None, time.fraction()) };
        let Some(date) = date else { return fraction; };
        let day = civil_day(date.year, date.month, date.day);
        let base = match epoch { XlsxIsoEpoch::Calendar1900 => civil_day(1899, 12, 30), XlsxIsoEpoch::Calendar1904 => civil_day(1904, 1, 1) };
        let mut serial = day - base;
        if matches!(epoch, XlsxIsoEpoch::Calendar1900) && (1..=60).contains(&serial) { serial -= 1; }
        serial as f64 + fraction
    }
}
/// 🚫 Distinguishes malformed values from valid-looking forms outside this subset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum XlsxIsoDateError { Invalid, Unsupported }

/// 📖 Parses exactly `YYYY-MM-DD`, `HH:MM:SS[.fraction]`, or `YYYY-MM-DDTHH:MM:SS[.fraction]`.
/// Fractions contain one to nine digits; zone offsets, `Z`, leap seconds and other lexical forms are not converted.
pub fn parse_xlsx_iso_date(text: &str) -> Result<XlsxIsoValue, XlsxIsoDateError> {
    use XlsxIsoDateError::{Invalid, Unsupported};
    let bytes = text.as_bytes();
    if bytes.len() > 29 { return Err(Unsupported); }
    if bytes.last().is_some_and(|b| matches!(b, b'Z' | b'z')) || bytes.get(8..).is_some_and(|tail| tail.iter().any(|b| matches!(b, b'+' | b'-'))) { return Err(Unsupported); }
    if bytes.len() == 10 && bytes.get(4) == Some(&b'-') { return date(bytes).map(XlsxIsoValue::Date); }
    if bytes.len() > 10 && bytes.get(10) == Some(&b'T') {
        let date = date(&bytes[..10])?; let time = time(&bytes[11..])?;
        return Ok(XlsxIsoValue::DateTime { date, time });
    }
    if bytes.get(2) == Some(&b':') { return time(bytes).map(XlsxIsoValue::Time); }
    Err(Invalid)
}
fn digits(bytes: &[u8]) -> Result<u32, XlsxIsoDateError> {
    let mut value = 0u32;
    for &byte in bytes { if !byte.is_ascii_digit() { return Err(XlsxIsoDateError::Invalid); } value = value * 10 + u32::from(byte - b'0'); }
    Ok(value)
}
fn date(bytes: &[u8]) -> Result<XlsxIsoDate, XlsxIsoDateError> {
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' { return Err(XlsxIsoDateError::Invalid); }
    let year = digits(&bytes[..4])? as u16; let month = digits(&bytes[5..7])? as u8; let day = digits(&bytes[8..10])? as u8;
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let max = match month { 1 | 3 | 5 | 7 | 8 | 10 | 12 => 31, 4 | 6 | 9 | 11 => 30, 2 if leap => 29, 2 => 28, _ => return Err(XlsxIsoDateError::Invalid) };
    if year == 0 || day == 0 || day > max { return Err(XlsxIsoDateError::Invalid); }
    Ok(XlsxIsoDate { year, month, day })
}
fn time(bytes: &[u8]) -> Result<XlsxIsoTime, XlsxIsoDateError> {
    if bytes.len() < 8 || bytes[2] != b':' || bytes[5] != b':' { return Err(XlsxIsoDateError::Invalid); }
    let hour = digits(&bytes[..2])? as u8; let minute = digits(&bytes[3..5])? as u8; let second = digits(&bytes[6..8])? as u8;
    if hour > 23 || minute > 59 || second > 59 { return Err(XlsxIsoDateError::Invalid); }
    let nanosecond = if bytes.len() == 8 { 0 } else {
        if bytes[8] != b'.' || bytes.len() == 9 { return Err(XlsxIsoDateError::Invalid); }
        let fraction = &bytes[9..]; if fraction.len() > 9 { return Err(XlsxIsoDateError::Unsupported); }
        digits(fraction)? * 10u32.pow((9 - fraction.len()) as u32)
    };
    Ok(XlsxIsoTime { hour, minute, second, nanosecond })
}
fn civil_day(year: u16, month: u8, day: u8) -> i64 {
    let mut year = i64::from(year); let month = i64::from(month); let day = i64::from(day);
    year -= i64::from(month <= 2); let era = year.div_euclid(400); let yoe = year - era * 400;
    let shifted = month + if month > 2 { -3 } else { 9 }; let doy = (153 * shifted + 2) / 5 + day - 1;
    era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn neutral_iso_date_cases_match_epoch_projections() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/cases.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let parsed = parse_xlsx_iso_date(case["text"].as_str().unwrap());
            if let Some(error) = case["error"].as_str() { assert_eq!(parsed.unwrap_err(), if error == "invalid" { XlsxIsoDateError::Invalid } else { XlsxIsoDateError::Unsupported }); continue; }
            let value = parsed.unwrap();
            let kind = match value { XlsxIsoValue::Date(_) => "date", XlsxIsoValue::DateTime { .. } => "datetime", XlsxIsoValue::Time(_) => "time" };
            assert_eq!(kind, case["kind"].as_str().unwrap());
            for (epoch, key) in [(XlsxIsoEpoch::Calendar1900, "serial1900"), (XlsxIsoEpoch::Calendar1904, "serial1904")] {
                assert!((value.serial(epoch) - case[key].as_f64().unwrap()).abs() < 1e-10, "{}", case["text"]);
            }
        }
        let value = parse_xlsx_iso_date("23:59:59.123456789").unwrap();
        assert!(matches!(value, XlsxIsoValue::Time(time) if time.fields() == (23, 59, 59, 123_456_789)));
    }
}
