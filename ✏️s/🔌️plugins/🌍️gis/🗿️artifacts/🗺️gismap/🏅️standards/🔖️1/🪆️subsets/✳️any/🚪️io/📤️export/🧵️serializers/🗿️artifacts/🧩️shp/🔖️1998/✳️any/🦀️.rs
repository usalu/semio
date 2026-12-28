//! 🧩️ gismap → zipped ESRI Shapefile — the layers `points`, `lines` and `areas` that hold features, each with `.shp`,
//! `.shx`, `.dbf`, a WGS84 `.prj` and a UTF-8 `.cpg`.
//!
//! 🔖 `IoFidelity::Lossy`: the format keeps attribute names to 10 bytes and texts to 254 bytes; properties of mixed
//! type are written as text.
//!
//! @see <https://www.esri.com/content/dam/esrisites/sitecore-archive/Files/Pdfs/library/whitepapers/pdfs/shapefile.pdf>
use crate::standards::v1::subsets::any::io::exchange::{archive, feature_shape, id_of, shapefile};
use crate::standards::v1::subsets::any::io::export::serializers::artifacts::json::v_rfc8259::geojson::geojson_features;
use crate::standards::v1::subsets::any::io::import::deserializers::artifacts::json::v_rfc8259::any::import_error;
use crate::GisMapSnapshot;
use semio_framework_diagnostic::TextError;
use semio_s_artifact_stdio_json::standards::v_rfc8259::subsets::geojson::io::text::snapshot::exact_serde_value;
use semio_s_artifact_stdio_json::standards::v_rfc8259::subsets::geojson::schema::{GeoJsonFeature, GeoJsonGeometry};
use serde_json::Value;

const LABEL: &str = "gismap→shp";
/// 🧮️ The most attributes one `.dbf` table holds.
const MAX_FIELDS: usize = 255;
const WGS84: &str = r#"GEOGCS["GCS_WGS_1984",DATUM["D_WGS_1984",SPHEROID["WGS_1984",6378137.0,298.257223563]],PRIMEM["Greenwich",0.0],UNIT["Degree",0.0174532925199433]]"#;

fn attribute(value: Value) -> Option<shapefile::Attribute> {
    Some(match value {
        Value::Null => return None,
        Value::Bool(flag) => shapefile::Attribute::Boolean(flag),
        Value::Number(number) => number.as_i64().map(shapefile::Attribute::Integer).or_else(|| number.as_f64().map(shapefile::Attribute::Number))?,
        Value::String(text) => shapefile::Attribute::Text(text),
        other => shapefile::Attribute::Text(other.to_string()),
    })
}

/// ✂️ How many texts of the map the written table cuts to [`shapefile::MAX_TEXT_BYTES`].
pub fn cut_texts(snapshot: &GisMapSnapshot) -> Result<usize, TextError> {
    let written = geojson_features(snapshot)?.into_iter().filter(|feature| matches!(feature.geometry, Some(GeoJsonGeometry::Point(_) | GeoJsonGeometry::LineString(_) | GeoJsonGeometry::Polygon(_))));
    Ok(written.map(|feature| {
        let texts = std::iter::once(Some(shapefile::Attribute::Text(id_of(&feature)))).chain(feature.properties.iter().flatten().map(|(_, value)| attribute(exact_serde_value(value))));
        texts.flatten().filter(|value| matches!(value, shapefile::Attribute::Text(text) if text.len() > shapefile::MAX_TEXT_BYTES)).count()
    }).sum())
}

pub fn serialize_bytes(snapshot: &GisMapSnapshot) -> Result<Vec<u8>, TextError> {
    let features = geojson_features(snapshot)?;
    let of = |family| features.iter().filter(move |feature| matches!((family, &feature.geometry), (shapefile::Family::Points, Some(GeoJsonGeometry::Point(_))) | (shapefile::Family::Lines, Some(GeoJsonGeometry::LineString(_))) | (shapefile::Family::Areas, Some(GeoJsonGeometry::Polygon(_)))));
    let mut files = Vec::new();
    for (name, family) in [("points", shapefile::Family::Points), ("lines", shapefile::Family::Lines), ("areas", shapefile::Family::Areas)] {
        let members: Vec<&GeoJsonFeature> = of(family).collect();
        if members.is_empty() && !(family == shapefile::Family::Points && features.is_empty()) {
            continue;
        }
        let mut names = vec!["id".to_string()];
        let mut seen = std::collections::HashSet::new();
        for (property, _) in members.iter().flat_map(|feature| feature.properties.iter().flatten()) {
            if seen.insert(property.as_str()) {
                names.push(property.clone());
            }
        }
        if names.len() > MAX_FIELDS {
            return Err(import_error(LABEL, format!("a shapefile table holds at most {MAX_FIELDS} attributes")));
        }
        let rows: Vec<Vec<Option<shapefile::Attribute>>> = members.iter().map(|feature| {
            let properties: std::collections::HashMap<&str, Value> = feature.properties.iter().flatten().map(|(name, value)| (name.as_str(), exact_serde_value(value))).collect();
            std::iter::once(Some(shapefile::Attribute::Text(id_of(feature)))).chain(names[1..].iter().map(|name| properties.get(name.as_str()).cloned().and_then(attribute))).collect()
        }).collect();
        let shapes: Vec<_> = members.iter().filter_map(|feature| feature.geometry.as_ref().map(feature_shape)).collect();
        let layer = shapefile::layer(family, &shapes, &names, &rows);
        for (extension, content) in [("shp", layer.shp), ("shx", layer.shx), ("dbf", layer.dbf), ("prj", WGS84.as_bytes().to_vec()), ("cpg", b"UTF-8".to_vec())] {
            files.push((format!("{name}.{extension}"), content));
        }
    }
    archive::packed(LABEL, &files)
}
