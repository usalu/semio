//! 🎯️ `section-pick`: what a pointer hits in a section or elevation, front to back, through a spatial grid built once per drawing and asked on every pick without reading the model again.
//!
//! A solid the plane cuts wins, then the nearest drawn edge within reach (cut outlines and visible edges in view), then the nearest filled body in view. A room the section cuts wins over the walls, slabs, roofs and ceilings
//! in view behind it, which stay reachable by their edges. An opening nothing fills is hit where its host has its hole.
//!
//! Related: <https://en.wikipedia.org/wiki/Hit-testing>.

use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;
use semio_s_artifact_bim_model_plan_linework::render::plan::FLATTEN_TOLERANCE;
use semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::plan_linework::{PlanKind, PlanLinework, PlanRegion, PlanStyle, PlanVertex};
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{ViewCategory, ViewKind};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::{resolved, ModelSnapshot};
use semio_framework_geometry::bulge::BulgeSeg;
use semio_framework_geometry::spatial_grid::SpatialGrid;
use semio_framework_geometry::{Point, Rect};
use std::collections::BTreeMap;

type Path = Vec<[f64; 2]>;

/// 🚪️ An opening the drawing has no body for, with the wall that carries it.
#[derive(Clone, Debug)]
pub struct Hole {
    pub host: String,
    pub region: PlanRegion,
}

/// 🫥️ What a section can pick although the drawing has no shape of it: the unfilled openings and the rooms the plane cuts.
#[derive(Clone, Debug, Default)]
pub struct Unlined {
    pub holes: Vec<Hole>,
    pub rooms: Vec<PlanRegion>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Layer {
    Cut,
    Edge,
    Front,
    Back,
    Room,
}

struct Shape {
    element: String,
    layer: Layer,
    outer: Path,
    holes: Vec<Path>,
    closed: bool,
}

/// 🗂️ The pick of one drawing: its shapes front to back in a spatial grid.
pub struct SectionPick {
    shapes: Vec<Shape>,
    grid: SpatialGrid,
    by_element: BTreeMap<String, Vec<usize>>,
}

fn path(vertices: &[PlanVertex], closed: bool) -> Path {
    let point = |vertex: &PlanVertex| Point { x: vertex.x, y: vertex.y };
    let Some(first) = vertices.first() else { return Vec::new() };
    let mut points = vec![point(first)];
    let edges = if closed { vertices.len() } else { vertices.len().saturating_sub(1) };
    for index in 0..edges {
        let (from, to) = (&vertices[index], &vertices[(index + 1) % vertices.len()]);
        BulgeSeg::new(point(from), point(to), from.bulge).flatten_into(FLATTEN_TOLERANCE, &mut points);
    }
    points.iter().map(|p| [p.x, p.y]).collect()
}

fn bounds_of(points: &[[f64; 2]]) -> Rect {
    let seed = points.first().copied().unwrap_or([0.0, 0.0]);
    let (low, high) = points.iter().fold((seed, seed), |(low, high), p| ([low[0].min(p[0]), low[1].min(p[1])], [high[0].max(p[0]), high[1].max(p[1])]));
    Rect::new(low[0], low[1], high[0], high[1])
}

fn inside(ring: &[[f64; 2]], p: [f64; 2]) -> bool {
    (0..ring.len()).filter(|&index| {
        let (a, b) = (ring[index], ring[(index + 1) % ring.len()]);
        (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0])
    })
    .count()
        % 2
        == 1
}

fn distance(points: &[[f64; 2]], p: [f64; 2]) -> f64 {
    points
        .windows(2)
        .map(|pair| {
            let (a, b) = (pair[0], pair[1]);
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let squared = dx * dx + dy * dy;
            let t = if squared == 0.0 { 0.0 } else { (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / squared).clamp(0.0, 1.0) };
            (p[0] - a[0] - t * dx).hypot(p[1] - a[1] - t * dy)
        })
        .fold(f64::INFINITY, f64::min)
}

impl SectionPick {
    /// 🏗️ Builds the pick of `drawing` with the `unlined` targets. `backdrop` tells the elements a cut room stands before; `seen` what the window shows.
    pub fn of(drawing: &PlanLinework, unlined: &Unlined, backdrop: &dyn Fn(&str) -> bool, seen: &dyn Fn(&str) -> bool) -> Self {
        let shown = |element: &str| !element.is_empty() && seen(element);
        let filled = |region: &PlanRegion, layer: Layer| Shape { element: region.element.clone(), layer, outer: path(&region.outer, true), holes: region.holes.iter().map(|hole| path(hole, true)).collect(), closed: true };
        let mut shapes: Vec<Shape> = drawing
            .regions
            .iter()
            .rev()
            .filter(|region| region.kind != PlanKind::Datum && shown(&region.element))
            .map(|region| filled(region, if region.kind == PlanKind::SectionCut { Layer::Cut } else if backdrop(&region.element) { Layer::Back } else { Layer::Front }))
            .collect();
        let mut holes_by_host = BTreeMap::<&str, Vec<&PlanRegion>>::new();
        for hole in unlined.holes.iter().filter(|hole| shown(&hole.region.element)) {
            holes_by_host.entry(hole.host.as_str()).or_default().push(&hole.region);
        }
        if !holes_by_host.is_empty() {
            let mut ordered = Vec::with_capacity(shapes.len().saturating_add(unlined.holes.len()));
            while let Some(shape) = shapes.pop() {
                if let Some(holes) = holes_by_host.remove(shape.element.as_str()) {
                    ordered.extend(holes.into_iter().map(|region| filled(region, Layer::Front)));
                }
                ordered.push(shape);
            }
            ordered.reverse();
            shapes = ordered;
        }
        shapes.extend(unlined.rooms.iter().filter(|room| shown(&room.element)).map(|room| filled(room, Layer::Room)));
        shapes.extend(drawing.polylines.iter().filter(|line| line.kind != PlanKind::Datum && line.style != PlanStyle::Hidden && shown(&line.element)).map(|line| Shape { element: line.element.clone(), layer: Layer::Edge, outer: path(&line.vertices, line.closed), holes: Vec::new(), closed: line.closed }));
        let grid = SpatialGrid::build(shapes.iter().map(|shape| bounds_of(&shape.outer)).collect(), None);
        let mut by_element: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for (index, shape) in shapes.iter().enumerate() {
            by_element.entry(shape.element.clone()).or_default().push(index);
        }
        Self { shapes, grid, by_element }
    }

    /// 🖍️ The drawn paths of one element, each with whether it is closed.
    pub fn paths_of(&self, element: &str) -> Vec<(Path, bool)> {
        self.by_element.get(element).into_iter().flatten().map(|&index| (self.shapes[index].outer.clone(), self.shapes[index].closed)).collect()
    }

    /// 🎯️ The element under `at` within `reach` metres.
    pub fn at(&self, at: [f64; 2], reach: f64) -> Option<&str> {
        let mut near: Vec<u32> = Vec::new();
        self.grid.query(Rect::new(at[0] - reach, at[1] - reach, at[0] + reach, at[1] + reach), |index| near.push(index));
        near.sort_unstable();
        let shapes: Vec<&Shape> = near.iter().map(|&index| &self.shapes[index as usize]).collect();
        let contains = |shape: &&Shape| inside(&shape.outer, at) && !shape.holes.iter().any(|hole| inside(hole, at));
        if let Some(cut) = shapes.iter().copied().filter(|shape| shape.layer == Layer::Cut).find(contains) {
            return Some(&cut.element);
        }
        let edge = shapes
            .iter()
            .copied()
            .filter(|shape| matches!(shape.layer, Layer::Edge | Layer::Cut))
            .map(|shape| (shape.holes.iter().map(|hole| distance(hole, at)).fold(distance(&shape.outer, at), f64::min), shape))
            .filter(|(away, _)| *away <= reach)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, shape)) = edge {
            return Some(&shape.element);
        }
        let room = shapes.iter().copied().filter(|shape| shape.layer == Layer::Room).find(contains);
        let body = shapes.iter().copied().filter(|shape| matches!(shape.layer, Layer::Front | Layer::Back)).find(contains);
        match (room, body) {
            (Some(room), Some(body)) if body.layer == Layer::Back => Some(&room.element),
            (room, body) => body.or(room).map(|shape| shape.element.as_str()),
        }
    }

    /// 🧩️ The drawn paths of every pickable element, each with whether it is closed: what a selection box is tested against.
    pub fn element_paths(&self) -> BTreeMap<&str, Vec<(Path, bool)>> {
        let mut found: BTreeMap<&str, Vec<(Path, bool)>> = BTreeMap::new();
        for shape in &self.shapes {
            found.entry(shape.element.as_str()).or_default().push((shape.outer.clone(), shape.closed));
        }
        found
    }
}

fn clip_span([start, end]: [f64; 2], length: f64) -> Option<[f64; 2]> {
    let (start, end) = (start.max(0.0), end.min(length));
    (end > start).then_some([start, end])
}

fn rectangle(element: &str, [u0, z0, u1, z1]: [f64; 4]) -> PlanRegion {
    let corner = |x: f64, y: f64| PlanVertex { x, y, bulge: 0.0 };
    PlanRegion { id: format!("unlined:{element}:{u0:.3}"), element: element.to_string(), kind: PlanKind::Silhouette, style: PlanStyle::Projection, outer: vec![corner(u0, z0), corner(u1, z0), corner(u1, z1), corner(u0, z1)], holes: Vec::new() }
}

fn target_rows<'a, T: 'a>(
    all: impl Iterator<Item = (&'a String, &'a T)> + 'a,
    only: Option<&'a std::collections::BTreeSet<&'a str>>,
    get: impl Fn(&str) -> Option<&'a T> + 'a,
) -> impl Iterator<Item = (&'a str, &'a T)> + 'a {
    only.is_none().then_some(all).into_iter().flatten().map(|(id, row)| (id.as_str(), row))
        .chain(only.into_iter().flatten().copied().filter_map(move |id| get(id).map(|row| (id, row))))
}

/// 🫥️ The openings without a body and, in a section, the rooms the plane of view `id` cuts.
pub fn unlined(snapshot: &ModelSnapshot, inference: &ModelInference, id: &str, drawing: &PlanLinework) -> Unlined {
    unlined_with(snapshot, inference, id, drawing, None)
}

/// 🔦️ Computes unlined highlights only for the requested authored elements.
pub fn unlined_for(snapshot: &ModelSnapshot, inference: &ModelInference, id: &str, drawing: &PlanLinework, elements: &[String]) -> Unlined {
    if elements.is_empty() { return Unlined::default(); }
    let only = elements.iter().map(String::as_str).collect();
    unlined_with(snapshot, inference, id, drawing, Some(&only))
}

fn unlined_with(snapshot: &ModelSnapshot, inference: &ModelInference, id: &str, drawing: &PlanLinework, only: Option<&std::collections::BTreeSet<&str>>) -> Unlined {
    let Some(view) = snapshot.views.get(id).map(|view| resolved(snapshot, view)) else { return Unlined::default() };
    let Some(plane) = view.plane.as_ref() else { return Unlined::default() };
    let (dx, dy) = (plane.end.x - plane.start.x, plane.end.y - plane.start.y);
    let length = dx.hypot(dy);
    if length <= 1e-9 {
        return Unlined::default();
    }
    let along = |x: f64, y: f64| ((x - plane.start.x) * dx + (y - plane.start.y) * dy) / length;
    let behind = |x: f64, y: f64| ((y - plane.start.y) * dx - (x - plane.start.x) * dy) / length;
    let mut found = Unlined::default();
    let mut frames = target_rows(inference.opening_frames.iter(), only, |key| inference.opening_frames.get(key)).peekable();
    if frames.peek().is_some() && !view.hides(ViewCategory::Openings) {
        let lined: std::collections::BTreeSet<&str> = drawing.regions.iter().map(|region| region.element.as_str()).collect();
        for (opening, frame) in frames {
            let Some(row) = snapshot.openings.get(opening) else { continue };
            if lined.contains(opening) || !lined.contains(row.host.as_str()) || frame.width <= 0.0 {
                continue;
            }
            let (origin, x, y) = (&frame.local.origin, &frame.local.x_axis, &frame.local.y_axis);
            let corners = [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)].map(|(i, j)| (origin.x + x.x * frame.width * i + y.x * frame.reveal_depth * j, origin.y + x.y * frame.width * i + y.y * frame.reveal_depth * j));
            let span = |values: [f64; 4]| values.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), v| (low.min(*v), high.max(*v)));
            let (u0, u1) = span(corners.map(|(px, py)| along(px, py)));
            let (near, far) = span(corners.map(|(px, py)| behind(px, py)));
            if far >= 0.0 && near <= view.depth {
                if let Some([u0, u1]) = clip_span([u0, u1], length) {
                    found.holes.push(Hole { host: row.host.clone(), region: rectangle(opening, [u0, origin.z, u1, origin.z + frame.height]) });
                }
            }
        }
    }
    if view.kind == ViewKind::Section && !view.hides(ViewCategory::Spaces) {
        for (space, room) in target_rows(inference.spaces.iter(), only, |key| inference.spaces.get(key)) {
            let Some(row) = snapshot.spaces.get(space) else { continue };
            if !view.shows_phase(row.phase) || !snapshot.storeys.get(&row.storey).is_some_and(|storey| storey.building == view.building) || room.outline.is_empty() {
                continue;
            }
            let mut crossings: Vec<f64> = std::iter::once(&room.outline)
                .chain(room.holes.iter())
                .flat_map(|ring| {
                    let ring = path(&ring.iter().map(|vertex| PlanVertex { x: vertex.point.x, y: vertex.point.y, bulge: vertex.bulge }).collect::<Vec<_>>(), true);
                    ring.windows(2).map(|pair| (pair[0], pair[1])).collect::<Vec<_>>()
                })
                .filter_map(|(a, b)| {
                    let (from, to) = (behind(a[0], a[1]), behind(b[0], b[1]));
                    ((from > 0.0) != (to > 0.0)).then(|| {
                        let t = from / (from - to);
                        along(a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t)
                    })
                })
                .collect();
            crossings.sort_by(f64::total_cmp);
            let height = if room.clear_height > 0.0 { room.clear_height } else { inference.storey_levels.get(&row.storey).map_or(0.0, |level| level.top_elevation - level.elevation) };
            for pair in crossings.chunks_exact(2) {
                let (u0, u1) = (pair[0].max(0.0), pair[1].min(length));
                if u1 > u0 {
                    found.rooms.push(rectangle(space, [u0, room.floor_z, u1, room.floor_z + height]));
                }
            }
        }
    }
    found
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
