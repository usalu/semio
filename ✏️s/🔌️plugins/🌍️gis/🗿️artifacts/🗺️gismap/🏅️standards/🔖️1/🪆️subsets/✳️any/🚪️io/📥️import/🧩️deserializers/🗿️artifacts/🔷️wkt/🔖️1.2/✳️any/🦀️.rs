//! 🔷️ gismap ← well-known text — one feature per geometry, an `SRID` of a supported system converted to WGS84;
//! multi-part geometries and collections become one feature per part.
//!
//! @see <https://www.ogc.org/standard/sfa/>
use crate::standards::v1::subsets::any::io::exchange::{crs, require_degrees, shape_feature, unsupported_system, wkt};
use crate::standards::v1::subsets::any::io::import::deserializers::artifacts::json::v_rfc8259::any::import_error;
use semio_framework_diagnostic::TextError;
use semio_framework_surface::terrain::geodetic_projection::CoordinateSystem;
use semio_s_artifact_stdio_json::standards::v_rfc8259::subsets::geojson::schema::GeoJsonFeature;

const LABEL: &str = "gismap←wkt";

/// 🧾️ The features of some geometries of a file; `srid` is the system in force before them.
pub fn features(text: &str, srid: Option<u32>) -> Result<Vec<GeoJsonFeature>, TextError> {
    let mut features = Vec::new();
    for (own, mut shape) in wkt::geometries(text).map_err(|error| import_error(LABEL, error))? {
        if let Some(code) = own.or(srid).filter(|code| *code != 0) {
            let system = CoordinateSystem::from_epsg(code).ok_or_else(|| unsupported_system(LABEL, &format!("EPSG:{code}")))?;
            shape.for_positions(&mut |position| crs::to_wgs84(system, position));
        }
        require_degrees(LABEL, &shape)?;
        features.push(shape_feature(None, &shape, Vec::new()));
    }
    Ok(features)
}
