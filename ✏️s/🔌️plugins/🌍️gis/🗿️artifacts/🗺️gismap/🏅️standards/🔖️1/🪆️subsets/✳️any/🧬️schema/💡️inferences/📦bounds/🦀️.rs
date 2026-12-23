//! 📦 `bounds` — one named inference: geographic bounding box across every `positions`/`routes`/`regions` feature.
//! Only geometry entries count: the top-level `lon`/`lat` pair, the `points` and `ring` vertex lists and every ring in
//! `holes`; a vertex is `[lon, lat, …]` in range and further ordinates (altitude) are ignored. Longitudes are the smallest
//! arc covering every vertex and edge, an edge spanning more than 180° running the short way over the antimeridian, so
//! `lon_min > lon_max` marks a box crossing it (RFC 7946 §5.2). Latitudes are the vertex extremes.

use crate::GisMapSnapshot;
use semio_framework_value::DslValue;
use semio_framework_value_derive::{FromValue, ToValue};
use std::collections::BTreeMap;

//#region 📦Bounds
/// 📦 Geographic bounding box; `lon_min > lon_max` means it crosses the antimeridian.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[value(rename_all = "camelCase")]
pub struct GisMapBounds {
    pub lon_min: f64,
    pub lon_max: f64,
    pub lat_min: f64,
    pub lat_max: f64,
}

/// 🔢️ Total-order key of a finite number, so longitude arcs can live in an ordered map.
fn order(value: f64) -> u64 {
    let bits = value.to_bits();
    if value < 0.0 { !bits } else { bits | 1 << 63 }
}

/// 🌐️ Disjoint covered longitude arcs keyed by their start, and the latitude extremes.
#[derive(Default)]
struct Extent {
    arcs: BTreeMap<u64, (f64, f64)>,
    latitudes: Option<(f64, f64)>,
}

impl Extent {
    fn cover(&mut self, mut start: f64, mut end: f64) {
        if let Some((&key, &(low, high))) = self.arcs.range(..=order(start)).next_back() {
            if high >= start {
                (start, end) = (low, end.max(high));
                self.arcs.remove(&key);
            }
        }
        while let Some((&key, &(_, high))) = self.arcs.range(order(start)..=order(end)).next() {
            end = end.max(high);
            self.arcs.remove(&key);
        }
        self.arcs.insert(order(start), (start, end));
    }

    fn vertex(&mut self, (lon, lat): (f64, f64)) {
        self.cover(lon, lon);
        let (low, high) = self.latitudes.unwrap_or((lat, lat));
        self.latitudes = Some((low.min(lat), high.max(lat)));
    }

    fn edge(&mut self, from: f64, to: f64) {
        let (west, east) = (from.min(to), from.max(to));
        match east - west {
            span if span >= 360.0 => self.cover(-180.0, 180.0),
            span if span > 180.0 => {
                self.cover(east, 180.0);
                self.cover(-180.0, west);
            }
            _ => self.cover(west, east),
        }
    }

    fn path(&mut self, vertices: &DslValue, closed: bool) {
        let mut first = None;
        let mut previous = None;
        for (lon, lat) in vertices.as_array().into_iter().flatten().filter_map(|entry| match entry.as_array() {
            Some([lon, lat, ..]) => position(lon, lat),
            _ => None,
        }) {
            self.vertex((lon, lat));
            if let Some(previous) = previous {
                self.edge(previous, lon);
            }
            first.get_or_insert(lon);
            previous = Some(lon);
        }
        if let (true, Some(first), Some(previous)) = (closed, first, previous) {
            self.edge(previous, first);
        }
    }

    fn feature(&mut self, region: bool, data: &DslValue) {
        if let Some(point) = data.get("lon").zip(data.get("lat")).and_then(|(lon, lat)| position(lon, lat)) {
            self.vertex(point);
        }
        if let Some(points) = data.get("points") {
            self.path(points, region);
        }
        if let Some(ring) = data.get("ring") {
            self.path(ring, true);
        }
        for hole in data.get("holes").and_then(DslValue::as_array).into_iter().flatten() {
            self.path(hole, true);
        }
    }

    fn bounds(&self) -> Option<GisMapBounds> {
        let (lat_min, lat_max) = self.latitudes?;
        let mut arcs = self.arcs.values().copied();
        let (west, mut east) = arcs.next()?;
        let mut widest: Option<(f64, f64, f64)> = None;
        for (start, end) in arcs {
            if widest.is_none_or(|(gap, ..)| start - east > gap) {
                widest = Some((start - east, start, east));
            }
            east = end;
        }
        let (lon_min, lon_max) = match widest {
            Some((gap, start, end)) if gap > west + 360.0 - east => (start, end),
            _ => (west, east),
        };
        Some(GisMapBounds { lon_min, lon_max, lat_min, lat_max })
    }
}

/// 📍️ A longitude and latitude a map can draw.
fn position(lon: &DslValue, lat: &DslValue) -> Option<(f64, f64)> {
    let (lon, lat) = (lon.as_f64()?, lat.as_f64()?);
    ((-180.0..=180.0).contains(&lon) && (-90.0..=90.0).contains(&lat)).then_some((lon + 0.0, lat))
}

fn visit_values<E>(value: &DslValue, depth: u32, checkpoint: &mut impl FnMut(u32) -> Result<(), E>) -> Result<(), E> {
    checkpoint(depth)?;
    match value {
        DslValue::Object(entries) => entries.iter().try_for_each(|(_, value)| visit_values(value, depth.saturating_add(1), checkpoint)),
        DslValue::Array(items) => items.iter().try_for_each(|item| visit_values(item, depth.saturating_add(1), checkpoint)),
        _ => Ok(()),
    }
}

/// ⏱️ Folds geometry without retaining a point vector and checks every visited value.
pub fn controlled_lon_lat_bounds<E>(snapshot: &GisMapSnapshot, checkpoint: &mut impl FnMut(u32) -> Result<(), E>) -> Result<Option<GisMapBounds>, E> {
    let mut extent = Extent::default();
    for (region, features) in [(false, &snapshot.positions), (false, &snapshot.routes), (true, &snapshot.regions)] {
        for feature in features.iter() {
            visit_values(&feature.data, 1, checkpoint)?;
            extent.feature(region, &feature.data);
        }
    }
    Ok(extent.bounds())
}

/// 📦 Bounding box of the whole map, or `None` when no feature carries geometry.
pub fn gis_map_bounds(snapshot: &GisMapSnapshot) -> Option<GisMapBounds> {
    controlled_lon_lat_bounds(snapshot, &mut |_| Ok::<(), std::convert::Infallible>(())).unwrap_or_else(|never| match never {})
}
//#endregion 📦Bounds

#[cfg(test)]
//#region 🧪️Tests
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
