//! 📎️ Weather carried by an energy document: only the hourly columns a simulation reads, as exact decimal integers,
//! each column deflated into its own byte field, with the station and the identity of the source file. A value that would be rounded or
//! that the engine cannot use is refused; reading a stored block is bounded by its declared hours.

use crate::site::{chronology::admit_row, WeatherCalendar, WeatherRecord};
use semio_framework_hash::Sha256;
use semio_s_artifact_stdio_epw::standards::energyplus::subsets::any::io::{decode_epw, parse_record_line};
use semio_s_artifact_stdio_epw::standards::energyplus::subsets::any::schema::snapshot::{EpwDataPeriod, EpwDataPeriods, EpwLocation, EpwRecord, STDIO_EPW_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_epw::EpwSnapshot;

/// 🪪️ The format tag of a stored block.
pub const FORMAT: &str = "energy.weather/1";
/// 📅️ A leap year.
pub const MAXIMUM_HOURS: usize = 8784;
/// 📏️ The largest EPW file read.
pub const MAXIMUM_SOURCE_BYTES: usize = 8 * 1024 * 1024;
/// 📐️ The longest line of an EPW file read.
pub const MAXIMUM_LINE_BYTES: usize = 4096;
/// 🗜️ The largest sum of deflated columns: the document envelope is 256 KiB.
pub const MAXIMUM_STORED_BYTES: usize = 192 * 1024;
/// 🧱️ The largest deflated column: one guest block.
pub const MAXIMUM_COLUMN_BYTES: usize = 64 * 1024;
/// 🏷️ The stored name of every column, in order.
pub const COLUMN_NAMES: [&str; 15] = ["year", "month", "day", "hour", "minute", "dryBulbC", "dewPointC", "relativeHumidityPercent", "pressurePa", "horizontalInfraredWM2", "directNormalWM2", "diffuseHorizontalWM2", "windDirectionDeg", "windSpeedMS", "liquidPrecipitationMm"];
/// 🧱️ Raw bytes of one stored hour.
pub const BYTES_PER_HOUR: usize = 32;

/// 🏛️ One stored column: how to reach it in an EPW record, its decimal places, its integer width and its missing code.
struct Column {
    name: &'static str,
    read: fn(&EpwRecord) -> &str,
    write: fn(&mut EpwRecord) -> &mut String,
    scale: u32,
    width: usize,
    missing: Option<i32>,
}

macro_rules! column {
    ($name:literal, $field:ident, $scale:literal, $width:literal, $missing:expr) => {
        Column { name: $name, read: |record| &record.$field, write: |record| &mut record.$field, scale: $scale, width: $width, missing: $missing }
    };
}

const COLUMNS: [Column; 15] = [
    column!("year", year, 0, 2, None),
    column!("month", month, 0, 2, None),
    column!("day", day, 0, 2, None),
    column!("hour", hour, 0, 2, None),
    column!("minute", minute, 0, 2, None),
    column!("dry bulb temperature", dry_bulb_temp, 1, 2, Some(999)),
    column!("dew point temperature", dew_point_temp, 1, 2, Some(999)),
    column!("relative humidity", relative_humidity, 0, 2, Some(999)),
    column!("atmospheric pressure", atmospheric_pressure, 0, 4, Some(999_999)),
    column!("horizontal infrared radiation", horizontal_infrared_radiation, 0, 2, Some(9999)),
    column!("direct normal radiation", direct_normal_radiation, 0, 2, Some(9999)),
    column!("diffuse horizontal radiation", diffuse_horizontal_radiation, 0, 2, Some(9999)),
    column!("wind direction", wind_direction, 0, 2, Some(999)),
    column!("wind speed", wind_speed, 1, 2, Some(9990)),
    column!("liquid precipitation depth", liquid_precip_depth, 1, 2, None),
];

/// 🚫️ Why a file or a stored block is not taken. Rows count data records from 1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    TooLarge,
    NotText { row: usize },
    LineTooLong { row: usize },
    Header { en: String, de: String },
    Calendar { detail: String },
    SubHourly { per_hour: u32 },
    Record { row: usize, detail: String },
    Number { column: &'static str, row: usize, value: String },
    Precision { column: &'static str, row: usize, value: String },
    Range { column: &'static str, row: usize, value: String },
    Missing { column: &'static str, row: usize },
    Order { row: usize },
    PartialDay { hours: usize },
    TooManyHours,
    NoRecords,
    ColumnTooLarge { column: &'static str, bytes: usize },
    NoRoom,
    Format { found: String },
    Damaged,
}

impl Refusal {
    pub fn code(&self) -> &'static str {
        match self {
            Self::TooLarge => "energy.weather.file-too-large",
            Self::NotText { .. } => "energy.weather.not-text",
            Self::LineTooLong { .. } => "energy.weather.line-too-long",
            Self::Header { .. } => "energy.weather.header",
            Self::Calendar { .. } => "energy.weather.calendar",
            Self::SubHourly { .. } => "energy.weather.sub-hourly",
            Self::Record { .. } => "energy.weather.record",
            Self::Number { .. } => "energy.weather.number",
            Self::Precision { .. } => "energy.weather.precision",
            Self::Range { .. } => "energy.weather.range",
            Self::Missing { .. } => "energy.weather.missing-value",
            Self::Order { .. } => "energy.weather.order",
            Self::PartialDay { .. } => "energy.weather.partial-day",
            Self::TooManyHours => "energy.weather.too-many-hours",
            Self::NoRecords => "energy.weather.no-records",
            Self::ColumnTooLarge { .. } => "energy.weather.column-too-large",
            Self::NoRoom => "energy.weather.no-room",
            Self::Format { .. } => "energy.weather.format",
            Self::Damaged => "energy.weather.damaged",
        }
    }

    pub fn en(&self) -> String {
        match self {
            Self::TooLarge => "The weather file is too large: at most 8 MiB.".into(),
            Self::NotText { row } => format!("Line {row} is not UTF-8 text."),
            Self::LineTooLong { row } => format!("Line {row} is longer than an EPW line can be."),
            Self::Header { en, .. } => format!("The EPW header cannot be read: {en}"),
            Self::Calendar { detail } => format!("The station or data period line is not usable: {detail}"),
            Self::SubHourly { per_hour } => format!("The file has {per_hour} records per hour. Only hourly weather files are supported."),
            Self::Record { row, detail } => format!("Data row {row} cannot be read: {detail}"),
            Self::Number { column, row, value } => format!("Data row {row}: {column} is not a plain number: {value}"),
            Self::Precision { column, row, value } => format!("Data row {row}: {column} {value} has more decimals than the EPW format allows. It is not rounded."),
            Self::Range { column, row, value } => format!("Data row {row}: {column} {value} is out of range."),
            Self::Missing { column, row } => format!("Data row {row}: {column} is marked as missing. Fill the gap in the weather file first."),
            Self::Order { row } => format!("Data row {row} does not follow the previous hour. The hours must be in order without gaps, starting at hour 1."),
            Self::PartialDay { hours } => format!("The file has {hours} hours. The data must end with a complete day."),
            Self::TooManyHours => "The file has more than one year of hours (8784).".into(),
            Self::NoRecords => "The file has no data rows.".into(),
            Self::ColumnTooLarge { column, bytes } => format!("The {column} column needs {bytes} bytes; a stored column may have at most 65536."),
            Self::NoRoom => "The model has no room for another weather import: the document would pass 6 MiB. Undo does not free room. Export the model as JSON and open that file as a new model: it starts without history and keeps the current weather.".into(),
            Self::Format { found } => format!("The stored weather has an unknown format: {found}"),
            Self::Damaged => "The stored weather data is damaged.".into(),
        }
    }

    pub fn de(&self) -> String {
        match self {
            Self::TooLarge => "Die Wetterdatei ist zu groß: höchstens 8 MiB.".into(),
            Self::NotText { row } => format!("Zeile {row} ist kein UTF-8-Text."),
            Self::LineTooLong { row } => format!("Zeile {row} ist länger, als eine EPW-Zeile sein kann."),
            Self::Header { de, .. } => format!("Der EPW-Kopf kann nicht gelesen werden: {de}"),
            Self::Calendar { detail } => format!("Die Stations- oder Datenperiodenzeile ist unbrauchbar: {detail}"),
            Self::SubHourly { per_hour } => format!("Die Datei hat {per_hour} Datensätze pro Stunde. Nur stündliche Wetterdateien werden unterstützt."),
            Self::Record { row, detail } => format!("Datenzeile {row} kann nicht gelesen werden: {detail}"),
            Self::Number { column, row, value } => format!("Datenzeile {row}: {column} ist keine einfache Zahl: {value}"),
            Self::Precision { column, row, value } => format!("Datenzeile {row}: {column} {value} hat mehr Nachkommastellen, als das EPW-Format erlaubt. Es wird nicht gerundet."),
            Self::Range { column, row, value } => format!("Datenzeile {row}: {column} {value} liegt außerhalb des Bereichs."),
            Self::Missing { column, row } => format!("Datenzeile {row}: {column} ist als fehlend markiert. Zuerst die Lücke in der Wetterdatei füllen."),
            Self::Order { row } => format!("Datenzeile {row} folgt nicht auf die vorige Stunde. Die Stunden müssen lückenlos in Reihenfolge stehen, beginnend mit Stunde 1."),
            Self::PartialDay { hours } => format!("Die Datei hat {hours} Stunden. Die Daten müssen mit einem vollständigen Tag enden."),
            Self::TooManyHours => "Die Datei hat mehr als ein Jahr an Stunden (8784).".into(),
            Self::NoRecords => "Die Datei hat keine Datenzeilen.".into(),
            Self::ColumnTooLarge { column, bytes } => format!("Die Spalte {column} braucht {bytes} Byte; eine gespeicherte Spalte darf höchstens 65536 haben."),
            Self::NoRoom => "Im Modell ist kein Platz für einen weiteren Wetterimport: Das Dokument würde 6 MiB überschreiten. Rückgängig macht keinen Platz frei. Das Modell als JSON exportieren und diese Datei als neues Modell öffnen: Es beginnt ohne Verlauf und behält das aktuelle Wetter.".into(),
            Self::Format { found } => format!("Das gespeicherte Wetter hat ein unbekanntes Format: {found}"),
            Self::Damaged => "Die gespeicherten Wetterdaten sind beschädigt.".into(),
        }
    }
}

/// 🔢️ The exact integer of a plain decimal at `scale` places; `Ok(None)` when it would have to be rounded.
fn scaled(text: &str, scale: u32) -> Result<Option<i64>, ()> {
    let text = text.trim();
    let (negative, digits) = match text.as_bytes().first() {
        Some(b'-') => (true, &text[1..]),
        Some(b'+') => (false, &text[1..]),
        _ => (false, text),
    };
    let (whole, fraction) = digits.split_once('.').unwrap_or((digits, ""));
    if whole.len() + fraction.len() == 0 || !whole.bytes().chain(fraction.bytes()).all(|byte| byte.is_ascii_digit()) {
        return Err(());
    }
    let kept = fraction.len().min(scale as usize);
    if fraction[kept..].bytes().any(|byte| byte != b'0') {
        return Ok(None);
    }
    let mut value = 0_i64;
    for byte in whole.bytes().chain(fraction[..kept].bytes()).chain(std::iter::repeat_n(b'0', scale as usize - kept)) {
        value = value.checked_mul(10).and_then(|value| value.checked_add(i64::from(byte - b'0'))).ok_or(())?;
    }
    Ok(Some(if negative { -value } else { value }))
}

fn formatted(value: i32, scale: u32) -> String {
    if scale == 0 {
        return value.to_string();
    }
    let unit = 10_u32.pow(scale);
    let magnitude = value.unsigned_abs();
    format!("{}{}.{:0places$}", if value < 0 { "-" } else { "" }, magnitude / unit, magnitude % unit, places = scale as usize)
}

fn hex(digest: [u8; 32]) -> String {
    semio_framework_hash::hex_lower(&digest)
}

/// 📎️ The stored weather. Station values are the lexemes of the source file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EmbeddedWeather {
    pub source_name: String,
    pub source_sha256: String,
    pub city: String,
    pub latitude: String,
    pub longitude: String,
    pub elevation: String,
    pub time_zone: String,
    pub actual_dates: bool,
    pub hours: u32,
    pub columns_sha256: String,
    pub columns: Vec<Vec<u8>>,
}

/// 📈️ What the window states about stored weather.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Headline {
    pub first_month_day: (u8, u8),
    pub last_month_day: (u8, u8),
    pub mean_dry_bulb_c: f64,
    pub minimum_dry_bulb_c: f64,
    pub maximum_dry_bulb_c: f64,
}

/// 🌊️ Reads one EPW file in chunks of any size and keeps the stored columns only.
pub struct Reader {
    source_name: String,
    hasher: Sha256,
    bytes: usize,
    line: Vec<u8>,
    lines: usize,
    header: Vec<String>,
    head: Option<EpwSnapshot>,
    calendar: WeatherCalendar,
    values: [Vec<i32>; 15],
    first: Option<WeatherRecord>,
    previous: Option<WeatherRecord>,
}

impl Reader {
    pub fn new(source_name: &str) -> Self {
        Self { source_name: source_name.chars().take(255).collect(), hasher: Sha256::new(), bytes: 0, line: Vec::new(), lines: 0, header: Vec::new(), head: None, calendar: WeatherCalendar::TypicalYear, values: Default::default(), first: None, previous: None }
    }

    /// 🔢️ Data rows taken so far.
    pub fn hours(&self) -> usize {
        self.values[0].len()
    }

    pub fn push(&mut self, chunk: &[u8]) -> Result<(), Refusal> {
        self.bytes = self.bytes.saturating_add(chunk.len());
        if self.bytes > MAXIMUM_SOURCE_BYTES {
            return Err(Refusal::TooLarge);
        }
        self.hasher.update(chunk);
        for part in chunk.split_inclusive(|byte| *byte == b'\n') {
            if self.line.len() + part.len() > MAXIMUM_LINE_BYTES {
                return Err(Refusal::LineTooLong { row: self.lines + 1 });
            }
            self.line.extend_from_slice(part);
            if part.ends_with(b"\n") {
                self.take_line()?;
            }
        }
        Ok(())
    }

    fn take_line(&mut self) -> Result<(), Refusal> {
        self.lines += 1;
        let bytes = std::mem::take(&mut self.line);
        let text = std::str::from_utf8(&bytes).map_err(|_| Refusal::NotText { row: self.lines })?.trim_end_matches(['\r', '\n']);
        let text = if self.lines == 1 { text.trim_start_matches('\u{feff}') } else { text };
        if self.header.len() < 8 {
            self.header.push(text.to_string());
            return Ok(());
        }
        if text.trim().is_empty() {
            return Ok(());
        }
        if self.head.is_none() {
            let (head, calendar) = head_of(&self.header, text)?;
            (self.head, self.calendar) = (Some(head), calendar);
        }
        let row = self.hours() + 1;
        if row > MAXIMUM_HOURS {
            return Err(Refusal::TooManyHours);
        }
        let record = parse_record_line(text).map_err(|detail| Refusal::Record { row, detail })?;
        self.take_record(&record, row)
    }

    fn take_record(&mut self, record: &EpwRecord, row: usize) -> Result<(), Refusal> {
        let mut values = [0_i32; 15];
        for (column, value) in COLUMNS.iter().zip(&mut values) {
            let text = (column.read)(record);
            let exact = scaled(text, column.scale).map_err(|()| Refusal::Number { column: column.name, row, value: text.into() })?.ok_or_else(|| Refusal::Precision { column: column.name, row, value: text.into() })?;
            if column.missing.is_some_and(|missing| exact >= i64::from(missing)) {
                return Err(Refusal::Missing { column: column.name, row });
            }
            let fits = if column.width == 2 { i16::try_from(exact).is_ok() } else { i32::try_from(exact).is_ok() };
            *value = i32::try_from(exact).ok().filter(|_| fits).ok_or_else(|| Refusal::Range { column: column.name, row, value: text.into() })?;
        }
        let weather = crate::weather_record(record).map_err(|error| Refusal::Record { row, detail: error.to_string() })?;
        let first = *self.first.get_or_insert(weather);
        if (self.previous.is_none() && weather.hour != 0) || !admit_row(self.calendar, first, self.previous, weather) {
            return Err(Refusal::Order { row });
        }
        self.previous = Some(weather);
        for (column, value) in self.values.iter_mut().zip(values) {
            column.push(value);
        }
        Ok(())
    }

    /// 🏁️ Takes the last line and deflates the columns.
    pub fn finish(mut self) -> Result<EmbeddedWeather, Refusal> {
        if !self.line.is_empty() {
            self.take_line()?;
        }
        let hours = self.hours();
        let Some(head) = self.head.take() else { return Err(Refusal::NoRecords) };
        if hours % 24 != 0 {
            return Err(Refusal::PartialDay { hours });
        }
        let mut raw = Vec::with_capacity(hours * BYTES_PER_HOUR);
        let mut columns = Vec::with_capacity(COLUMNS.len());
        for (column, values) in COLUMNS.iter().zip(&self.values) {
            let bytes = planes(values, column.width);
            columns.push(deflated(column.name, &bytes)?);
            raw.extend_from_slice(&bytes);
        }
        if columns.iter().map(Vec::len).sum::<usize>() > MAXIMUM_STORED_BYTES {
            return Err(Refusal::TooLarge);
        }
        let location = &head.location;
        Ok(EmbeddedWeather {
            source_name: self.source_name,
            source_sha256: hex(self.hasher.finalize()),
            city: location.city.trim().into(),
            latitude: location.latitude.trim().into(),
            longitude: location.longitude.trim().into(),
            elevation: location.elevation.trim().into(),
            time_zone: location.time_zone.trim().into(),
            actual_dates: self.calendar == WeatherCalendar::ActualDates,
            hours: hours as u32,
            columns_sha256: hex(Sha256::digest(&raw)),
            columns,
        })
    }
}

/// 📥️ Reads a whole file.
pub fn read(source_name: &str, bytes: &[u8]) -> Result<EmbeddedWeather, Refusal> {
    let mut reader = Reader::new(source_name);
    reader.push(bytes)?;
    reader.finish()
}

fn head_of(header: &[String], first_row: &str) -> Result<(EpwSnapshot, WeatherCalendar), Refusal> {
    let mut text = header.join("\n");
    text.push('\n');
    text.push_str(first_row);
    let head = decode_epw(&text).map_err(|error| Refusal::Header { en: error.en, de: error.de })?;
    if head.data_periods.records_per_hour != 1 {
        return Err(Refusal::SubHourly { per_hour: head.data_periods.records_per_hour });
    }
    let calendar = crate::weather_metadata(&head).map_err(|error| Refusal::Calendar { detail: error.to_string() })?.calendar;
    Ok((head, calendar))
}

fn planes(values: &[i32], width: usize) -> Vec<u8> {
    (0..width).flat_map(|plane| values.iter().map(move |value| value.to_le_bytes()[plane])).collect()
}

/// 🗜️ One column deflated, refused when it does not fit one guest block.
fn deflated(name: &'static str, raw: &[u8]) -> Result<Vec<u8>, Refusal> {
    let stored = semio_framework_deflate::deflate(raw);
    if stored.len() > MAXIMUM_COLUMN_BYTES {
        return Err(Refusal::ColumnTooLarge { column: name, bytes: stored.len() });
    }
    Ok(stored)
}

impl EmbeddedWeather {
    /// 🗜️ The column block: every column inflated under the length its hours declare, then checked as a whole.
    fn raw(&self) -> Result<Vec<u8>, Refusal> {
        let hours = self.hours as usize;
        if hours == 0 || hours > MAXIMUM_HOURS || hours % 24 != 0 || self.columns.len() != COLUMNS.len() {
            return Err(Refusal::Damaged);
        }
        let mut raw = Vec::with_capacity(hours * BYTES_PER_HOUR);
        for (column, stored) in COLUMNS.iter().zip(&self.columns) {
            let expected = hours * column.width;
            if stored.len() > MAXIMUM_COLUMN_BYTES {
                return Err(Refusal::Damaged);
            }
            let values = semio_framework_deflate::inflate(stored, expected).map_err(|_| Refusal::Damaged)?;
            if values.len() != expected {
                return Err(Refusal::Damaged);
            }
            raw.extend_from_slice(&values);
        }
        if hex(Sha256::digest(&raw)) != self.columns_sha256 {
            return Err(Refusal::Damaged);
        }
        Ok(raw)
    }

    /// 🔁️ The EPW snapshot a run reads, with the stored columns at their original values; every column no run reads is zero.
    pub fn snapshot(&self) -> Result<EpwSnapshot, Refusal> {
        let raw = self.raw()?;
        let hours = self.hours as usize;
        let mut records = vec![EpwRecord::from_fields(std::array::from_fn(|_| "0".into())); hours];
        let mut offset = 0;
        for column in &COLUMNS {
            for (hour, record) in records.iter_mut().enumerate() {
                *(column.write)(record) = formatted(stored_value(&raw[offset..], column.width, hours, hour), column.scale);
            }
            offset += column.width * hours;
        }
        let date = |record: &EpwRecord| if self.actual_dates { format!("{}/{}/{}", record.year, record.month, record.day) } else { format!("{}/{}", record.month, record.day) };
        let (Some(first), Some(last)) = (records.first(), records.last()) else { return Err(Refusal::Damaged) };
        let period = EpwDataPeriod { name: "Data".into(), start_day_of_week: "Sunday".into(), start_date: date(first), end_date: date(last) };
        Ok(EpwSnapshot {
            schema: STDIO_EPW_DOCUMENT_SCHEMA.into(),
            location: EpwLocation { city: self.city.clone(), state_province: String::new(), country: String::new(), source: String::new(), wmo: String::new(), latitude: self.latitude.clone(), longitude: self.longitude.clone(), time_zone: self.time_zone.clone(), elevation: self.elevation.clone() },
            design_conditions: "DESIGN CONDITIONS,0".into(),
            typical_extreme_periods: "TYPICAL/EXTREME PERIODS,0".into(),
            ground_temperatures: "GROUND TEMPERATURES,0".into(),
            holidays_dst: "HOLIDAYS/DAYLIGHT SAVINGS,No,0,0,0".into(),
            comments_1: "COMMENTS 1".into(),
            comments_2: "COMMENTS 2".into(),
            data_periods: EpwDataPeriods { records_per_hour: 1, periods: vec![period] },
            records,
        })
    }

    /// 📈️ Period and outdoor temperatures, read from the columns alone.
    pub fn headline(&self) -> Result<Headline, Refusal> {
        let raw = self.raw()?;
        let hours = self.hours as usize;
        let value = |index: usize, hour: usize| {
            let offset: usize = COLUMNS[..index].iter().map(|column| column.width * hours).sum();
            stored_value(&raw[offset..], COLUMNS[index].width, hours, hour)
        };
        let date = |hour: usize| (value(1, hour) as u8, value(2, hour) as u8);
        let dry_bulb = (0..hours).map(|hour| value(5, hour));
        let (minimum, maximum) = dry_bulb.clone().fold((i32::MAX, i32::MIN), |(low, high), value| (low.min(value), high.max(value)));
        Ok(Headline { first_month_day: date(0), last_month_day: date(hours - 1), mean_dry_bulb_c: dry_bulb.map(f64::from).sum::<f64>() / 10.0 / hours as f64, minimum_dry_bulb_c: f64::from(minimum) / 10.0, maximum_dry_bulb_c: f64::from(maximum) / 10.0 })
    }
}

/// 🔢️ The integer of one hour in the byte planes of a column.
fn stored_value(planes: &[u8], width: usize, hours: usize, hour: usize) -> i32 {
    let mut bytes = [0_u8; 4];
    for (plane, byte) in bytes.iter_mut().take(width).enumerate() {
        *byte = planes[plane * hours + hour];
    }
    if width == 2 { i32::from(i16::from_le_bytes([bytes[0], bytes[1]])) } else { i32::from_le_bytes(bytes) }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
