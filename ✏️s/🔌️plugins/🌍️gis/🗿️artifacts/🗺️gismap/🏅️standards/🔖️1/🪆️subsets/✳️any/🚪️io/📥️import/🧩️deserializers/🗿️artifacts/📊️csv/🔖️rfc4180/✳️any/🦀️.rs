//! 📊️ gismap ← CSV (RFC 4180, header row) — a row with a `wkt` cell (any well-known text geometry) takes that
//! geometry, any other row the position at `lat`/`latitude`/`y` and `lon`/`lng`/`longitude`/`x` (`alt`/`ele` optional).
//! `id` names the feature, every other non-empty column is a text property. Columns are separated by commas, or by
//! semicolons or tabs as spreadsheets of many locales write them, then with decimal commas in the coordinate columns.
//!
//! 🔖 `IoFidelity::Lossy`: property types are text.
//!
//! @see <https://www.rfc-editor.org/rfc/rfc4180>
use crate::standards::v1::subsets::any::io::exchange::{feature, imported, number, shape_geometry, wkt};
use crate::standards::v1::subsets::any::io::import::deserializers::artifacts::json::v_rfc8259::any::{import_error, utf8_source};
use crate::standards::v1::subsets::any::io::import::deserializers::artifacts::json::v_rfc8259::geojson::RenamedIds;
use crate::GisMapSnapshot;
use semio_framework_diagnostic::TextError;
use semio_s_artifact_stdio_csv::standards::v_rfc4180::subsets::any::io::text::snapshot::decode_csv_with;
use semio_s_artifact_stdio_csv::CsvRecord;
use semio_s_artifact_stdio_json::standards::v_rfc8259::subsets::geojson::schema::{GeoJsonFeature, GeoJsonGeometry};

const LABEL: &str = "gismap←csv";
/// 🧷️ Stands for a comma of a cell while another separator is read as the comma.
const KEPT_COMMA: char = '\u{1f}';

/// 🪓️ The column separator of a file, read off its header line outside quotes: `;` or a tab where one outnumbers the
/// commas, else the comma.
pub fn separator(file: &[u8]) -> u8 {
    let (mut quoted, mut counts) = (false, [0_usize; 3]);
    for byte in file {
        match byte {
            b'"' => quoted = !quoted,
            b'\r' | b'\n' if !quoted => break,
            b',' if !quoted => counts[0] += 1,
            b';' if !quoted => counts[1] += 1,
            b'\t' if !quoted => counts[2] += 1,
            _ => {}
        }
    }
    [(b';', counts[1]), (b'\t', counts[2])].into_iter().fold((b',', counts[0]), |best, found| if found.1 > best.1 { found } else { best }).0
}

fn records(text: &str, separator: char) -> Vec<CsvRecord> {
    if separator == ',' {
        return decode_csv_with(text, true).records;
    }
    let mut quoted = false;
    let commas: String = text.chars().map(|letter| match letter {
        '"' => {
            quoted = !quoted;
            letter
        }
        ',' if !quoted => KEPT_COMMA,
        found if found == separator && !quoted => ',',
        other => other,
    }).collect();
    let mut records = decode_csv_with(&commas, true).records;
    for field in records.iter_mut().flat_map(|record| record.fields.iter_mut()) {
        field.value = field.value.replace(KEPT_COMMA, ",");
    }
    records
}

pub fn deserialize_bytes(bytes: &[u8]) -> Result<GisMapSnapshot, TextError> {
    read_bytes(bytes).map(|(snapshot, _)| snapshot)
}

/// 📥️ [`deserialize_bytes`] with the ids it had to change.
pub fn read_bytes(bytes: &[u8]) -> Result<(GisMapSnapshot, RenamedIds), TextError> {
    imported(LABEL, &features(utf8_source(LABEL, bytes)?, 0)?)
}

/// 🧾️ The features of a header row and the records below it; `before` records of the file precede them.
pub fn features(text: &str, before: usize) -> Result<Vec<GeoJsonFeature>, TextError> {
    let separator = char::from(separator(text.as_bytes()));
    let records = records(text, separator);
    let header = records.first().ok_or_else(|| import_error(LABEL, "the file has no header row"))?;
    let names: Vec<&str> = header.fields.iter().map(|field| field.value.trim()).collect();
    let column = |aliases: &[&str]| names.iter().position(|name| aliases.iter().any(|alias| name.eq_ignore_ascii_case(alias)));
    let (id, shape) = (column(&["id"]), column(&["wkt"]));
    let (lat, lon, alt) = (column(&["lat", "latitude", "y"]), column(&["lon", "lng", "longitude", "x"]), column(&["alt", "altitude", "elevation", "ele"]));
    if shape.is_none() && (lat.is_none() || lon.is_none()) {
        return Err(import_error(LABEL, "the header names neither a latitude and longitude column nor a wkt column"));
    }
    let mut features = Vec::new();
    for (row, record) in records.iter().enumerate().skip(1) {
        if record.fields.iter().all(|field| field.value.is_empty()) {
            continue;
        }
        let cell = |index: Option<usize>| index.and_then(|index| record.fields.get(index)).map_or("", |field| field.value.as_str());
        let geometry = if cell(shape).is_empty() {
            let coordinate = |index| {
                let (label, written) = (format!("{LABEL}: row {}", before + row + 1), cell(index));
                match written.split_once(',').filter(|_| separator != ',' && !written.contains('.')) {
                    Some((whole, fraction)) => number(&label, &format!("{whole}.{fraction}")).or_else(|_| number(&label, written)),
                    None => number(&label, written),
                }
            };
            let mut position = vec![coordinate(lon)?, coordinate(lat)?];
            if !cell(alt).is_empty() {
                position.push(coordinate(alt)?);
            }
            GeoJsonGeometry::Point(position)
        } else {
            let Some(found) = wkt::geometry(cell(shape)).map_err(|error| import_error(LABEL, format!("row {}: {error}", before + row + 1)))? else { continue };
            shape_geometry(&found)
        };
        let properties = names
            .iter()
            .enumerate()
            .filter(|(index, _)| ![id, shape, lat, lon, alt].contains(&Some(*index)) && !cell(Some(*index)).is_empty())
            .map(|(index, name)| (name.to_string(), cell(Some(index)).to_string()))
            .collect();
        features.push(feature((!cell(id).is_empty()).then(|| cell(id).to_string()), geometry, properties));
    }
    Ok(features)
}
