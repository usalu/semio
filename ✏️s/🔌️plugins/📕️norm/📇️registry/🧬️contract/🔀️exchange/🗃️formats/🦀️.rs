//! 🗃️ The input formats and what their leaves share: the `path`/`value` rows and the sheet names of the workbook layout.

use crate::io::{export, import};
use crate::leaves::{cell_text, flatten, parse_cell, parse_path, path_text, unflatten, Schema};
use crate::{ExchangeError, ExchangeFile};
use semio_framework_value::DslValue;

pub(crate) const INDEX_SHEET: &str = "index";
pub(crate) const GENERAL_SHEET: &str = "general";
pub(crate) const ITEM_COLUMN: &str = "=";

/// 🔤️ The formats the inputs of a norm are exchanged in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputFormat {
    Json,
    Csv,
    Tsv,
    Xlsx,
}

impl InputFormat {
    pub const ALL: [InputFormat; 4] = [InputFormat::Json, InputFormat::Csv, InputFormat::Tsv, InputFormat::Xlsx];

    pub fn extension(self) -> &'static str {
        match self {
            Self::Json => "json",
            Self::Csv => "csv",
            Self::Tsv => "tsv",
            Self::Xlsx => "xlsx",
        }
    }

    pub fn mime(self) -> &'static str {
        match self {
            Self::Json => "application/json",
            Self::Csv => "text/csv",
            Self::Tsv => "text/tab-separated-values",
            Self::Xlsx => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        }
    }

    /// 🔎️ The format a file name or bare extension names.
    pub fn of_name(name: &str) -> Option<Self> {
        let extension = name.rsplit('.').next().unwrap_or(name).to_ascii_lowercase();
        Self::ALL.into_iter().find(|format| format.extension() == extension)
    }
}

/// 📤️ The inputs `value` of one norm as a file named `stem.<extension>`.
pub fn write_inputs(value: &DslValue, schema: &Schema, format: InputFormat, stem: &str) -> Result<ExchangeFile, ExchangeError> {
    let write = match format {
        InputFormat::Json => export::json::write,
        InputFormat::Csv => export::csv::write,
        InputFormat::Tsv => export::tsv::write,
        InputFormat::Xlsx => export::xlsx::write,
    };
    Ok(ExchangeFile { name: format!("{stem}.{}", format.extension()), mime: format.mime(), bytes: write(value, schema)? })
}

/// 📥️ Reads a file of `format` back into the value tree.
pub fn read_inputs(bytes: &[u8], schema: &Schema, format: InputFormat) -> Result<DslValue, ExchangeError> {
    let read = match format {
        InputFormat::Json => import::json::read,
        InputFormat::Csv => import::csv::read,
        InputFormat::Tsv => import::tsv::read,
        InputFormat::Xlsx => import::xlsx::read,
    };
    read(bytes, schema)
}

/// 🔤️ The text of a file without its byte order mark.
pub(crate) fn utf8<'a>(bytes: &'a [u8], format: &str) -> Result<&'a str, ExchangeError> {
    std::str::from_utf8(bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes)).map_err(|error| ExchangeError::new(format, error.to_string()))
}

pub(crate) fn long_rows(value: &DslValue, schema: &Schema) -> Vec<Vec<String>> {
    let mut rows = vec![vec!["path".to_string(), "value".to_string()]];
    rows.extend(flatten(value).into_iter().map(|(path, leaf)| vec![path_text(&path), cell_text(&leaf, schema.kind(&path))]));
    rows
}

pub(crate) fn read_long(records: Vec<Vec<String>>, schema: &Schema) -> Result<DslValue, ExchangeError> {
    let mut records = records.into_iter();
    let header = records.next().unwrap_or_default();
    if header.first().map(String::as_str) != Some("path") || header.get(1).map(String::as_str) != Some("value") {
        return Err(ExchangeError::new("row 1", "the first row must be 'path' and 'value'"));
    }
    let mut leaves = Vec::new();
    for (index, record) in records.enumerate() {
        let place = format!("row {}", index + 2);
        if record.iter().all(String::is_empty) {
            continue;
        }
        if record.iter().skip(2).any(|cell| !cell.is_empty()) {
            return Err(ExchangeError::new(place, "more than the two columns 'path' and 'value'"));
        }
        let path = parse_path(record.first().map(String::as_str).unwrap_or_default())?;
        if path.is_empty() {
            return Err(ExchangeError::new(place, "the path is missing"));
        }
        if let Some(value) = parse_cell(record.get(1).map(String::as_str).unwrap_or_default(), schema.kind(&path), &place)? {
            leaves.push((path, value));
        }
    }
    unflatten(leaves)
}
