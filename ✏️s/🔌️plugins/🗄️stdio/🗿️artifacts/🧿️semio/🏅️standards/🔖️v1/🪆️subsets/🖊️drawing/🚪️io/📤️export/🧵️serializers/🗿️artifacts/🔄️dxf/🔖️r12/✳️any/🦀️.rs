//! 📤️ `s.stdio.semio/v1/drawing` → `dxf` (r12). DXF is y-up. A page drawing is y-down, so each of
//! its points is written as `(x, height - y)` and `$EXTMIN`/`$EXTMAX` carry the canvas size; a world
//! drawing ([`DrawingAxis::World`]) is written as it is. A
//! closed two-arc circle under a similarity stays a `CIRCLE`; every other subpath is one
//! `POLYLINE` whose circular arcs are exact bulges, while elliptical arcs and bezier curves are
//! sampled at 32 segments per cubic (R12 has no ellipse or spline entity). `Text` becomes one `TEXT`
//! per line with height, rotation, width factor, oblique angle and mirroring from the text size and
//! the composed transform; non-ASCII characters are `\\U+XXXX`. Only non-finite input is refused with a
//! typed [`DrawingExportRefusal`]; every other adjustment to what R12 can state is reported as a [`Notice`].
//!
//! A path's style carries over as the entity colour (group 62, nearest AutoCAD colour index of the
//! stroke, else of the fill, alpha composed over white) and polyline width (groups 40/41). A filled
//! path of three or four straight corners becomes a `SOLID`; any other fill stays a coloured
//! outline. `Image` has no R12 entity and is dropped.
//!
//! R12 states no gradient, clip, cap, join or transparency: a gradient becomes its average colour, a clip is not
//! applied and dashes are cut into separate line pieces.

use semio_s_artifact_stdio_semio_drawing_svg_export::DRAWING_TEXT_LINE_HEIGHT;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioRgba;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawNode, DrawStyle, DrawingSourceTextMetadata, PathSegment, SemioDrawingSnapshot};
use semio_s_artifact_stdio_semio_drawing::schema::geometry::{aci_rgb, arc_to_cubics, circle_normal_form, compose_affine, dashed_runs, flatten, semio_transform_affine, similarity_scale, transform_point, Affine, DrawingAxis, drawing_extent};
use semio_s_artifact_stdio_semio_drawing::io::refusal::{note_loss, sanitize_drawing, DrawingExportRefusal, DrawingLossCode, Notice, Noticed};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawLineCap, DrawLineJoin};
use {semio_plugin::ArtifactSerializer,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_dxf::{
    schema::snapshot::{DxfEntity, DxfCircle, DxfPolyline, DxfSolid, DxfText, DxfVertex, DxfHeaderVar, DxfLayer, DxfTables, DxfValue},
    DxfSnapshot,
};

const FROM_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("drawing") };
const INTO_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.dxf", standard: StandardId("r12"), subset: SubsetId::ANY };

const CURVE_SAMPLES: usize = 32;
const DEFAULT_TEXT_SIZE: f64 = 16.0;

//#region 🔖️Path
/// 🧵️ Collects the polylines of one path: points are mapped through the group matrix, then flipped.
struct Polylines<'a> {
    matrix: &'a Affine,
    axis: DrawingAxis,
    height: f64,
    layer: &'a str,
    codes: &'a [(i32, DxfValue)],
    vertices: Vec<DxfVertex>,
    out: &'a mut Vec<DxfEntity>,
}

impl Polylines<'_> {
    fn map(&self, point: [f64; 2]) -> [f64; 2] {
        let [x, y] = transform_point(self.matrix, point);
        [x, self.axis.map_y(y, self.height)]
    }

    fn push(&mut self, point: [f64; 2]) {
        let [x, y] = self.map(point);
        self.vertices.push(DxfVertex { x, y, z: 0.0, bulge: 0.0, unknown_group_codes: vec![] });
    }

    fn open(&mut self, pen: [f64; 2]) {
        if self.vertices.is_empty() {
            self.push(pen);
        }
    }

    fn flush(&mut self, closed: bool) {
        let mut vertices = std::mem::take(&mut self.vertices);
        if closed && vertices.len() > 2 {
            let (first, last) = (&vertices[0], &vertices[vertices.len() - 1]);
            if (first.x - last.x).hypot(first.y - last.y) <= 1e-9 * first.x.abs().max(first.y.abs()).max(1.0) {
                vertices.pop();
            }
        }
        if vertices.len() > 1 {
            self.out.push(DxfEntity::Polyline(DxfPolyline { vertices, closed, layer: self.layer.into(), unknown_group_codes: self.codes.to_vec() }));
        }
    }

    fn cubic(&mut self, from: [f64; 2], c1: [f64; 2], c2: [f64; 2], to: [f64; 2]) {
        for step in 1..=CURVE_SAMPLES {
            let t = step as f64 / CURVE_SAMPLES as f64;
            let u = 1.0 - t;
            let (w0, w1, w2, w3) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
            self.push([w0 * from[0] + w1 * c1[0] + w2 * c2[0] + w3 * to[0], w0 * from[1] + w1 * c1[1] + w2 * c2[1] + w3 * to[1]]);
        }
    }

    /// 🌙️ A circular arc under a shape-preserving matrix is a bulge `tan(angle / 4)`, positive when it turns counter-clockwise in the file; any other arc is sampled.
    fn arc(&mut self, from: [f64; 2], rx: f64, ry: f64, x_rotation: f64, large_arc: bool, sweep: bool, to: [f64; 2]) {
        let chord = (to[0] - from[0]).hypot(to[1] - from[1]);
        if chord == 0.0 {
            return;
        }
        let [a, b, c, d, _, _] = *self.matrix;
        let scale = a.hypot(b);
        let conformal = (scale - c.hypot(d)).abs() <= 1e-9 * scale && (a * c + b * d).abs() <= 1e-9 * scale * scale;
        let (radius, other) = (rx.abs(), ry.abs());
        if radius > 0.0 && conformal && (radius - other).abs() <= 1e-9 * radius {
            let angle = 2.0 * (chord / (2.0 * radius)).min(1.0).asin();
            let angle = if large_arc { std::f64::consts::TAU - angle } else { angle };
            let direction = self.axis.sign() * if sweep == (a * d - b * c > 0.0) { 1.0 } else { -1.0 };
            if let Some(vertex) = self.vertices.last_mut() {
                vertex.bulge = direction * (angle / 4.0).tan();
            }
            self.push(to);
            return;
        }
        let mut start = from;
        for [c1, c2, end] in arc_to_cubics(from, rx, ry, x_rotation, large_arc, sweep, to) {
            if rx == 0.0 || ry == 0.0 {
                self.push(end);
            } else {
                self.cubic(start, c1, c2, end);
            }
            start = end;
        }
    }

    fn path(&mut self, segments: &[PathSegment]) {
        let point = |p: SemioPoint2| [p.x, p.y];
        let (mut pen, mut start) = ([0.0, 0.0], [0.0, 0.0]);
        for segment in segments {
            match *segment {
                PathSegment::MoveTo { to } => {
                    self.flush(false);
                    pen = point(to);
                    start = pen;
                    self.push(pen);
                }
                PathSegment::LineTo { to } => {
                    self.open(pen);
                    pen = point(to);
                    self.push(pen);
                }
                PathSegment::CubicTo { c1, c2, to } => {
                    self.open(pen);
                    self.cubic(pen, point(c1), point(c2), point(to));
                    pen = point(to);
                }
                PathSegment::QuadTo { c, to } => {
                    self.open(pen);
                    let (c, to) = (point(c), point(to));
                    let raise = |from: [f64; 2]| [from[0] + 2.0 / 3.0 * (c[0] - from[0]), from[1] + 2.0 / 3.0 * (c[1] - from[1])];
                    self.cubic(pen, raise(pen), raise(to), to);
                    pen = to;
                }
                PathSegment::ArcTo { rx, ry, x_rotation, large_arc, sweep, to } => {
                    self.open(pen);
                    self.arc(pen, rx, ry, x_rotation, large_arc, sweep, point(to));
                    pen = point(to);
                }
                PathSegment::Close => {
                    self.flush(true);
                    pen = start;
                }
            }
        }
        self.flush(false);
    }
}

fn same_turn(segments: &[PathSegment]) -> bool {
    matches!(segments, [_, PathSegment::ArcTo { sweep: first, .. }, PathSegment::ArcTo { sweep: second, .. }, _] if first == second)
}
//#endregion 🔖️Path

//#region 🔖️Text
/// 📏️ The em size a DXF text height is derived from: unitless or `px` lengths, `pt` at 4/3, 16 when unstated.
fn text_size(metadata: Option<&DrawingSourceTextMetadata>) -> Option<f64> {
    let Some(size) = metadata.and_then(|metadata| metadata.size.as_ref()) else { return Some(DEFAULT_TEXT_SIZE) };
    let value = match size.as_unitless() {
        Some(value) => Some(value),
        None => {
            let source = size.as_expression()?.trim();
            let (number, factor) = if let Some(number) = source.strip_suffix("px") { (number, 1.0) } else if let Some(number) = source.strip_suffix("pt") { (number, 4.0 / 3.0) } else { (source, 1.0) };
            number.trim().parse::<f64>().ok().map(|value| value * factor)
        }
    };
    value.filter(|value| value.is_finite() && *value > 0.0)
}

/// 🔤️ One line as an R12 string: `%%` sequences and `\U+` escapes of the source stay literal, non-ASCII becomes `\U+XXXX`
/// and a character R12 cannot carry becomes `?`.
fn text_value(line: &str, losses: &mut Vec<Notice>) -> String {
    let doubled = line.contains("%%");
    let mut out = String::with_capacity(line.len());
    for (index, character) in line.char_indices() {
        match character {
            '%' if doubled => out.push_str("%%%"),
            '\\' if line[index + 1..].starts_with("U+") => out.push_str("\\U+005C"),
            ' '..='~' => out.push(character),
            _ if character.is_control() || u32::from(character) > 0xffff => {
                note_loss(losses, DrawingLossCode::CharacterReplaced, line);
                out.push('?');
            }
            _ => out.push_str(&format!("\\U+{:04X}", u32::from(character))),
        }
    }
    out
}

fn text_entities(value: &str, at: SemioPoint2, metadata: Option<&DrawingSourceTextMetadata>, matrix: &Affine, axis: DrawingAxis, height: f64, layer: &str, out: &mut Vec<DxfEntity>, losses: &mut Vec<Notice>) {
    let size = text_size(metadata).unwrap_or_else(|| {
        note_loss(losses, DrawingLossCode::TextSizeDefaulted, value);
        DEFAULT_TEXT_SIZE
    });
    let matrix = metadata.and_then(|metadata| metadata.transform).map_or(*matrix, |m| compose_affine(matrix, &[m.a, m.b, m.c, m.d, m.e, m.f]));
    let [a, b, c, d, _, _] = matrix;
    let (advance, determinant) = (a.hypot(b), a * d - b * c);
    if !(advance > 0.0 && determinant.abs() > 1e-12 * advance * advance) {
        note_loss(losses, DrawingLossCode::TextSkipped, value);
        return;
    }
    let glyph_height = size * determinant.abs() / advance;
    let width_factor = advance * advance / determinant.abs();
    let rotation = (axis.sign() * b).atan2(a).to_degrees().rem_euclid(360.0);
    let oblique = (axis.sign() * (a * c + b * d) / determinant.abs()).atan().to_degrees();
    let mut codes = Vec::new();
    if rotation.abs() > 1e-9 && (rotation - 360.0).abs() > 1e-9 {
        codes.push((50, DxfValue::Double { value: rotation }));
    }
    if (width_factor - 1.0).abs() > 1e-9 {
        codes.push((41, DxfValue::Double { value: width_factor }));
    }
    if oblique.abs() > 1e-9 {
        codes.push((51, DxfValue::Double { value: oblique }));
    }
    if determinant < 0.0 {
        codes.push((71, DxfValue::Int { value: 4 }));
    }
    for (index, line) in value.replace("\r\n", "\n").split(['\r', '\n']).enumerate() {
        if line.is_empty() {
            continue;
        }
        let [x, y] = transform_point(&matrix, [at.x, at.y - axis.sign() * index as f64 * size * DRAWING_TEXT_LINE_HEIGHT]);
        let value = text_value(line, losses);
        out.push(DxfEntity::Text(DxfText { position: [x, axis.map_y(y, height), 0.0], height: glyph_height, value, layer: layer.into(), unknown_group_codes: codes.clone() }));
    }
}
//#endregion 🔖️Text

//#region 🔖️Style
/// 🎯️ The AutoCAD colour index nearest to `color` composed over white.
pub fn nearest_aci(color: SemioRgba) -> u8 {
    let alpha = f64::from(color.a);
    let target = [color.r, color.g, color.b].map(|channel| (f64::from(channel) * alpha + 1.0 - alpha) * 255.0);
    let distance = |index: u8| aci_rgb(index).iter().zip(target).map(|(a, b)| (a - b) * (a - b)).sum::<f64>();
    (1..=255).min_by(|a, b| distance(*a).total_cmp(&distance(*b))).unwrap_or(7)
}

/// 🔺️ The corners, in file coordinates and `SOLID` order, of one closed path of three or four straight edges.
pub(crate) fn corners(segments: &[PathSegment], matrix: &Affine, axis: DrawingAxis, height: f64) -> Option<[[f64; 3]; 4]> {
    let [PathSegment::MoveTo { to: first }, edges @ .., PathSegment::Close] = segments else { return None };
    let mut points = vec![*first];
    for edge in edges {
        let PathSegment::LineTo { to } = edge else { return None };
        points.push(*to);
    }
    let at = |index: usize| {
        let [x, y] = transform_point(matrix, [points[index].x, points[index].y]);
        [x, axis.map_y(y, height), 0.0]
    };
    match points.len() {
        3 => Some([at(0), at(1), at(2), at(2)]),
        4 => Some([at(0), at(1), at(3), at(2)]),
        _ => None,
    }
}

/// 🌈️ The colour a format without gradients and transparency states for a style: the mean of the gradient stops for a
/// gradient, else the fill, with the style's opacity multiplied into both paints.
pub(crate) fn stated_paints(style: Option<&DrawStyle>, losses: &mut Vec<Notice>) -> (Option<SemioRgba>, Option<SemioRgba>) {
    let Some(style) = style else { return (None, None) };
    let opacity = style.opacity.unwrap_or(1.0);
    let gradient = style.paint.as_ref().and_then(|paint| paint.gradient.as_ref()).filter(|gradient| !gradient.stops.is_empty());
    let fill = match gradient {
        Some(gradient) => {
            note_loss(losses, DrawingLossCode::GradientFlattened, &style.name);
            let mean = |channel: fn(&SemioRgba) -> f32| gradient.stops.iter().map(|stop| channel(&stop.color)).sum::<f32>() / gradient.stops.len() as f32;
            Some(SemioRgba { r: mean(|c| c.r), g: mean(|c| c.g), b: mean(|c| c.b), a: mean(|c| c.a) })
        }
        None => style.fill,
    };
    let mut visible = |color: Option<SemioRgba>| color.map(|color| SemioRgba { a: color.a * opacity, ..color }).filter(|color| color.a > 0.0).inspect(|color| {
        if color.a < 1.0 {
            note_loss(losses, DrawingLossCode::OpacityComposed, &style.name);
        }
    });
    (visible(fill), visible(style.stroke))
}

/// 🩹️ Reports the clip, caps and joins of a style that a CAD format does not state.
pub(crate) fn note_unstated_paint(style: Option<&DrawStyle>, stroked: bool, losses: &mut Vec<Notice>) {
    let Some((name, paint)) = style.and_then(|style| Some((&style.name, style.paint.as_ref()?))) else { return };
    if !paint.clip.is_empty() {
        note_loss(losses, DrawingLossCode::ClipIgnored, name);
    }
    if stroked && (paint.cap.is_some_and(|cap| cap != DrawLineCap::Butt) || paint.join.is_some_and(|join| join != DrawLineJoin::Miter)) {
        note_loss(losses, DrawingLossCode::CapJoinDropped, name);
    }
}

/// 🖌️ One path under its style: a `SOLID` for a fillable polygon, then the coloured line with its width.
fn path_entities(segments: &[PathSegment], style: Option<&DrawStyle>, matrix: &Affine, axis: DrawingAxis, height: f64, layer: &str, out: &mut Vec<DxfEntity>, losses: &mut Vec<Notice>) {
    let (fill, stroke) = stated_paints(style, losses);
    note_unstated_paint(style, stroke.is_some(), losses);
    let colour = |color: SemioRgba| (62, DxfValue::Int { value: i64::from(nearest_aci(color)) });
    if let Some(fill) = fill {
        match corners(segments, matrix, axis, height) {
            Some(points) => {
                out.push(DxfEntity::Solid(DxfSolid { points, layer: layer.into(), unknown_group_codes: vec![colour(fill)] }));
                if stroke.is_none() {
                    return;
                }
            }
            None => note_loss(losses, DrawingLossCode::FillOutlined, style.map_or("", |style| &style.name)),
        }
    }
    let mut codes: Vec<_> = stroke.or(fill).map(colour).into_iter().collect();
    let scale = similarity_scale(matrix).unwrap_or_else(|| (matrix[0] * matrix[3] - matrix[1] * matrix[2]).abs().sqrt());
    if let Some(width) = stroke.and(style.and_then(|style| style.stroke_width)) {
        if similarity_scale(matrix).is_none() {
            note_loss(losses, DrawingLossCode::StrokeUnevenScale, style.map_or("", |style| &style.name));
        }
        let value = width * scale;
        codes.extend([(40, DxfValue::Double { value }), (41, DxfValue::Double { value })]);
    }
    let dash = stroke.and(style.and_then(|style| style.paint.as_ref())).map_or(&[][..], |paint| &paint.dash);
    if !dash.is_empty() {
        note_loss(losses, DrawingLossCode::DashSegmented, style.map_or("", |style| &style.name));
        for subpath in flatten(segments, scale.max(1e-9)).into_iter().filter(|subpath| subpath.points.len() > 1) {
            for run in dashed_runs(&subpath.points, subpath.closed, dash) {
                let mut line = Polylines { matrix, axis, height, layer, codes: &codes, vertices: Vec::new(), out };
                run.into_iter().for_each(|point| line.push(point));
                line.flush(false);
            }
        }
        return;
    }
    match (similarity_scale(matrix), circle_normal_form(segments)) {
        (Some(scale), Some((center, radius))) if same_turn(segments) => {
            let [x, y] = transform_point(matrix, center);
            codes.truncate(usize::from(stroke.or(fill).is_some()));
            out.push(DxfEntity::Circle(DxfCircle { center: [x, axis.map_y(y, height), 0.0], radius: radius * scale, layer: layer.into(), unknown_group_codes: codes }));
        }
        _ => Polylines { matrix, axis, height, layer, codes: &codes, vertices: Vec::new(), out }.path(segments),
    }
}
//#endregion 🔖️Style

//#region 🔖️EntityBuild
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn collect_entities(node: &DrawNode, matrix: &Affine, axis: DrawingAxis, height: f64, layer: &str, styles: &[DrawStyle], out: &mut Vec<DxfEntity>, losses: &mut Vec<Notice>) {
    match node {
        DrawNode::Group { transform, children } => {
            let inner = compose_affine(matrix, &semio_transform_affine(transform));
            for c in children {
                collect_entities(c, &inner, axis, height, layer, styles, out, losses);
            }
        }
        DrawNode::Path { segments, style } => path_entities(segments, style.as_ref().and_then(|name| styles.iter().find(|style| &style.name == name)), matrix, axis, height, layer, out, losses),
        DrawNode::Text { value, at, metadata, .. } => text_entities(value, *at, metadata.as_ref(), matrix, axis, height, layer, out, losses),
        DrawNode::Image { mime, .. } => note_loss(losses, DrawingLossCode::ImageDropped, mime),
    }
}
//#endregion 🔖️EntityBuild

//#region 🔖️Serializer
pub struct SemioDrawingToDxf;

impl ArtifactSerializer for SemioDrawingToDxf {
    type From = SemioDrawingSnapshot;
    type Into = DxfSnapshot;
    const FROM: Dialect = FROM_DIALECT;
    const INTO: Dialect = INTO_DIALECT;

    async fn serialize(from: &Self::From) -> Result<Self::Into, store::PackError> {
        dxf_from_drawing(from, DrawingAxis::Page).map_err(|refusal| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, refusal.to_string())))
    }
}

/// 📄️ The DXF document of `from`, whose `y` points the way `axis` states.
pub fn dxf_from_drawing(from: &SemioDrawingSnapshot, axis: DrawingAxis) -> Result<DxfSnapshot, DrawingExportRefusal> {
    Ok(dxf_from_drawing_reporting(from, axis)?.value)
}

/// 🩹️ [`dxf_from_drawing`] with what had to be adjusted.
pub fn dxf_from_drawing_reporting(drawing: &SemioDrawingSnapshot, axis: DrawingAxis) -> Result<Noticed<DxfSnapshot>, DrawingExportRefusal> {
    let mut losses = Vec::new();
    let from = &sanitize_drawing(drawing, &mut losses)?;
    let [left, _, right, bottom] = drawing_extent(from);
    let side = |page: f64, content: f64| if page > 0.0 { page } else { content.max(0.0) };
    let (width, height) = (side(from.canvas.width, right), side(from.canvas.height, bottom));
    let mut entities = Vec::new();
    let mut layer_defs = Vec::new();
    for layer in &from.layers {
        layer_defs.push(DxfLayer { name: layer.id.clone(), color: 7, linetype: "CONTINUOUS".into(), flags: if layer.visible { 0 } else { 1 }, unknown_group_codes: vec![] });
        collect_entities(&layer.root, &[1.0, 0.0, 0.0, 1.0, 0.0, 0.0], axis, height, &layer.id, &from.styles, &mut entities, &mut losses);
    }
        let extent = |name: &str, x: f64, y: f64| DxfHeaderVar { name: name.into(), group_code: 10, value: DxfValue::Point { value: [x, y, 0.0] }, extra_group_codes: vec![] };
    let mut header_vars = vec![DxfHeaderVar { name: "$ACADVER".into(), group_code: 1, value: DxfValue::Str { value: "AC1009".into() }, extra_group_codes: vec![] }];
    if axis == DrawingAxis::Page {
        header_vars.extend([extent("$EXTMIN", left.min(0.0), (height - bottom).min(0.0)), extent("$EXTMAX", width, height)]);
    }
    Ok(Noticed { value: DxfSnapshot {
        schema: semio_s_artifact_stdio_dxf::STDIO_DXF_DOCUMENT_SCHEMA.into(),
        header_vars,
        tables: DxfTables { layers: layer_defs, ..DxfTables::default() },
        other_tables: vec![],
        blocks: vec![],
        entities,
    }, notices: losses })
}
//#endregion 🔖️Serializer

//#region 🔖️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🔖️Tests
