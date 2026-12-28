//! 📍️ Uniform world-space grid over overlay features, shared by hover picking, marquee and lasso queries.
//!
//! A query returns every feature whose world bounds meet the queried bounds, in id order; the caller applies its exact screen-space test.

use super::*;

// #region 🔖️SpatialIndex
const MAX_GRID_SIDE: usize = 256;
const MAX_CELLS_PER_ENTRY: usize = 64;

/// 📦️ Axis-aligned world bounds; the bounds of no points meet nothing.
#[derive(Clone, Copy)]
pub struct WorldBounds {
    min: Point,
    max: Point,
}

impl WorldBounds {
    pub fn of(points: impl IntoIterator<Item = Point>) -> Self {
        points.into_iter().fold(Self { min: Point::new(f64::INFINITY, f64::INFINITY), max: Point::new(f64::NEG_INFINITY, f64::NEG_INFINITY) }, |bounds, p| Self {
            min: Point::new(bounds.min.x.min(p.x), bounds.min.y.min(p.y)),
            max: Point::new(bounds.max.x.max(p.x), bounds.max.y.max(p.y)),
        })
    }

    fn meets(&self, other: &Self) -> bool {
        self.min.x <= other.max.x && self.max.x >= other.min.x && self.min.y <= other.max.y && self.max.y >= other.min.y
    }

    fn is_finite(&self) -> bool {
        self.min.x.is_finite() && self.min.y.is_finite() && self.max.x.is_finite() && self.max.y.is_finite()
    }
}

/// 📌️ One indexed feature: its id, projected world vertices and hole rings.
pub struct OverlayEntry {
    pub id: String,
    pub world: Vec<Point>,
    pub holes: Vec<Vec<Point>>,
    bounds: WorldBounds,
}

/// 🕸️ The grid of one overlay layer; `large` holds the features spanning too many cells to be listed in each.
pub struct OverlayGrid {
    entries: Vec<OverlayEntry>,
    extent: WorldBounds,
    side: usize,
    cells: Vec<Vec<usize>>,
    large: Vec<usize>,
}

impl OverlayGrid {
    fn build<'a>(features: impl Iterator<Item = &'a MapOverlayFeature>) -> Self {
        let entries: Vec<OverlayEntry> = features
            .map(|feature| {
                let project = |ring: &[[f64; 2]]| ring.iter().map(|[lon, lat]| projection::lonlat_to_world(*lon, *lat)).collect::<Vec<Point>>();
                let world = project(&feature.coordinates);
                let holes = feature.holes.iter().map(|hole| project(hole)).collect();
                let bounds = WorldBounds::of(world.iter().copied());
                OverlayEntry { id: feature.id.clone(), world, holes, bounds }
            })
            .collect();
        let extent = WorldBounds::of(entries.iter().filter(|entry| entry.bounds.is_finite()).flat_map(|entry| [entry.bounds.min, entry.bounds.max]));
        let side = ((entries.len() as f64).sqrt().ceil() as usize).clamp(1, MAX_GRID_SIDE);
        let mut grid = Self { entries, extent, side, cells: vec![Vec::new(); side * side], large: Vec::new() };
        for index in 0..grid.entries.len() {
            let bounds = grid.entries[index].bounds;
            let (columns, rows) = grid.cell_ranges(&bounds);
            if !bounds.is_finite() || (columns.end() - columns.start() + 1) * (rows.end() - rows.start() + 1) > MAX_CELLS_PER_ENTRY {
                grid.large.push(index);
                continue;
            }
            for row in rows {
                for column in columns.clone() {
                    grid.cells[row * grid.side + column].push(index);
                }
            }
        }
        grid
    }

    fn cell_ranges(&self, bounds: &WorldBounds) -> (std::ops::RangeInclusive<usize>, std::ops::RangeInclusive<usize>) {
        let last = self.side - 1;
        let cell = |value: f64, origin: f64, end: f64| (((value - origin) / ((end - origin) / self.side as f64).max(f64::MIN_POSITIVE)) as usize).min(last);
        (cell(bounds.min.x, self.extent.min.x, self.extent.max.x)..=cell(bounds.max.x, self.extent.min.x, self.extent.max.x), cell(bounds.min.y, self.extent.min.y, self.extent.max.y)..=cell(bounds.max.y, self.extent.min.y, self.extent.max.y))
    }

    /// 🔎️ The entries whose bounds meet `query`, in id order.
    pub fn candidates(&self, query: WorldBounds) -> Vec<&OverlayEntry> {
        let (columns, rows) = self.cell_ranges(&query);
        let cell_count = (columns.end().saturating_sub(*columns.start()) + 1) * (rows.end().saturating_sub(*rows.start()) + 1);
        if cell_count >= self.entries.len() {
            return self.entries.iter().filter(|entry| entry.bounds.meets(&query)).collect();
        }
        let mut indices = self.large.clone();
        for row in rows {
            for column in columns.clone() {
                indices.extend_from_slice(&self.cells[row * self.side + column]);
            }
        }
        indices.sort_unstable();
        indices.dedup();
        indices.into_iter().map(|index| &self.entries[index]).filter(|entry| entry.bounds.meets(&query)).collect()
    }
}

/// 🗂️ One grid per overlay layer id.
pub struct OverlayIndex(std::collections::BTreeMap<String, OverlayGrid>);

impl OverlayIndex {
    pub fn build(tables: &MapOverlayTables) -> Self {
        Self(tables.layers.iter().map(|(layer, features)| (layer.clone(), OverlayGrid::build(features.values()))).collect())
    }

    pub fn candidates(&self, layer: &str, query: WorldBounds) -> Vec<&OverlayEntry> {
        self.0.get(layer).map(|grid| grid.candidates(query)).unwrap_or_default()
    }
}
// #endregion 🔖️SpatialIndex
