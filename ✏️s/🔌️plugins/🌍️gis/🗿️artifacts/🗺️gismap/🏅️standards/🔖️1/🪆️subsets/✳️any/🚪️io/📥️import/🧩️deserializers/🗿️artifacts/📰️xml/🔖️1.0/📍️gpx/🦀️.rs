//! 📍️ gismap ← GPX 1.1 — waypoints become positions (`ele` the altitude), routes and track segments become routes.
//! `name`, `desc`, `cmt`, `sym`, `type` and `time` become `name`, `description`, `comment`, `symbol`, `kind`, `time`.
//!
//! 🔖 `IoFidelity::Lossy`: feature ids are assigned; segments and routes under two points, per-point data of tracks and
//! extensions are dropped.
//!
//! @see <https://www.topografix.com/GPX/1/1/>
use crate::standards::v1::subsets::any::io::exchange::{attribute, children, feature, imported, local, named, number, parsed_xml, text_of};
use crate::standards::v1::subsets::any::io::import::deserializers::artifacts::json::v_rfc8259::geojson::RenamedIds;
use crate::GisMapSnapshot;
use semio_framework_diagnostic::TextError;
use semio_s_artifact_stdio_json::standards::v_rfc8259::subsets::geojson::schema::{GeoJsonFeature, GeoJsonGeometry, GeoJsonPosition};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;

const LABEL: &str = "gismap←gpx";
const PROPERTIES: [(&str, &str); 6] = [("name", "name"), ("desc", "description"), ("cmt", "comment"), ("sym", "symbol"), ("type", "kind"), ("time", "time")];

fn properties(node: &XmlNode) -> Vec<(String, String)> {
    PROPERTIES.iter().filter_map(|(tag, key)| named(node, tag).next().map(|child| (key.to_string(), text_of(child)))).collect()
}

fn vertex(node: &XmlNode) -> Result<GeoJsonPosition, TextError> {
    let coordinate = |name: &str| number(LABEL, attribute(node, name).unwrap_or_default());
    let mut position = vec![coordinate("lon")?, coordinate("lat")?];
    if let Some(elevation) = named(node, "ele").next() {
        position.push(number(LABEL, &text_of(elevation))?);
    }
    Ok(position)
}

fn path<'a>(node: &'a XmlNode, point: &'a str) -> Result<Vec<GeoJsonPosition>, TextError> {
    named(node, point).map(vertex).collect()
}

pub fn deserialize_bytes(bytes: &[u8]) -> Result<GisMapSnapshot, TextError> {
    read_bytes(bytes).map(|(snapshot, _)| snapshot)
}

/// 📥️ [`deserialize_bytes`] with the ids it had to change.
pub fn read_bytes(bytes: &[u8]) -> Result<(GisMapSnapshot, RenamedIds), TextError> {
    imported(LABEL, &features(bytes)?)
}

/// 🧾️ The features of one GPX document.
pub fn features(bytes: &[u8]) -> Result<Vec<GeoJsonFeature>, TextError> {
    let root = parsed_xml(LABEL, bytes, "gpx")?;
    let mut features = Vec::new();
    for node in children(&root) {
        let lines = match local(node) {
            Some("wpt") => {
                features.push(feature(None, GeoJsonGeometry::Point(vertex(node)?), properties(node)));
                continue;
            }
            Some("rte") => vec![path(node, "rtept")?],
            Some("trk") => named(node, "trkseg").map(|segment| path(segment, "trkpt")).collect::<Result<Vec<_>, _>>()?,
            _ => continue,
        };
        let mut lines: Vec<_> = lines.into_iter().filter(|line| line.len() >= 2).collect();
        let geometry = match lines.len() {
            0 => continue,
            1 => GeoJsonGeometry::LineString(lines.remove(0)),
            _ => GeoJsonGeometry::MultiLineString(lines),
        };
        features.push(feature(None, geometry, properties(node)));
    }
    Ok(features)
}
