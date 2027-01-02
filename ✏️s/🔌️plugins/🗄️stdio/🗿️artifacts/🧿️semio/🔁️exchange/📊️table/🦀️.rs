//! 🔁️ Named tables to bytes and back: csv, tsv, xlsx, json and html, each through the stdio codec that owns the format.

#[path = "📊️csv/🦀️.rs"]
mod delimited;
#[path = "📕️xlsx/🦀️.rs"]
pub mod spreadsheet;
#[path = "🧾️json/🦀️.rs"]
mod json;
#[path = "🌐️html/🦀️.rs"]
pub mod html;

use std::fmt;

/// 🗣️ A language for user-facing texts; none is assumed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    En,
    De,
}

/// 🕳️ What a format could not hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LossKind {
    ExtraTablesDropped,
    FormulaFlattened,
    ControlCharacterReplaced,
    SheetNameChanged,
    DateWrittenAsText,
    DateReadAsText,
    NumberWrittenAsText,
    RaggedRowPadded,
    ColumnNamesChanged,
    ErrorValueKeptAsText,
    MergedCellsSplit,
    ContentOutsideTables,
    FormattingDropped,
    ImageDropped,
    ListFlattened,
    LinkTargetDropped,
    PageBreakDropped,
    LayoutDropped,
    TextRecoveredOnly,
    CharacterUnavailableInFont,
    NotesDropped,
    UnsupportedBlock,
}

/// 🩺️ One thing lost, where it was and how often; show each as a diagnostic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Loss {
    pub kind: LossKind,
    pub place: String,
    pub count: usize,
}

impl Loss {
    pub fn new(kind: LossKind, place: impl Into<String>, count: usize) -> Self {
        Self { kind, place: place.into(), count }
    }

    pub fn code(&self) -> &'static str {
        match self.kind {
            LossKind::ExtraTablesDropped => "exchange.extra-tables-dropped",
            LossKind::FormulaFlattened => "exchange.formula-flattened",
            LossKind::ControlCharacterReplaced => "exchange.control-character-replaced",
            LossKind::SheetNameChanged => "exchange.sheet-name-changed",
            LossKind::DateWrittenAsText => "exchange.date-written-as-text",
            LossKind::DateReadAsText => "exchange.date-read-as-text",
            LossKind::NumberWrittenAsText => "exchange.number-written-as-text",
            LossKind::RaggedRowPadded => "exchange.ragged-row-padded",
            LossKind::ColumnNamesChanged => "exchange.column-names-changed",
            LossKind::ErrorValueKeptAsText => "exchange.error-value-kept-as-text",
            LossKind::MergedCellsSplit => "exchange.merged-cells-split",
            LossKind::ContentOutsideTables => "exchange.content-outside-tables",
            LossKind::FormattingDropped => "exchange.formatting-dropped",
            LossKind::ImageDropped => "exchange.image-dropped",
            LossKind::ListFlattened => "exchange.list-flattened",
            LossKind::LinkTargetDropped => "exchange.link-target-dropped",
            LossKind::PageBreakDropped => "exchange.page-break-dropped",
            LossKind::LayoutDropped => "exchange.layout-dropped",
            LossKind::TextRecoveredOnly => "exchange.text-recovered-only",
            LossKind::CharacterUnavailableInFont => "exchange.character-unavailable-in-font",
            LossKind::NotesDropped => "exchange.notes-dropped",
            LossKind::UnsupportedBlock => "exchange.unsupported-block",
        }
    }

    pub fn message(&self, language: Language) -> String {
        let (en, de) = match self.kind {
            LossKind::ExtraTablesDropped => ("further tables left out; the format holds one", "weitere Tabellen weggelassen; das Format fasst nur eine"),
            LossKind::FormulaFlattened => ("formulas written as their values", "Formeln als Werte geschrieben"),
            LossKind::ControlCharacterReplaced => ("tabs or line breaks replaced by spaces", "Tabulatoren oder Zeilenumbrüche durch Leerzeichen ersetzt"),
            LossKind::SheetNameChanged => ("sheet names adjusted to the spreadsheet rules", "Blattnamen an die Regeln der Tabellenkalkulation angepasst"),
            LossKind::DateWrittenAsText => ("dates outside the spreadsheet range written as text", "Daten außerhalb des Kalenderbereichs als Text geschrieben"),
            LossKind::DateReadAsText => ("dates with unsupported precision or timezone read as text", "Daten mit nicht unterstützter Genauigkeit oder Zeitzone als Text gelesen"),
            LossKind::NumberWrittenAsText => ("infinite or undefined numbers written as text", "unendliche oder undefinierte Zahlen als Text geschrieben"),
            LossKind::RaggedRowPadded => ("rows of unequal length aligned to the columns", "ungleich lange Zeilen an die Spalten angeglichen"),
            LossKind::ColumnNamesChanged => ("empty or repeated column names made unique", "leere oder doppelte Spaltennamen eindeutig gemacht"),
            LossKind::ErrorValueKeptAsText => ("error values read as text", "Fehlerwerte als Text gelesen"),
            LossKind::MergedCellsSplit => ("merged cells split", "verbundene Zellen getrennt"),
            LossKind::ContentOutsideTables => ("content outside tables ignored", "Inhalt außerhalb von Tabellen ignoriert"),
            LossKind::FormattingDropped => ("character formatting dropped", "Zeichenformatierung verworfen"),
            LossKind::ImageDropped => ("images left out", "Bilder weggelassen"),
            LossKind::ListFlattened => ("list structure flattened to paragraphs", "Listenstruktur zu Absätzen abgeflacht"),
            LossKind::LinkTargetDropped => ("link targets dropped", "Linkziele verworfen"),
            LossKind::PageBreakDropped => ("page breaks dropped", "Seitenumbrüche verworfen"),
            LossKind::LayoutDropped => ("positions and page layout dropped", "Positionen und Seitenlayout verworfen"),
            LossKind::TextRecoveredOnly => ("only the text was recovered", "nur der Text wurde übernommen"),
            LossKind::CharacterUnavailableInFont => ("characters missing from the font replaced", "in der Schrift fehlende Zeichen ersetzt"),
            LossKind::NotesDropped => ("speaker notes left out", "Sprechernotizen weggelassen"),
            LossKind::UnsupportedBlock => ("content the format cannot express left out", "vom Format nicht darstellbarer Inhalt weggelassen"),
        };
        let text = match language {
            Language::En => en,
            Language::De => de,
        };
        if self.place.is_empty() { format!("{text} ({})", self.count) } else { format!("{}: {text} ({})", self.place, self.count) }
    }
}

/// 📒️ Collects losses, merging repeats of one kind at one place.
#[derive(Debug, Default)]
pub struct Losses(Vec<Loss>);

impl Losses {
    pub fn add(&mut self, kind: LossKind, place: &str) {
        match self.0.iter_mut().find(|loss| loss.kind == kind && loss.place == place) {
            Some(loss) => loss.count += 1,
            None => self.0.push(Loss::new(kind, place, 1)),
        }
    }

    pub fn into_vec(self) -> Vec<Loss> {
        self.0
    }
}

/// 📦️ Encoded bytes and what did not fit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Exported {
    pub bytes: Vec<u8>,
    pub losses: Vec<Loss>,
}

/// 🚫️ Bytes that are not of the format, or content no encoder accepts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExchangeError {
    pub message: String,
}

impl ExchangeError {
    pub fn new(message: impl fmt::Display) -> Self {
        Self { message: message.to_string() }
    }
}

impl fmt::Display for ExchangeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for ExchangeError {}

/// 🔤️ Decodes UTF-8 text, dropping a byte order mark.
pub fn utf8(bytes: &[u8]) -> Result<&str, ExchangeError> {
    std::str::from_utf8(bytes).map(|text| text.strip_prefix('\u{feff}').unwrap_or(text)).map_err(|error| ExchangeError::new(format!("not UTF-8 text: {error}")))
}

/// 🗂️ The table formats.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TableFormat {
    Csv,
    Tsv,
    Xlsx,
    Json,
    Html,
}

impl TableFormat {
    pub const ALL: [TableFormat; 5] = [Self::Csv, Self::Tsv, Self::Xlsx, Self::Json, Self::Html];

    pub fn extension(self) -> &'static str {
        match self {
            Self::Csv => "csv",
            Self::Tsv => "tsv",
            Self::Xlsx => "xlsx",
            Self::Json => "json",
            Self::Html => "html",
        }
    }

    pub fn media_type(self) -> &'static str {
        match self {
            Self::Csv => "text/csv",
            Self::Tsv => "text/tab-separated-values",
            Self::Xlsx => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            Self::Json => "application/json",
            Self::Html => "text/html",
        }
    }

    pub fn from_extension(extension: &str) -> Option<Self> {
        let extension = extension.trim_start_matches('.').to_ascii_lowercase();
        Self::ALL.into_iter().find(|format| format.extension() == extension || (extension == "htm" && *format == Self::Html))
    }

    pub fn label(self, language: Language) -> &'static str {
        match (self, language) {
            (Self::Csv, Language::En) => "Comma-separated values (CSV)",
            (Self::Csv, Language::De) => "Kommagetrennte Werte (CSV)",
            (Self::Tsv, Language::En) => "Tab-separated values (TSV)",
            (Self::Tsv, Language::De) => "Tabulatorgetrennte Werte (TSV)",
            (Self::Xlsx, Language::En) => "Excel workbook (XLSX)",
            (Self::Xlsx, Language::De) => "Excel-Arbeitsmappe (XLSX)",
            (Self::Json, _) => "JSON",
            (Self::Html, Language::En) => "Web page (HTML)",
            (Self::Html, Language::De) => "Webseite (HTML)",
        }
    }

    pub fn holds_many_tables(self) -> bool {
        matches!(self, Self::Xlsx | Self::Json | Self::Html)
    }
}

/// 📅️ A calendar date with an optional time of day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Date {
    pub year: i32,
    pub month: u8,
    pub day: u8,
    pub time: Option<(u8, u8, u8)>,
}

impl Date {
    pub fn parse(iso: &str) -> Option<Self> {
        let iso = iso.trim();
        let (date, time) = match iso.split_once(['T', ' ']) {
            Some((date, time)) => (date, Some(time.trim_end_matches('Z'))),
            None => (iso, None),
        };
        let mut parts = date.split('-');
        let (year, month, day) = (parts.next()?, parts.next()?, parts.next()?);
        if parts.next().is_some() || year.len() != 4 || month.len() != 2 || day.len() != 2 || [year, month, day].iter().any(|part| !part.bytes().all(|byte| byte.is_ascii_digit())) {
            return None;
        }
        let (year, month, day): (i32, u8, u8) = (year.parse().ok()?, month.parse().ok()?, day.parse().ok()?);
        if !(1..=12).contains(&month) || day == 0 || day > days_in_month(year, month) {
            return None;
        }
        let time = match time {
            None => None,
            Some(time) => {
                let mut parts = time.split(':');
                let hour: u8 = parts.next()?.parse().ok()?;
                let minute: u8 = parts.next()?.parse().ok()?;
                let second: u8 = match parts.next() {
                    Some(second) => second.split('.').next()?.parse().ok()?,
                    None => 0,
                };
                if parts.next().is_some() || hour > 23 || minute > 59 || second > 59 {
                    return None;
                }
                Some((hour, minute, second))
            }
        };
        Some(Self { year, month, day, time })
    }

    pub fn iso(&self) -> String {
        match self.time {
            None => format!("{:04}-{:02}-{:02}", self.year, self.month, self.day),
            Some((hour, minute, second)) => format!("{:04}-{:02}-{:02}T{hour:02}:{minute:02}:{second:02}", self.year, self.month, self.day),
        }
    }
}

fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        2 if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// 🔲️ One typed cell.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Cell {
    #[default]
    Empty,
    Text(String),
    Integer(i64),
    Number(f64),
    Bool(bool),
    Date(Date),
    Formula { expression: String, cached: Option<Box<Cell>> },
}

impl Cell {
    /// 🔤️ The cell as the text a text format holds.
    pub fn text(&self) -> String {
        match self {
            Self::Empty => String::new(),
            Self::Text(text) => text.clone(),
            Self::Integer(value) => value.to_string(),
            Self::Number(value) => value.to_string(),
            Self::Bool(value) => value.to_string(),
            Self::Date(date) => date.iso(),
            Self::Formula { cached: Some(cached), .. } => cached.text(),
            Self::Formula { expression, cached: None } => format!("={expression}"),
        }
    }

    pub fn as_number(&self) -> Option<f64> {
        match self {
            Self::Integer(value) => Some(*value as f64),
            Self::Number(value) => Some(*value),
            Self::Text(text) => text.trim().parse().ok().filter(|value: &f64| value.is_finite()),
            Self::Formula { cached: Some(cached), .. } => cached.as_number(),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(value) => Some(*value),
            Self::Text(text) if text.trim().eq_ignore_ascii_case("true") => Some(true),
            Self::Text(text) if text.trim().eq_ignore_ascii_case("false") => Some(false),
            Self::Formula { cached: Some(cached), .. } => cached.as_bool(),
            _ => None,
        }
    }

    pub fn as_date(&self) -> Option<Date> {
        match self {
            Self::Date(date) => Some(*date),
            Self::Text(text) => Date::parse(text),
            Self::Formula { cached: Some(cached), .. } => cached.as_date(),
            _ => None,
        }
    }
}

macro_rules! cell_from {
    ($($source:ty => $build:expr),* $(,)?) => {
        $(impl From<$source> for Cell {
            fn from(value: $source) -> Self {
                $build(value)
            }
        })*
    };
}

cell_from!(
    &str => |value: &str| Cell::Text(value.to_string()),
    String => Cell::Text,
    i64 => Cell::Integer,
    i32 => |value: i32| Cell::Integer(i64::from(value)),
    u32 => |value: u32| Cell::Integer(i64::from(value)),
    usize => |value: usize| i64::try_from(value).map_or_else(|_| Cell::Text(value.to_string()), Cell::Integer),
    f64 => Cell::Number,
    bool => Cell::Bool,
    Date => Cell::Date,
);

impl<T: Into<Cell>> From<Option<T>> for Cell {
    fn from(value: Option<T>) -> Self {
        value.map_or(Cell::Empty, Into::into)
    }
}

/// 📋️ One named table: column names and rows of cells.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Table {
    pub name: String,
    pub columns: Vec<String>,
    pub rows: Vec<Vec<Cell>>,
}

impl Table {
    pub fn new(name: impl Into<String>, columns: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self { name: name.into(), columns: columns.into_iter().map(Into::into).collect(), rows: Vec::new() }
    }

    pub fn push(&mut self, row: Vec<Cell>) {
        self.rows.push(row);
    }

    pub fn column(&self, name: &str) -> Option<usize> {
        self.columns.iter().position(|column| column == name)
    }
}

/// 📥️ Decoded tables and what could not be read.
#[derive(Clone, Debug, PartialEq)]
pub struct ImportedTables {
    pub tables: Vec<Table>,
    pub losses: Vec<Loss>,
}

/// 📐️ Aligns every row to the column count, widening the columns for longer rows.
fn align(table: &Table, losses: &mut Losses) -> Table {
    let width = table.rows.iter().map(Vec::len).max().unwrap_or(0).max(table.columns.len());
    let mut aligned = table.clone();
    if width > aligned.columns.len() {
        aligned.columns.resize(width, String::new());
    }
    for row in &mut aligned.rows {
        if row.len() != width {
            losses.add(LossKind::RaggedRowPadded, &table.name);
            row.resize(width, Cell::Empty);
        }
    }
    aligned
}

fn borrow_single_rectangular(tables: &[Table]) -> Option<&Table> {
    let [table] = tables else { return None };
    table.rows.iter().all(|row| row.len() == table.columns.len()).then_some(table)
}

/// 📤️ Writes tables in one format; formats holding one table write the first.
pub fn export_tables(tables: &[Table], format: TableFormat) -> Result<Exported, ExchangeError> {
    let mut losses = Losses::default();
    if matches!(format, TableFormat::Csv | TableFormat::Html) {
        if let Some(table) = borrow_single_rectangular(tables) {
            let bytes = match format {
                TableFormat::Csv => delimited::write_csv(Some(table), &mut losses),
                TableFormat::Html => html::write(std::slice::from_ref(table), &mut losses),
                _ => unreachable!(),
            };
            return Ok(Exported { bytes, losses: losses.into_vec() });
        }
    }
    let aligned: Vec<Table> = tables.iter().map(|table| align(table, &mut losses)).collect();
    if !format.holds_many_tables() {
        for table in aligned.iter().skip(1) {
            losses.add(LossKind::ExtraTablesDropped, &table.name);
        }
    }
    let bytes = match format {
        TableFormat::Csv => delimited::write_csv(aligned.first(), &mut losses),
        TableFormat::Tsv => delimited::write_tsv(aligned.first(), &mut losses),
        TableFormat::Xlsx => spreadsheet::write(&aligned, &mut losses)?,
        TableFormat::Json => json::write(&aligned, &mut losses),
        TableFormat::Html => html::write(&aligned, &mut losses),
    };
    Ok(Exported { bytes, losses: losses.into_vec() })
}

/// 📥️ Reads tables of one format.
pub fn import_tables(bytes: &[u8], format: TableFormat) -> Result<ImportedTables, ExchangeError> {
    let mut losses = Losses::default();
    let tables = match format {
        TableFormat::Csv => delimited::read_csv(utf8(bytes)?, &mut losses),
        TableFormat::Tsv => delimited::read_tsv(utf8(bytes)?, &mut losses),
        TableFormat::Xlsx => spreadsheet::read(bytes, &mut losses)?,
        TableFormat::Json => json::read(utf8(bytes)?, &mut losses)?,
        TableFormat::Html => html::read(utf8(bytes)?, &mut losses)?,
    };
    Ok(ImportedTables { tables, losses: losses.into_vec() })
}

/// 🧱️ Builds a table from a header record and data records of text.
fn from_records(records: Vec<Vec<String>>, losses: &mut Losses) -> Vec<Table> {
    let mut records = records.into_iter();
    let Some(columns) = records.next() else { return Vec::new() };
    let rows = records.map(|record| record.into_iter().map(|field| if field.is_empty() { Cell::Empty } else { Cell::Text(field) }).collect()).collect();
    vec![align(&Table { name: String::new(), columns, rows }, losses)]
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
