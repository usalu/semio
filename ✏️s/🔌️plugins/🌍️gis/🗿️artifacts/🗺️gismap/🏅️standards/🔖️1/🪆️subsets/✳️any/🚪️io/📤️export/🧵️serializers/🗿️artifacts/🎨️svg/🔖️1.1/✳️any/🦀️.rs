//! 🗺️ gismap → svg — the map's fitted page drawing (`page_drawing`: markers, routes and
//! regions, north up) written as SVG 1.1 by `s.stdio.semio/v1/drawing`'s own export leaf.
//!
//! 🔖 `IoFidelity::Lossy`: a picture of the map — coordinates are shifted onto the page and feature
//! ids and payloads beyond geometry are not carried.
use crate::standards::v1::subsets::any::schema::drawing_bridge::gis_map_snapshot_to_drawing;
use crate::GisMapSnapshot;
use semio_framework_value::{DslValue, Number};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::SemioDrawingSnapshot;
use {semio_s_artifact_stdio_semio_drawing_export::encode_drawing, semio_s_artifact_stdio_semio_drawing::io::SemioDrawingFormat};

/// 📐️ The longer side of a map picture's feature area, in page units.
pub const PAGE_EXTENT: f64 = 1024.0;

pub fn register() {}

/// 📍️ Every `[lon, lat]` a feature payload draws.
fn vertices(data: &DslValue) -> Vec<[f64; 2]> {
    let chain = data.get("points").or_else(|| data.get("ring")).and_then(DslValue::as_array).unwrap_or_default();
    let mut found: Vec<[f64; 2]> = chain.iter().filter_map(|entry| Some([entry.as_array()?.first()?.as_f64()?, entry.as_array()?.get(1)?.as_f64()?])).collect();
    if let Some((lon, lat)) = data.get("lon").and_then(DslValue::as_f64).zip(data.get("lat").and_then(DslValue::as_f64)) {
        found.push([lon, lat]);
    }
    found
}

/// 🪄️ The payload with its drawn geometry moved by `at`.
fn placed(data: &DslValue, at: &impl Fn([f64; 2]) -> [f64; 2]) -> DslValue {
    let number = |value: f64| DslValue::Number(Number::Float(value));
    let point = data.get("lon").and_then(DslValue::as_f64).zip(data.get("lat").and_then(DslValue::as_f64)).map(|(lon, lat)| at([lon, lat]));
    let chain = |value: &DslValue| DslValue::Array(vertices(&DslValue::Object(vec![("points".to_string(), value.clone())])).into_iter().map(|vertex| DslValue::Array(at(vertex).into_iter().map(number).collect())).collect());
    DslValue::Object(
        data.as_object()
            .unwrap_or_default()
            .iter()
            .map(|(key, value)| {
                let moved = match (key.as_str(), point) {
                    ("lon", Some(point)) => number(point[0]),
                    ("lat", Some(point)) => number(point[1]),
                    ("points" | "ring", _) => chain(value),
                    ("holes", _) => DslValue::Array(value.as_array().unwrap_or_default().iter().map(chain).collect()),
                    _ => value.clone(),
                };
                (key.clone(), moved)
            })
            .collect(),
    )
}

/// 🔭️ The page drawing of the map fitted to [`PAGE_EXTENT`]: geographic degrees are scaled to page units, longitudes
/// shortened by the cosine of the middle latitude so shapes keep their proportions.
pub fn page_drawing(snapshot: &GisMapSnapshot) -> SemioDrawingSnapshot {
    let features = snapshot.positions.iter().chain(snapshot.routes.iter()).chain(snapshot.regions.iter());
    let (low, high) = features.flat_map(|feature| vertices(&feature.data)).fold(([f64::MAX; 2], [f64::MIN; 2]), |(low, high), [x, y]| ([low[0].min(x), low[1].min(y)], [high[0].max(x), high[1].max(y)]));
    if low[0] > high[0] {
        return gis_map_snapshot_to_drawing(snapshot);
    }
    let shortening = ((low[1] + high[1]) / 2.0).to_radians().cos().abs().max(0.01);
    let span = ((high[0] - low[0]) * shortening).max(high[1] - low[1]);
    let scale = if span > 0.0 { PAGE_EXTENT / span } else { 1.0 };
    let at = |[lon, lat]: [f64; 2]| [(lon - low[0]) * shortening * scale, (lat - low[1]) * scale];
    let mut page = snapshot.clone();
    for feature in page.positions.iter_mut().chain(page.routes.iter_mut()).chain(page.regions.iter_mut()) {
        feature.data = placed(&feature.data, &at);
    }
    gis_map_snapshot_to_drawing(&page)
}

pub fn serialize_bytes(snapshot: &GisMapSnapshot) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    encode_drawing(&page_drawing(snapshot), SemioDrawingFormat::Svg).map_err(|error| semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("gismap→svg: {error}"), semio_framework_diagnostic::TextSpan::at(1, 1)))
}
