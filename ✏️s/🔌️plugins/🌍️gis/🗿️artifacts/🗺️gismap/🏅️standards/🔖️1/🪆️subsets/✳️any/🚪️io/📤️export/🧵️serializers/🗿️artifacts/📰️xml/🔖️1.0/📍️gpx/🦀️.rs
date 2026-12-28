//! 📍️ gismap → GPX 1.1 — positions become waypoints, routes tracks, region rings closed track segments.
//!
//! 🔖 `IoFidelity::Lossy`: GPX has no polygons and no feature ids; a feature without `name` is named by its caption, else its id.
//!
//! @see <https://www.topografix.com/GPX/1/1/>
use crate::standards::v1::subsets::any::io::exchange::{closed, element, id_of, leaf, text_properties, written_xml};
use crate::standards::v1::subsets::any::io::export::serializers::artifacts::json::v_rfc8259::geojson::geojson_features;
use crate::GisMapSnapshot;
use semio_framework_diagnostic::TextError;
use semio_s_artifact_stdio_json::standards::v_rfc8259::subsets::geojson::schema::GeoJsonGeometry;
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;

fn point(name: &str, position: &[f64], mut described: Vec<XmlNode>) -> XmlNode {
    if let Some(elevation) = position.get(2) {
        described.insert(0, leaf("ele", elevation.to_string()));
    }
    element(name, vec![("lat", position[1].to_string()), ("lon", position[0].to_string())], described)
}

pub fn serialize_bytes(snapshot: &GisMapSnapshot) -> Result<Vec<u8>, TextError> {
    let (mut waypoints, mut tracks) = (Vec::new(), Vec::new());
    let captions = snapshot.positions.iter().chain(&snapshot.routes).chain(&snapshot.regions).map(|feature| feature.data.get("label").map(|label| label.as_str().map_or_else(|| serde_json::Value::from(label).to_string(), str::to_string)));
    for (feature, caption) in geojson_features(snapshot)?.into_iter().zip(captions) {
        let properties = text_properties(&feature);
        let property = |key: &str| properties.iter().find(|(name, _)| name == key).map(|(_, value)| value.clone());
        let described = |tags: &[(&str, &str)]| -> Vec<XmlNode> {
            tags.iter().filter_map(|(tag, key)| property(key).or_else(|| (*key == "name").then(|| caption.clone().unwrap_or_else(|| id_of(&feature)))).map(|value| leaf(tag, value))).collect()
        };
        let lines = match &feature.geometry {
            Some(GeoJsonGeometry::Point(position)) => {
                waypoints.push(point("wpt", position, described(&[("name", "name"), ("cmt", "comment"), ("desc", "description"), ("sym", "symbol"), ("type", "kind")])));
                continue;
            }
            Some(GeoJsonGeometry::LineString(line)) => vec![line.clone()],
            Some(GeoJsonGeometry::Polygon(rings)) => rings.iter().map(|ring| closed(ring)).collect(),
            _ => continue,
        };
        let mut track = described(&[("name", "name"), ("cmt", "comment"), ("desc", "description"), ("type", "kind")]);
        track.extend(lines.iter().map(|line| element("trkseg", Vec::new(), line.iter().map(|position| point("trkpt", position, Vec::new())).collect())));
        tracks.push(element("trk", Vec::new(), track));
    }
    waypoints.append(&mut tracks);
    written_xml("gismap→gpx", element("gpx", vec![("version", "1.1".to_string()), ("creator", "semio".to_string()), ("xmlns", "http://www.topografix.com/GPX/1/1".to_string())], waypoints))
}
