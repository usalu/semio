//! 🏗️ Projection of one top-level entity (and everything it references) into display items.

use std::collections::HashMap;
use std::f64::consts::TAU;

use semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::header::DwgHeaderVariables;
use semio_s_artifact_stdio_dwg_snapshot_objects::{DwgLogicalObject, DwgLogicalObjectBody};
use semio_s_artifact_stdio_dwg_snapshot_objects_entities::*;
use semio_s_artifact_stdio_dwg_snapshot_objects_tables::{DwgBlockHeaderTableRecord, DwgComplexColor, DwgComplexColorValue, DwgLayerTableRecord, DwgTableRecordBody};

use crate::scene::curves::{bulge_arc, cubic_spans, Curve, Nurbs};
use crate::scene::math::*;
use crate::scene::style::{dash_pattern, lineweight, Paint, DEFAULT_LINEWEIGHT};
use crate::scene::text::{text_runs, DwgTextRun};
use crate::scene::dimension::Measure;
use crate::scene::{DwgFill, DwgGrip, DwgGripKind, DwgSceneItem, DwgSceneText, DwgSegment, DwgSnapKind, DwgTextAlign};

const MAXIMUM_DEPTH: usize = 32;
const MAXIMUM_ITEMS_PER_ENTITY: usize = 1 << 20;
/// 📏️ Estimated advance of one character relative to its height and width factor.
pub const CHARACTER_ADVANCE: f64 = 0.85;

/// ⚙️ Header variables that change the projection.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    linetype_scale: f64,
    point_mode: u16,
    point_size: f64,
    fill_mode: bool,
    paper_linetype_scaling: bool,
    pub ray_reach: f64,
}

impl Settings {
    pub fn new(header: &DwgHeaderVariables) -> Self {
        let positive = |value: f64, fallback: f64| if value.is_finite() && value > 0.0 { value } else { fallback };
        let height = header.model_space.extents_maximum.get(1).zip(header.model_space.extents_minimum.get(1)).map_or(0.0, |(high, low)| high - low);
        let size = header.scalars.point_display_size;
        Self {
            linetype_scale: positive(header.scalars.linetype_scale, 1.0),
            point_mode: header.integers.point_display_mode,
            point_size: if size > 0.0 { size } else { positive(height * if size < 0.0 { -size / 100.0 } else { 0.01 }, 1.0) },
            fill_mode: header.modes.fill_mode || header == &DwgHeaderVariables::default(),
            paper_linetype_scaling: header.modes.paper_space_linetype_scale,
            ray_reach: 100.0 * positive(height, 1000.0),
        }
    }
}

/// 🗂️ Handle to object row of one drawing.
#[derive(Clone, Debug, Default)]
pub struct Lookup {
    rows: HashMap<u64, u32>,
    count: usize,
}

impl Lookup {
    pub fn new(objects: &[DwgLogicalObject]) -> Self {
        Self { rows: objects.iter().enumerate().map(|(row, object)| (object.handle, row as u32)).collect(), count: objects.len() }
    }

    pub fn get<'a>(&self, objects: &'a [DwgLogicalObject], handle: u64) -> Option<&'a DwgLogicalObject> {
        objects.get(*self.rows.get(&handle)? as usize).filter(|object| object.handle == handle)
    }

    pub fn current(&self, objects: &[DwgLogicalObject], changed: &[u64]) -> bool {
        self.count == objects.len() && changed.iter().all(|handle| self.get(objects, *handle).is_some())
    }
}

pub fn body(object: &DwgLogicalObject) -> Option<&DwgEntityBody> {
    match object.body.as_ref()? {
        DwgLogicalObjectBody::Entity(body) => Some(body),
        _ => None,
    }
}

/// 🧩️ Entities that are drawn through their parent only.
pub fn subordinate(body: &DwgEntityBody) -> bool {
    matches!(body, DwgEntityBody::BlockBegin(_) | DwgEntityBody::BlockEnd(_) | DwgEntityBody::Vertex(_) | DwgEntityBody::Vertex2d(_) | DwgEntityBody::PolyfaceFace(_) | DwgEntityBody::SequenceEnd(_))
}

/// 🧬️ What an entity inherits from the insert, dimension or viewport that displays it.
#[derive(Clone, Debug)]
pub struct Context {
    pub transform: Affine,
    pub(crate) nested: bool,
    layer: u64,
    paint: Paint,
    width: f64,
    dashes: Vec<f64>,
    dash_scale: f64,
    frozen: Vec<u64>,
    stack: Vec<u64>,
}

impl Default for Context {
    fn default() -> Self {
        Self { transform: Affine::default(), nested: false, layer: 0, paint: Paint::default(), width: DEFAULT_LINEWEIGHT, dashes: Vec::new(), dash_scale: 1.0, frozen: Vec::new(), stack: Vec::new() }
    }
}

#[derive(Clone)]
pub(crate) struct Style {
    pub layer: u64,
    pub paint: Paint,
    pub width: f64,
    pub dashes: Vec<f64>,
    locked: bool,
    plottable: bool,
}

/// 📦️ The projection of one top-level entity.
#[derive(Default)]
pub struct Output {
    pub items: Vec<DwgSceneItem>,
    pub grips: Vec<DwgGrip>,
    pub dependencies: Vec<u64>,
    pub closed: bool,
    pub area: Option<f64>,
}

pub struct Projector<'a> {
    pub objects: &'a [DwgLogicalObject],
    pub lookup: &'a Lookup,
    pub settings: &'a Settings,
    pub top: u64,
    pub out: Output,
}

fn text_box(anchor: P, along: P, up: P, width: f64, height: f64, align: DwgTextAlign) -> [P; 4] {
    let shift = match align {
        DwgTextAlign::Left => 0.0,
        DwgTextAlign::Center => -0.5,
        DwgTextAlign::Right => -1.0,
    };
    let origin = add(anchor, mul(along, shift * width));
    let (right, top) = (mul(along, width), mul(up, height));
    [origin, add(origin, right), add(add(origin, right), top), add(origin, top)]
}

pub(crate) fn segments_of(curves: &[Curve], closed: bool) -> Vec<DwgSegment> {
    let mut segments = Vec::with_capacity(curves.len() + 1);
    let mut at: Option<P> = None;
    let mut cubics = Vec::new();
    for curve in curves {
        let start = curve.start();
        if at.is_none_or(|at| distance(at, start) > 1e-9 * (1.0 + at[0].abs() + at[1].abs())) {
            segments.push(DwgSegment::Move(start));
        }
        match curve {
            Curve::Segment(_, end) => segments.push(DwgSegment::Line(*end)),
            _ => {
                cubics.clear();
                curve.cubics(&mut cubics);
                segments.extend(cubics.iter().map(|c| DwgSegment::Cubic(c[1], c[2], c[3])));
            }
        }
        at = Some(curve.end());
    }
    if closed && !curves.is_empty() {
        segments.push(DwgSegment::Close);
    }
    segments
}

fn flatten_loop(curves: &[Curve]) -> Vec<P> {
    let mut points = Vec::new();
    curves.iter().for_each(|curve| curve.flatten(24, &mut points));
    points
}

impl DwgSceneItem {
    pub(crate) fn blank(handle: u64, source: u64) -> Self {
        Self {
            handle,
            source,
            layer_handle: 0,
            color: [0.0, 0.0, 0.0, 1.0],
            foreground: true,
            width: DEFAULT_LINEWEIGHT,
            dashes: Vec::new(),
            segments: Vec::new(),
            stroke: true,
            fill: None,
            texts: Vec::new(),
            bounds: EMPTY,
            clip: None,
            locked: false,
            plottable: true,
            curves: Vec::new(),
            loops: Vec::new(),
            marks: Vec::new(),
            unbounded: false,
        }
    }

    /// 📦️ Recomputes `bounds` from the geometry.
    pub(crate) fn measure(&mut self) {
        let mut bounds = EMPTY;
        self.curves.iter().for_each(|curve| bounds = union(bounds, curve.bounds()));
        self.loops.iter().flatten().for_each(|point| include(&mut bounds, *point));
        self.texts.iter().flat_map(|text| text.corners).for_each(|point| include(&mut bounds, point));
        if is_empty(bounds) {
            self.marks.iter().for_each(|mark| include(&mut bounds, mark.1));
        }
        if let Some(clip) = self.clip {
            bounds = [bounds[0].max(clip[0]), bounds[1].max(clip[1]), bounds[2].min(clip[2]), bounds[3].min(clip[3])];
        }
        self.bounds = bounds;
    }

    /// 📦️ The box the spatial index files the item under: geometry plus snap points.
    pub(crate) fn reach(&self) -> Rect {
        let mut reach = self.bounds;
        self.marks.iter().for_each(|mark| include(&mut reach, mark.1));
        for curve in &self.curves {
            if let Curve::Conic { center, .. } = curve {
                include(&mut reach, *center);
            }
        }
        reach
    }
}

impl<'a> Projector<'a> {
    pub fn object(&mut self, handle: u64) -> Option<&'a DwgLogicalObject> {
        self.lookup.get(self.objects, handle)
    }

    pub(crate) fn record(&mut self, handle: u64) -> Option<&'a DwgTableRecordBody> {
        match self.object(handle)?.body.as_ref()? {
            DwgLogicalObjectBody::TableRecord(record) => Some(record),
            _ => None,
        }
    }

    pub(crate) fn depend(&mut self, handle: u64) {
        if handle != 0 && handle != self.top && self.out.dependencies.last() != Some(&handle) {
            self.out.dependencies.push(handle);
        }
    }

    fn layer(&mut self, handle: u64) -> Option<&'a DwgLayerTableRecord> {
        match self.record(handle)? {
            DwgTableRecordBody::Layer(layer) => Some(layer),
            _ => None,
        }
    }

    pub fn block(&mut self, handle: u64) -> Option<&'a DwgBlockHeaderTableRecord> {
        match self.record(handle)? {
            DwgTableRecordBody::BlockHeader(block) => Some(block),
            _ => None,
        }
    }

    fn linetype(&mut self, handle: u64, scale: f64) -> Vec<f64> {
        self.depend(handle);
        match self.record(handle) {
            Some(DwgTableRecordBody::Linetype(linetype)) => dash_pattern(linetype.dashes.iter().map(|dash| dash.length), scale),
            _ => Vec::new(),
        }
    }

    fn complex(color: &DwgComplexColor) -> Paint {
        match &color.value {
            DwgComplexColorValue::ByColor { red, green, blue } => Paint::rgb([*red, *green, *blue]),
            DwgComplexColorValue::ByAci { index } => Paint::index(*index),
            _ => Paint::index(color.index),
        }
    }

    /// 🎨️ Effective appearance of an entity, or `None` when its layer hides it.
    fn style(&mut self, common: &DwgEntityCommon, context: &Context) -> Option<Style> {
        if common.invisible != 0 {
            return None;
        }
        let (style, off, frozen) = self.appearance(common, context);
        (!off && !frozen).then_some(style)
    }

    /// 🖌️ The resolved appearance of an entity, whether its effective layer is off and whether it is frozen.
    fn appearance(&mut self, common: &DwgEntityCommon, context: &Context) -> (Style, bool, bool) {
        let own = self.layer(common.layer_handle);
        let inherits = context.nested && own.is_none_or(|layer| layer.common.name == "0");
        let handle = if inherits { context.layer } else { common.layer_handle };
        self.depend(common.layer_handle);
        self.depend(handle);
        let layer = self.layer(handle);
        let off = layer.is_some_and(|layer| layer.off);
        let frozen = layer.is_some_and(|layer| layer.frozen) || context.frozen.contains(&handle);
        let mut paint = match common.color.kind {
            DwgEntityColorKind::ByLayer => layer.map(|layer| Self::complex(&layer.color)).unwrap_or_default(),
            DwgEntityColorKind::ByBlock => context.paint,
            DwgEntityColorKind::Index => Paint::index(common.color.index),
            DwgEntityColorKind::TrueColor => Paint::packed(common.color.rgb),
        };
        if let Some(transparency) = common.color.transparency {
            if transparency >> 24 == 2 {
                paint.color[3] = f64::from(transparency & 0xff) / 255.0;
            }
        }
        let width = match common.lineweight {
            30 => context.width,
            29 => layer.and_then(|layer| lineweight(layer.lineweight)).unwrap_or(DEFAULT_LINEWEIGHT),
            code => lineweight(code).unwrap_or(DEFAULT_LINEWEIGHT),
        };
        let scale = self.settings.linetype_scale * context.dash_scale * if common.linetype_scale > 0.0 { common.linetype_scale } else { 1.0 };
        let dashes = match common.linetype {
            DwgEntityReferenceMode::ByLayer => layer.and_then(|layer| layer.linetype_handle).map_or_else(Vec::new, |linetype| self.linetype(linetype, scale)),
            DwgEntityReferenceMode::ByBlock => context.dashes.clone(),
            DwgEntityReferenceMode::Continuous => Vec::new(),
            DwgEntityReferenceMode::Explicit => common.linetype_handle.map_or_else(Vec::new, |linetype| self.linetype(linetype, scale)),
        };
        (Style { layer: handle, paint, width, dashes, locked: layer.is_some_and(|layer| layer.locked), plottable: layer.is_none_or(|layer| layer.plottable) }, off, frozen)
    }

    pub(crate) fn item(&self, source: u64, style: &Style) -> DwgSceneItem {
        DwgSceneItem {
            layer_handle: style.layer,
            color: style.paint.color,
            foreground: style.paint.foreground,
            width: style.width,
            dashes: style.dashes.clone(),
            locked: style.locked,
            plottable: style.plottable,
            ..DwgSceneItem::blank(self.top, source)
        }
    }

    pub(crate) fn push(&mut self, mut item: DwgSceneItem) {
        item.measure();
        if (!is_empty(item.bounds) || !item.marks.is_empty()) && self.out.items.len() < MAXIMUM_ITEMS_PER_ENTITY {
            self.out.items.push(item);
        }
    }

    pub(crate) fn stroke(&mut self, source: u64, style: &Style, curves: Vec<Curve>, closed: bool) {
        let mut item = self.item(source, style);
        item.segments = segments_of(&curves, closed);
        item.curves = curves;
        self.push(item);
    }

    /// 🪣️ An area: `outlines` bound the fill, `curves` are what picking and measuring see.
    pub(crate) fn area(&mut self, source: u64, style: &Style, outlines: Vec<Vec<Curve>>, curves: Vec<Curve>) {
        let mut item = self.item(source, style);
        item.stroke = false;
        item.fill = self.settings.fill_mode.then_some(DwgFill { color: style.paint.color, foreground: style.paint.foreground });
        item.stroke = item.fill.is_none();
        item.segments = outlines.iter().flat_map(|outline| segments_of(outline, true)).collect();
        item.loops = outlines.iter().map(|outline| flatten_loop(outline)).collect();
        item.curves = curves;
        self.push(item);
    }

    pub(crate) fn grip(&mut self, context: &Context, kind: DwgGripKind, point: P) {
        if !context.nested {
            self.out.grips.push(DwgGrip { handle: self.top, kind, point });
        }
    }

    pub(crate) fn arc(transform: &Affine, center: P3, x: P3, y: P3, start: f64, sweep: f64) -> Curve {
        Curve::Conic { center: transform.point(center), u: transform.vector(x), v: transform.vector(y), start, sweep }
    }

    pub fn entity(&mut self, handle: u64, context: &Context) {
        self.depend(handle);
        let Some(object) = self.object(handle) else { return };
        let Some(entity) = body(object) else { return };
        if subordinate(entity) {
            return;
        }
        let style = self.style(entity.common(), context);
        match entity {
            DwgEntityBody::Insert(insert) => return self.insert(handle, insert, style, context),
            DwgEntityBody::MInsert(array) => return self.array(handle, array, style, context),
            _ => {}
        }
        let Some(style) = style else { return };
        match entity {
            DwgEntityBody::Line(line) => {
                let (a, b) = (context.transform.point(p3(&line.start)), context.transform.point(p3(&line.end)));
                self.grip(context, DwgGripKind::Vertex(0), a);
                self.grip(context, DwgGripKind::Midpoint(0), lerp(a, b, 0.5));
                self.grip(context, DwgGripKind::Vertex(1), b);
                self.stroke(handle, &style, vec![Curve::Segment(a, b)], false);
            }
            DwgEntityBody::Circle(circle) => {
                let transform = context.transform.then(&Affine::object(&circle.extrusion));
                let (c, r) = (p3(&circle.center), circle.radius.abs());
                let curve = Self::arc(&transform, c, [r, 0.0, 0.0], [0.0, r, 0.0], 0.0, TAU);
                self.grip(context, DwgGripKind::Center, transform.point(c));
                (0..4).for_each(|i| self.grip(context, DwgGripKind::Quadrant(i), curve.point(i as f64 / 4.0)));
                self.out.closed = !context.nested;
                self.stroke(handle, &style, vec![curve], true);
            }
            DwgEntityBody::Arc(arc) => {
                let transform = context.transform.then(&Affine::object(&arc.extrusion));
                let (c, r) = (p3(&arc.center), arc.radius.abs());
                let sweep = (arc.end_angle - arc.start_angle).rem_euclid(TAU);
                let curve = Self::arc(&transform, c, [r, 0.0, 0.0], [0.0, r, 0.0], arc.start_angle, if sweep == 0.0 { TAU } else { sweep });
                self.grip(context, DwgGripKind::Center, transform.point(c));
                self.grip(context, DwgGripKind::Vertex(0), curve.start());
                self.grip(context, DwgGripKind::Midpoint(0), curve.point(0.5));
                self.grip(context, DwgGripKind::Vertex(1), curve.end());
                self.stroke(handle, &style, vec![curve], false);
            }
            DwgEntityBody::Ellipse(ellipse) => {
                let (c, major) = (p3(&ellipse.center), p3(&ellipse.major_axis));
                let n = Affine::object(&ellipse.extrusion).columns[2];
                let ratio = ellipse.axis_ratio;
                let minor = [(n[1] * major[2] - n[2] * major[1]) * ratio, (n[2] * major[0] - n[0] * major[2]) * ratio, (n[0] * major[1] - n[1] * major[0]) * ratio];
                let sweep = (ellipse.end_parameter - ellipse.start_parameter).rem_euclid(TAU);
                let full = sweep < 1e-9 || sweep > TAU - 1e-9;
                let curve = Self::arc(&context.transform, c, major, minor, ellipse.start_parameter, if full { TAU } else { sweep });
                self.grip(context, DwgGripKind::Center, context.transform.point(c));
                if full {
                    (0..4).for_each(|i| self.grip(context, DwgGripKind::Quadrant(i), curve.point(i as f64 / 4.0)));
                } else {
                    self.grip(context, DwgGripKind::Vertex(0), curve.start());
                    self.grip(context, DwgGripKind::Vertex(1), curve.end());
                }
                self.out.closed = !context.nested && full;
                self.stroke(handle, &style, vec![curve], full);
            }
            DwgEntityBody::LwPolyline(polyline) => self.polyline(handle, polyline, &style, context),
            DwgEntityBody::Spline(spline) => self.spline(handle, spline, &style, context),
            DwgEntityBody::Point(point) => self.point(handle, point, &style, context),
            DwgEntityBody::Text(text) => self.text(handle, text, &style, context),
            DwgEntityBody::Face3d(face) => {
                let corners: Vec<P> = face.corners.chunks_exact(3).map(|corner| context.transform.point(p3(corner))).collect();
                let count = corners.len();
                let curves: Vec<Curve> = (0..count).filter(|i| face.invisible_edges & (1 << i) == 0 && distance(corners[*i], corners[(i + 1) % count]) > 0.0).map(|i| Curve::Segment(corners[i], corners[(i + 1) % count])).collect();
                corners.iter().enumerate().for_each(|(i, point)| self.grip(context, DwgGripKind::Vertex(i), *point));
                self.stroke(handle, &style, curves, false);
            }
            DwgEntityBody::Polyline3d(polyline) => {
                let mut points = Vec::with_capacity(polyline.vertex_handles.len());
                for vertex in &polyline.vertex_handles {
                    self.depend(*vertex);
                    if let Some(DwgEntityBody::Vertex(vertex)) = self.object(*vertex).and_then(body) {
                        points.push(context.transform.point(p3(&vertex.point)));
                    }
                }
                let closed = polyline.flags & 1 != 0 && points.len() > 2;
                let mut curves: Vec<Curve> = points.windows(2).map(|pair| Curve::Segment(pair[0], pair[1])).collect();
                if closed {
                    curves.push(Curve::Segment(points[points.len() - 1], points[0]));
                }
                points.iter().enumerate().for_each(|(i, point)| self.grip(context, DwgGripKind::Vertex(i), *point));
                self.out.closed = !context.nested && closed;
                self.stroke(handle, &style, curves, closed);
            }
            DwgEntityBody::PolyfaceMesh(mesh) => self.mesh(handle, mesh, &style, context),
            DwgEntityBody::DimensionLinear(value) => {
                let [first, second, on] = [p3(&value.extension_line_1), p3(&value.extension_line_2), p3(&value.definition_point)];
                self.dimension(handle, &value.dimension, Measure::Linear { first, second, on, angle: Some(value.dimension_rotation) }, &style, context);
            }
            DwgEntityBody::DimensionAligned(value) => {
                let [first, second, on] = [p3(&value.extension_line_1), p3(&value.extension_line_2), p3(&value.definition_point)];
                self.dimension(handle, &value.dimension, Measure::Linear { first, second, on, angle: None }, &style, context);
            }
            DwgEntityBody::DimensionAngular3Point(value) => {
                let measure = Measure::Angle { vertex: p3(&value.vertex), first: p3(&value.extension_line_1), second: p3(&value.extension_line_2), arc: p3(&value.definition_point) };
                self.dimension(handle, &value.dimension, measure, &style, context);
            }
            DwgEntityBody::DimensionAngular2Line(value) => {
                let [a, b, c, d] = [p3(&value.line_1_start), p3(&value.line_1_end), p3(&value.line_2_start), p3(&value.definition_point)];
                let (u, v) = ([b[0] - a[0], b[1] - a[1]], [d[0] - c[0], d[1] - c[1]]);
                let t = cross([c[0] - a[0], c[1] - a[1]], v) / cross(u, v);
                if t.is_finite() {
                    let vertex = [a[0] + u[0] * t, a[1] + u[1] * t, a[2]];
                    let arc = p3(&value.arc_point);
                    let farther = |p: P3, q: P3| if distance([p[0], p[1]], [vertex[0], vertex[1]]) > distance([q[0], q[1]], [vertex[0], vertex[1]]) { p } else { q };
                    self.dimension(handle, &value.dimension, Measure::Angle { vertex, first: farther(a, b), second: farther(c, d), arc }, &style, context);
                }
            }
            DwgEntityBody::DimensionRadius(value) => {
                self.dimension(handle, &value.dimension, Measure::Radius { center: p3(&value.definition_point), chord: p3(&value.chord_point) }, &style, context);
            }
            DwgEntityBody::DimensionDiameter(value) => {
                self.dimension(handle, &value.dimension, Measure::Diameter { first: p3(&value.definition_point), second: p3(&value.chord_point) }, &style, context);
            }
            DwgEntityBody::DimensionOrdinate(value) => {
                let measure = Measure::Ordinate { origin: p3(&value.definition_point), feature: p3(&value.feature_location), end: p3(&value.leader_endpoint), along_x: value.flags & 1 != 0 };
                self.dimension(handle, &value.dimension, measure, &style, context);
            }
            DwgEntityBody::Viewport(viewport) => self.viewport(handle, viewport, &style, context),
            DwgEntityBody::MText(text) => self.multiline(handle, text, &style, context),
            DwgEntityBody::Attribute(attribute) => {
                if attribute.flags & 1 == 0 {
                    self.attribute(handle, attribute, &attribute.value, &style, context);
                }
            }
            DwgEntityBody::AttributeDefinition(attribute) => {
                if !context.nested {
                    self.attribute(handle, attribute, &attribute.tag, &style, context);
                } else if attribute.flags & 3 == 2 {
                    self.attribute(handle, attribute, &attribute.value, &style, context);
                }
            }
            DwgEntityBody::Solid(solid) | DwgEntityBody::Trace(solid) => self.solid(handle, solid, &style, context),
            DwgEntityBody::Polyline2d(polyline) => self.polyline_2d(handle, polyline, &style, context),
            DwgEntityBody::Hatch(hatch) => self.hatch(handle, hatch, &style, context),
            DwgEntityBody::Leader(leader) => self.leader(handle, leader, &style, context),
            DwgEntityBody::Ray(ray) => self.ray(handle, ray, false, &style, context),
            DwgEntityBody::XLine(ray) => self.ray(handle, ray, true, &style, context),
            DwgEntityBody::Opaque(_) => {}
            DwgEntityBody::Insert(_) | DwgEntityBody::MInsert(_) | DwgEntityBody::BlockBegin(_) | DwgEntityBody::BlockEnd(_) | DwgEntityBody::Vertex(_) | DwgEntityBody::Vertex2d(_) | DwgEntityBody::PolyfaceFace(_) | DwgEntityBody::SequenceEnd(_) => {}
        }
    }

    pub(crate) fn polyline(&mut self, handle: u64, polyline: &DwgLwPolylineEntity, style: &Style, context: &Context) {
        let transform = context.transform.then(&Affine::object(&polyline.extrusion));
        let vertices = &polyline.vertices;
        let z = polyline.elevation;
        let local = |i: usize| {
            let p = p3(&vertices[i].point);
            [p[0], p[1]]
        };
        let count = vertices.len();
        let pieces = if polyline.closed && count > 1 { count } else { count.saturating_sub(1) };
        let place = |curve: Curve| match curve {
            Curve::Segment(a, b) => Curve::Segment(transform.point([a[0], a[1], z]), transform.point([b[0], b[1], z])),
            Curve::Conic { center, u, start, sweep, .. } => Self::arc(&transform, [center[0], center[1], z], [u[0], 0.0, 0.0], [0.0, u[0], 0.0], start, sweep),
            cubic => cubic,
        };
        let mut centre = Vec::with_capacity(pieces);
        let mut outlines = Vec::new();
        let variable = vertices.iter().any(|vertex| vertex.start_width.unwrap_or_default() > 0.0 || vertex.end_width.unwrap_or_default() > 0.0);
        let constant = polyline.constant_width.unwrap_or_default();
        let mut thin = Vec::new();
        for i in 0..pieces {
            let next = (i + 1) % count;
            let curve = bulge_arc(local(i), local(next), vertices[i].bulge);
            let (start, end) = if variable { (vertices[i].start_width.unwrap_or_default(), vertices[i].end_width.unwrap_or_default()) } else { (constant, constant) };
            if start > 0.0 || end > 0.0 {
                let steps = if matches!(curve, Curve::Segment(..)) { 1 } else { 24 };
                let edge = |side: f64| -> Vec<P> {
                    (0..=steps)
                        .map(|step| {
                            let t = step as f64 / steps as f64;
                            let at = add(curve.point(t), mul(left(unit(curve.derivative(t))), side * (start + (end - start) * t) / 2.0));
                            transform.point([at[0], at[1], z])
                        })
                        .collect()
                };
                let mut ring = edge(1.0);
                ring.extend(edge(-1.0).into_iter().rev());
                outlines.push((0..ring.len()).map(|k| Curve::Segment(ring[k], ring[(k + 1) % ring.len()])).collect::<Vec<_>>());
            } else {
                thin.push(place(curve));
            }
            centre.push(place(curve));
        }
        for i in 0..count {
            let p = local(i);
            let at = transform.point([p[0], p[1], z]);
            self.grip(context, DwgGripKind::Vertex(i), at);
            if let Some(curve) = centre.get(i) {
                self.grip(context, DwgGripKind::Midpoint(i), curve.point(0.5));
            }
        }
        self.out.closed = !context.nested && polyline.closed;
        if outlines.is_empty() {
            self.stroke(handle, style, centre, polyline.closed);
        } else if !thin.is_empty() {
            let mut item = self.item(handle, style);
            item.segments = segments_of(&thin, false);
            item.curves = centre;
            self.push(item);
            self.area(handle, style, outlines, Vec::new());
        } else {
            self.area(handle, style, outlines, centre);
        }
    }

    fn spline(&mut self, handle: u64, spline: &DwgSplineEntity, style: &Style, context: &Context) {
        let controls: Vec<P3> = spline.control_points.chunks_exact(3).map(p3).collect();
        let weights: &[f64] = if spline.rational { &spline.weights } else { &[] };
        let Some(nurbs) = Nurbs::new(spline.degree as usize, &controls, &spline.knots, weights, spline.closed || spline.periodic) else { return };
        let mut spans = Vec::new();
        nurbs.beziers().iter().for_each(|polygon| cubic_spans(polygon, &mut spans));
        let curves: Vec<Curve> = spans.iter().map(|span| Curve::Cubic(span.map(|point| context.transform.point(point)))).collect();
        let (Some(first), Some(last)) = (curves.first().map(Curve::start), curves.last().map(Curve::end)) else { return };
        let closed = spline.closed || distance(first, last) <= 1e-9 * (1.0 + length(first));
        controls.iter().enumerate().for_each(|(i, point)| self.grip(context, DwgGripKind::Control(i), context.transform.point(*point)));
        self.out.closed = !context.nested && closed;
        let mut item = self.item(handle, style);
        item.segments = segments_of(&curves, closed);
        item.curves = curves;
        if !closed {
            item.marks = vec![(DwgSnapKind::Endpoint, first), (DwgSnapKind::Endpoint, last)];
        }
        self.push(item);
    }

    fn point(&mut self, handle: u64, point: &DwgPointEntity, style: &Style, context: &Context) {
        let at = context.transform.point(p3(&point.point));
        let (mode, half) = (self.settings.point_mode, self.settings.point_size / 2.0);
        let at_offset = |x: f64, y: f64| add(at, [x, y]);
        let line = |a: P, b: P| Curve::Segment(a, b);
        let mut curves = match mode & 31 {
            1 => Vec::new(),
            2 => vec![line(at_offset(-half, 0.0), at_offset(half, 0.0)), line(at_offset(0.0, -half), at_offset(0.0, half))],
            3 => vec![line(at_offset(-half, -half), at_offset(half, half)), line(at_offset(-half, half), at_offset(half, -half))],
            4 => vec![line(at, at_offset(0.0, half))],
            _ => vec![line(at, at)],
        };
        if mode & 32 != 0 {
            curves.push(Curve::Conic { center: at, u: [half, 0.0], v: [0.0, half], start: 0.0, sweep: TAU });
        }
        if mode & 64 != 0 {
            let corners = [at_offset(-half, -half), at_offset(half, -half), at_offset(half, half), at_offset(-half, half)];
            curves.extend((0..4).map(|i| line(corners[i], corners[(i + 1) % 4])));
        }
        self.grip(context, DwgGripKind::Node, at);
        let mut item = self.item(handle, style);
        item.segments = segments_of(&curves, false);
        item.dashes.clear();
        item.marks = vec![(DwgSnapKind::Node, at)];
        item.curves = curves;
        item.measure();
        if is_empty(item.bounds) {
            item.bounds = [at[0], at[1], at[0], at[1]];
        }
        self.out.items.push(item);
    }

    fn mesh(&mut self, handle: u64, mesh: &DwgPolyfaceMeshEntity, style: &Style, context: &Context) {
        let mut points = Vec::new();
        let mut faces = Vec::new();
        for child in &mesh.vertex_handles {
            self.depend(*child);
            match self.object(*child).and_then(body) {
                Some(DwgEntityBody::Vertex(vertex)) => points.push(context.transform.point(p3(&vertex.point))),
                Some(DwgEntityBody::PolyfaceFace(face)) => faces.push(&face.indices),
                _ => {}
            }
        }
        let mut curves = Vec::new();
        for face in faces {
            let used: Vec<i16> = face.iter().copied().filter(|index| *index != 0).collect();
            for (i, from) in used.iter().enumerate() {
                let to = used[(i + 1) % used.len()];
                if let (true, Some(a), Some(b)) = (*from > 0, points.get(from.unsigned_abs() as usize - 1), points.get(to.unsigned_abs() as usize - 1)) {
                    curves.push(Curve::Segment(*a, *b));
                }
            }
        }
        points.iter().enumerate().for_each(|(i, point)| self.grip(context, DwgGripKind::Vertex(i), *point));
        self.stroke(handle, style, curves, false);
    }

    /// 🔤️ One text line placed in entity coordinates: `anchor` on the baseline, direction `rotation`.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn line_of_text(&mut self, transform: &Affine, anchor: P3, rotation: f64, height: f64, width_factor: f64, oblique: f64, align: DwgTextAlign, fit: Option<f64>, flip: [bool; 2], runs: Vec<DwgTextRun>) -> Option<DwgSceneText> {
        let (sin, cos) = rotation.sin_cos();
        let [mirror_x, mirror_y] = flip.map(|flipped| if flipped { -1.0 } else { 1.0 });
        let along = transform.vector([cos * mirror_x, sin * mirror_x, 0.0]);
        let shear = oblique.tan() * mirror_x;
        let up = transform.vector([cos * shear - sin * mirror_y, sin * shear + cos * mirror_y, 0.0]);
        let (scale_x, forward) = (length(along), unit(along));
        let scale_y = cross(forward, up).abs();
        if !(height > 0.0 && scale_x > 0.0 && scale_y > 0.0) || runs.iter().all(|run| run.text.is_empty()) {
            return None;
        }
        let world_height = height * scale_y;
        let world_factor = if width_factor > 0.0 { width_factor } else { 1.0 } * scale_x / scale_y;
        let fit = fit.map(|width| width * scale_x);
        let width = fit.unwrap_or_else(|| runs.iter().map(|run| run.text.chars().count() as f64 * run.height_factor).sum::<f64>() * CHARACTER_ADVANCE * world_height * world_factor);
        let normal = if cross(forward, up) < 0.0 { mul(left(forward), -1.0) } else { left(forward) };
        let at = transform.point(anchor);
        Some(DwgSceneText {
            anchor: at,
            align,
            height: world_height,
            rotation: forward[1].atan2(forward[0]),
            width_factor: world_factor,
            oblique: (dot(up, forward) / scale_y).atan(),
            mirrored: cross(forward, up) < 0.0,
            fit_width: fit,
            corners: text_box(at, forward, normal, width, world_height, align),
            runs,
        })
    }

    pub(crate) fn texts(&mut self, handle: u64, style: &Style, texts: Vec<DwgSceneText>, insertion: P) {
        if texts.is_empty() {
            return;
        }
        let mut item = self.item(handle, style);
        item.stroke = false;
        item.texts = texts;
        item.marks = vec![(DwgSnapKind::Insertion, insertion)];
        self.push(item);
    }

    pub(crate) fn text(&mut self, handle: u64, text: &DwgTextEntity, style: &Style, context: &Context) {
        let transform = context.transform.then(&Affine::object(&text.extrusion));
        let z = text.elevation;
        let insertion = p3(&text.insertion);
        let insertion = [insertion[0], insertion[1], z];
        let alignment = text.alignment.as_ref().map(|point| p3(point)).map_or(insertion, |point| [point[0], point[1], z]);
        let (h, v) = (text.horizontal_alignment, text.vertical_alignment);
        let mut anchor = if h == 0 && v == 0 { insertion } else { alignment };
        let mut height = text.height;
        let (mut rotation, mut fit) = (text.rotation, None);
        let runs = text_runs(&text.value);
        if h == 3 || h == 5 {
            let delta = [alignment[0] - insertion[0], alignment[1] - insertion[1]];
            let span = length(delta);
            if span > 0.0 {
                anchor = insertion;
                rotation = delta[1].atan2(delta[0]);
                fit = Some(span);
                if h == 3 {
                    let natural = runs.iter().map(|run| run.text.chars().count()).sum::<usize>() as f64 * CHARACTER_ADVANCE * height * text.width_factor.max(1e-6);
                    height *= span / natural.max(1e-12);
                }
            }
        }
        let align = match h {
            1 | 4 => DwgTextAlign::Center,
            2 => DwgTextAlign::Right,
            _ => DwgTextAlign::Left,
        };
        let drop = match (h, v) {
            (4, _) | (_, 2) => 0.5,
            (_, 1) => -0.3,
            (_, 3) => 1.0,
            _ => 0.0,
        };
        anchor = [anchor[0] + rotation.sin() * drop * height, anchor[1] - rotation.cos() * drop * height, z];
        let flip = [text.generation & 2 != 0, text.generation & 4 != 0];
        let line = self.line_of_text(&transform, anchor, rotation, height, text.width_factor, text.oblique_angle, align, fit, flip, runs);
        self.grip(context, DwgGripKind::Insertion, transform.point(insertion));
        self.texts(handle, style, line.into_iter().collect(), transform.point(insertion));
    }

    /// 🧩️ Members of a block in draw order.
    fn members(&mut self, block: u64) -> Vec<u64> {
        let Some(record) = self.block(block) else { return Vec::new() };
        if !record.owned_entity_handles.is_empty() {
            return record.owned_entity_handles.clone();
        }
        self.objects.iter().filter(|object| object.owner_handle == Some(block) && body(object).is_some_and(|body| !subordinate(body))).map(|object| object.handle).collect()
    }

    /// 🧩️ Draws a block's members under `context`; cycles and excessive nesting are cut.
    pub(crate) fn expand(&mut self, block: u64, mut context: Context) {
        if context.stack.contains(&block) || context.stack.len() >= MAXIMUM_DEPTH {
            return;
        }
        context.stack.push(block);
        context.nested = true;
        self.depend(block);
        for member in self.members(block) {
            if self.out.items.len() >= MAXIMUM_ITEMS_PER_ENTITY {
                break;
            }
            self.entity(member, &context);
        }
    }

    pub(crate) fn inherit(context: &Context, style: &Style, transform: Affine) -> Context {
        Context { transform, nested: context.nested, layer: style.layer, paint: style.paint, width: style.width, dashes: style.dashes.clone(), dash_scale: context.dash_scale, frozen: context.frozen.clone(), stack: context.stack.clone() }
    }

    /// 🧮️ MINSERT: the insert repeated over its rows and columns in the rotated frame.
    fn array(&mut self, handle: u64, array: &DwgMInsertEntity, style: Option<Style>, context: &Context) {
        const MAXIMUM_CELLS: usize = 10_000;
        let (sin, cos) = array.insert.rotation.sin_cos();
        for cell in 0..(usize::from(array.columns.max(1)) * usize::from(array.rows.max(1))).min(MAXIMUM_CELLS) {
            let columns = usize::from(array.columns.max(1));
            let (x, y) = ((cell % columns) as f64 * array.column_spacing, (cell / columns) as f64 * array.row_spacing);
            let at = p3(&array.insert.insertion);
            let mut insert = array.insert.clone();
            insert.insertion = vec![at[0] + x * cos - y * sin, at[1] + x * sin + y * cos, at[2]];
            if cell > 0 {
                insert.attribute_handles.clear();
            }
            self.insert(handle, &insert, style.clone(), context);
        }
    }

    pub(crate) fn insert(&mut self, handle: u64, insert: &DwgInsertEntity, style: Option<Style>, context: &Context) {
        self.depend(insert.block_header_handle);
        let style = match style {
            Some(style) => style,
            None => {
                let (style, _, frozen) = self.appearance(&insert.common, context);
                if insert.common.invisible != 0 || frozen {
                    return;
                }
                style
            }
        };
        let base = self.block(insert.block_header_handle).map_or([0.0; 3], |block| block.base_point);
        let scale = p3(&insert.scale).map(|factor| if factor == 0.0 { 1.0 } else { factor });
        let ocs = context.transform.then(&Affine::object(&insert.extrusion));
        let transform = ocs
            .then(&Affine::translate(p3(&insert.insertion)))
            .then(&Affine::rotate_z(insert.rotation))
            .then(&Affine::scale(scale))
            .then(&Affine::translate(base.map(|value| -value)));
        let insertion = ocs.point(p3(&insert.insertion));
        self.grip(context, DwgGripKind::Insertion, insertion);
        let first = self.out.items.len();
        let mut inner = Self::inherit(context, &style, transform);
        inner.dash_scale *= scale[0].abs();
        self.expand(insert.block_header_handle, inner);
        for attribute in &insert.attribute_handles {
            let mut outer = Self::inherit(context, &style, context.transform);
            outer.nested = true;
            self.entity(*attribute, &outer);
        }
        if let Some(item) = self.out.items.get_mut(first) {
            item.marks.push((DwgSnapKind::Insertion, insertion));
        }
    }

    fn viewport(&mut self, handle: u64, viewport: &DwgViewportEntity, style: &Style, context: &Context) {
        let center = p3(&viewport.center);
        let (w, h) = (viewport.width.abs() / 2.0, viewport.height.abs() / 2.0);
        if !(w > 0.0 && h > 0.0) || context.nested || viewport.status.contains(&DwgViewportStatusFlag::ViewportOff) {
            return;
        }
        let rect = [center[0] - w, center[1] - h, center[0] + w, center[1] + h];
        let corners = [[rect[0], rect[1]], [rect[2], rect[1]], [rect[2], rect[3]], [rect[0], rect[3]]];
        let border: Vec<Curve> = (0..4).map(|i| Curve::Segment(corners[i], corners[(i + 1) % 4])).collect();
        corners.iter().enumerate().for_each(|(i, point)| self.grip(context, DwgGripKind::Vertex(i), *point));
        self.grip(context, DwgGripKind::Center, [center[0], center[1]]);
        self.stroke(handle, style, border, true);
        if !(viewport.view_height > 0.0) {
            return;
        }
        let Some(model) = crate::scene::model_block(self.objects, self.lookup) else { return };
        let scale = viewport.height.abs() / viewport.view_height;
        let direction = p3(&viewport.view_direction);
        let basis = if direction == [0.0; 3] { Affine::default() } else { Affine::object(&viewport.view_direction) };
        let [x, y, z] = basis.columns;
        let to_view = Affine { columns: std::array::from_fn(|axis| [x[axis], y[axis], z[axis]]), translation: [0.0; 3] };
        let target = p3(&viewport.view_target);
        let view = p3(&viewport.view_center);
        let transform = Affine::translate([center[0], center[1], 0.0])
            .then(&Affine::scale([scale, scale, scale]))
            .then(&Affine::translate([-view[0], -view[1], 0.0]))
            .then(&Affine::rotate_z(viewport.twist_angle))
            .then(&to_view)
            .then(&Affine::translate(target.map(|value| -value)));
        let inner = Context { transform, nested: true, dash_scale: if self.settings.paper_linetype_scaling { 1.0 } else { scale }, frozen: viewport.frozen_layer_handles.clone(), ..Context::default() };
        let first = self.out.items.len();
        self.depend(model);
        for member in crate::scene::space_members(self.objects, self.lookup, model) {
            if self.out.items.len() >= MAXIMUM_ITEMS_PER_ENTITY {
                break;
            }
            self.entity(member, &inner);
        }
        let inside_view = self.out.items.split_off(first);
        self.out.items.extend(inside_view.into_iter().filter_map(|item| crate::scene::clip::item(item, rect)));
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
