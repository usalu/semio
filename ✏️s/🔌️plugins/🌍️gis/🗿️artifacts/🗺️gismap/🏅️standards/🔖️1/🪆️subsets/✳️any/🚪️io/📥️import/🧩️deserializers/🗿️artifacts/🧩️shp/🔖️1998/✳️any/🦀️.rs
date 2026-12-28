//! 🧩️ gismap ← ESRI Shapefile — each record one feature (multi-part records one per part), attributes become
//! properties, an `id` attribute names the feature, and the system of the `.prj` is converted to WGS84; without one the
//! coordinates must be degrees.
//!
//! @see <https://www.esri.com/content/dam/esrisites/sitecore-archive/Files/Pdfs/library/whitepapers/pdfs/shapefile.pdf>
use crate::standards::v1::subsets::any::io::exchange::{crs, require_degrees, shape::Shape, shape_feature, shapefile};
use semio_framework_diagnostic::TextError;
use semio_framework_surface::terrain::geodetic_projection::CoordinateSystem;
use semio_s_artifact_stdio_json::standards::v_rfc8259::subsets::geojson::schema::GeoJsonFeature;
use serde_json::Value;

pub const LABEL: &str = "gismap←shp";

fn value(attribute: shapefile::Attribute) -> Value {
    match attribute {
        shapefile::Attribute::Text(text) => Value::from(text),
        shapefile::Attribute::Integer(number) => Value::from(number),
        shapefile::Attribute::Number(number) => Value::from(number),
        shapefile::Attribute::Boolean(flag) => Value::from(flag),
    }
}

/// 📍️ The feature of one record with its attribute row.
pub fn feature(mut shape: Shape, row: shapefile::Row, system: Option<CoordinateSystem>) -> Result<GeoJsonFeature, TextError> {
    if let Some(system) = system {
        shape.for_positions(&mut |position| crs::to_wgs84(system, position));
    }
    require_degrees(LABEL, &shape)?;
    let mut id = None;
    let mut properties = Vec::new();
    for (name, attribute) in row {
        match value(attribute) {
            found if name.eq_ignore_ascii_case("id") => id = Some(found.as_str().map_or_else(|| found.to_string(), str::to_string)),
            found => properties.push((name, found)),
        }
    }
    Ok(shape_feature(id, &shape, properties))
}
