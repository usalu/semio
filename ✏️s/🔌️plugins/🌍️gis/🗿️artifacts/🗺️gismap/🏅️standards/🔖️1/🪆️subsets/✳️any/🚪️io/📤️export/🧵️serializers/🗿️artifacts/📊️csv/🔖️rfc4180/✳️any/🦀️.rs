//! 📊️ gismap → CSV (RFC 4180) — one row per feature: `id`, `lat`, `lon`, `alt` for positions, `wkt` for routes and
//! regions, then every property name in order.
//!
//! 🔖 `IoFidelity::Semantic`: ids and geometry survive the sibling import; property values come back as text.
//!
//! @see <https://www.rfc-editor.org/rfc/rfc4180>
use crate::standards::v1::subsets::any::io::exchange::{closed, id_of, text_properties};
use crate::standards::v1::subsets::any::io::export::serializers::artifacts::json::v_rfc8259::geojson::geojson_features;
use crate::GisMapSnapshot;
use semio_framework_diagnostic::TextError;
use semio_s_artifact_stdio_csv::standards::v_rfc4180::subsets::any::io::text::snapshot::encode_csv_with;
use semio_s_artifact_stdio_csv::{CsvField, CsvRecord, CsvSnapshot};
use semio_s_artifact_stdio_json::standards::v_rfc8259::subsets::geojson::schema::GeoJsonGeometry;
use std::collections::BTreeSet;

const COLUMNS: [&str; 5] = ["id", "lat", "lon", "alt", "wkt"];

fn path(positions: &[Vec<f64>]) -> String {
    positions.iter().map(|position| position.iter().map(f64::to_string).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join(", ")
}

fn record(values: Vec<String>) -> CsvRecord {
    CsvRecord { fields: values.into_iter().map(|value| CsvField { value, quoted: false }).collect() }
}

pub fn serialize_bytes(snapshot: &GisMapSnapshot) -> Result<Vec<u8>, TextError> {
    let features = geojson_features(snapshot)?;
    let names: BTreeSet<String> = features.iter().flat_map(text_properties).map(|(name, _)| name).filter(|name| !COLUMNS.iter().any(|column| name.eq_ignore_ascii_case(column))).collect();
    let mut records = vec![record(COLUMNS.iter().map(ToString::to_string).chain(names.iter().cloned()).collect())];
    for feature in &features {
        let mut cells = [id_of(feature), String::new(), String::new(), String::new(), String::new()];
        match &feature.geometry {
            Some(GeoJsonGeometry::Point(position)) => {
                cells[1] = position[1].to_string();
                cells[2] = position[0].to_string();
                cells[3] = position.get(2).map(f64::to_string).unwrap_or_default();
            }
            Some(GeoJsonGeometry::LineString(line)) => cells[4] = format!("LINESTRING ({})", path(line)),
            Some(GeoJsonGeometry::Polygon(rings)) => cells[4] = format!("POLYGON ({})", rings.iter().map(|ring| format!("({})", path(&closed(ring)))).collect::<Vec<_>>().join(", ")),
            _ => {}
        }
        let properties = text_properties(feature);
        records.push(record(cells.into_iter().chain(names.iter().map(|name| properties.iter().find(|(key, _)| key == name).map(|(_, value)| value.clone()).unwrap_or_default())).collect()));
    }
    Ok(encode_csv_with(&CsvSnapshot { records, ..CsvSnapshot::default() }, "\r\n").into_bytes())
}
