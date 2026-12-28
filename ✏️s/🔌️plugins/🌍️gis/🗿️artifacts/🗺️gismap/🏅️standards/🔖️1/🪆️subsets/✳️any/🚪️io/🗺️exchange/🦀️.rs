//! 🔁️ gismap ⇄ GPX 1.1, KML 2.2 and CSV (RFC 4180) with their dialects and composer rows, and the file formats of the
//! editor's exchange: KMZ, TopoJSON, well-known text and Shapefiles. GPX and KML go through `s.stdio.xml`, CSV through
//! `s.stdio.csv`, and features through the GeoJSON feature model of the sibling GeoJSON leaves, so ids and families
//! follow one rule.
use crate::standards::v1::subsets::any::io::import::deserializers::artifacts::json::{v_rfc8259::any::{checked_import, import_error, utf8_source}, v_rfc8259::geojson::{gis_map_features_from_geojson, RenamedIds}};
use crate::standards::v1::subsets::any::io::io_registry::rebuild_native_snapshot;
use self::shape::Shape;
use crate::GisMapSnapshot;
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_framework_diagnostic::TextError;
use semio_plugin::io::{ComposeError, ComposeFuture, ComposedArtifact, ComposerEntry, Confidence, ErasedComposeSource, IoPayload};
use semio_s_artifact_stdio_json::standards::v_rfc8259::subsets::base::schema::snapshot::JsonValue;
use semio_s_artifact_stdio_json::standards::v_rfc8259::subsets::geojson::io::text::snapshot::exact_serde_value;
use semio_s_artifact_stdio_json::standards::v_rfc8259::subsets::geojson::schema::{GeoJsonFeature, GeoJsonGeometry, GeoJsonId};
use semio_s_artifact_stdio_xml::schema::snapshot::{XmlAttr, XmlDeclaration, XmlDocument, XmlNode};
use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::{xml_document_from_text, xml_document_to_text_checked};
use serde_json::Value;

#[path = "📦️archive/🦀️.rs"]
pub mod archive;
#[path = "🧭️crs/🦀️.rs"]
pub mod crs;
#[path = "🪜️reading/🦀️.rs"]
pub mod reading;
#[path = "🔶️shape/🦀️.rs"]
pub mod shape;
#[path = "✂️spans/🦀️.rs"]
pub mod spans;
#[path = "🧩️shapefile/🦀️.rs"]
pub mod shapefile;
#[path = "🕸️topology/🦀️.rs"]
pub mod topology;
#[path = "🔷️wkt/🦀️.rs"]
pub mod wkt;
#[path = "../📥️import/🧩️deserializers/🗿️artifacts/📊️csv/🔖️rfc4180/✳️any/🦀️.rs"]
pub mod csv_in;
#[path = "../📥️import/🧩️deserializers/🗿️artifacts/🔣️json/🔖️rfc8259/🧭️referenced/🦀️.rs"]
pub mod json_in;
#[path = "../📤️export/🧵️serializers/🗿️artifacts/🗜️kmz/🔖️2.2/✳️any/🦀️.rs"]
pub mod kmz_out;
#[path = "../📥️import/🧩️deserializers/🗿️artifacts/🧩️shp/🔖️1998/✳️any/🦀️.rs"]
pub mod shp_in;
#[path = "../📤️export/🧵️serializers/🗿️artifacts/🧩️shp/🔖️1998/✳️any/🦀️.rs"]
pub mod shp_out;
#[path = "../📥️import/🧩️deserializers/🗿️artifacts/🔣️json/🔖️rfc8259/🗺️topojson/🦀️.rs"]
pub mod topojson_in;
#[path = "../📥️import/🧩️deserializers/🗿️artifacts/🔷️wkt/🔖️1.2/✳️any/🦀️.rs"]
pub mod wkt_in;
#[path = "../📤️export/🧵️serializers/🗿️artifacts/🔷️wkt/🔖️1.2/✳️any/🦀️.rs"]
pub mod wkt_out;
#[path = "../📤️export/🧵️serializers/🗿️artifacts/📊️csv/🔖️rfc4180/✳️any/🦀️.rs"]
pub mod csv_out;
#[path = "../📥️import/🧩️deserializers/🗿️artifacts/📰️xml/🔖️1.0/📍️gpx/🦀️.rs"]
pub mod gpx_in;
#[path = "../📤️export/🧵️serializers/🗿️artifacts/📰️xml/🔖️1.0/📍️gpx/🦀️.rs"]
pub mod gpx_out;
#[path = "../📥️import/🧩️deserializers/🗿️artifacts/📰️xml/🔖️1.0/🌏️kml/🦀️.rs"]
pub mod kml_in;
#[path = "../📤️export/🧵️serializers/🗿️artifacts/📰️xml/🔖️1.0/🌏️kml/🦀️.rs"]
pub mod kml_out;

pub const GPX_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.xml", standard: StandardId("1.0"), subset: SubsetId("gpx") };
pub const KML_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.xml", standard: StandardId("1.0"), subset: SubsetId("kml") };
pub const CSV_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.csv", standard: StandardId("rfc4180"), subset: SubsetId("*") };

/// 🪆️ The deepest element nesting an XML import accepts; the XML parser recurses once per level.
pub const MAX_XML_DEPTH: usize = 64;

/// 📥️ The reader of a dialect this module imports.
pub fn reader(dialect: Dialect) -> Option<fn(&[u8]) -> Result<GisMapSnapshot, TextError>> {
    match dialect {
        dialect if dialect == GPX_DIALECT => Some(gpx_in::deserialize_bytes),
        dialect if dialect == KML_DIALECT => Some(kml_in::deserialize_bytes),
        dialect if dialect == CSV_DIALECT => Some(csv_in::deserialize_bytes),
        _ => None,
    }
}

fn compose(sources: &[ErasedComposeSource], dialect: Dialect, write: fn(&GisMapSnapshot) -> Result<Vec<u8>, TextError>) -> ComposeFuture<'_> {
    Box::pin(async move {
        let snapshot = rebuild_native_snapshot(sources)?;
        let bytes = write(&snapshot).map_err(|error| ComposeError { message: error.to_string(), diagnostics: Vec::new() })?;
        Ok(ComposedArtifact { dialect, payload: IoPayload::Binary(bytes), diagnostics: Vec::new(), confidence: Confidence::Medium })
    })
}

fn compose_gpx(sources: &[ErasedComposeSource]) -> ComposeFuture<'_> {
    compose(sources, GPX_DIALECT, gpx_out::serialize_bytes)
}

fn compose_kml(sources: &[ErasedComposeSource]) -> ComposeFuture<'_> {
    compose(sources, KML_DIALECT, kml_out::serialize_bytes)
}

fn compose_csv(sources: &[ErasedComposeSource]) -> ComposeFuture<'_> {
    compose(sources, CSV_DIALECT, csv_out::serialize_bytes)
}

/// 🧾️ The export composer rows of this module.
pub fn rows() -> Vec<ComposerEntry> {
    vec![
        ComposerEntry { writes: GPX_DIALECT, reads: &[crate::GISMAP_DIALECT], compose: compose_gpx },
        ComposerEntry { writes: KML_DIALECT, reads: &[crate::GISMAP_DIALECT], compose: compose_kml },
        ComposerEntry { writes: CSV_DIALECT, reads: &[crate::GISMAP_DIALECT], compose: compose_csv },
    ]
}

/// 🔶️ A file geometry in the GeoJSON model.
pub fn shape_geometry(shape: &Shape) -> GeoJsonGeometry {
    match shape {
        Shape::Point(position) => GeoJsonGeometry::Point(position.clone()),
        Shape::MultiPoint(path) => GeoJsonGeometry::MultiPoint(path.clone()),
        Shape::Line(path) => GeoJsonGeometry::LineString(path.clone()),
        Shape::MultiLine(paths) => GeoJsonGeometry::MultiLineString(paths.clone()),
        Shape::Polygon(rings) => GeoJsonGeometry::Polygon(rings.clone()),
        Shape::MultiPolygon(polygons) => GeoJsonGeometry::MultiPolygon(polygons.clone()),
        Shape::Collection(members) => GeoJsonGeometry::GeometryCollection(members.iter().map(shape_geometry).collect()),
    }
}

/// 🔶️ A GeoJSON geometry as a file geometry.
pub fn feature_shape(geometry: &GeoJsonGeometry) -> Shape {
    match geometry {
        GeoJsonGeometry::Point(position) => Shape::Point(position.clone()),
        GeoJsonGeometry::MultiPoint(path) => Shape::MultiPoint(path.clone()),
        GeoJsonGeometry::LineString(path) => Shape::Line(path.clone()),
        GeoJsonGeometry::MultiLineString(paths) => Shape::MultiLine(paths.clone()),
        GeoJsonGeometry::Polygon(rings) => Shape::Polygon(rings.iter().map(|ring| closed(ring)).collect()),
        GeoJsonGeometry::MultiPolygon(polygons) => Shape::MultiPolygon(polygons.iter().map(|rings| rings.iter().map(|ring| closed(ring)).collect()).collect()),
        GeoJsonGeometry::GeometryCollection(members) => Shape::Collection(members.iter().map(feature_shape).collect()),
    }
}

/// 📍️ A GeoJSON feature of a file geometry with typed properties.
pub fn shape_feature(id: Option<String>, shape: &Shape, properties: Vec<(String, Value)>) -> GeoJsonFeature {
    GeoJsonFeature { id: id.map(GeoJsonId::Text), geometry: Some(shape_geometry(shape)), properties: Some(properties.into_iter().map(|(name, value)| (name, JsonValue::from(value))).collect()) }
}

/// 🚫️ The refusal of a file in a coordinate system the map cannot convert.
pub fn unsupported_system(label: &str, system: &str) -> TextError {
    import_error(label, format!("the coordinate system \"{system}\" is not supported"))
}

/// 🌐️ Refuses positions that are no longitude and latitude, the sign of a projected file that names no system.
pub fn require_degrees(label: &str, shape: &Shape) -> Result<(), TextError> {
    let mut degrees = true;
    shape.clone().for_positions(&mut |position| degrees &= position.len() >= 2 && position[0].abs() <= 180.0 && position[1].abs() <= 90.0);
    if degrees { Ok(()) } else { Err(import_error(label, "the file names no coordinate system")) }
}

/// 🔢️ A finite number.
pub fn number(label: &str, text: &str) -> Result<f64, TextError> {
    text.trim().parse::<f64>().ok().filter(|value| value.is_finite()).ok_or_else(|| import_error(label, format!("\"{text}\" is not a number")))
}

/// 📍️ A GeoJSON feature with text properties.
pub fn feature(id: Option<String>, geometry: GeoJsonGeometry, properties: Vec<(String, String)>) -> GeoJsonFeature {
    GeoJsonFeature { id: id.map(GeoJsonId::Text), geometry: Some(geometry), properties: Some(properties.into_iter().map(|(name, value)| (name, JsonValue::from(Value::String(value)))).collect()) }
}

/// 🗺️ The checked map of imported features and the ids that had to change.
pub fn imported(label: &str, features: &[GeoJsonFeature]) -> Result<(GisMapSnapshot, RenamedIds), TextError> {
    let (snapshot, renamed) = gis_map_features_from_geojson(features);
    checked_import(label, snapshot).map(|snapshot| (snapshot, renamed))
}

/// 🏷️ An exported feature's properties as text: strings verbatim, everything else as JSON.
pub fn text_properties(feature: &GeoJsonFeature) -> Vec<(String, String)> {
    feature.properties.iter().flatten().map(|(name, value)| (name.clone(), match exact_serde_value(value) {
        Value::String(text) => text,
        other => other.to_string(),
    })).collect()
}

/// 🪪️ An exported feature's id.
pub fn id_of(feature: &GeoJsonFeature) -> String {
    match &feature.id {
        Some(GeoJsonId::Text(id)) => id.clone(),
        _ => String::new(),
    }
}

/// 🔁️ A ring closed on its first vertex.
pub fn closed(ring: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let mut ring = ring.to_vec();
    if ring.first() != ring.last() {
        ring.extend(ring.first().cloned());
    }
    ring
}

fn nesting(text: &str) -> usize {
    let (mut rest, mut depth, mut deepest) = (text, 0_usize, 0_usize);
    while let Some(at) = rest.find('<') {
        rest = &rest[at..];
        let close = if rest.starts_with("<!--") { "-->" } else if rest.starts_with("<![CDATA[") { "]]>" } else { ">" };
        let Some(end) = rest.find(close) else { break };
        if rest.starts_with("</") {
            depth = depth.saturating_sub(1);
        } else if !rest.starts_with("<!") && !rest.starts_with("<?") && !rest[..end].ends_with('/') {
            depth += 1;
            deepest = deepest.max(depth);
        }
        rest = &rest[end + close.len()..];
    }
    deepest
}

/// 🌳️ The bounded root element `root` of an XML source.
pub fn parsed_xml(label: &str, bytes: &[u8], root: &str) -> Result<XmlNode, TextError> {
    let text = utf8_source(label, bytes)?;
    if nesting(text) > MAX_XML_DEPTH {
        return Err(import_error(label, format!("elements nest deeper than {MAX_XML_DEPTH}")));
    }
    let mut document = xml_document_from_text(text).map_err(|error| import_error(label, error))?;
    document.root.take().filter(|node| local(node) == Some(root)).ok_or_else(|| import_error(label, format!("the root element is not <{root}>")))
}

/// 📤️ The XML 1.0 file of `root`.
pub fn written_xml(label: &str, root: XmlNode) -> Result<Vec<u8>, TextError> {
    let document = XmlDocument { root: Some(root), declaration: Some(XmlDeclaration::new("1.0", Some("UTF-8".to_string()), None)), ..XmlDocument::default() };
    xml_document_to_text_checked(&document).map(String::into_bytes).map_err(|error| import_error(label, error))
}

/// 🔤️ An element's name without its namespace prefix.
pub fn local(node: &XmlNode) -> Option<&str> {
    match node {
        XmlNode::Element { name, .. } => name.rsplit(':').next(),
        _ => None,
    }
}

/// 👶️ An element's child nodes.
pub fn children(node: &XmlNode) -> &[XmlNode] {
    match node {
        XmlNode::Element { children, .. } => children,
        _ => &[],
    }
}

/// 🔎️ An element's child elements named `name`.
pub fn named<'a>(node: &'a XmlNode, name: &'a str) -> impl Iterator<Item = &'a XmlNode> {
    children(node).iter().filter(move |child| local(child) == Some(name))
}

/// 📝️ An element's trimmed character data.
pub fn text_of(node: &XmlNode) -> String {
    let text: String = children(node).iter().filter_map(|child| match child {
        XmlNode::Text { text } | XmlNode::CData { text } => Some(text.as_str()),
        _ => None,
    }).collect();
    text.trim().to_string()
}

/// 🏷️ An element's attribute.
pub fn attribute<'a>(node: &'a XmlNode, name: &str) -> Option<&'a str> {
    match node {
        XmlNode::Element { attrs, .. } => attrs.iter().find(|attr| attr.name == name).map(|attr| attr.value.as_str()),
        _ => None,
    }
}

/// 🧱️ An element.
pub fn element(name: &str, attrs: Vec<(&str, String)>, children: Vec<XmlNode>) -> XmlNode {
    XmlNode::Element { name: name.to_string(), attrs: attrs.into_iter().map(|(name, value)| XmlAttr { name: name.to_string(), value }).collect(), children }
}

/// 🍃️ An element holding only text.
pub fn leaf(name: &str, text: String) -> XmlNode {
    element(name, Vec::new(), vec![XmlNode::Text { text }])
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
#[cfg(test)]
#[path = "🧪️tests/🔷️formats/🦀️.rs"]
mod format_tests;
