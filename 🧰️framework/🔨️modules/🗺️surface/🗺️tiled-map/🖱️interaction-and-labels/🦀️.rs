//! 🖱️ Map interaction plan, geometry hit-test helpers and basemap label declutter.
//!
//! Plans are produced and committed by [`super::MapHost`]; the geometry helpers back its feature picking.

use super::*;

// #region 🔖️MapContent
//#region 🔖️InteractionPlan
#[derive(Clone, Copy, Debug)]
pub enum MapInteractionIntent {
    Wheel { sx: f64, sy: f64, delta_y: f64 },
    PointerDown { sx: f64, sy: f64, button: u8 },
    PointerMove { sx: f64, sy: f64 },
    PointerUp { sx: f64, sy: f64 },
    Camera { x: f64, y: f64, zoom: f64 },
}

#[derive(Clone, Debug)]
pub struct MapInteractionPlan {
    pub(super) revision: u64,
    pub(super) expected_camera: camera::Camera,
    pub(super) expected_interaction: MapInteraction,
    pub(super) next_camera: camera::Camera,
    pub(super) next_interaction: MapInteraction,
    pub(super) emit_camera: bool,
}

impl MapInteractionPlan {
    pub fn camera(&self) -> [f64; 3] {
        [self.next_camera.x, self.next_camera.y, self.next_camera.zoom]
    }
}

pub(super) fn map_camera_matches(left: &camera::Camera, right: &camera::Camera) -> bool {
    left.x.to_bits() == right.x.to_bits() && left.y.to_bits() == right.y.to_bits() && left.zoom.to_bits() == right.zoom.to_bits()
}

pub(super) fn map_interaction_matches(left: &MapInteraction, right: &MapInteraction) -> bool {
    match (left, right) {
        (MapInteraction::None, MapInteraction::None) => true,
        (MapInteraction::Pan { origin: left_origin, start_screen: left_start }, MapInteraction::Pan { origin: right_origin, start_screen: right_start }) => {
            map_camera_matches(left_origin, right_origin) && left_start.x.to_bits() == right_start.x.to_bits() && left_start.y.to_bits() == right_start.y.to_bits()
        }
        _ => false,
    }
}
//#endregion 🔖️InteractionPlan

pub(super) fn map_point_segment_distance(px: f64, py: f64, x0: f64, y0: f64, x1: f64, y1: f64) -> f64 {
    let dx = x1 - x0;
    let dy = y1 - y0;
    let len2 = dx * dx + dy * dy;
    if len2 < 1e-12 {
        return ((px - x0).powi(2) + (py - y0).powi(2)).sqrt();
    }
    let t = ((px - x0) * dx + (py - y0) * dy) / len2;
    let t = t.clamp(0.0, 1.0);
    let qx = x0 + t * dx;
    let qy = y0 + t * dy;
    ((px - qx).powi(2) + (py - qy).powi(2)).sqrt()
}

/// 〰️ The drawn edges of a line or area as open polylines: the line itself, or every ring of an area closed.
pub(super) fn map_overlay_outline(geometry: MapOverlayGeometry, points: &[Point], holes: &[Vec<Point>]) -> Vec<Vec<Point>> {
    if geometry != MapOverlayGeometry::Area {
        return vec![points.to_vec()];
    }
    std::iter::once(points).chain(holes.iter().map(Vec::as_slice)).filter(|ring| ring.len() >= 2).map(|ring| ring.iter().chain(ring.first()).copied().collect()).collect()
}

/// 📏️ Screen distance from `(sx, sy)` to one overlay feature: the marker centre for a point, the nearest segment for a line, zero inside an area and outside its holes, else the nearest edge of any of its rings; `None` when the feature has too few coordinates.
pub(super) fn map_overlay_distance(geometry: MapOverlayGeometry, points: &[Point], holes: &[Vec<Point>], sx: f64, sy: f64) -> Option<f64> {
    match geometry {
        MapOverlayGeometry::Point => points.first().map(|s| ((s.x - sx).powi(2) + (s.y - sy).powi(2)).sqrt()),
        MapOverlayGeometry::Line | MapOverlayGeometry::Area => {
            if points.len() < 2 {
                return None;
            }
            if geometry == MapOverlayGeometry::Area && map_point_in_polygon(sx, sy, points) && !holes.iter().any(|hole| map_point_in_polygon(sx, sy, hole)) {
                return Some(0.0);
            }
            Some(map_overlay_outline(geometry, points, holes).iter().flat_map(|edge| edge.windows(2)).map(|pair| map_point_segment_distance(sx, sy, pair[0].x, pair[0].y, pair[1].x, pair[1].y)).fold(f64::INFINITY, f64::min))
        }
    }
}

/// 🧹️ Evicts the least recently touched unpinned tiles (never-touched first, ties by key) until the cache is within its entry budget.
pub(super) fn retain_recent_tiles<V>(tiles: &mut std::collections::BTreeMap<String, V>, touch: &mut std::collections::BTreeMap<String, u64>, pinned: &std::collections::BTreeSet<String>) {
    let excess = tiles.len().saturating_sub(MAX_MAP_TILE_CACHE_ENTRIES);
    if excess == 0 {
        return;
    }
    touch.retain(|key, _| tiles.contains_key(key));
    let mut victims: Vec<(u64, String)> = tiles.keys().filter(|key| !pinned.contains(key.as_str())).map(|key| (touch.get(key.as_str()).copied().unwrap_or(0), key.clone())).collect();
    victims.sort_unstable();
    for (_, key) in victims.into_iter().take(excess) {
        tiles.remove(&key);
        touch.remove(&key);
    }
}

fn map_segments_intersect_rect(start: Point, end: Point, min: Point, max: Point) -> bool {
    let Point { x: x0, y: y0 } = start;
    let Point { x: x1, y: y1 } = end;
    let Point { x: min_x, y: min_y } = min;
    let Point { x: max_x, y: max_y } = max;
    if (x0 >= min_x && x0 <= max_x && y0 >= min_y && y0 <= max_y) || (x1 >= min_x && x1 <= max_x && y1 >= min_y && y1 <= max_y) {
        return true;
    }
    let edges = [(min_x, min_y, max_x, min_y), (max_x, min_y, max_x, max_y), (max_x, max_y, min_x, max_y), (min_x, max_y, min_x, min_y)];
    for (ax, ay, bx, by) in edges {
        if map_segments_intersect(start, end, Point::new(ax, ay), Point::new(bx, by)) {
            return true;
        }
    }
    false
}

fn map_segments_intersect(a: Point, b: Point, c: Point, d: Point) -> bool {
    let Point { x: ax, y: ay } = a;
    let Point { x: bx, y: by } = b;
    let Point { x: cx, y: cy } = c;
    let Point { x: dx, y: dy } = d;
    fn orient(px: f64, py: f64, qx: f64, qy: f64, rx: f64, ry: f64) -> f64 {
        (qy - py) * (rx - qx) - (qx - px) * (ry - qy)
    }
    fn on_segment(px: f64, py: f64, qx: f64, qy: f64, rx: f64, ry: f64) -> bool {
        rx <= px.max(qx) + 1e-9 && rx + 1e-9 >= px.min(qx) && ry <= py.max(qy) + 1e-9 && ry + 1e-9 >= py.min(qy)
    }
    let o1 = orient(ax, ay, bx, by, cx, cy);
    let o2 = orient(ax, ay, bx, by, dx, dy);
    let o3 = orient(cx, cy, dx, dy, ax, ay);
    let o4 = orient(cx, cy, dx, dy, bx, by);
    if o1 * o2 < 0.0 && o3 * o4 < 0.0 {
        return true;
    }
    if o1.abs() < 1e-9 && on_segment(ax, ay, bx, by, cx, cy) {
        return true;
    }
    if o2.abs() < 1e-9 && on_segment(ax, ay, bx, by, dx, dy) {
        return true;
    }
    if o3.abs() < 1e-9 && on_segment(cx, cy, dx, dy, ax, ay) {
        return true;
    }
    if o4.abs() < 1e-9 && on_segment(cx, cy, dx, dy, bx, by) {
        return true;
    }
    false
}

pub(super) fn map_polyline_intersects_rect(points: &[Point], min_x: f64, min_y: f64, max_x: f64, max_y: f64) -> bool {
    for p in points {
        if p.x >= min_x && p.x <= max_x && p.y >= min_y && p.y <= max_y {
            return true;
        }
    }
    for pair in points.windows(2) {
        let a = pair[0];
        let b = pair[1];
        if map_segments_intersect_rect(a, b, Point::new(min_x, min_y), Point::new(max_x, max_y)) {
            return true;
        }
    }
    false
}

pub(super) fn map_point_in_polygon(px: f64, py: f64, polygon: &[Point]) -> bool {
    let mut inside = false;
    let n = polygon.len();
    if n < 3 {
        return false;
    }
    let mut j = n - 1;
    for i in 0..n {
        let pi = polygon[i];
        let pj = polygon[j];
        let intersect = (pi.y > py) != (pj.y > py) && px < (pj.x - pi.x) * (py - pi.y) / (pj.y - pi.y + 1e-12) + pi.x;
        if intersect {
            inside = !inside;
        }
        j = i;
    }
    inside
}

pub(super) fn map_polyline_intersects_polygon(points: &[Point], polygon: &[Point]) -> bool {
    for p in points {
        if map_point_in_polygon(p.x, p.y, polygon) {
            return true;
        }
    }
    for pair in points.windows(2) {
        let a = pair[0];
        let b = pair[1];
        let n = polygon.len();
        for i in 0..n {
            let c = polygon[i];
            let d = polygon[(i + 1) % n];
            if map_segments_intersect(a, b, c, d) {
                return true;
            }
        }
    }
    false
}

// #region 🔖️LabelDeclutter
/// 🚦️ Greedy basemap caption placement: at most `max_count` captions inside the viewport, none meeting an earlier one or an overlay box.
pub(super) struct LabelDeclutter {
    boxes: BoxGrid,
    count: usize,
    max_count: usize,
    width: f64,
    height: f64,
}

impl LabelDeclutter {
    pub(super) fn for_viewport(viewport: &camera::Viewport, max_count: usize, boxes: BoxGrid) -> Self {
        Self { boxes, count: 0, max_count: max_count.max(1), width: viewport.width.max(1) as f64, height: viewport.height.max(1) as f64 }
    }

    pub(super) fn try_place(&mut self, label: &str, origin: Point, px: f64) -> bool {
        if self.count >= self.max_count {
            return false;
        }
        let pad = px * ui_styling::metrics::label::PAD_RATIO;
        let glyphs = label_box(label, px, origin);
        let area = Rect::new(glyphs.x0() - pad, glyphs.y0() - pad, glyphs.x1() + pad, glyphs.y1() + pad);
        if area.x1() < 0.0 || area.y1() < 0.0 || area.x0() > self.width || area.y0() > self.height || !self.boxes.try_insert(area) {
            return false;
        }
        self.count += 1;
        true
    }
}
// #endregion 🔖️LabelDeclutter
// #endregion 🔖️MapContent
