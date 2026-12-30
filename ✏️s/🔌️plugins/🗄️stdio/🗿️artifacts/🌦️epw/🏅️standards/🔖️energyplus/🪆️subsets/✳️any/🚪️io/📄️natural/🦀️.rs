//! 📄️ The natural EnergyPlus Weather text codec: 8 header lines and 35-column records, shared by the editor's natural-file open/save and the IO registry.

use crate::standards::energyplus::subsets::any::schema::snapshot::{EpwDataPeriod, EpwDataPeriods, EpwLocation, EpwRecord, EpwSnapshot, EPW_RECORD_FIELD_COUNT, STDIO_EPW_DOCUMENT_SCHEMA};

//#region 🔖️Sniff
/// 🔍️ Real magic: an EPW file's first line always starts with the `LOCATION` keyword
/// (https://bigladdersoftware.com/epx/docs/9-6/auxiliary-programs/energyplus-weather-file-epw-data-dictionary.html#location).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn sniff_real_bytes(bytes: &[u8]) -> bool {
    let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
    bytes.starts_with(b"LOCATION,") || String::from_utf8_lossy(bytes).trim_start().starts_with("LOCATION,")
}
//#endregion 🔖️Sniff

//#region 🔖️LineSplit
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn require_prefix<'a>(line: &'a str, prefix: &str) -> Result<&'a str, String> {
    if line.starts_with(prefix) {
        Ok(line)
    } else {
        Err(format!("epw: expected a line starting with {prefix:?}, got {line:?}"))
    }
}

fn fields<const N: usize>(line: &str) -> Option<[&str; N]> {
    let mut parts = line.split(',');
    let mut fields = [""; N];
    for field in &mut fields { *field = parts.next()?; }
    parts.next().is_none().then_some(fields)
}
//#endregion 🔖️LineSplit

//#region 🔖️Location
/// 🧭️ Borrows the exact ten fields of an EPW location line.
pub fn parse_location_fields(line: &str) -> Option<[&str; 10]> {
    fields::<10>(line).filter(|fields| fields[0] == "LOCATION")
}

/// 📐️ EPW LOCATION line: `LOCATION,City,StateProvince,Country,Source,WMO,Latitude,Longitude,
/// TimeZone,Elevation` — 10 comma-separated tokens (`LOCATION` keyword + 9 data fields).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn parse_location_line(line: &str) -> Result<EpwLocation, String> {
    let fields = parse_location_fields(line).ok_or_else(|| {
        format!("epw: LOCATION line must have exactly 10 fields, got {}: {line:?}", line.split(',').count())
    })?;
    Ok(EpwLocation {
        city: fields[1].to_string(),
        state_province: fields[2].to_string(),
        country: fields[3].to_string(),
        source: fields[4].to_string(),
        wmo: fields[5].to_string(),
        latitude: fields[6].to_string(),
        longitude: fields[7].to_string(),
        time_zone: fields[8].to_string(),
        elevation: fields[9].to_string(),
    })
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn encode_location_line(l: &EpwLocation) -> String {
    format!("LOCATION,{},{},{},{},{},{},{},{},{}", l.city, l.state_province, l.country, l.source, l.wmo, l.latitude, l.longitude, l.time_zone, l.elevation)
}
//#endregion 🔖️Location

//#region 🔖️DataPeriods
/// 📐️ DATA PERIODS line: `DATA PERIODS,N,RecordsPerHour,(Name,StartDayOfWeek,StartDate,EndDate)×N`.
/// The leading `N` is re-derived from `periods.len()` on encode (redundant, not lossy).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn parse_data_periods_line(line: &str) -> Result<EpwDataPeriods, String> {
    let fields: Vec<&str> = line.split(',').collect();
    if fields.len() < 3 || fields[0] != "DATA PERIODS" {
        return Err(format!("epw: DATA PERIODS line malformed: {line:?}"));
    }
    let n_periods: usize = fields[1].parse().map_err(|_| format!("epw: bad DATA PERIODS count {:?}", fields[1]))?;
    let records_per_hour: u32 = fields[2].parse().map_err(|_| format!("epw: bad DATA PERIODS records-per-hour {:?}", fields[2]))?;
    let rest = &fields[3..];
    if rest.len() % 4 != 0 || rest.len() / 4 != n_periods {
        return Err(format!("epw: DATA PERIODS count {n_periods} does not match {} period fields", rest.len()));
    }
    let periods = rest.chunks(4).map(|c| EpwDataPeriod { name: c[0].to_string(), start_day_of_week: c[1].to_string(), start_date: c[2].to_string(), end_date: c[3].to_string() }).collect();
    Ok(EpwDataPeriods { records_per_hour, periods })
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn encode_data_periods_line(d: &EpwDataPeriods) -> String {
    let mut out = format!("DATA PERIODS,{},{}", d.periods.len(), d.records_per_hour);
    for p in &d.periods {
        out.push_str(&format!(",{},{},{},{}", p.name, p.start_day_of_week, p.start_date, p.end_date));
    }
    out
}
//#endregion 🔖️DataPeriods

//#region 🔖️Record
/// 🧾️ Borrows the exact hourly EPW columns without constructing an owned record.
pub fn parse_record_fields(line: &str) -> Option<[&str; EPW_RECORD_FIELD_COUNT]> {
    fields(line)
}

/// 📐️ One data record: exactly 35 comma-separated columns, spec order — no defaults, no
/// coercion; a wrong column count is a hard decode error.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn parse_record_line(line: &str) -> Result<EpwRecord, String> {
    let fields = parse_record_fields(line).ok_or_else(|| {
        format!("expected {EPW_RECORD_FIELD_COUNT} columns, got {}: {line:?}", line.split(',').count())
    })?;
    Ok(EpwRecord::from_fields(fields.map(str::to_owned)))
}
//#endregion 🔖️Record

//#region 🔖️DecodeError
/// 🚧️ A refused EPW file with a stable code and the reason in both languages. English comes first and no language is the default.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EpwDecodeError {
    pub code: &'static str,
    pub en: String,
    pub de: String,
}

impl EpwDecodeError {
    // 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
    pub fn new(code: &'static str, en: String, de: String) -> Self {
        Self { code, en, de }
    }

    /// 🔤️ The refusal for bytes that are not UTF-8 text.
    // 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
    pub fn not_utf8(detail: &str) -> Self {
        Self::new("stdio.epw.not-utf8", format!("the file is not valid UTF-8: {detail}"), format!("die Datei ist kein gültiges UTF-8: {detail}"))
    }
}

impl From<String> for EpwDecodeError {
    fn from(detail: String) -> Self {
        Self::new("stdio.epw.malformed", detail.clone(), format!("Ungültige EPW-Zeile: {detail}"))
    }
}

impl std::fmt::Display for EpwDecodeError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "[{}] EPW: {} / EPW: {}", self.code, self.en, self.de)
    }
}

impl std::error::Error for EpwDecodeError {}

impl From<EpwDecodeError> for String {
    fn from(error: EpwDecodeError) -> Self {
        error.to_string()
    }
}
//#endregion 🔖️DecodeError

//#region 🔖️SnapshotCodec
/// 📥️ Decodes a full EPW text document: 8 typed/retained header lines + N fully-typed 35-column
/// data records.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn decode_epw(text: &str) -> Result<EpwSnapshot, EpwDecodeError> {
    let mut lines = text.strip_prefix('\u{feff}').unwrap_or(text).lines();
    let headers: [Option<&str>; 8] = std::array::from_fn(|_| lines.next());
    let [Some(location), Some(design), Some(typical), Some(ground), Some(holidays), Some(first_comment), Some(second_comment), Some(periods)] = headers else {
        let count = headers.iter().take_while(|line| line.is_some()).count();
        return Err(EpwDecodeError::new("stdio.epw.header-lines", format!("expected at least 8 header lines, got {count}"), format!("mindestens 8 Kopfzeilen erwartet, {count} gefunden")));
    };
    let location = parse_location_line(location)?;
    let design_conditions = require_prefix(design, "DESIGN CONDITIONS")?.to_string();
    let typical_extreme_periods = require_prefix(typical, "TYPICAL/EXTREME PERIODS")?.to_string();
    let ground_temperatures = require_prefix(ground, "GROUND TEMPERATURES")?.to_string();
    let holidays_dst = require_prefix(holidays, "HOLIDAYS/DAYLIGHT SAVINGS")?.to_string();
    let comments_1 = require_prefix(first_comment, "COMMENTS 1")?.to_string();
    let comments_2 = require_prefix(second_comment, "COMMENTS 2")?.to_string();
    let data_periods = parse_data_periods_line(periods)?;

    let mut records = Vec::new();
    for (i, line) in lines.enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        records.push(parse_record_line(line).map_err(|e| EpwDecodeError::new("stdio.epw.record", format!("record {i}: {e}"), format!("Datensatz {i}: {e}")))?);
    }
    if records.is_empty() {
        return Err(EpwDecodeError::new("stdio.epw.no-records", "the file has no data records".into(), "die Datei enthält keine Datensätze".into()));
    }

    Ok(EpwSnapshot { schema: STDIO_EPW_DOCUMENT_SCHEMA.into(), location, design_conditions, typical_extreme_periods, ground_temperatures, holidays_dst, comments_1, comments_2, data_periods, records })
}

/// 📤️ Encodes a full EPW text document. Always emits CRLF line endings (the real EnergyPlus
/// convention, matching every field's own retained W0 fixture) with a trailing CRLF after the
/// last record.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn encode_epw(snap: &EpwSnapshot) -> String {
    let mut out = String::new();
    write_epw(snap, &mut out).expect("writing to a String does not fail");
    out
}

#[path = "⏳️writer.rs"]
mod writer;
pub use writer::{EpwCaptureBuffer, EpwWriter, EpwWriterPosition};

#[path = "🌧️capture.rs"]
mod capture;
pub use capture::{EpwPagedCapture, EPW_CAPTURE_MAX_BYTES};

/// 📝️ Writes canonical EPW text into the caller's sink without collecting a second copy of the records.
// 🚫️async: E1 pure codec helper, consumed by the synchronous natural-file format.
pub fn write_epw(snap: &EpwSnapshot, out: &mut impl std::fmt::Write) -> std::fmt::Result {
    let mut writer = EpwWriter::new(snap);
    while !writer.is_done() { writer.advance(out, usize::MAX)?; }
    Ok(())
}
//#endregion 🔖️SnapshotCodec
