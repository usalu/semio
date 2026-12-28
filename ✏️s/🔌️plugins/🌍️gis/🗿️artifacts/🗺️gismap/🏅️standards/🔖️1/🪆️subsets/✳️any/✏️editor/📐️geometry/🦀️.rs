//! 📐️ Spherical measures of map geometry: vertex counts, route lengths, region areas and document bounds.

#[path = "🧮️operations/🦀️.rs"]
pub mod operations;

use crate::{GisMapSnapshot, MapFeature};
use semio_framework_value::DslValue;
use semio_s_artifact_gis_gismap_inferences::standards::v1::subsets::any::schema::inferences::bounds::gis_map_bounds;

/// 🌍️ Mean earth radius (GRS80), the sphere route lengths are measured on.
pub const GIS2D_MEAN_EARTH_RADIUS_METRES: f64 = 6_371_008.8;
/// 🌐️ Equatorial earth radius (WGS84), the sphere of the Chamberlain-Duquette ring area.
pub const GIS2D_EQUATORIAL_EARTH_RADIUS_METRES: f64 = 6_378_137.0;

/// 📏️ Vertex count, length and area of one feature or a sum of features.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FeatureMeasures {
    pub vertices: usize,
    pub length_metres: f64,
    pub area_square_metres: f64,
}

/// 🗺️ The smallest longitude/latitude box around every vertex and edge; `lon_min > lon_max` crosses the antimeridian.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MapBounds {
    pub lon_min: f64,
    pub lat_min: f64,
    pub lon_max: f64,
    pub lat_max: f64,
}

/// 📊️ The measures and bounds of a whole document.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DocumentMeasures {
    pub total: FeatureMeasures,
    pub bounds: Option<MapBounds>,
}

fn vertex(value: &DslValue) -> Option<[f64; 2]> {
    let pair = value.as_array()?;
    let (lon, lat) = (pair.first()?.as_f64()?, pair.get(1)?.as_f64()?);
    (lon.is_finite() && lat.is_finite()).then_some([lon, lat])
}

fn line(value: Option<&DslValue>) -> Vec<[f64; 2]> {
    value.and_then(DslValue::as_array).map(|points| points.iter().filter_map(vertex).collect()).unwrap_or_default()
}

fn ring(value: Option<&DslValue>) -> Vec<[f64; 2]> {
    let mut points = line(value);
    if points.len() > 1 && points.first() == points.last() {
        points.pop();
    }
    points
}

/// 📏️ Great-circle (haversine) length of a polyline.
pub fn path_length_metres(points: &[[f64; 2]]) -> f64 {
    points
        .windows(2)
        .map(|pair| {
            let (from_lat, to_lat) = (pair[0][1].to_radians(), pair[1][1].to_radians());
            let (half_lat, half_lon) = ((to_lat - from_lat) / 2.0, (pair[1][0] - pair[0][0]).to_radians() / 2.0);
            let chord = half_lat.sin().powi(2) + from_lat.cos() * to_lat.cos() * half_lon.sin().powi(2);
            2.0 * GIS2D_MEAN_EARTH_RADIUS_METRES * chord.sqrt().asin()
        })
        .sum()
}

/// 🔲️ Unsigned spherical area (Chamberlain-Duquette) of an open ring; edges take the short way across the antimeridian.
pub fn ring_area_square_metres(points: &[[f64; 2]]) -> f64 {
    let count = points.len();
    if count < 3 {
        return 0.0;
    }
    let sum: f64 = (0..count)
        .map(|index| {
            let span = points[(index + 1) % count][0] - points[(index + count - 1) % count][0];
            let span = if span > 180.0 { span - 360.0 } else if span < -180.0 { span + 360.0 } else { span };
            span.to_radians() * points[index][1].to_radians().sin()
        })
        .sum();
    (sum * GIS2D_EQUATORIAL_EARTH_RADIUS_METRES * GIS2D_EQUATORIAL_EARTH_RADIUS_METRES / 2.0).abs()
}

fn region_rings(data: &DslValue) -> (Vec<[f64; 2]>, Vec<Vec<[f64; 2]>>) {
    let outer = ring(data.get("ring").or_else(|| data.get("points")));
    let holes = data.get("holes").and_then(DslValue::as_array).map(|holes| holes.iter().map(|hole| ring(Some(hole))).collect()).unwrap_or_default();
    (outer, holes)
}

/// 📍️ Every `[lon, lat]` vertex of one feature payload of `collection`.
pub fn vertices(collection: &str, data: &DslValue) -> Vec<[f64; 2]> {
    match collection {
        "routes" => line(data.get("points")),
        "regions" => {
            let (outer, holes) = region_rings(data);
            outer.into_iter().chain(holes.into_iter().flatten()).collect()
        }
        _ => match (data.get("lon").and_then(DslValue::as_f64), data.get("lat").and_then(DslValue::as_f64)) {
            (Some(lon), Some(lat)) if lon.is_finite() && lat.is_finite() => vec![[lon, lat]],
            _ => Vec::new(),
        },
    }
}

/// 📐️ The measures of one feature payload of the `collection` it belongs to.
pub fn feature_measures(collection: &str, data: &DslValue) -> FeatureMeasures {
    let count = vertices(collection, data).len();
    match collection {
        "routes" => FeatureMeasures { vertices: count, length_metres: path_length_metres(&line(data.get("points"))), area_square_metres: 0.0 },
        "regions" => {
            let (outer, holes) = region_rings(data);
            let area = ring_area_square_metres(&outer) - holes.iter().map(|hole| ring_area_square_metres(hole)).sum::<f64>();
            FeatureMeasures { vertices: count, length_metres: 0.0, area_square_metres: area.max(0.0) }
        }
        _ => FeatureMeasures { vertices: count, length_metres: 0.0, area_square_metres: 0.0 },
    }
}

/// ➕️ The sum of the measures of `(collection, feature)` pairs.
pub fn summed_measures<'a, 'b>(features: impl IntoIterator<Item = (&'a str, &'b MapFeature)>) -> FeatureMeasures {
    features.into_iter().map(|(collection, feature)| feature_measures(collection, &feature.data)).fold(FeatureMeasures::default(), |sum, next| FeatureMeasures {
        vertices: sum.vertices + next.vertices,
        length_metres: sum.length_metres + next.length_metres,
        area_square_metres: sum.area_square_metres + next.area_square_metres,
    })
}

/// 🗂️ Every feature of the document beside the collection that holds it.
pub fn collection_members(document: &GisMapSnapshot) -> impl Iterator<Item = (&'static str, &MapFeature)> {
    document
        .positions
        .iter()
        .map(|feature| ("positions", feature))
        .chain(document.routes.iter().map(|feature| ("routes", feature)))
        .chain(document.regions.iter().map(|feature| ("regions", feature)))
}

/// 📊️ Total length, total area and bounds of the document.
pub fn document_measures(document: &GisMapSnapshot) -> DocumentMeasures {
    let bounds = gis_map_bounds(document).map(|bounds| MapBounds { lon_min: bounds.lon_min, lat_min: bounds.lat_min, lon_max: bounds.lon_max, lat_max: bounds.lat_max });
    DocumentMeasures { total: summed_measures(collection_members(document)), bounds }
}

/// 🔢️ A non-negative `value` with `places` decimals, the locale's `decimal` separator and thousands grouped by the other mark.
fn grouped(value: f64, places: usize, decimal: &str) -> String {
    let text = format!("{value:.places$}");
    let (whole, fraction) = text.split_once('.').unwrap_or((&text, ""));
    let mut out = String::new();
    for (index, digit) in whole.chars().enumerate() {
        if index > 0 && (whole.len() - index) % 3 == 0 {
            out.push(if decimal == "," { '.' } else { ',' });
        }
        out.push(digit);
    }
    if !fraction.is_empty() {
        out.push_str(decimal);
        out.push_str(fraction);
    }
    out
}

/// 🧮️ Two decimals below a thousand, else none.
fn measure(value: f64, decimal: &str) -> String {
    grouped(value, if value < 1_000.0 { 2 } else { 0 }, decimal)
}

/// 📏️ Whole metres below one kilometre, else kilometres.
pub fn format_length(metres: f64, decimal: &str) -> String {
    if metres < 1_000.0 {
        format!("{} m", grouped(metres, 0, decimal))
    } else {
        format!("{} km", measure(metres / 1_000.0, decimal))
    }
}

/// 🔲️ Whole square metres below one square kilometre, else square kilometres.
pub fn format_area(square_metres: f64, decimal: &str) -> String {
    if square_metres < 1_000_000.0 {
        format!("{} m²", grouped(square_metres, 0, decimal))
    } else {
        format!("{} km²", measure(square_metres / 1_000_000.0, decimal))
    }
}

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
