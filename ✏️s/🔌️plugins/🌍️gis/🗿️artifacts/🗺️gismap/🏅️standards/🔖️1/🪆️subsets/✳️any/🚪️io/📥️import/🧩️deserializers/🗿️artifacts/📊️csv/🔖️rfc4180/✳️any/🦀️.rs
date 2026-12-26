//! 📊️ gismap ← CSV (RFC 4180, header row) — a row with a `wkt` cell (`POINT`, `LINESTRING`, `POLYGON`) takes that
//! geometry, any other row the position at `lat`/`latitude`/`y` and `lon`/`lng`/`longitude`/`x` (`alt`/`ele` optional).
//! `id` names the feature, every other non-empty column is a text property.
//!
//! 🔖 `IoFidelity::Lossy`: property types are text.
//!
//! @see <https://www.rfc-editor.org/rfc/rfc4180>
use crate::standards::v1::subsets::any::io::exchange::{feature, imported, number};
use crate::standards::v1::subsets::any::io::import::deserializers::artifacts::json::v_rfc8259::any::{import_error, utf8_source};
use crate::standards::v1::subsets::any::io::import::deserializers::artifacts::json::v_rfc8259::geojson::RenamedIds;
use crate::GisMapSnapshot;
use semio_framework_diagnostic::TextError;
use semio_s_artifact_stdio_csv::standards::v_rfc4180::subsets::any::io::text::snapshot::decode_csv_with;
use semio_s_artifact_stdio_json::standards::v_rfc8259::subsets::geojson::schema::{GeoJsonGeometry, GeoJsonPosition};

const LABEL: &str = "gismap←csv";

fn vertex(text: &str) -> Result<GeoJsonPosition, TextError> {
    let position = text.split_whitespace().map(|part| number(LABEL, part)).collect::<Result<Vec<_>, _>>()?;
    if position.len() < 2 {
        return Err(import_error(LABEL, format!("WKT vertex \"{text}\" is not lon lat [alt]")));
    }
    Ok(position)
}

fn path(text: &str) -> Result<Vec<GeoJsonPosition>, TextError> {
    text.split(',').map(vertex).collect()
}

fn wkt(text: &str) -> Result<GeoJsonGeometry, TextError> {
    let unknown = || import_error(LABEL, format!("\"{text}\" is not a WKT POINT, LINESTRING or POLYGON"));
    let (kind, body) = text.trim().split_once('(').ok_or_else(unknown)?;
    let body = body.strip_suffix(')').ok_or_else(unknown)?;
    match kind.split_whitespace().next().unwrap_or_default().to_ascii_uppercase().as_str() {
        "POINT" => vertex(body).map(GeoJsonGeometry::Point),
        "LINESTRING" => path(body).map(GeoJsonGeometry::LineString),
        "POLYGON" => {
            let rings = body.split(')').filter_map(|ring| ring.split_once('(')).map(|(_, ring)| path(ring)).collect::<Result<Vec<_>, _>>()?;
            if rings.is_empty() {
                return Err(unknown());
            }
            Ok(GeoJsonGeometry::Polygon(rings))
        }
        _ => Err(unknown()),
    }
}

pub fn deserialize_bytes(bytes: &[u8]) -> Result<GisMapSnapshot, TextError> {
    read_bytes(bytes).map(|(snapshot, _)| snapshot)
}

/// 📥️ [`deserialize_bytes`] with the ids it had to change.
pub fn read_bytes(bytes: &[u8]) -> Result<(GisMapSnapshot, RenamedIds), TextError> {
    let records = decode_csv_with(utf8_source(LABEL, bytes)?, true).records;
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
            let coordinate = |index| number(&format!("{LABEL}: row {}", row + 1), cell(index));
            let mut position = vec![coordinate(lon)?, coordinate(lat)?];
            if !cell(alt).is_empty() {
                position.push(coordinate(alt)?);
            }
            GeoJsonGeometry::Point(position)
        } else {
            wkt(cell(shape)).map_err(|error| TextError { message: format!("row {}: {}", row + 1, error.message), ..error })?
        };
        let properties = names
            .iter()
            .enumerate()
            .filter(|(index, _)| ![id, shape, lat, lon, alt].contains(&Some(*index)) && !cell(Some(*index)).is_empty())
            .map(|(index, name)| (name.to_string(), cell(Some(index)).to_string()))
            .collect();
        features.push(feature((!cell(id).is_empty()).then(|| cell(id).to_string()), geometry, properties));
    }
    imported(LABEL, &features)
}
