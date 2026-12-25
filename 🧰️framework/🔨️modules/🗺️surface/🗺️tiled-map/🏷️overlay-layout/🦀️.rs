//! 🏷️ Screen-space layout of the point overlays: marker clusters and decluttered captions, computed once per quarter zoom level in pan-invariant pixels, plus the box grid every map label is placed against.
//!
//! Priority of a caption is selected, then hovered, then document order; each tries right, left, above and below its marker and hides when all four meet a marker or an earlier caption.

use std::collections::{BTreeMap, HashMap};

use super::*;

// #region 🔖️BoxGrid
/// 📦️ Screen boxes hashed into square cells, for "does this box meet any placed one" without scanning them all.
pub(super) struct BoxGrid {
    boxes: Vec<Rect>,
    heads: HashMap<(i32, i32), usize>,
    links: Vec<(usize, usize)>,
}

impl Default for BoxGrid {
    fn default() -> Self {
        Self { boxes: Vec::new(), heads: HashMap::new(), links: Vec::new() }
    }
}

impl BoxGrid {
    const CELL: f64 = 64.0;
    const END: usize = usize::MAX;

    fn cells(rect: Rect) -> impl Iterator<Item = (i32, i32)> {
        let cell = |value: f64| (value / Self::CELL).floor() as i32;
        let (columns, rows) = (cell(rect.x0())..=cell(rect.x1()), cell(rect.y0())..=cell(rect.y1()));
        rows.flat_map(move |row| columns.clone().map(move |column| (column, row)))
    }

    /// 🔎️ Whether `rect` overlaps a placed box; touching edges do not count.
    pub(super) fn meets(&self, rect: Rect) -> bool {
        Self::cells(rect).any(|key| {
            let mut link = self.heads.get(&key).copied().unwrap_or(Self::END);
            while link != Self::END {
                let (index, next) = self.links[link];
                let other = self.boxes[index];
                if rect.x0() < other.x1() && other.x0() < rect.x1() && rect.y0() < other.y1() && other.y0() < rect.y1() {
                    return true;
                }
                link = next;
            }
            false
        })
    }

    pub(super) fn insert(&mut self, rect: Rect) {
        let index = self.boxes.len();
        self.boxes.push(rect);
        for key in Self::cells(rect) {
            let head = self.heads.entry(key).or_insert(Self::END);
            self.links.push((index, *head));
            *head = self.links.len() - 1;
        }
    }

    /// 📥️ Places `rect` unless it meets a placed box.
    pub(super) fn try_insert(&mut self, rect: Rect) -> bool {
        let free = !self.meets(rect);
        if free {
            self.insert(rect);
        }
        free
    }
}
// #endregion 🔖️BoxGrid

// #region 🔖️OverlayLayout
/// 🏷️ The hit kind of a marker standing for several features.
pub const MAP_CLUSTER_KIND: &str = "cluster";

const ZOOM_STEPS_PER_LEVEL: f64 = 4.0;
const LABEL_PAD_PX: f64 = 2.0;
const CLUSTER_GAP_PX: f64 = 2.0;
const CLUSTER_FIT_RATIO: f64 = 0.6;

/// 🔤️ The box the glyphs of a caption drawn at `origin` cover.
pub(super) fn label_box(label: &str, px: f64, origin: Point) -> Rect {
    let width = text::label_advance(label, px) * ui_styling::metrics::label::SCALE_RATIO;
    let top = origin.y - px * ui_styling::metrics::label::VERTICAL_OFFSET_RATIO;
    Rect::new(origin.x, top, origin.x + width, top + px * ui_styling::metrics::label::SCALE_RATIO)
}

fn padded(rect: Rect) -> Rect {
    Rect::new(rect.x0() - LABEL_PAD_PX, rect.y0() - LABEL_PAD_PX, rect.x1() + LABEL_PAD_PX, rect.y1() + LABEL_PAD_PX)
}

/// 🔢️ Text size of a cluster count beside a marker radius `radius`.
pub(super) fn cluster_count_px(radius: f64) -> f64 {
    (radius * 1.5).max(10.0)
}

/// 📍️ One drawn marker: a feature, or a cluster seeded by its first member in document order.
pub(super) struct Marker {
    pub(super) layer: usize,
    pub(super) feature: usize,
    pub(super) world: Point,
    pub(super) radius: f64,
    pub(super) count: usize,
    pub(super) selected: bool,
    pub(super) hovered: bool,
    pub(super) label: Option<Point>,
    pub(super) min: Point,
    pub(super) max: Point,
}

/// 🗺️ Markers in layer then document order, the features each cluster swallowed (per layer, id to marker) and each layer's caption size.
#[derive(Default)]
pub(super) struct OverlayLayout {
    pub(super) key: u64,
    pub(super) markers: Vec<Marker>,
    pub(super) swallowed: Vec<HashMap<String, usize>>,
    pub(super) label_px: Vec<f64>,
}

impl MapHost {
    fn clusters_apart(&self) -> bool {
        self.camera.zoom >= MAP_CAMERA_ZOOM_MAX * (1.0 - 1e-6)
    }

    /// 🔭️ The quarter level at or below the camera zoom, the scale clusters and captions are decided at.
    fn layout_zoom(&self) -> f64 {
        2f64.powf((self.camera.zoom.log2() * ZOOM_STEPS_PER_LEVEL + 1e-9).floor() / ZOOM_STEPS_PER_LEVEL)
    }

    pub(super) fn overlay_layout_key(&self) -> u64 {
        [self.layout_zoom().to_bits(), self.clusters_apart() as u64, self.viewport.width as u64, self.viewport.height as u64, self.policy_revision, self.overlay_revision, self.marks_revision, Self::layer_switches_hash(&self.layer_switches), self.pinned_band_id().map_or(0, |id| fnv1a_bytes(REVISION_FNV_OFFSET, id.as_bytes()))]
            .into_iter()
            .fold(REVISION_FNV_OFFSET, fnv1a_mix)
    }

    /// 🧮️ The layout of the current zoom level, rebuilt only when one of its inputs changes.
    pub(super) fn overlay_layout(&self) -> Arc<OverlayLayout> {
        let key = self.overlay_layout_key();
        if let Some(layout) = self.overlay_layout.borrow().as_ref().filter(|layout| layout.key == key) {
            return layout.clone();
        }
        let layout = Arc::new(self.build_overlay_layout(key));
        *self.overlay_layout.borrow_mut() = Some(layout.clone());
        layout
    }

    fn build_overlay_layout(&self, key: u64) -> OverlayLayout {
        let zoom = self.layout_zoom();
        let apart = self.clusters_apart();
        let mut level = self.camera.clone();
        level.x = 0.0;
        level.zoom = zoom;
        let span = viewport_lon_span_degrees(&level, &self.viewport);
        let policy = self.policy();
        let band = policy.band_for_span(span, None);
        let layers = policy.overlay_layers();
        let mut layout = OverlayLayout { key, markers: Vec::new(), swallowed: vec![HashMap::new(); layers.len()], label_px: vec![0.0; layers.len()] };
        let mut boxes = BoxGrid::default();
        let mut captions: Vec<(u8, usize)> = Vec::new();
        for (layer_index, layer) in layers.iter().enumerate().filter(|(_, layer)| layer.geometry == MapOverlayGeometry::Point) {
            let labels = MapLayerTarget::OverlayLabels(layer.id.clone());
            let visible = self.layer_visible(&MapLayerTarget::Overlay(layer.id.clone()));
            let labelled = visible && self.layer_visible(&labels);
            layout.label_px[layer_index] = policy.label_px(band, span, self.layer_weight(&labels));
            let radius = layer.point_radius * self.layer_weight(&MapLayerTarget::Overlay(layer.id.clone()));
            let reach = radius * 2.0 + CLUSTER_GAP_PX;
            let mut seeds: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
            let first = layout.markers.len();
            for (feature_index, id) in self.overlay_order.get(&layer.id).into_iter().flatten().enumerate() {
                let Some(feature) = self.overlays.feature(&layer.id, id) else {
                    continue;
                };
                let Some([lon, lat]) = feature.coordinates.first().copied() else {
                    continue;
                };
                let world = projection::lonlat_to_world(lon, lat);
                let (selected, hovered) = self.overlay_marks(layer, id);
                let at = Point::new(world.x * zoom, -world.y * zoom);
                if layer.cluster && !apart && !selected && !hovered {
                    let cell = ((at.x / reach).floor() as i64, (at.y / reach).floor() as i64);
                    let seed = (-1..=1)
                        .flat_map(|dx| (-1..=1).map(move |dy| (cell.0 + dx, cell.1 + dy)))
                        .filter_map(|near| seeds.get(&near))
                        .flatten()
                        .copied()
                        .filter(|&index| {
                            let seed = layout.markers[index].world;
                            (seed.x * zoom - at.x).hypot(-seed.y * zoom - at.y) < reach
                        })
                        .min();
                    if let Some(index) = seed {
                        let marker = &mut layout.markers[index];
                        marker.count += 1;
                        marker.min = Point::new(marker.min.x.min(world.x), marker.min.y.min(world.y));
                        marker.max = Point::new(marker.max.x.max(world.x), marker.max.y.max(world.y));
                        layout.swallowed[layer_index].insert(id.clone(), index);
                        continue;
                    }
                    seeds.entry(cell).or_default().push(layout.markers.len());
                }
                layout.markers.push(Marker { layer: layer_index, feature: feature_index, world, radius, count: 1, selected, hovered, label: None, min: world, max: world });
            }
            for index in first..layout.markers.len() {
                let marker = &mut layout.markers[index];
                let id = &self.overlay_order[&layer.id][marker.feature];
                if marker.count > 1 {
                    let count_px = cluster_count_px(marker.radius);
                    marker.radius = (marker.radius * 1.25).max(text::label_advance(&marker.count.to_string(), count_px) * ui_styling::metrics::label::SCALE_RATIO * 0.5 + 3.0);
                    layout.swallowed[layer_index].insert(id.clone(), index);
                } else if labelled && self.overlays.feature(&layer.id, id).and_then(|feature| feature.label.as_deref()).is_some_and(|label| !label.trim().is_empty()) {
                    captions.push((if marker.selected { 0 } else if marker.hovered { 1 } else { 2 }, index));
                }
                if visible {
                    let (x, y, r) = (marker.world.x * zoom, -marker.world.y * zoom, marker.radius);
                    boxes.insert(Rect::new(x - r, y - r, x + r, y + r));
                }
            }
        }
        captions.sort_unstable();
        for (_, index) in captions {
            let marker = &layout.markers[index];
            let layer = &layers[marker.layer];
            let Some(label) = self.overlays.feature(&layer.id, &self.overlay_order[&layer.id][marker.feature]).and_then(|feature| feature.label.as_deref()) else {
                continue;
            };
            let px = layout.label_px[marker.layer];
            let size = label_box(label.trim(), px, Point::ZERO);
            let (width, height) = (size.width(), size.height());
            let gap = marker.radius + layer.label_offset_px.max(LABEL_PAD_PX);
            let center = Point::new(marker.world.x * zoom, -marker.world.y * zoom);
            let anchor = [(gap, -height * 0.5), (-gap - width, -height * 0.5), (-width * 0.5, -gap - height), (-width * 0.5, gap)]
                .into_iter()
                .map(|(dx, dy)| Point::new(dx, dy - size.y0()))
                .find(|offset| boxes.try_insert(padded(label_box(label.trim(), px, Point::new(center.x + offset.x, center.y + offset.y)))));
            layout.markers[index].label = anchor;
        }
        layout
    }

    /// 📷️ The camera `[x, y, zoom]` that frames the members of the cluster under `(sx, sy)`, at least one level closer; identical places go to the deepest zoom.
    pub fn cluster_camera_at(&self, sx: f64, sy: f64) -> Option<[f64; 3]> {
        let hit: serde_json::Value = serde_json::from_str(&self.hit_test_feature_json(sx, sy)).ok()?;
        if hit["kind"] != MAP_CLUSTER_KIND {
            return None;
        }
        serde_json::from_value(hit["camera"].clone()).ok()
    }

    pub(super) fn cluster_camera(&self, marker: &Marker) -> [f64; 3] {
        let fit = |pixels: u32, span: f64| f64::from(pixels) * CLUSTER_FIT_RATIO / span;
        let (width, height) = (marker.max.x - marker.min.x, marker.max.y - marker.min.y);
        let zoom = fit(self.viewport.width, width).min(fit(self.viewport.height, height));
        let zoom = if zoom.is_finite() { zoom.max(self.camera.zoom * 2.0) } else { MAP_CAMERA_ZOOM_MAX };
        let mut camera = self.camera.clone();
        (camera.x, camera.y, camera.zoom) = ((marker.min.x + marker.max.x) * 0.5, -(marker.min.y + marker.max.y) * 0.5, zoom.min(MAP_CAMERA_ZOOM_MAX));
        clamp_camera_to_world_bounds(&mut camera, &self.viewport);
        [camera.x, camera.y, camera.zoom]
    }

    /// 🗂️ The ids of every member of the clusters `admits` accepts by their marker position, per layer.
    pub(super) fn cluster_members(&self, layer: &str, mut admits: impl FnMut(Point) -> bool) -> BTreeMap<String, ()> {
        let layout = self.overlay_layout();
        let Some(layer_index) = self.policy().overlay_layers().iter().position(|row| row.id == layer) else {
            return BTreeMap::new();
        };
        let mut admitted: HashMap<usize, bool> = HashMap::new();
        layout.swallowed[layer_index]
            .iter()
            .filter(|(_, &index)| *admitted.entry(index).or_insert_with(|| admits(map_viewport::world_to_screen(&self.camera, &self.viewport, layout.markers[index].world))))
            .map(|(id, _)| (id.clone(), ()))
            .collect()
    }
}
// #endregion 🔖️OverlayLayout
