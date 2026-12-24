//! 🌏️ gismap → KML 2.2 — one `Placemark` per feature with its id, `name`, `description` and every other property as
//! `ExtendedData`.
//!
//! 🔖 `IoFidelity::Semantic`: ids and geometry survive the sibling import; property values come back as text.
//!
//! @see <https://docs.ogc.org/is/12-007r2/12-007r2.html>
use crate::standards::v1::subsets::any::io::exchange::{closed, element, id_of, leaf, text_properties, written_xml};
use crate::standards::v1::subsets::any::io::export::serializers::artifacts::json::v_rfc8259::geojson::geojson_features;
use crate::GisMapSnapshot;
use semio_framework_diagnostic::TextError;
use semio_s_artifact_stdio_json::standards::v_rfc8259::subsets::geojson::schema::GeoJsonGeometry;
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;

fn coordinates(positions: &[Vec<f64>]) -> XmlNode {
    leaf("coordinates", positions.iter().map(|position| position.iter().map(f64::to_string).collect::<Vec<_>>().join(",")).collect::<Vec<_>>().join(" "))
}

fn geometry(geometry: &GeoJsonGeometry) -> Option<XmlNode> {
    Some(match geometry {
        GeoJsonGeometry::Point(position) => element("Point", Vec::new(), vec![coordinates(std::slice::from_ref(position))]),
        GeoJsonGeometry::LineString(line) => element("LineString", Vec::new(), vec![coordinates(line)]),
        GeoJsonGeometry::Polygon(rings) => element("Polygon", Vec::new(), rings.iter().enumerate().map(|(index, ring)| element(if index == 0 { "outerBoundaryIs" } else { "innerBoundaryIs" }, Vec::new(), vec![element("LinearRing", Vec::new(), vec![coordinates(&closed(ring))])])).collect()),
        _ => return None,
    })
}

pub fn serialize_bytes(snapshot: &GisMapSnapshot) -> Result<Vec<u8>, TextError> {
    let placemarks = geojson_features(snapshot)?
        .iter()
        .map(|feature| {
            let (described, extended): (Vec<_>, Vec<_>) = text_properties(feature).into_iter().partition(|(name, _)| name == "name" || name == "description");
            let mut nodes: Vec<XmlNode> = ["name", "description"].into_iter().filter_map(|tag| described.iter().find(|(name, _)| name == tag).map(|(_, value)| leaf(tag, value.clone()))).collect();
            if !extended.is_empty() {
                nodes.push(element("ExtendedData", Vec::new(), extended.into_iter().map(|(name, value)| element("Data", vec![("name", name)], vec![leaf("value", value)])).collect()));
            }
            nodes.extend(feature.geometry.as_ref().and_then(geometry));
            element("Placemark", vec![("id", id_of(feature))], nodes)
        })
        .collect();
    written_xml("gismap→kml", element("kml", vec![("xmlns", "http://www.opengis.net/kml/2.2".to_string())], vec![element("Document", Vec::new(), placemarks)]))
}
