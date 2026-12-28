//! 🎨️ Bridge between a gismap document and a `SemioDrawingSnapshot`: positions, routes and regions become markers and polylines (and back). Depends on the snapshot only, so the text snapshot facet can render maps without reaching the schema root.

use crate::{GisMapSnapshot, MapFeature};
use crate::standards::v1::subsets::any::map_composition::{gis_map_snapshot_with_derived_children};
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioRgba;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioTransform;
use semio_s_artifact_stdio_semio_drawing::schema::geometry::{circle_normal_form, compose_affine, flatten_segments, semio_transform_affine};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawCanvas, DrawLayer, DrawNode, DrawStyle, PathSegment, SemioDrawingSnapshot};
use semio_framework_value::{DslValue, Number};

//#region 🔖️DrawingBridge
/// 🎨️ The two named styles every gis-built `SemioDrawingSnapshot` references: a filled marker for
/// point features, a stroked line for route/region polylines.
pub const GIS_POINT_STYLE: &str = "gis-point";
pub const GIS_LINE_STYLE: &str = "gis-line";

/// 📍️ Reads `{ lon, lat }` off a position feature's opaque payload (the shape both
/// `gis_map_document_from_descriptor_json` and the reuse-map DSL fixture use).
fn feature_lon_lat(data: &DslValue) -> Option<(f64, f64)> {
    let value = data;
    let lon = value.get("lon").and_then(DslValue::as_f64)?;
    let lat = value.get("lat").and_then(DslValue::as_f64)?;
    Some((lon, lat))
}

/// 〰️ One `[[lon, lat], …]` chain.
fn chain(value: &DslValue) -> Option<Vec<SemioPoint2>> {
    let points = value.as_array()?;
    let vertices: Vec<SemioPoint2> = points
        .iter()
        .filter_map(|entry| {
            let pair = entry.as_array()?;
            let x = pair.first()?.as_f64()?;
            let y = pair.get(1)?.as_f64()?;
            Some(SemioPoint2 { x, y })
        })
        .collect();
    if vertices.is_empty() {
        None
    } else {
        Some(vertices)
    }
}

/// 〰️ Reads a `{ points: [[lon, lat], …] }` route or `{ ring: [[lon, lat], …] }` region chain.
fn feature_line(data: &DslValue) -> Option<Vec<SemioPoint2>> {
    chain(data.get("points").or_else(|| data.get("ring"))?)
}

/// 🕳️ The rings of a region: its outline first, then its `holes`.
fn feature_rings(data: &DslValue) -> Option<Vec<Vec<SemioPoint2>>> {
    let mut rings = vec![feature_line(data)?];
    rings.extend(data.get("holes").and_then(DslValue::as_array).into_iter().flatten().filter_map(chain));
    Some(rings)
}

/// ✏️ The sub path of one open (route) or closed (region ring) polyline, vertices mapped into drawing space by `place`.
fn polyline_segments(vertices: &[SemioPoint2], place: impl Fn(&SemioPoint2) -> SemioPoint2, closed: bool) -> Vec<PathSegment> {
    let mut segments: Vec<PathSegment> = vertices.iter().enumerate().map(|(index, vertex)| if index == 0 { PathSegment::MoveTo { to: place(vertex) } } else { PathSegment::LineTo { to: place(vertex) } }).collect();
    if closed {
        segments.push(PathSegment::Close);
    }
    segments
}

fn line_draw_node(segments: Vec<PathSegment>) -> DrawNode {
    DrawNode::Path { segments, style: Some(GIS_LINE_STYLE.into()) }
}

fn draw_layer(id: &str, name: &str, children: Vec<DrawNode>) -> DrawLayer {
    DrawLayer { id: id.into(), name: name.into(), visible: true, root: DrawNode::Group { transform: SemioTransform::identity(), children } }
}

/// ⚪️ One position feature lowered to a circular marker in the two-arc circle normal form the
/// drawing↔dxf bridge writes as an exact `CIRCLE`: `[MoveTo(c+r), ArcTo(c−r), ArcTo(c+r), Close]`.
fn point_marker_draw_node(center: &SemioPoint2, radius: f64, place: impl Fn(&SemioPoint2) -> SemioPoint2) -> DrawNode {
    let c = place(center);
    let right = SemioPoint2 { x: c.x + radius, y: c.y };
    let left = SemioPoint2 { x: c.x - radius, y: c.y };
    DrawNode::Path {
        segments: vec![
            PathSegment::MoveTo { to: right },
            PathSegment::ArcTo { rx: radius, ry: radius, x_rotation: 0.0, large_arc: false, sweep: true, to: left },
            PathSegment::ArcTo { rx: radius, ry: radius, x_rotation: 0.0, large_arc: false, sweep: true, to: right },
            PathSegment::Close,
        ],
        style: Some(GIS_POINT_STYLE.into()),
    }
}

/// 🌐️ Radius, in map units (degrees), of the circle a position becomes in a world-coordinate file.
pub const GIS_WORLD_MARKER_RADIUS: f64 = 1e-4;

/// 🕳️ The layer of a WORLD drawing that holds the hole outlines, so that a dxf or dwg file read back knows them.
pub const GIS_HOLE_LAYER: &str = "gis-holes";

/// 🗺️ The map's features in world coordinates: position points, route chains, region rings.
struct MapGeometry {
    positions: Vec<SemioPoint2>,
    routes: Vec<Vec<SemioPoint2>>,
    regions: Vec<Vec<Vec<SemioPoint2>>>,
}

impl MapGeometry {
    fn of(document: &GisMapSnapshot) -> Self {
        Self {
            positions: document.positions.iter().filter_map(|feature| feature_lon_lat(&feature.data)).map(|(lon, lat)| SemioPoint2 { x: lon, y: lat }).collect(),
            routes: document.routes.iter().filter_map(|feature| feature_line(&feature.data)).collect(),
            regions: document.regions.iter().filter_map(|feature| feature_rings(&feature.data)).collect(),
        }
    }

    fn bounds(&self) -> (f64, f64, f64, f64) {
        let all = self.positions.iter().chain(self.routes.iter().flatten()).chain(self.regions.iter().flatten().flatten());
        let (min_x, min_y, max_x, max_y) = all.fold((f64::MAX, f64::MAX, f64::MIN, f64::MIN), |(min_x, min_y, max_x, max_y), p| (min_x.min(p.x), min_y.min(p.y), max_x.max(p.x), max_y.max(p.y)));
        if min_x.is_finite() { (min_x, min_y, max_x, max_y) } else { (0.0, 0.0, 0.0, 0.0) }
    }

    fn drawing(&self, width: f64, height: f64, marker_radius: f64, stroke_width: f64, holes_apart: bool, place: impl Fn(&SemioPoint2) -> SemioPoint2 + Copy) -> SemioDrawingSnapshot {
        let mut children: Vec<DrawNode> = Vec::with_capacity(self.positions.len() + self.routes.len() + self.regions.len());
        children.extend(self.positions.iter().map(|point| point_marker_draw_node(point, marker_radius, place)));
        children.extend(self.routes.iter().map(|line| line_draw_node(polyline_segments(line, place, false))));
        let mut holes = Vec::new();
        for rings in &self.regions {
            let (together, apart) = rings.split_at(if holes_apart { 1 } else { rings.len() });
            children.push(line_draw_node(together.iter().flat_map(|ring| polyline_segments(ring, place, true)).collect()));
            holes.extend(apart.iter().map(|ring| line_draw_node(polyline_segments(ring, place, true))));
        }
        let mut layers = vec![draw_layer("gis-features", "GIS Features", children)];
        if !holes.is_empty() {
            layers.push(draw_layer(GIS_HOLE_LAYER, GIS_HOLE_LAYER, holes));
        }
        SemioDrawingSnapshot {
            canvas: DrawCanvas { width, height, background: None },
            styles: vec![
                DrawStyle { name: GIS_POINT_STYLE.into(), fill: Some(SemioRgba { r: 0.145, g: 0.388, b: 0.922, a: 1.0 }), stroke: None, stroke_width: None, opacity: None, paint: None },
                DrawStyle { name: GIS_LINE_STYLE.into(), fill: None, stroke: Some(SemioRgba { r: 0.0, g: 0.0, b: 0.0, a: 1.0 }), stroke_width: Some(stroke_width), opacity: None, paint: None },
            ],
            layers,
            ..SemioDrawingSnapshot::default()
        }
    }
}

/// 🌉️ The map as a PAGE drawing for canvas formats (svg, pdf, png): positions become circular
/// markers, routes/regions open/closed polylines (a region's holes further sub paths of its path), north up, canvas sized to the feature bounding box
/// (32px pad, 256px floor). Map units become canvas units one to one.
pub fn gis_map_snapshot_to_drawing(document: &GisMapSnapshot) -> SemioDrawingSnapshot {
    let geometry = MapGeometry::of(document);
    let (min_x, min_y, max_x, max_y) = geometry.bounds();
    let pad = 32.0;
    let width = ((max_x - min_x) + pad * 2.0).max(256.0);
    let height = ((max_y - min_y) + pad * 2.0).max(256.0);
    geometry.drawing(width, height, 6.0, 1.0, false, move |p: &SemioPoint2| SemioPoint2 { x: p.x - min_x + pad, y: max_y - p.y + pad })
}

/// 🌐️ The map as a WORLD drawing (y up) for coordinate formats (dxf, dwg), written through
/// `encode_world_drawing`: every vertex is its own `(lon, lat)`, positions are circles of [`GIS_WORLD_MARKER_RADIUS`]; [`gis_map_snapshot_from_drawing`]
/// reads it back feature for feature.
pub fn gis_map_snapshot_to_world_drawing(document: &GisMapSnapshot) -> SemioDrawingSnapshot {
    let geometry = MapGeometry::of(document);
    let (min_x, min_y, max_x, max_y) = geometry.bounds();
    geometry.drawing((max_x - min_x).max(GIS_WORLD_MARKER_RADIUS), (max_y - min_y).max(GIS_WORLD_MARKER_RADIUS), GIS_WORLD_MARKER_RADIUS, 0.0, true, |p: &SemioPoint2| *p)
}

/// 📐️ Whether most vertices of `inner` lie inside the ring `outer`.
fn encloses(outer: &[[f64; 2]], inner: &[[f64; 2]]) -> bool {
    let inside = |[x, y]: [f64; 2]| outer.iter().zip(outer.iter().cycle().skip(1)).filter(|(from, to)| (from[1] > y) != (to[1] > y) && x < (to[0] - from[0]) * (y - from[1]) / (to[1] - from[1]) + from[0]).count() % 2 == 1;
    inner.iter().filter(|point| inside(**point)).count() * 2 > inner.len()
}

fn ring_area(ring: &[[f64; 2]]) -> f64 {
    (ring.iter().zip(ring.iter().cycle().skip(1)).map(|(from, to)| from[0] * to[1] - to[0] * from[1]).sum::<f64>() / 2.0).abs()
}

fn chain_value(points: &[[f64; 2]]) -> DslValue {
    DslValue::Array(points.iter().map(|[x, y]| DslValue::Array(vec![DslValue::Number(Number::Float(*x)), DslValue::Number(Number::Float(*y))])).collect())
}

/// 🧺️ What a drawing walk has found: finished positions and routes, region rings by region, and the rings of the hole layer.
#[derive(Default)]
struct DrawingReading {
    document: GisMapSnapshot,
    regions: Vec<Vec<Vec<[f64; 2]>>>,
    holes: Vec<Vec<[f64; 2]>>,
}

impl DrawingReading {
    fn walk(&mut self, node: &DrawNode, matrix: [f64; 6], in_hole_layer: bool) {
        let apply = |p: [f64; 2]| [matrix[0] * p[0] + matrix[2] * p[1] + matrix[4], matrix[1] * p[0] + matrix[3] * p[1] + matrix[5]];
        match node {
            DrawNode::Group { transform, children } => {
                let inner = compose_affine(&matrix, &semio_transform_affine(transform));
                children.iter().for_each(|child| self.walk(child, inner, in_hole_layer));
            }
            DrawNode::Path { segments, .. } => {
                if let Some((centre, _)) = circle_normal_form(segments) {
                    let [lon, lat] = apply(centre);
                    let id = format!("position-{}", self.document.positions.len());
                    self.document.positions.push(MapFeature { id: id.clone(), data: DslValue::object([("id".into(),DslValue::String(id)),("lon".into(),DslValue::Number(Number::Float(lon))),("lat".into(),DslValue::Number(Number::Float(lat)))]) });
                    return;
                }
                let first = self.regions.len();
                for (points, closed) in flatten_segments(segments, 1.0) {
                    let points: Vec<[f64; 2]> = points.iter().map(|p| apply(*p)).collect();
                    if !closed {
                        let id = format!("route-{}", self.document.routes.len());
                        self.document.routes.push(MapFeature { id: id.clone(), data: DslValue::object([("id".into(),DslValue::String(id)),("points".into(),chain_value(&points))]) });
                    } else if in_hole_layer {
                        self.holes.push(points);
                    } else {
                        match self.regions[first..].iter_mut().find(|rings| encloses(&rings[0], &points)) {
                            Some(rings) => rings.push(points),
                            None => self.regions.push(vec![points]),
                        }
                    }
                }
            }
            DrawNode::Text { .. } | DrawNode::Image { .. } => {}
        }
    }

    /// 🏁️ Gives every ring of the hole layer to the smallest region around it, and builds the regions.
    fn finish(mut self) -> GisMapSnapshot {
        for hole in std::mem::take(&mut self.holes) {
            let around = self.regions.iter().enumerate().filter(|(_, rings)| encloses(&rings[0], &hole)).min_by(|(_, left), (_, right)| ring_area(&left[0]).total_cmp(&ring_area(&right[0]))).map(|(index, _)| index);
            match around {
                Some(index) => self.regions[index].push(hole),
                None => self.regions.push(vec![hole]),
            }
        }
        for rings in self.regions {
            let id = format!("region-{}", self.document.regions.len());
            let mut data = vec![("id".into(), DslValue::String(id.clone())), ("points".into(), chain_value(&rings[0]))];
            if rings.len() > 1 {
                data.push(("holes".into(), DslValue::Array(rings[1..].iter().map(|ring| chain_value(ring)).collect())));
            }
            self.document.regions.push(MapFeature { id, data: DslValue::Object(data) });
        }
        self.document
    }
}

/// 📥️ Reads a WORLD drawing (a dxf or dwg file's geometry, coordinates taken as `lon`/`lat`) into map
/// features: circles become positions at their centres, closed paths regions, open paths routes.
/// A closed sub path inside another of the same path, or a ring of the layer [`GIS_HOLE_LAYER`], is a hole.
/// Group transforms are applied; text and images carry no map feature and are skipped.
pub fn gis_map_snapshot_from_drawing(drawing: &SemioDrawingSnapshot) -> GisMapSnapshot {
    let mut reading = DrawingReading::default();
    for layer in &drawing.layers {
        reading.walk(&layer.root, [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], layer.name == GIS_HOLE_LAYER);
    }
    gis_map_snapshot_with_derived_children(reading.finish())
}

//#endregion 🔖️DrawingBridge
