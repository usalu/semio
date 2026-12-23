//! 📤️ `s.stdio.semio/v1/drawing` → `png` (1.2) — this repository's own anti-aliased vector
//! rasterizer, so every domain artifact that projects into a drawing gets a real raster export.
//!
//! Painting model (the same one the sibling svg leaf writes, so an svg renderer is a usable oracle):
//! visible layers in order, each node painted source-over into a premultiplied canvas; a `Path`
//! fills with the non-zero rule (every subpath implicitly closed) and then strokes with the style's
//! caps, joins, miter limit and dashes (SVG's defaults butt, miter, 4, solid); a gradient replaces the
//! solid fill, a clip limits both paints; a node without a style fills black and does not
//! stroke, exactly SVG's defaults; `opacity` multiplies both paints. Coverage is exact signed-area
//! accumulation per pixel, clamped to one, so edges are anti-aliased without supersampling.
//!
//! `Text` is painted as the glyph outlines of the engine's font runs (see [`text`]) under its family, size,
//! transform and line breaks, filled and stroked like a `Path`.
//!
//! 🔖 Documented lossiness (`IoFidelity::Lossy`): `Image` nodes are painted only for `image/png` payloads,
//! nearest sampled, and every other payload is left out and reported; the raster is `canvas` units at one pixel each, uniformly shrunk so neither edge
//! exceeds [`DRAWING_RASTER_MAX_EDGE`].
//!
//! @see https://www.w3.org/TR/SVG11/painting.html
//! @see https://www.w3.org/TR/SVG11/implnote.html#ArcImplementationNotes

extern crate semio_os_kernel as store;

use semio_s_artifact_stdio_semio_base::schema::geometry::SemioRgba;
#[cfg(test)] use semio_s_artifact_stdio_semio_base::schema::geometry::{SemioPoint2, SemioTransform};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::{DrawFillRule, DrawGradient, DrawGradientKind, DrawLineCap, DrawLineJoin, DrawNode, DrawStyle, SemioDrawingSnapshot};
use semio_s_artifact_stdio_semio_drawing::io::refusal::{note_loss, DrawingLossCode, Notice, Noticed};
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::PathSegment;
use semio_s_artifact_stdio_semio_drawing::schema::geometry::{Affine, compose_affine, dashed_runs, distance, flatten, semio_transform_affine, transform_point};
use {semio_plugin::ArtifactSerializer,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_png::{schema::snapshot::{PngImage, PngColorType}, PngSnapshot};

#[path = "🔤️text/🦀️.rs"]
pub mod text;
use text::{drawing_text_outline, drawing_text_typography, paintable_drawing, DrawingPaintRefusal, DrawingTextFace};

const FROM_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("drawing") };
const INTO_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.png", standard: StandardId("1.2"), subset: SubsetId::ANY };

/// 📏️ Largest raster edge in pixels; larger canvases are scaled down uniformly.
pub const DRAWING_RASTER_MAX_EDGE: f64 = 4096.0;
/// 📐️ SVG's default miter limit, used where a style states none.
pub const SVG_DEFAULT_MITER_LIMIT: f64 = 4.0;

//#region 🔖️Raster
/// 🖼️ One straight (non-premultiplied) RGBA8 raster, row-major, top row first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SemioRaster {
    pub width: u32,
    pub height: u32,
    pub rgba8: Vec<u8>,
}

struct Canvas {
    width: usize,
    height: usize,
    premultiplied: Vec<[f32; 4]>,
    accumulation: Vec<f32>,
    dirty: Option<[usize; 4]>,
}

impl Canvas {
    fn new(width: usize, height: usize, background: Option<&SemioRgba>) -> Self {
        let fill = background.map_or([0.0; 4], |c| [c.r * c.a, c.g * c.a, c.b * c.a, c.a]);
        Self { width, height, premultiplied: vec![fill; width * height], accumulation: vec![0.0; (width + 2) * height], dirty: None }
    }

    fn edge(&mut self, from: [f64; 2], to: [f64; 2]) {
        let stride = self.width + 2;
        let right = self.width as f32;
        let (p0, p1) = ([from[0] as f32, from[1] as f32], [to[0] as f32, to[1] as f32]);
        if (p0[1] - p1[1]).abs() <= f32::EPSILON || !(p0[0].is_finite() && p0[1].is_finite() && p1[0].is_finite() && p1[1].is_finite()) {
            return;
        }
        let (direction, top, bottom) = if p0[1] < p1[1] { (1.0f32, p0, p1) } else { (-1.0f32, p1, p0) };
        let dxdy = (bottom[0] - top[0]) / (bottom[1] - top[1]);
        let first_row = top[1].max(0.0).floor() as usize;
        let last_row = (bottom[1].ceil().max(0.0) as usize).min(self.height);
        for row in first_row..last_row {
            let row_top = (row as f32).max(top[1]);
            let row_bottom = ((row + 1) as f32).min(bottom[1]);
            let dy = row_bottom - row_top;
            if dy <= 0.0 {
                continue;
            }
            let x_at_top = (top[0] + (row_top - top[1]) * dxdy).clamp(0.0, right);
            let x_at_bottom = (top[0] + (row_bottom - top[1]) * dxdy).clamp(0.0, right);
            let d = dy * direction;
            let (x0, x1) = if x_at_top < x_at_bottom { (x_at_top, x_at_bottom) } else { (x_at_bottom, x_at_top) };
            let line = row * stride;
            let touched = [row, row, x0.floor() as usize, x1.ceil() as usize + 1];
            self.dirty = Some(self.dirty.map_or(touched, |[r0, r1, c0, c1]| [r0.min(row), r1.max(row), c0.min(touched[2]), c1.max(touched[3])]));
            let x0_floor = x0.floor();
            let x0i = x0_floor as usize;
            let x1_ceil = x1.ceil();
            let x1i = x1_ceil as usize;
            if x1i <= x0i + 1 {
                let middle = 0.5 * (x0 + x1) - x0_floor;
                self.accumulation[line + x0i] += d - d * middle;
                self.accumulation[line + x0i + 1] += d * middle;
            } else {
                let inverse_width = (x1 - x0).recip();
                let x0_fraction = x0 - x0_floor;
                let a0 = 0.5 * inverse_width * (1.0 - x0_fraction) * (1.0 - x0_fraction);
                let x1_fraction = x1 - x1_ceil + 1.0;
                let am = 0.5 * inverse_width * x1_fraction * x1_fraction;
                self.accumulation[line + x0i] += d * a0;
                if x1i == x0i + 2 {
                    self.accumulation[line + x0i + 1] += d * (1.0 - a0 - am);
                } else {
                    let a1 = inverse_width * (1.5 - x0_fraction);
                    self.accumulation[line + x0i + 1] += d * (a1 - a0);
                    for column in x0i + 2..x1i - 1 {
                        self.accumulation[line + column] += d * inverse_width;
                    }
                    let a2 = a1 + (x1i - x0i - 3) as f32 * inverse_width;
                    self.accumulation[line + x1i - 1] += d * (1.0 - a2 - am);
                }
                self.accumulation[line + x1i] += d * am;
            }
        }
    }

    fn polygon(&mut self, points: &[[f64; 2]]) {
        for index in 0..points.len() {
            self.edge(points[index], points[(index + 1) % points.len()]);
        }
    }

    /// 🧮️ Visits the winding coverage of every touched pixel and clears the accumulation.
    fn resolve(&mut self, rule: DrawFillRule, mut visit: impl FnMut(usize, usize, f32)) {
        let stride = self.width + 2;
        let Some([first_row, last_row, first_column, last_column]) = self.dirty.take() else { return };
        for row in first_row..=last_row {
            let mut winding = 0.0f32;
            for column in first_column..=last_column.min(stride - 1) {
                winding += self.accumulation[row * stride + column];
                self.accumulation[row * stride + column] = 0.0;
                if column < self.width {
                    let covered = match rule {
                        DrawFillRule::Nonzero => winding.abs().min(1.0),
                        DrawFillRule::Evenodd => 1.0 - (winding.abs() % 2.0 - 1.0).abs(),
                    };
                    visit(column, row, covered);
                }
            }
        }
    }

    /// 🎭️ The accumulated outline as one coverage value per pixel.
    fn coverage(&mut self) -> Vec<f32> {
        let mut mask = vec![0.0; self.width * self.height];
        let width = self.width;
        self.resolve(DrawFillRule::Nonzero, |column, row, coverage| mask[row * width + column] = coverage);
        mask
    }

    fn composite(&mut self, shade: &Shade, mask: Option<&[f32]>, rule: DrawFillRule) {
        let width = self.width;
        let mut pixels = std::mem::take(&mut self.premultiplied);
        self.resolve(rule, |column, row, coverage| {
            let index = row * width + column;
            let coverage = coverage * mask.map_or(1.0, |mask| mask[index]);
            if coverage <= 0.0 {
                return;
            }
            let color = shade.at(column, row);
            let alpha = coverage * color[3];
            let pixel = &mut pixels[index];
            for channel in 0..3 {
                pixel[channel] = color[channel] * alpha + pixel[channel] * (1.0 - alpha);
            }
            pixel[3] = alpha + pixel[3] * (1.0 - alpha);
        });
        self.premultiplied = pixels;
    }

    fn blit(&mut self, inverse: &Affine, source: &SemioRaster, size: [f64; 2], alpha: f32) {
        for row in 0..self.height {
            for column in 0..self.width {
                let local = transform_point(inverse, [column as f64 + 0.5, row as f64 + 0.5]);
                if local[0] < 0.0 || local[1] < 0.0 || local[0] >= size[0] || local[1] >= size[1] {
                    continue;
                }
                let sx = ((local[0] / size[0]) * source.width as f64) as usize;
                let sy = ((local[1] / size[1]) * source.height as f64) as usize;
                let at = (sy.min(source.height as usize - 1) * source.width as usize + sx.min(source.width as usize - 1)) * 4;
                let Some(texel) = source.rgba8.get(at..at + 4) else { continue };
                let a = texel[3] as f32 / 255.0 * alpha;
                let pixel = &mut self.premultiplied[row * self.width + column];
                for channel in 0..3 {
                    pixel[channel] = texel[channel] as f32 / 255.0 * a + pixel[channel] * (1.0 - a);
                }
                pixel[3] = a + pixel[3] * (1.0 - a);
            }
        }
    }

    fn into_raster(self) -> SemioRaster {
        let mut rgba8 = Vec::with_capacity(self.width * self.height * 4);
        for pixel in &self.premultiplied {
            let alpha = pixel[3].clamp(0.0, 1.0);
            let unpremultiply = |value: f32| if alpha > 0.0 { ((value / alpha).clamp(0.0, 1.0) * 255.0).round() as u8 } else { 0 };
            rgba8.extend_from_slice(&[unpremultiply(pixel[0]), unpremultiply(pixel[1]), unpremultiply(pixel[2]), (alpha * 255.0).round() as u8]);
        }
        SemioRaster { width: self.width as u32, height: self.height as u32, rgba8 }
    }
}
//#endregion 🔖️Raster



//#region 🔖️Stroke
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn positively_wound(mut polygon: Vec<[f64; 2]>) -> Vec<[f64; 2]> {
    let area: f64 = (0..polygon.len()).map(|i| {
        let (a, b) = (polygon[i], polygon[(i + 1) % polygon.len()]);
        a[0] * b[1] - b[0] * a[1]
    }).sum();
    if area < 0.0 {
        polygon.reverse();
    }
    polygon
}

/// ✒️ The resolved pen of one stroke, in the coordinates of the stroked path.
struct Pen {
    half_width: f64,
    cap: DrawLineCap,
    join: DrawLineJoin,
    miter_limit: f64,
    pixel_scale: f64,
}

impl Pen {
    fn disc(&self, centre: [f64; 2]) -> Vec<[f64; 2]> {
        let steps = ((self.half_width * self.pixel_scale * std::f64::consts::TAU / 2.0).ceil() as usize).clamp(12, 256);
        (0..steps).map(|step| {
            let (sin, cos) = (step as f64 / steps as f64 * std::f64::consts::TAU).sin_cos();
            [centre[0] + self.half_width * cos, centre[1] + self.half_width * sin]
        }).collect()
    }

    fn quad(&self, a: [f64; 2], b: [f64; 2], d: [f64; 2]) -> Vec<[f64; 2]> {
        let n = [-d[1] * self.half_width, d[0] * self.half_width];
        positively_wound(vec![[a[0] + n[0], a[1] + n[1]], [b[0] + n[0], b[1] + n[1]], [b[0] - n[0], b[1] - n[1]], [a[0] - n[0], a[1] - n[1]]])
    }
}

/// 🖊️ The stroke outline of one run of points as positively wound polygons (segment quads, joins and caps).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn stroke_polygons(run: &[[f64; 2]], closed: bool, pen: &Pen) -> Vec<Vec<[f64; 2]>> {
    let mut points: Vec<[f64; 2]> = Vec::with_capacity(run.len());
    for p in run {
        if points.last().is_none_or(|last| distance(*last, *p) > 1e-9) {
            points.push(*p);
        }
    }
    if closed && points.len() > 2 && distance(points[0], *points.last().expect("non-empty")) <= 1e-9 {
        points.pop();
    }
    if points.len() < 2 {
        return match (run.len() > 1, pen.cap, points.first()) {
            (true, DrawLineCap::Round, Some(point)) => vec![pen.disc(*point)],
            (true, DrawLineCap::Square, Some(point)) => vec![pen.quad([point[0] - pen.half_width, point[1]], [point[0] + pen.half_width, point[1]], [1.0, 0.0])],
            _ => Vec::new(),
        };
    }
    let segment_count = if closed { points.len() } else { points.len() - 1 };
    let direction = |i: usize| {
        let (a, b) = (points[i % points.len()], points[(i + 1) % points.len()]);
        let length = distance(a, b);
        [(b[0] - a[0]) / length, (b[1] - a[1]) / length]
    };
    let mut polygons = Vec::new();
    for i in 0..segment_count {
        polygons.push(pen.quad(points[i], points[(i + 1) % points.len()], direction(i)));
    }
    if !closed {
        let (first, last) = (points[0], points[points.len() - 1]);
        match pen.cap {
            DrawLineCap::Butt => {}
            DrawLineCap::Round => polygons.extend([pen.disc(first), pen.disc(last)]),
            DrawLineCap::Square => {
                let (start, end) = (direction(0), direction(segment_count - 1));
                let reach = pen.half_width;
                polygons.push(pen.quad([first[0] - start[0] * reach, first[1] - start[1] * reach], first, start));
                polygons.push(pen.quad(last, [last[0] + end[0] * reach, last[1] + end[1] * reach], end));
            }
        }
    }
    let joints: Vec<usize> = if closed { (0..points.len()).collect() } else { (1..points.len() - 1).collect() };
    for joint in joints {
        let incoming = direction((joint + points.len() - 1) % points.len());
        let outgoing = direction(joint);
        let turn = incoming[0] * outgoing[1] - incoming[1] * outgoing[0];
        if turn.abs() < 1e-12 {
            continue;
        }
        let v = points[joint];
        if pen.join == DrawLineJoin::Round {
            polygons.push(pen.disc(v));
            continue;
        }
        let side = if turn > 0.0 { -1.0 } else { 1.0 };
        let half_width = pen.half_width;
        let n_in = [-incoming[1] * half_width * side, incoming[0] * half_width * side];
        let n_out = [-outgoing[1] * half_width * side, outgoing[0] * half_width * side];
        let a = [v[0] + n_in[0], v[1] + n_in[1]];
        let b = [v[0] + n_out[0], v[1] + n_out[1]];
        let cos_phi = ((n_in[0] * n_out[0] + n_in[1] * n_out[1]) / (half_width * half_width)).clamp(-1.0, 1.0);
        let cos_half = ((1.0 + cos_phi) / 2.0).sqrt();
        let polygon = if pen.join == DrawLineJoin::Miter && cos_half >= 1.0 / pen.miter_limit {
            let bisector = [n_in[0] + n_out[0], n_in[1] + n_out[1]];
            let length = (bisector[0].powi(2) + bisector[1].powi(2)).sqrt();
            let reach = half_width / cos_half;
            vec![v, a, [v[0] + bisector[0] / length * reach, v[1] + bisector[1] / length * reach], b]
        } else {
            vec![v, a, b]
        };
        polygons.push(positively_wound(polygon));
    }
    polygons
}
//#endregion 🔖️Stroke

//#region 🔖️Paint
/// 🎨️ What colour a covered pixel takes.
enum Shade<'a> {
    Solid([f32; 4]),
    Gradient { gradient: &'a DrawGradient, inverse: Affine, opacity: f32 },
}

impl Shade<'_> {
    fn at(&self, column: usize, row: usize) -> [f32; 4] {
        match self {
            Self::Solid(color) => *color,
            Self::Gradient { gradient, inverse, opacity } => {
                let [x, y] = transform_point(inverse, [column as f64 + 0.5, row as f64 + 0.5]);
                let [dx, dy] = [x - gradient.start.x, y - gradient.start.y];
                let [vx, vy] = [gradient.end.x - gradient.start.x, gradient.end.y - gradient.start.y];
                let t = match gradient.kind {
                    DrawGradientKind::Linear if vx * vx + vy * vy > 0.0 => (dx * vx + dy * vy) / (vx * vx + vy * vy),
                    DrawGradientKind::Radial if gradient.radius > 0.0 => dx.hypot(dy) / gradient.radius,
                    _ => 1.0,
                };
                let color = gradient_color(gradient, t);
                premultiplied_paint(&color, *opacity)
            }
        }
    }
}

/// 🌈️ The colour of a gradient at `t`, padded with its end stops.
fn gradient_color(gradient: &DrawGradient, t: f64) -> SemioRgba {
    let Some(first) = gradient.stops.first() else { return SemioRgba { r: 0.0, g: 0.0, b: 0.0, a: 0.0 } };
    let mut previous = first;
    for stop in &gradient.stops {
        if t < stop.offset {
            let span = stop.offset - previous.offset;
            let k = if span > 0.0 { ((t - previous.offset) / span).clamp(0.0, 1.0) as f32 } else { 1.0 };
            let (a, b) = (previous.color, stop.color);
            return SemioRgba { r: a.r + (b.r - a.r) * k, g: a.g + (b.g - a.g) * k, b: a.b + (b.b - a.b) * k, a: a.a + (b.a - a.a) * k };
        }
        previous = stop;
    }
    previous.color
}

/// 🔁️ The inverse of an affine map, `None` for one that collapses the plane.
fn inverted(m: &Affine) -> Option<Affine> {
    let determinant = m[0] * m[3] - m[1] * m[2];
    (determinant.abs() >= 1e-12).then(|| [m[3] / determinant, -m[1] / determinant, -m[2] / determinant, m[0] / determinant, (m[2] * m[5] - m[3] * m[4]) / determinant, (m[1] * m[4] - m[0] * m[5]) / determinant])
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn premultiplied_paint(color: &SemioRgba, opacity: f32) -> [f32; 4] {
    [color.r.clamp(0.0, 1.0), color.g.clamp(0.0, 1.0), color.b.clamp(0.0, 1.0), (color.a * opacity).clamp(0.0, 1.0)]
}

fn outline(canvas: &mut Canvas, points: &[[f64; 2]], matrix: &Affine) {
    let transformed: Vec<[f64; 2]> = points.iter().map(|p| transform_point(matrix, *p)).collect();
    canvas.polygon(&transformed);
}

fn paint_path(canvas: &mut Canvas, segments: &[PathSegment], style: Option<&str>, styles: &[DrawStyle], matrix: &Affine) {
    let style = style.and_then(|name| styles.iter().find(|s| s.name == name));
    let black = SemioRgba { r: 0.0, g: 0.0, b: 0.0, a: 1.0 };
    let (fill, stroke, width, opacity) = match style {
        Some(s) => (s.fill, s.stroke, s.stroke_width.unwrap_or(1.0), s.opacity.unwrap_or(1.0)),
        None => (Some(black), None, 1.0, 1.0),
    };
    let paint = style.and_then(|style| style.paint.as_ref());
    let pixel_scale = (matrix[0] * matrix[3] - matrix[1] * matrix[2]).abs().sqrt().max(1e-9);
    let subpaths = flatten(segments, pixel_scale);
    let mask = paint.filter(|paint| !paint.clip.is_empty()).map(|paint| {
        for subpath in flatten(&paint.clip, pixel_scale) {
            outline(canvas, &subpath.points, matrix);
        }
        canvas.coverage()
    });
    let gradient = paint.and_then(|paint| paint.gradient.as_ref()).and_then(|gradient| {
        let placed = gradient.transform.map_or(*matrix, |m| compose_affine(matrix, &m.as_array()));
        inverted(&placed).map(|inverse| Shade::Gradient { gradient, inverse, opacity })
    });
    if let Some(shade) = gradient.or_else(|| fill.map(|fill| Shade::Solid(premultiplied_paint(&fill, opacity)))) {
        for subpath in &subpaths {
            outline(canvas, &subpath.points, matrix);
        }
        canvas.composite(&shade, mask.as_deref(), paint.and_then(|paint| paint.fill_rule).unwrap_or_default());
    }
    if let Some(stroke) = stroke.filter(|_| width > 0.0) {
        let pen = Pen {
            half_width: width / 2.0,
            cap: paint.and_then(|paint| paint.cap).unwrap_or_default(),
            join: paint.and_then(|paint| paint.join).unwrap_or_default(),
            miter_limit: paint.and_then(|paint| paint.miter_limit).unwrap_or(SVG_DEFAULT_MITER_LIMIT),
            pixel_scale,
        };
        let dash = paint.map_or(&[][..], |paint| &paint.dash);
        for subpath in &subpaths {
            let runs = if dash.is_empty() || subpath.points.len() < 2 { vec![(subpath.points.clone(), subpath.closed)] } else { dashed_runs(&subpath.points, subpath.closed, dash).into_iter().map(|run| (run, false)).collect() };
            for (run, closed) in runs {
                for polygon in stroke_polygons(&run, closed, &pen) {
                    outline(canvas, &polygon, matrix);
                }
            }
        }
        canvas.composite(&Shade::Solid(premultiplied_paint(&stroke, opacity)), mask.as_deref(), DrawFillRule::Nonzero);
    }
}

/// 🌿️ Every painted node with the matrix that places it, in paint order.
fn leaves(node: &DrawNode, matrix: &Affine, out: &mut Vec<(DrawNode, Affine)>) {
    match node {
        DrawNode::Group { transform, children } => {
            let inner = compose_affine(matrix, &semio_transform_affine(transform));
            for child in children {
                leaves(child, &inner, out);
            }
        }
        leaf => out.push((leaf.clone(), *matrix)),
    }
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn paint_leaf(canvas: &mut Canvas, node: &DrawNode, styles: &[DrawStyle], matrix: &Affine, losses: &mut Vec<Notice>) -> Result<(), DrawingPaintRefusal> {
    match node {
        DrawNode::Group { .. } => {}
        DrawNode::Path { segments, style } => paint_path(canvas, segments, style.as_deref(), styles, matrix),
        DrawNode::Image { at, width, height, mime, bytes } => {
            if *width <= 0.0 || *height <= 0.0 {
                return Ok(());
            }
            let source = (mime == "image/png").then(|| {
                let snapshot = semio_s_artifact_stdio_png::standards::v1_2::subsets::any::io::decode_png(bytes).ok()?;
                let rgba8 = semio_s_artifact_stdio_png::schema::operations::png_rgba8_preview(&snapshot.image).ok()?;
                (snapshot.image.width > 0 && snapshot.image.height > 0).then_some(SemioRaster { width: snapshot.image.width, height: snapshot.image.height, rgba8 })
            }).flatten();
            let Some(source) = source else {
                note_loss(losses, DrawingLossCode::ImageDropped, mime);
                return Ok(());
            };
            if let Some(inverse) = inverted(&compose_affine(matrix, &[1.0, 0.0, 0.0, 1.0, at.x, at.y])) {
                canvas.blit(&inverse, &source, [*width, *height], 1.0);
            }
        }
        DrawNode::Text { value, at, style, metadata } => {
            let typography = drawing_text_typography(metadata.as_ref(), value, losses);
            let family = match typography.face {
                DrawingTextFace::Shipped(family) => family,
                DrawingTextFace::Standard(font) => {
                    note_loss(losses, DrawingLossCode::FontSubstituted, font);
                    semio_framework_2d::text::DrawingTextFamily::Anta
                }
            };
            let outline = drawing_text_outline(value, *at, typography.size, family, losses)?;
            paint_path(canvas, &outline, style.as_deref(), styles, &compose_affine(matrix, &typography.matrix));
        }
    }
    Ok(())
}

/// 🐾️ A raster painted one node per step, so a caller can show progress and stop between steps.
pub struct DrawingRasterizer {
    canvas: Canvas,
    styles: Vec<DrawStyle>,
    pending: std::collections::VecDeque<(DrawNode, Affine)>,
    losses: Vec<Notice>,
}

impl DrawingRasterizer {
    /// 🌱️ The blank canvas and paint order of `drawing`.
    pub fn new(drawing: &SemioDrawingSnapshot) -> Result<Self, DrawingPaintRefusal> {
        let mut losses = Vec::new();
        let drawing = paintable_drawing(drawing, &mut losses)?;
        let (width, height) = (drawing.canvas.width, drawing.canvas.height);
        if !(width > 0.0 && height > 0.0) {
            return Err(DrawingPaintRefusal::CanvasSize);
        }
        let scale = (DRAWING_RASTER_MAX_EDGE / width.max(height)).min(1.0);
        if scale < 1.0 {
            note_loss(&mut losses, DrawingLossCode::RasterScaled, &format!("{width} x {height}"));
        }
        let (columns, rows) = ((width * scale).ceil().max(1.0) as usize, (height * scale).ceil().max(1.0) as usize);
        let mut pending = Vec::new();
        for layer in drawing.layers.iter().filter(|layer| layer.visible) {
            leaves(&layer.root, &[scale, 0.0, 0.0, scale, 0.0, 0.0], &mut pending);
        }
        Ok(Self { canvas: Canvas::new(columns, rows, drawing.canvas.background.as_ref()), styles: drawing.styles, pending: pending.into(), losses })
    }

    /// 🖌️ Paints the next node; `false` once none is left.
    pub fn step(&mut self) -> Result<bool, DrawingPaintRefusal> {
        let Some((node, matrix)) = self.pending.pop_front() else { return Ok(false) };
        paint_leaf(&mut self.canvas, &node, &self.styles, &matrix, &mut self.losses)?;
        Ok(true)
    }

    /// 🏁️ The painted raster and what had to be adjusted.
    pub fn finish(self) -> Noticed<SemioRaster> {
        Noticed { value: self.canvas.into_raster(), notices: self.losses }
    }
}

/// 🖼️ Paints every visible layer of `drawing` into an RGBA8 raster (see the module doc for the model).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn rasterize_drawing(drawing: &SemioDrawingSnapshot) -> Result<SemioRaster, DrawingPaintRefusal> {
    let mut rasterizer = DrawingRasterizer::new(drawing)?;
    while rasterizer.step()? {}
    Ok(rasterizer.finish().value)
}

/// 📦️ A painted raster as an 8 bit RGBA png document.
pub fn raster_png(raster: SemioRaster) -> Result<PngSnapshot, String> {
    let snapshot = PngSnapshot { schema: semio_s_artifact_stdio_png::STDIO_PNG_DOCUMENT_SCHEMA.into(), image: PngImage {
        width: raster.width, height: raster.height, color_type: PngColorType::Rgba, bit_depth: 8,
        samples: raster.rgba8.into_iter().map(u16::from).collect(), ..Default::default()
    } };
    snapshot.validate()?;
    Ok(snapshot)
}

/// 🗜️ A painted raster as png file bytes.
pub fn encode_raster_png(raster: SemioRaster) -> Result<Vec<u8>, String> {
    semio_s_artifact_stdio_png::standards::v1_2::subsets::any::io::encode_png(&raster_png(raster)?)
}
//#endregion 🔖️Paint

//#region 🔖️Serializer
pub struct SemioDrawingToPng;

impl ArtifactSerializer for SemioDrawingToPng {
    type From = SemioDrawingSnapshot;
    type Into = PngSnapshot;
    const FROM: Dialect = FROM_DIALECT;
    const INTO: Dialect = INTO_DIALECT;

    async fn serialize(from: &Self::From) -> Result<Self::Into, store::PackError> {
        let invalid = |detail: String| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, detail));
        raster_png(rasterize_drawing(from).map_err(|detail| invalid(detail.to_string()))?).map_err(invalid)
    }
}
//#endregion 🔖️Serializer

