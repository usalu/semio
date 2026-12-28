//! 🌏️ gismap ← KML 2.2 — every `Placemark` with a geometry: `Point` a position, `LineString` and `LinearRing` a route,
//! `Polygon` a region with its holes, `MultiGeometry` one feature per part. The `id` attribute, `name`, `description`
//! and `ExtendedData/Data` carry over.
//!
//! 🔖 `IoFidelity::Lossy`: styles, folders, overlays and `SchemaData` are dropped, `ExtendedData` values are text.
//!
//! @see <https://docs.ogc.org/is/12-007r2/12-007r2.html>
use crate::standards::v1::subsets::any::io::exchange::{attribute, children, feature, imported, local, named, number, parsed_xml, text_of};
use crate::standards::v1::subsets::any::io::import::deserializers::artifacts::json::v_rfc8259::any::import_error;
use crate::standards::v1::subsets::any::io::import::deserializers::artifacts::json::v_rfc8259::geojson::RenamedIds;
use crate::GisMapSnapshot;
use semio_framework_diagnostic::TextError;
use semio_s_artifact_stdio_json::standards::v_rfc8259::subsets::geojson::schema::{GeoJsonFeature, GeoJsonGeometry, GeoJsonPosition};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;

const LABEL: &str = "gismap←kml";

fn coordinates(node: &XmlNode) -> Result<Vec<GeoJsonPosition>, TextError> {
    let text = named(node, "coordinates").next().map(text_of).unwrap_or_default();
    text.split_whitespace()
        .map(|tuple| {
            let position = tuple.split(',').map(|part| number(LABEL, part)).collect::<Result<Vec<_>, _>>()?;
            if position.len() < 2 {
                return Err(import_error(LABEL, format!("coordinate \"{tuple}\" is not lon,lat[,alt]")));
            }
            Ok(position)
        })
        .collect()
}

fn geometry(node: &XmlNode) -> Result<Option<GeoJsonGeometry>, TextError> {
    Ok(match local(node) {
        Some("Point") => coordinates(node)?.into_iter().next().map(GeoJsonGeometry::Point),
        Some("LineString" | "LinearRing") => Some(GeoJsonGeometry::LineString(coordinates(node)?)),
        Some("Polygon") => {
            let mut rings = Vec::new();
            for boundary in ["outerBoundaryIs", "innerBoundaryIs"] {
                for ring in named(node, boundary).flat_map(|boundary| named(boundary, "LinearRing")) {
                    rings.push(coordinates(ring)?);
                }
                if rings.is_empty() {
                    break;
                }
            }
            (!rings.is_empty()).then_some(GeoJsonGeometry::Polygon(rings))
        }
        Some("MultiGeometry") => Some(GeoJsonGeometry::GeometryCollection(children(node).iter().filter_map(|child| geometry(child).transpose()).collect::<Result<_, _>>()?)),
        _ => None,
    })
}

fn properties(placemark: &XmlNode) -> Vec<(String, String)> {
    let described = ["name", "description"].into_iter().filter_map(|tag| named(placemark, tag).next().map(|child| (tag.to_string(), text_of(child))));
    let extended = named(placemark, "ExtendedData")
        .flat_map(|data| named(data, "Data"))
        .filter_map(|data| Some((attribute(data, "name")?.to_string(), named(data, "value").next().map(text_of).unwrap_or_default())));
    described.chain(extended).collect()
}

fn placemarks<'a>(node: &'a XmlNode, found: &mut Vec<&'a XmlNode>) {
    if local(node) == Some("Placemark") {
        found.push(node);
    } else {
        children(node).iter().for_each(|child| placemarks(child, found));
    }
}

pub fn deserialize_bytes(bytes: &[u8]) -> Result<GisMapSnapshot, TextError> {
    read_bytes(bytes).map(|(snapshot, _)| snapshot)
}

/// 📥️ [`deserialize_bytes`] with the ids it had to change.
pub fn read_bytes(bytes: &[u8]) -> Result<(GisMapSnapshot, RenamedIds), TextError> {
    imported(LABEL, &features(bytes)?)
}

/// 🧾️ The features of one KML document.
pub fn features(bytes: &[u8]) -> Result<Vec<GeoJsonFeature>, TextError> {
    let root = parsed_xml(LABEL, bytes, "kml")?;
    let mut found = Vec::new();
    placemarks(&root, &mut found);
    let mut features = Vec::new();
    for placemark in found {
        for child in children(placemark) {
            if let Some(geometry) = geometry(child)? {
                features.push(feature(attribute(placemark, "id").map(str::to_string), geometry, properties(placemark)));
                break;
            }
        }
    }
    Ok(features)
}
