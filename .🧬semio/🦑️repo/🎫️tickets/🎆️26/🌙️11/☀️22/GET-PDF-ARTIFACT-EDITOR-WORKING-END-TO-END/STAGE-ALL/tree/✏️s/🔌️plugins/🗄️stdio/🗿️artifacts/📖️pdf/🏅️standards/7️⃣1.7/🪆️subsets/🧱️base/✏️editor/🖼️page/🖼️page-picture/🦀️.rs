//! 🖼️ Page pictures: a raster of one page drawn from its canvas layers. The page strip draws text as word bars; a PNG export draws every glyph outline, taking a bundled face where the document embeds none. Gradients, dashes, caps, joins, constant alpha and blend modes follow the layers.
//! [Scanline coverage](https://www.w3.org/TR/SVG2/painting.html#FillRuleProperty)

use super::*;
use semio_s_artifact_stdio_pdf_fonts::standards::v1_7::subsets::base::modules::fonts::truetype::TrueTypeFont;
pub use semio_s_artifact_stdio_pdf_fonts::standards::v1_7::subsets::base::modules::fonts::truetype::TrueTypeOutlineSegment;
use std::sync::OnceLock;
use semio_framework_pixels::compositing::{blend, CompositeBlend};

//#region 🖼️PagePicture
/// 🧮️ Coverage rows per pixel.
const SUBROWS: usize = 4;
/// 🪜️ Straight pieces one curve is drawn with.
const CURVE_PIECES: usize = 8;
/// 🧢️ Layers one picture draws at most; the rest of a denser page stays blank.
const LAYER_LIMIT: usize = 20_000;
/// 🎚️ Colour steps per channel; fewer distinct colours keep the PNG small.
const COLOR_STEP: f64 = 8.0;
/// 🧵️ Dashes one contour is cut into at most.
const DASH_LIMIT: usize = 4096;
const BORDER: [f64; 3] = [0.75, 0.75, 0.78];

type Point = (f64, f64);
type Contour = Vec<Point>;

fn numbers<const N: usize>(value: &Value) -> Option<[f64; N]> {
    let items = value.as_array().filter(|items| items.len() >= N)?;
    let mut found = [0.0; N];
    for (slot, item) in found.iter_mut().zip(items) { *slot = item.as_f64().filter(|number| number.is_finite())?; }
    Some(found)
}

fn color(value: &Value) -> Option<[f64; 4]> {
    numbers::<3>(value).map(|[r, g, b]| [r, g, b, value[3].as_f64().unwrap_or(1.0)])
}

/// 🌈️ The colour stops of a gradient paint, ascending by offset.
fn stops(paint: &Value) -> Vec<(f64, [f64; 4])> {
    paint["stops"].as_array().into_iter().flatten().filter_map(|stop| Some((stop["offset"].as_f64()?, color(&stop["color"])?))).collect()
}

/// 🌈️ The colour at `offset` of a padded gradient.
fn along(stops: &[(f64, [f64; 4])], offset: f64) -> [f64; 4] {
    let after = stops.partition_point(|(at, _)| *at <= offset);
    match (after.checked_sub(1).map(|before| stops[before]), stops.get(after)) {
        (Some((from, low)), Some((to, high))) if *to > from => std::array::from_fn(|channel| low[channel] + (high[channel] - low[channel]) * (offset - from) / (to - from)),
        (Some((_, low)), _) => low,
        (None, Some((_, high))) => *high,
        (None, None) => [0.0; 4],
    }
}

/// 🪜️ The points of one Bézier curve from `from` through `controls` to `to`, the start left out.
fn flatten(contour: &mut Contour, from: Point, controls: [Option<Point>; 2], to: Point, place: &dyn Fn(f64, f64) -> Point) -> Result<(), PageRasterError> {
    let mut anchors = [from; 4];
    let mut degree = 1;
    for control in controls.into_iter().flatten() {
        anchors[degree] = control;
        degree += 1;
    }
    anchors[degree] = to;
    let pieces = if degree == 1 { 1 } else { CURVE_PIECES };
    contour.try_reserve(pieces).map_err(|_| PageRasterError::Capacity)?;
    for piece in 1..=pieces {
        let t = piece as f64 / pieces as f64;
        let mut points = anchors;
        for remaining in (1..=degree).rev() {
            for index in 0..remaining {
                let (x, y) = points[index];
                let (next_x, next_y) = points[index + 1];
                points[index] = (x + (next_x - x) * t, y + (next_y - y) * t);
            }
        }
        contour.push(place(points[0].0, points[0].1));
    }
    Ok(())
}

/// 🪜️ The contours of a segment list, curves flattened.
fn contours(segments: &Value, place: &dyn Fn(f64, f64) -> Point) -> Result<Vec<Contour>, PageRasterError> {
    let mut found: Vec<Contour> = Vec::new();
    let mut at = (0.0, 0.0);
    for segment in segments.as_array().into_iter().flatten() {
        let point = |key: &str| numbers::<2>(&segment[key]).map(|[x, y]| (x, y));
        let kind = segment["kind"].as_str().unwrap_or_default();
        if kind == "close" {
            if let Some(contour) = found.last_mut() {
                if let Some(first) = contour.first().copied() {
                    contour.try_reserve(1).map_err(|_| PageRasterError::Capacity)?;
                    contour.push(first);
                }
            }
            continue;
        }
        let Some(to) = point("to") else { continue };
        if kind == "move" || found.is_empty() {
            found.try_reserve(1).map_err(|_| PageRasterError::Capacity)?;
            let mut contour = Vec::new();
            contour.try_reserve(1).map_err(|_| PageRasterError::Capacity)?;
            contour.push(place(to.0, to.1));
            found.push(contour);
        } else {
            let controls = [point("ctrl1"), point("ctrl2")];
            flatten(found.last_mut().expect("an open contour"), at, controls, to, place)?;
        }
        at = to;
    }
    Ok(found)
}

/// 🖊️ How a stroke is drawn, every length in pixels.
struct Pen {
    half: f64,
    cap: String,
    join: String,
    miter_limit: f64,
    dash: Vec<f64>,
    phase: f64,
}

impl Pen {
    fn of(stroke: &Value, unit: f64) -> Self {
        let mut dash: Vec<f64> = stroke["dash"].as_array().into_iter().flatten().filter_map(Value::as_f64).map(|length| (length * unit).max(0.0)).collect();
        if dash.iter().sum::<f64>() < 0.5 { dash.clear(); }
        if dash.len() % 2 == 1 { dash.extend_from_within(..); }
        Self {
            half: (stroke["width"].as_f64().unwrap_or(1.0) * unit / 2.0).max(0.25),
            cap: stroke["cap"].as_str().unwrap_or("butt").to_owned(),
            join: stroke["join"].as_str().unwrap_or("miter").to_owned(),
            miter_limit: stroke["miterLimit"].as_f64().unwrap_or(10.0),
            dash,
            phase: stroke["dashOffset"].as_f64().unwrap_or(0.0) * unit,
        }
    }

    /// ✂️ The painted runs of a contour after the dash pattern.
    fn runs(&self, contour: &[Point]) -> Result<Vec<Contour>, PageRasterError> {
        let mut runs: Vec<Contour> = Vec::new();
        let total: f64 = self.dash.iter().sum();
        if !self.phase.is_finite() || !total.is_finite() || total <= 0.0 { return Err(PageRasterError::Complexity); }
        let (mut index, mut left) = (0, self.phase.rem_euclid(total));
        while left >= self.dash[index] {
            left -= self.dash[index];
            index = (index + 1) % self.dash.len();
        }
        left = self.dash[index] - left;
        let mut open = false;
        for pair in contour.windows(2) {
            let ((x0, y0), (x1, y1)) = (pair[0], pair[1]);
            let length = (x1 - x0).hypot(y1 - y0);
            if !length.is_finite() { return Err(PageRasterError::Complexity); }
            if length <= 0.0 { continue; }
            let point = |at: f64| (x0 + (x1 - x0) * at / length, y0 + (y1 - y0) * at / length);
            let mut at = 0.0;
            while at < length {
                let step = left.min(length - at);
                if index % 2 == 0 {
                    if !open {
                        if runs.len() == DASH_LIMIT { return Err(PageRasterError::Complexity); }
                        runs.try_reserve(1).map_err(|_| PageRasterError::Capacity)?;
                        let mut run = Vec::new();
                        run.try_reserve(2).map_err(|_| PageRasterError::Capacity)?;
                        run.push(point(at));
                        runs.push(run);
                        open = true;
                    }
                    if let Some(run) = runs.last_mut() {
                        run.try_reserve(1).map_err(|_| PageRasterError::Capacity)?;
                        run.push(point(at + step));
                    }
                }
                at += step;
                left -= step;
                if left <= 1e-9 {
                    index = (index + 1) % self.dash.len();
                    left = self.dash[index];
                    open = false;
                }
            }
        }
        Ok(runs)
    }

    /// 🧱️ The outline of the stroked contours as equally wound polygons: a quad per piece, then joins and caps.
    fn outline(&self, contours: Vec<Contour>, visible: [f64; 4]) -> Result<Vec<Contour>, PageRasterError> {
        let mut found = Vec::new();
        for contour in contours {
            if !self.contour_intersects(&contour, visible) { continue; }
            if self.dash.is_empty() {
                let closed = contour.len() > 2 && contour.first() == contour.last();
                self.outline_run(contour, closed, &mut found);
            } else {
                for run in self.runs(&contour)? {
                    self.outline_run(run, false, &mut found);
                }
            }
        }
        Ok(found)
    }

    /// 🖌️ Draws quads, joins, and caps from one owned run in winding order.
    fn outline_run(&self, mut points: Contour, around: bool, found: &mut Vec<Contour>) {
        points.dedup_by(|a, b| (a.0 - b.0).hypot(a.1 - b.1) < 1e-6);
        if points.len() < 2 { return; }
        let directions: Vec<Point> = points.windows(2).map(|pair| {
            let length = (pair[1].0 - pair[0].0).hypot(pair[1].1 - pair[0].1);
            ((pair[1].0 - pair[0].0) / length, (pair[1].1 - pair[0].1) / length)
        }).collect();
        for (pair, (dx, dy)) in points.windows(2).zip(&directions) {
            let (nx, ny) = (-dy * self.half, dx * self.half);
            found.push(wound(vec![(pair[0].0 + nx, pair[0].1 + ny), (pair[1].0 + nx, pair[1].1 + ny), (pair[1].0 - nx, pair[1].1 - ny), (pair[0].0 - nx, pair[0].1 - ny)]));
        }
        for (index, pair) in directions.windows(2).enumerate() { self.joint(found, points[index + 1], pair[0], pair[1]); }
        if around {
            self.joint(found, points[0], directions[directions.len() - 1], directions[0]);
        } else {
            let (first, last) = (directions[0], directions[directions.len() - 1]);
            self.end(found, points[0], (-first.0, -first.1));
            self.end(found, points[points.len() - 1], last);
        }
    }

    /// 🪟️ Gives a conservative viewport test that includes square caps and miter joins.
    fn contour_intersects(&self, contour: &[Point], [left, top, right, bottom]: [f64; 4]) -> bool {
        if left >= right || top >= bottom || contour.is_empty() { return false; }
        let reach = self.half * self.miter_limit.max(2.0) + 1.0;
        if !reach.is_finite() { return true; }
        let (mut low, mut high) = ((f64::INFINITY, f64::INFINITY), (f64::NEG_INFINITY, f64::NEG_INFINITY));
        for &(x, y) in contour {
            if !x.is_finite() || !y.is_finite() { return true; }
            low = (low.0.min(x), low.1.min(y));
            high = (high.0.max(x), high.1.max(y));
        }
        low.0 - reach < right && high.0 + reach > left && low.1 - reach < bottom && high.1 + reach > top
    }

    fn joint(&self, found: &mut Vec<Contour>, at: Point, from: Point, to: Point) {
        let cross = from.0 * to.1 - from.1 * to.0;
        if cross.abs() < 1e-9 && from.0 * to.0 + from.1 * to.1 > 0.0 { return; }
        if self.join == "round" { found.push(disk(at, self.half)); return; }
        let side = if cross > 0.0 { -self.half } else { self.half };
        let a = (at.0 - from.1 * side, at.1 + from.0 * side);
        let b = (at.0 - to.1 * side, at.1 + to.0 * side);
        let cosine = (from.0 * to.0 + from.1 * to.1).clamp(-1.0, 1.0);
        let ratio = (2.0 / (1.0 + cosine)).sqrt();
        if self.join == "miter" && ratio.is_finite() && ratio <= self.miter_limit && cross.abs() > 1e-9 {
            let t = ((b.0 - a.0) * to.1 - (b.1 - a.1) * to.0) / cross;
            found.push(wound(vec![at, a, (a.0 + from.0 * t, a.1 + from.1 * t), b]));
        } else {
            found.push(wound(vec![at, a, b]));
        }
    }

    fn end(&self, found: &mut Vec<Contour>, at: Point, out: Point) {
        match self.cap.as_str() {
            "round" => found.push(disk(at, self.half)),
            "square" => {
                let (nx, ny) = (-out.1 * self.half, out.0 * self.half);
                let tip = (at.0 + out.0 * self.half, at.1 + out.1 * self.half);
                found.push(wound(vec![(at.0 + nx, at.1 + ny), (tip.0 + nx, tip.1 + ny), (tip.0 - nx, tip.1 - ny), (at.0 - nx, at.1 - ny)]));
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod stroke_tests {
    use super::*;

    /// 🧱️ The solid outline reuses its run while retaining square caps and nonzero winding.
    #[test]
    fn solid_outline_keeps_square_cap_polygons_in_order() {
        let pen = Pen { half: 2.0, cap: "square".into(), join: "bevel".into(), miter_limit: 4.0, dash: Vec::new(), phase: 0.0 };
        let outline = pen.outline(vec![vec![(12.0, 16.0), (12.0, 16.0), (28.0, 16.0)]], [0.0, 0.0, 40.0, 32.0]).unwrap();
        assert_eq!(outline, vec![
            vec![(12.0, 14.0), (28.0, 14.0), (28.0, 18.0), (12.0, 18.0)],
            vec![(12.0, 18.0), (10.0, 18.0), (10.0, 14.0), (12.0, 14.0)],
            vec![(28.0, 14.0), (30.0, 14.0), (30.0, 18.0), (28.0, 18.0)],
        ]);
    }
}

/// 🔁️ The polygon wound so that overlapping pieces add up under the nonzero rule.
fn wound(mut polygon: Contour) -> Contour {
    let area: f64 = (0..polygon.len()).map(|index| {
        let ((x0, y0), (x1, y1)) = (polygon[index], polygon[(index + 1) % polygon.len()]);
        x0 * y1 - x1 * y0
    }).sum();
    if area < 0.0 { polygon.reverse(); }
    polygon
}

fn disk((x, y): Point, radius: f64) -> Contour {
    let sides = ((radius * 3.0) as usize).clamp(8, 48);
    wound((0..sides).map(|side| {
        let (sine, cosine) = (side as f64 / sides as f64 * std::f64::consts::TAU).sin_cos();
        (x + radius * cosine, y + radius * sine)
    }).collect())
}

/// 🎭️ The coverage of the pixels inside one rectangle of the picture; every other pixel has none.
struct Mask {
    left: usize,
    top: usize,
    width: usize,
    height: usize,
    coverage: MaskCoverage,
}

enum MaskCoverage {
    Rectangle(RectCoverage),
    Dense(Vec<f64>),
}

struct RectCoverage {
    first: usize,
    last: usize,
    start: usize,
    end: usize,
    left_edge: [f64; SUBROWS + 1],
    right_edge: [f64; SUBROWS + 1],
}

impl Mask {
    fn len(&self) -> usize { self.width * self.height }

    /// 📏️ Bounds positive coverage and identifies shapes that fill the entire extent.
    fn covered_bounds(&self) -> Option<([usize; 4], bool)> {
        let (left, top, right, bottom, exact) = match &self.coverage {
            MaskCoverage::Rectangle(rect) => {
                if rect.start == rect.end { return None; }
                let left = rect.first + usize::from(rect.left_edge[1] == 0.0);
                let right = rect.last + usize::from(rect.right_edge[1] > 0.0);
                (left, rect.start / SUBROWS, right, rect.end.div_ceil(SUBROWS), true)
            }
            MaskCoverage::Dense(_) => (0, 0, self.width, self.height, false),
        };
        (left < right && top < bottom).then_some(([self.left + left, self.top + top, self.left + right, self.top + bottom], exact))
    }

    fn at_local(&self, column: usize, row: usize) -> f64 {
        match &self.coverage {
            MaskCoverage::Rectangle(rect) => rect.at(column, row),
            MaskCoverage::Dense(values) => values[row * self.width + column],
        }
    }

    fn at(&self, x: usize, y: usize) -> f64 {
        match (x.checked_sub(self.left), y.checked_sub(self.top)) {
            (Some(column), Some(row)) if column < self.width && row < self.height => self.at_local(column, row),
            _ => 0.0,
        }
    }
}

fn mask_intersects(mask: &Mask, clips: &[Mask]) -> bool {
    let Some(([mut left, mut top, mut right, mut bottom], mut exact)) = mask.covered_bounds() else { return false };
    for clip in clips {
        let Some(([clip_left, clip_top, clip_right, clip_bottom], clip_exact)) = clip.covered_bounds() else { return false };
        (left, top, right, bottom) = (left.max(clip_left), top.max(clip_top), right.min(clip_right), bottom.min(clip_bottom));
        if left >= right || top >= bottom { return false; }
        exact &= clip_exact;
    }
    exact || (top..bottom).any(|y| (left..right).any(|x| {
        if mask.at(x, y) <= 0.0 { return false; }
        clips.iter().all(|clip| clip.at(x, y) > 0.0)
    }))
}

struct Picture {
    width: usize,
    height: usize,
    pixels: Vec<[f64; 3]>,
}

/// 🧱️ A raster refusal carrying the reason a page could not be completed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageRasterError {
    Capacity,
    ImageUnsupported,
    Complexity,
}

impl Picture {
    /// 📐️ How much of each pixel the contours cover, computed over their own bounds.
    fn coverage(&self, contours: &[Contour], even_odd: bool) -> Result<Mask, PageRasterError> {
        let (mut low, mut high) = ((f64::INFINITY, f64::INFINITY), (f64::NEG_INFINITY, f64::NEG_INFINITY));
        for (x, y) in contours.iter().flatten() {
            low = (low.0.min(*x), low.1.min(*y));
            high = (high.0.max(*x), high.1.max(*y));
        }
        let clamp = |value: f64, limit: usize| if value.is_finite() { value.clamp(0.0, limit as f64) as usize } else { 0 };
        let (left, top) = (clamp(low.0.floor(), self.width), clamp(low.1.floor(), self.height));
        let (width, height) = (clamp(high.0.ceil(), self.width).saturating_sub(left), clamp(high.1.ceil(), self.height).saturating_sub(top));
        let cells = width.checked_mul(height).ok_or(PageRasterError::Capacity)?;
        if cells == 0 { return Ok(Mask { left, top, width, height, coverage: MaskCoverage::Dense(Vec::new()) }); }
        let rows = height.checked_mul(SUBROWS).ok_or(PageRasterError::Capacity)?;
        if let [contour] = contours {
            if let Some(rect) = RectCoverage::new(contour, left, top, width, rows) {
                return Ok(Mask { left, top, width, height, coverage: MaskCoverage::Rectangle(rect) });
            }
        }
        let mut values = Vec::new();
        values.try_reserve_exact(cells).map_err(|_| PageRasterError::Capacity)?;
        values.resize(cells, 0.0);
        const SLAB_ROWS: usize = 128;
        let mut crossings: Vec<Vec<(f64, i32)>> = Vec::new();
        crossings.try_reserve_exact(rows.min(SLAB_ROWS)).map_err(|_| PageRasterError::Capacity)?;
        crossings.resize_with(rows.min(SLAB_ROWS), Vec::new);
        let mut slab_start = 0;
        while slab_start < rows {
            let slab_end = slab_start.saturating_add(SLAB_ROWS).min(rows);
            if slab_start != 0 { for found in &mut crossings { found.clear(); } }
            for contour in contours {
                for index in 0..contour.len() {
                    let ((x0, y0), (x1, y1)) = (contour[index], contour[(index + 1) % contour.len()]);
                    if y0 == y1 { continue; }
                    let (upper, lower, winding) = if y0 < y1 { (y0, y1, 1) } else { (y1, y0, -1) };
                    let row_of = |y: f64| ((y - top as f64) * SUBROWS as f64 - 0.5).ceil().clamp(0.0, rows as f64) as usize;
                    let start = row_of(upper).max(slab_start);
                    let end = row_of(lower).min(slab_end);
                    for row in start..end {
                        let found = &mut crossings[row - slab_start];
                        let y = top as f64 + (row as f64 + 0.5) / SUBROWS as f64;
                        found.try_reserve(1).map_err(|_| PageRasterError::Capacity)?;
                        found.push((x0 + (y - y0) / (y1 - y0) * (x1 - x0) - left as f64, winding));
                    }
                }
            }
            for row in slab_start..slab_end {
                let found = &mut crossings[row - slab_start];
                found.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
                let line = &mut values[row / SUBROWS * width..][..width];
                let mut winding = 0;
                for pair in found.windows(2) {
                    winding += pair[0].1;
                    if if even_odd { winding % 2 == 0 } else { winding == 0 } { continue; }
                    let (from, to) = (pair[0].0.clamp(0.0, width as f64), pair[1].0.clamp(0.0, width as f64));
                    for (column, covered) in line.iter_mut().enumerate().take(to.ceil() as usize).skip(from.floor() as usize) {
                        *covered += (to.min(column as f64 + 1.0) - from.max(column as f64)).max(0.0) / SUBROWS as f64;
                    }
                }
            }
            slab_start = slab_end;
        }
        Ok(Mask { left, top, width, height, coverage: MaskCoverage::Dense(values) })
    }

    /// 🎨️ Lays `paint` over the covered pixels, blended with what is there by `mode`.
    fn lay(&mut self, mask: &Mask, clips: &[Mask], mode: CompositeBlend, paint: impl Fn(usize, usize) -> Option<[f64; 4]>) {
        BlendSpan::new().advance(self, mask, clips, mode, mask.len(), paint);
    }
}

/// 🖌️ The next cell of a held coverage mask to composite.
struct BlendSpan {
    next: usize,
}

impl BlendSpan {
    fn new() -> Self { Self { next: 0 } }

    /// 🎨️ Visits a fixed subset of the held layer mask in the original compositing order.
    fn advance(
        &mut self,
        picture: &mut Picture,
        mask: &Mask,
        clips: &[Mask],
        mode: CompositeBlend,
        maximum_cells: usize,
        paint: impl Fn(usize, usize) -> Option<[f64; 4]>,
    ) -> (usize, bool) {
        let start = self.next;
        let end = start.saturating_add(maximum_cells).min(mask.len());
        for index in start..end {
            let (column, row) = (index % mask.width, index / mask.width);
            let covered = mask.at_local(column, row);
            if !(covered > 0.0) { continue; }
            let (x, y) = (mask.left + column, mask.top + row);
            let clipped = clips.iter().fold(1.0, |share, clip| share * clip.at(x, y).min(1.0));
            if clipped <= 0.0 { continue; }
            let Some([r, g, b, a]) = paint(x, y) else { continue };
            let alpha = (covered.min(1.0) * a * clipped).clamp(0.0, 1.0);
            let pixel = &mut picture.pixels[y * picture.width + x];
            let over = if mode == CompositeBlend::Normal { [r, g, b] } else { blend(*pixel, [r, g, b], mode) };
            for (channel, over) in pixel.iter_mut().zip(over) { *channel += (over - *channel) * alpha; }
        }
        self.next = end;
        (end - start, end == mask.len())
    }
}

impl RectCoverage {
    /// ▫️ Stores one axis-aligned rectangle with the existing subrow sampling and exact edge coverage.
    fn new(outline: &[Point], left: usize, top: usize, width: usize, subrows: usize) -> Option<Self> {
        let (a, b, c, d) = match outline {
            &[a, b, c, d] => (a, b, c, d),
            &[a, b, c, d, end] if a == end => (a, b, c, d),
            _ => return None,
        };
        let (b, d) = if a.0 == b.0 { (d, b) } else { (b, d) };
        if ![a, b, c, d].iter().all(|&(x,y)| x.is_finite() && y.is_finite()) ||
            a.0 == c.0 || a.1 == c.1 || a.1 != b.1 || b.0 != c.0 || c.1 != d.1 || d.0 != a.0
        {
            return None;
        }
        let from = (a.0.min(c.0) - left as f64).clamp(0.0, width as f64);
        let to = (a.0.max(c.0) - left as f64).clamp(0.0, width as f64);
        if to <= from { return None; }
        let first = from.floor() as usize;
        let last = to.ceil() as usize - 1;
        let row_of = |y: f64| ((y - top as f64) * SUBROWS as f64 - 0.5).ceil().clamp(0.0, subrows as f64) as usize;
        let edge = |column: usize| {
            let part = (to.min(column as f64 + 1.0) - from.max(column as f64)) / SUBROWS as f64;
            let mut covered = [0.0; SUBROWS + 1];
            for index in 1..=SUBROWS { covered[index] = covered[index - 1] + part; }
            covered
        };
        Some(Self { first, last, start: row_of(a.1.min(c.1)), end: row_of(a.1.max(c.1)), left_edge: edge(first), right_edge: edge(last) })
    }

    fn at(&self, column: usize, row: usize) -> f64 {
        if column < self.first || column > self.last { return 0.0; }
        let local = row * SUBROWS;
        let covered = self.end.min(local + SUBROWS).saturating_sub(self.start.max(local));
        if column == self.first { return self.left_edge[covered]; }
        if column == self.last { return self.right_edge[covered]; }
        covered as f64 / SUBROWS as f64
    }
}

/// ✂️ The coverage each clip of `layer` leaves.
fn clipping(picture: &Picture, layer: &Value, place: &dyn Fn(f64, f64) -> Point) -> Result<Vec<Mask>, PageRasterError> {
    let mut masks = Vec::new();
    if let Some([x, y, width, height]) = numbers::<4>(&layer["clipRect"]) {
        let corners = vec![place(x, y), place(x + width, y), place(x + width, y + height), place(x, y + height)];
        let around = corners[0].0 <= 0.01 && corners[0].1 <= 0.01 && corners[2].0 >= picture.width as f64 - 0.01 && corners[2].1 >= picture.height as f64 - 0.01;
        if !around {
            masks.try_reserve(1).map_err(|_| PageRasterError::Capacity)?;
            masks.push(picture.coverage(&[corners], false)?);
        }
    }
    for polygon in layer["clipPolygons"].as_array().into_iter().flatten() {
        let corners = polygon.as_array().into_iter().flatten().filter_map(|point| numbers::<2>(point).map(|[x, y]| place(x, y))).collect();
        masks.try_reserve(1).map_err(|_| PageRasterError::Capacity)?;
        masks.push(picture.coverage(&[corners], false)?);
    }
    for path in layer["clipPaths"].as_array().into_iter().flatten() {
        masks.try_reserve(1).map_err(|_| PageRasterError::Capacity)?;
        masks.push(picture.coverage(&contours(&path["segments"], place)?, path["fillRule"] == "evenodd")?);
    }
    Ok(masks)
}

/// 🔤️ The bundled faces that stand in for the families of text layers: sans, mono, serif.
fn substitutes() -> &'static [Option<TrueTypeFont>; 3] {
    static FACES: OnceLock<[Option<TrueTypeFont>; 3]> = OnceLock::new();
    FACES.get_or_init(|| [semio_font_anta_latin_regular::OUTLINE, semio_font_share_tech_mono_latin_regular::OUTLINE, semio_font_kelly_slab_latin_regular::OUTLINE].map(|data| TrueTypeFont::parse(data).ok()))
}

/// 📏️ The baseline start, the size and the length in layer units a text layer is set on.
fn text_line(layer: &Value, matrix: [f64; 6]) -> Option<(f64, f64, f64, f64)> {
    let size = layer["text"]["size"].as_f64().filter(|size| *size > 0.0)?;
    let [a, b, ..] = matrix;
    let length = a.hypot(b);
    if length <= 0.0 { return None; }
    let extent = if a.abs() >= b.abs() { layer["width"].as_f64().unwrap_or(0.0) * length / a.abs() } else { layer["height"].as_f64().unwrap_or(0.0) * length / b.abs() };
    Some((layer["x"].as_f64().unwrap_or(0.0), layer["y"].as_f64().unwrap_or(0.0) + size, size, extent / length))
}

/// 🔤️ One bar per word of a text layer, as wide as the word's share of the line.
fn word_bars(layer: &Value, local: &dyn Fn(f64, f64) -> Point, matrix: [f64; 6]) -> Vec<Contour> {
    let content = layer["text"]["content"].as_str().unwrap_or_default();
    let count = content.chars().count();
    let Some((x, baseline, size, extent)) = text_line(layer, matrix).filter(|_| count > 0) else { return Vec::new() };
    let advance = extent / count as f64;
    let mut at = 0;
    content.split_inclusive(char::is_whitespace).filter_map(|word| {
        let start = x + at as f64 * advance;
        at += word.chars().count();
        let end = start + word.trim_end().chars().count() as f64 * advance;
        (end > start).then(|| vec![local(start, baseline - size * 0.5), local(end, baseline - size * 0.5), local(end, baseline), local(start, baseline)])
    }).collect()
}

/// ✒️ A text layer's glyph outlines as path segments in layer units, in the face standing in for its family and stretched to the line's length.
pub fn visit_glyph_segments<E>(layer: &Value, mut visit: impl FnMut(TrueTypeOutlineSegment) -> Result<(), E>) -> Result<(), E> {
    let content = layer["text"]["content"].as_str().unwrap_or_default();
    let matrix = numbers::<6>(&layer["transform"]).unwrap_or(PDF_IDENTITY_MATRIX);
    let face = match layer["text"]["fontFamily"].as_str() { Some("Share Tech Mono") => 1, Some("Kelly Slab") => 2, _ => 0 };
    let (Some((x, baseline, size, extent)), Some(font)) = (text_line(layer, matrix), substitutes()[face].as_ref().or(substitutes()[0].as_ref())) else { return Ok(()) };
    let lookup = |character: char| font.unicode_map.get(&u32::from(character)).copied();
    let advance = |glyph: Option<u16>| glyph.map_or(500.0, |glyph| font.advance_1000(glyph)) * size / 1000.0;
    let natural: f64 = content.chars().map(|character| advance(lookup(character))).sum();
    if natural <= 0.0 { return Ok(()); }
    let stretch = if extent > 0.0 { extent / natural } else { 1.0 };
    let unit = size / f64::from(font.units_per_em.max(1));
    let mut pen = x;
    for character in content.chars() {
        let glyph = lookup(character);
        let place = |[px, py]: [f64; 2]| [pen + px * unit * stretch, baseline - py * unit];
        for segment in glyph.and_then(|glyph| font.glyph_outline(glyph)).unwrap_or_default() {
            use TrueTypeOutlineSegment::*;
            visit(match segment {
                MoveTo(to) => MoveTo(place(to)),
                LineTo(to) => LineTo(place(to)),
                QuadraticTo { control, to } => QuadraticTo { control: place(control), to: place(to) },
                CubicTo { first, second, to } => CubicTo { first: place(first), second: place(second), to: place(to) },
                Close => Close,
            })?;
        }
        pen += advance(glyph) * stretch;
    }
    Ok(())
}

fn glyph_segments(layer: &Value) -> Vec<Value> {
    let mut found = Vec::new();
    let result: Result<(), std::convert::Infallible> = visit_glyph_segments(layer, |segment| {
        use TrueTypeOutlineSegment::*;
        found.push(match segment {
            MoveTo(to) => json!({ "kind": "move", "to": to }),
            LineTo(to) => json!({ "kind": "line", "to": to }),
            QuadraticTo { control, to } => json!({ "kind": "cubic", "ctrl1": control, "to": to }),
            CubicTo { first, second, to } => json!({ "kind": "cubic", "ctrl1": first, "ctrl2": second, "to": to }),
            Close => json!({ "kind": "close" }),
        });
        Ok(())
    });
    match result { Ok(()) => found, Err(never) => match never {} }
}

/// 🏋️ The most pixels of one layer image a page picture decodes; a larger photo keeps its backdrop.
const PICTURE_SOURCE_PIXELS: u64 = 4 * 1024 * 1024;

fn image_intersects(corners: &[Point; 4], visible: [f64; 4], opacity: f64, width: f64, height: f64) -> bool {
    let [left, top, right, bottom] = visible;
    opacity > 0.0 && width > 0.0 && height > 0.0 && left < right && top < bottom
        && corners.iter().all(|(x, y)| x.is_finite() && y.is_finite())
        && corners.iter().any(|(x, _)| *x > left) && corners.iter().any(|(x, _)| *x < right)
        && corners.iter().any(|(_, y)| *y > top) && corners.iter().any(|(_, y)| *y < bottom)
}

/// 🧮️ Samples straight RGBA through a pixel's PDF image coordinates.
fn sample_image(image: &semio_framework_pixels::RasterImage, [image_width, image_height]: [f64; 2], opacity: f64, source: impl Fn(f64, f64) -> Option<Point>) -> Option<[f64; 4]> {
    let mut sum = [0.0; 4];
    let samples = [0.125, 0.375, 0.625, 0.875];
    for (offset_x, offset_y) in samples.iter().flat_map(|y| samples.iter().map(move |x| (x, y))) {
        let (u, v) = source(*offset_x, *offset_y)?;
        let between = |share: f64, count: u32| {
            let at = (share * f64::from(count) - 0.5).clamp(0.0, f64::from(count - 1));
            let low = at.floor() as usize;
            [(low, 1.0 - at.fract()), ((low + 1).min(count as usize - 1), at.fract())]
        };
        for (row, down) in between(v / image_height, image.height) {
            for (column, across) in between(u / image_width, image.width) {
                let at = (row * image.width as usize + column) * 4;
                let pixel = image.pixels.get(at..at + 4)?;
                let alpha = f64::from(pixel[3]) / 255.0 * across * down;
                for channel in 0..3 { sum[channel] += f64::from(pixel[channel]) / 255.0 * alpha; }
                sum[3] += alpha;
            }
        }
    }
    (sum[3] > 0.0).then(|| [sum[0] / sum[3], sum[1] / sum[3], sum[2] / sum[3], sum[3] / 16.0 * opacity])
}

/// 🧮️ Reuses separable interpolation taps while preserving the original summation order.
fn sample_image_separable(
    image: &semio_framework_pixels::RasterImage,
    [image_width, image_height]: [f64; 2],
    opacity: f64,
    diagonal: bool,
    quarter: bool,
    source: impl Fn(f64, f64) -> Option<Point>,
) -> Option<[f64; 4]> {
    if !diagonal && !quarter {
        return sample_image(image, [image_width, image_height], opacity, source);
    }
    let swap = quarter && !diagonal;
    let samples = [0.125, 0.375, 0.625, 0.875];
    let between = |share: f64, count: u32| {
        let at = (share * f64::from(count) - 0.5).clamp(0.0, f64::from(count - 1));
        let low = at.floor() as usize;
        [(low, 1.0 - at.fract()), ((low + 1).min(count as usize - 1), at.fract())]
    };
    let mut horizontal = [[(0usize, 0.0f64); 2]; 4];
    let mut vertical = horizontal;
    for i in 0..4 {
        let (u, v) = if swap { source(samples[0], samples[i])? } else { source(samples[i], samples[0])? };
        if !u.is_finite() || !v.is_finite() {
            return sample_image(image, [image_width, image_height], opacity, source);
        }
        horizontal[i] = between(u / image_width, image.width);
    }
    for i in 0..4 {
        let (u, v) = if swap { source(samples[i], samples[0])? } else { source(samples[0], samples[i])? };
        if !u.is_finite() || !v.is_finite() {
            return sample_image(image, [image_width, image_height], opacity, source);
        }
        vertical[i] = between(v / image_height, image.height);
    }
    let mut sum = [0.0; 4];
    for y in 0..4 {
        for x in 0..4 {
            let rows = if swap { vertical[x] } else { vertical[y] };
            let columns = if swap { horizontal[y] } else { horizontal[x] };
            for (row, down) in rows {
                for (column, across) in columns {
                    let at = (row * image.width as usize + column) * 4;
                    let pixel = image.pixels.get(at..at + 4)?;
                    let alpha = f64::from(pixel[3]) / 255.0 * across * down;
                    for channel in 0..3 {
                        sum[channel] += f64::from(pixel[channel]) / 255.0 * alpha;
                    }
                    sum[3] += alpha;
                }
            }
        }
    }
    (sum[3] > 0.0).then(|| [sum[0] / sum[3], sum[1] / sum[3], sum[2] / sum[3], sum[3] / 16.0 * opacity])
}

fn image_source(encoded: &str) -> Option<semio_framework_pixels::RasterImage> {
    let maximum = semio_framework_pixels::MAXIMUM_BLOCKING_PNG_INPUT_BYTES;
    if encoded.len() > maximum.div_ceil(3) * 4 { return None; }
    let header = semio_framework_io_base64::base64_standard_decode(encoded.get(..32)?).ok()?;
    if !header.starts_with(b"\x89PNG\r\n\x1a\n") { return None; }
    let side = |at: usize| header.get(at..at + 4).map(|bytes| u64::from(u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])));
    let pixels = side(16)? * side(20)?;
    if pixels == 0 || pixels > PICTURE_SOURCE_PIXELS { return None; }
    let data = semio_framework_io_base64::base64_standard_decode(encoded).ok()?;
    semio_framework_pixels::decode_png_owned(data, PICTURE_SOURCE_PIXELS as usize).ok()
}

/// 🖼️ Draws a complete page thumbnail within the paint-layer budget.
pub fn page_picture<'a, Layers>(layers: Layers, frame: [f64; 4], edge: f64) -> Option<String>
where
    Layers: IntoIterator<Item = &'a Value>,
    Layers::IntoIter: Clone,
{
    let layers = layers.into_iter();
    if layers.clone().nth(LAYER_LIMIT).is_some() { return None; }
    let mut raster = PageRaster::new(PageRaster::dimensions(frame, edge)?, Some(BORDER), false)?;
    for layer in layers { raster.draw(layer).ok()?; }
    png_data_url(&raster.finish(COLOR_STEP)?)
}

/// 📐️ A validated raster placement and its exact allocation dimensions.
#[derive(Clone, Copy)]
pub struct PageRasterDimensions {
    left: f64,
    top: f64,
    scale: f64,
    scale_x: f64,
    scale_y: f64,
    width: usize,
    height: usize,
    pixels: usize,
}

impl PageRasterDimensions {
    pub fn pixel_count(&self) -> usize { self.pixels }
}

/// 🎨️ One page picture drawn layer by layer, so a caller can stop between layers.
pub struct PageRaster {
    picture: Picture,
    left: f64,
    top: f64,
    scale: f64,
    scale_x: f64,
    scale_y: f64,
    border: Option<[f64; 3]>,
    glyphs: bool,
}

/// 🧮️ The affine footprint and clip masks of a visible page image.
pub struct PageImageGeometry {
    mask: Mask,
    clips: Vec<Mask>,
    inverse: [f64; 6],
    origin: [f64; 2],
    scale: [f64; 2],
    size: [f64; 2],
    opacity: f64,
    mode: CompositeBlend,
    span: BlendSpan,
}

impl PageImageGeometry {
    /// 🧷️ Pairs the prepared page footprint with decoded pixels when paint owns both.
    pub fn with_image(self, image: semio_framework_pixels::RasterImage) -> PageImagePaint {
        PageImagePaint { image, geometry: self }
    }

    /// 🎨️ Composites at most `maximum_cells` cells from an admitted decoded raster.
    pub fn advance(&mut self, raster: &mut PageRaster, image: &semio_framework_pixels::RasterImage, maximum_cells: usize) -> (usize, bool) {
        let [left, top] = self.origin;
        let [scale_x, scale_y] = self.scale;
        self.span.advance(&mut raster.picture, &self.mask, &self.clips, self.mode, maximum_cells, |x, y| {
            sample_image_separable(
                image, self.size, self.opacity,
                self.inverse[1] == 0.0 && self.inverse[2] == 0.0,
                self.inverse[0] == 0.0 && self.inverse[3] == 0.0,
                |dx, dy| {
                    Some(apply(self.inverse, (x as f64 + dx) / scale_x + left, (y as f64 + dy) / scale_y + top))
                },
            )
        })
    }
}

/// 🖼️ A decoded image and its page-space footprint held across paint turns.
pub struct PageImagePaint {
    image: semio_framework_pixels::RasterImage,
    geometry: PageImageGeometry,
}

impl PageImagePaint {
    /// 🎨️ Composites at most `maximum_cells` cells into the page picture.
    pub fn advance(&mut self, raster: &mut PageRaster, maximum_cells: usize) -> (usize, bool) {
        self.geometry.advance(raster, &self.image, maximum_cells)
    }
}

/// 🧮️ Owns the unfinished conversion from the page picture to opaque RGBA.
pub struct PageRasterFinish {
    input: std::vec::IntoIter<[f64; 3]>,
    pixels: Vec<u8>,
    width: usize,
    height: usize,
    border: Option<[f64; 3]>,
    step: f64,
}

impl PageRasterFinish {
    /// ▶️ Converts up to the given number of pixels, returning whether the image is complete.
    pub fn advance(&mut self, maximum_pixels: usize) -> bool {
        let start = self.pixels.len() / 4;
        for (offset, pixel) in self.input.by_ref().take(maximum_pixels).enumerate() {
            let index = start + offset;
            let (column, row) = (index % self.width, index / self.width);
            let framed = column == 0 || row == 0 || column + 1 == self.width || row + 1 == self.height;
            let [r, g, b] = self.border.filter(|_| framed).unwrap_or(pixel)
                .map(|value| ((value * 255.0 / self.step).round() * self.step).clamp(0.0, 255.0) as u8);
            self.pixels.extend_from_slice(&[r, g, b, 255]);
        }
        self.is_complete()
    }

    /// 🟢️ Whether the page has only output encoding left.
    pub fn is_complete(&self) -> bool { self.input.as_slice().is_empty() }

    /// 🏁️ Releases the final raster only after all of its colors have been converted.
    pub fn into_image(self) -> Option<semio_framework_pixels::RasterImage> {
        self.is_complete().then_some(semio_framework_pixels::RasterImage {
            width: self.width as u32, height: self.height as u32, pixels: self.pixels,
        })
    }
}

impl PageRaster {
    /// 📐️ Validates the exact rounded raster dimensions before allocation.
    pub fn dimensions(frame: [f64; 4], edge: f64) -> Option<PageRasterDimensions> {
        let [left, top, page_width, page_height] = frame;
        if !frame.iter().all(|value| value.is_finite()) || !edge.is_finite() || page_width <= 0.0 || page_height <= 0.0 || edge <= 0.0 { return None; }
        let scale = edge / page_width.max(page_height).max(1.0);
        let width = (page_width * scale).round().max(1.0);
        let height = (page_height * scale).round().max(1.0);
        if !scale.is_finite() || scale <= 0.0 || !width.is_finite() || !height.is_finite() || width > u32::MAX as f64 || height > u32::MAX as f64 { return None; }
        let (width, height) = (width as usize, height as usize);
        let pixels = width.checked_mul(height)?;
        if pixels.checked_mul(std::mem::size_of::<[f64; 3]>())? > isize::MAX as usize { return None; }
        let (scale_x, scale_y) = (width as f64 / page_width, height as f64 / page_height);
        if !scale_x.is_finite() || !scale_y.is_finite() { return None; }
        Some(PageRasterDimensions { left, top, scale, scale_x, scale_y, width, height, pixels })
    }

    /// 📐️ Allocates a page from its previously validated dimensions.
    pub fn new(dimensions: PageRasterDimensions, border: Option<[f64; 3]>, glyphs: bool) -> Option<Self> {
        let mut pixels = Vec::new();
        pixels.try_reserve_exact(dimensions.pixels).ok()?;
        pixels.resize(dimensions.pixels, [1.0; 3]);
        let picture = Picture { width: dimensions.width, height: dimensions.height, pixels };
        Some(Self { picture, left: dimensions.left, top: dimensions.top, scale: dimensions.scale, scale_x: dimensions.scale_x, scale_y: dimensions.scale_y, border, glyphs })
    }

    /// 🖌️ Draws one canvas layer and returns the pixels it visited.
    pub fn draw(&mut self, layer: &Value) -> Result<usize, PageRasterError> {
        self.draw_inner(layer, false)
    }

    /// 🛑 Refuses a visible image the PNG renderer cannot decode.
    pub fn draw_export(&mut self, layer: &Value) -> Result<usize, PageRasterError> {
        self.draw_inner(layer, true)
    }

    /// 🧱️ Draws the vector portion and retains any visible image footprint for separate decode.
    pub fn prepare_export_layer(&mut self, layer: &Value) -> Result<(usize, Option<PageImageGeometry>), PageRasterError> {
        let (visited, image) = self.prepare_layer(layer, true, |_| Ok(Some(())))?;
        Ok((visited, image.map(|(geometry, ())| geometry)))
    }

    /// 🖼️ Decodes a PNG layer after the caller has qualified its footprint.
    pub fn decode_png_layer(layer: &Value) -> Result<semio_framework_pixels::RasterImage, PageRasterError> {
        layer["image"]["src"].as_str().and_then(|source| source.strip_prefix("data:image/png;base64,"))
            .and_then(image_source).ok_or(PageRasterError::ImageUnsupported)
    }

    fn draw_inner(&mut self, layer: &Value, strict: bool) -> Result<usize, PageRasterError> {
        let (visited, image) = self.prepare_layer(layer, strict, |encoded| {
            let image = encoded.and_then(image_source);
            if strict && image.is_none() { return Err(PageRasterError::ImageUnsupported); }
            Ok(image)
        })?;
        let image_cells = image.map_or(0, |(mut geometry, image)| geometry.advance(self, &image, usize::MAX).0);
        Ok(visited.saturating_add(image_cells))
    }

    fn prepare_layer<S>(
        &mut self,
        layer: &Value,
        strict: bool,
        decode: impl FnOnce(Option<&str>) -> Result<Option<S>, PageRasterError>,
    ) -> Result<(usize, Option<(PageImageGeometry, S)>), PageRasterError> {
        let (left, top, scale_x, scale_y) = (self.left, self.top, self.scale_x, self.scale_y);
        let place = move |x: f64, y: f64| ((x - left) * scale_x, (y - top) * scale_y);
        let matrix = numbers::<6>(&layer["transform"]).unwrap_or(PDF_IDENTITY_MATRIX);
        let local = |x: f64, y: f64| { let (x, y) = apply(matrix, x, y); place(x, y) };
        let inverse = invert(matrix);
        let source = move |x: usize, y: usize, dx: f64, dy: f64| inverse.map(|inverse| apply(inverse, (x as f64 + dx) / scale_x + left, (y as f64 + dy) / scale_y + top));
        let opacity = layer["opacity"].as_f64().unwrap_or(1.0);
        let mode = layer["blendMode"].as_str().and_then(|name| name.parse().ok()).unwrap_or(CompositeBlend::Normal);
        let clips = clipping(&self.picture, layer, &place)?;
        let visible = clips.iter().fold([0.0, 0.0, self.picture.width as f64, self.picture.height as f64], |[left, top, right, bottom], clip| {
            [left.max(clip.left as f64), top.max(clip.top as f64), right.min((clip.left + clip.width) as f64), bottom.min((clip.top + clip.height) as f64)]
        });
        let faded = |[r, g, b, a]: [f64; 4]| [r, g, b, a * opacity];
        let (fill, stroke) = (color(&layer["fill"]["color"]).map(faded), color(&layer["stroke"]["color"]).map(faded));
        let gradient = stops(&layer["fill"]);
        let mut visited = 0;
        let mut lay = |picture: &mut Picture, mask: Mask, paint: &dyn Fn(usize, usize) -> Option<[f64; 4]>| {
            visited += mask.len();
            picture.lay(&mask, &clips, mode, paint);
        };
        if layer["segments"].is_array() {
            let shape = contours(&layer["segments"], &local)?;
            let even_odd = layer["fillRule"] != "nonzero";
            if !gradient.is_empty() {
                let [x1, y1, x2, y2] = ["x1", "y1", "x2", "y2"].map(|key| layer["fill"][key].as_f64().unwrap_or(0.0));
                let span = (x2 - x1).powi(2) + (y2 - y1).powi(2);
                let mask = self.picture.coverage(&shape, even_odd)?;
                lay(&mut self.picture, mask, &|x, y| {
                    let (u, v) = source(x, y, 0.5, 0.5)?;
                    let offset = if span > 0.0 { ((u - x1) * (x2 - x1) + (v - y1) * (y2 - y1)) / span } else { 1.0 };
                    Some(faded(along(&gradient, offset.clamp(0.0, 1.0))))
                });
            } else if let Some(fill) = fill {
                let mask = self.picture.coverage(&shape, even_odd)?;
                lay(&mut self.picture, mask, &|_, _| Some(fill));
            }
            if let Some(stroke) = stroke {
                let unit = (matrix[0] * matrix[3] - matrix[1] * matrix[2]).abs().sqrt() * self.scale;
                let mask = self.picture.coverage(&Pen::of(&layer["stroke"], unit).outline(shape, visible)?, false)?;
                lay(&mut self.picture, mask, &|_, _| Some(stroke));
            }
        }
        if let Some([r, g, b, a]) = fill.or(stroke).filter(|_| layer["text"].is_object()) {
            if self.glyphs {
                let mask = self.picture.coverage(&contours(&Value::Array(glyph_segments(layer)), &local)?, false)?;
                lay(&mut self.picture, mask, &|_, _| Some([r, g, b, a]));
            } else {
                let mask = self.picture.coverage(&word_bars(layer, &local, matrix), false)?;
                lay(&mut self.picture, mask, &|_, _| Some([r, g, b, a * 0.6]));
            }
        }
        if !layer["image"].is_object() { return Ok((visited, None)); }
        let Some(inverse) = inverse else { return Ok((visited, None)) };
        let encoded = layer["image"]["src"].as_str().and_then(|source| source.strip_prefix("data:image/png;base64,"));
        if !strict && encoded.is_none() { return Ok((visited, None)); }
        let (image_width, image_height) = (layer["width"].as_f64().unwrap_or(0.0), layer["height"].as_f64().unwrap_or(0.0));
        let corners = [local(0.0, 0.0), local(image_width, 0.0), local(image_width, image_height), local(0.0, image_height)];
        if !image_intersects(&corners, visible, opacity, image_width, image_height) { return Ok((visited, None)); }
        let mask = if strict {
            let mask = self.picture.coverage(&[corners.to_vec()], false)?;
            if !mask_intersects(&mask, &clips) { return Ok((visited, None)); }
            Some(mask)
        } else { None };
        let Some(image) = decode(encoded)? else { return Ok((visited, None)) };
        let mask = match mask { Some(mask) => mask, None => self.picture.coverage(&[corners.to_vec()], false)? };
        let geometry = PageImageGeometry {
            mask, clips, inverse, origin: [left, top], scale: [scale_x, scale_y],
            size: [image_width, image_height], opacity, mode, span: BlendSpan::new(),
        };
        Ok((visited, Some((geometry, image))))
    }

    /// 🏁️ Converts the finished picture to opaque RGBA using the supplied colour step.
    pub fn finish(self, step: f64) -> Option<semio_framework_pixels::RasterImage> {
        let mut finish = self.begin_finish(step)?;
        finish.advance(usize::MAX);
        finish.into_image()
    }

    /// 🎚️ Allocates the final RGBA backing before converting the page in bounded spans.
    pub fn begin_finish(self, step: f64) -> Option<PageRasterFinish> {
        if !step.is_finite() || step <= 0.0 { return None; }
        let picture = self.picture;
        let mut pixels = Vec::new();
        pixels.try_reserve_exact(picture.pixels.len().checked_mul(4)?).ok()?;
        Some(PageRasterFinish {
            input: picture.pixels.into_iter(), pixels, width: picture.width, height: picture.height,
            border: self.border, step,
        })
    }
}
//#endregion 🖼️PagePicture

#[cfg(test)]
mod strict_export_tests {
    use super::*;

    #[test]
    fn coverage_slabs_preserve_winding_at_boundaries_and_rectangle_shortcut() {
        let picture = Picture { width: 4, height: 70, pixels: Vec::new() };
        let rectangle = vec![(0.0, 0.0), (4.0, 0.0), (4.0, 66.0), (0.0, 66.0)];
        let analytic = picture.coverage(&[rectangle.clone()], false).unwrap();
        assert!(matches!(analytic.coverage, MaskCoverage::Rectangle(_)));
        let contours = [rectangle.clone(), rectangle];
        let nonzero = picture.coverage(&contours, false).unwrap();
        let even_odd = picture.coverage(&contours, true).unwrap();
        for y in [0, 31, 32, 63, 64, 65] {
            for x in 0..4 {
                assert_eq!(nonzero.at(x, y), 1.0);
                assert_eq!(even_odd.at(x, y), 0.0);
            }
        }
        assert_eq!(nonzero.at(0, 66), 0.0);
    }

    #[test]
    fn strict_export_rejects_only_visible_strokes_over_the_dash_limit() {
        let raster = || PageRaster::new(PageRaster::dimensions([0.0, 0.0, 8200.0, 8.0], 8200.0).unwrap(), None, true).unwrap();
        let stroke = |end: f64, y: f64| json!({
            "segments": [{"kind":"move","to":[0.0,y]},{"kind":"line","to":[end,y]}],
            "stroke": {"color":[0.0,0.0,0.0],"width":1.0,"dash":[1.0,1.0]},
        });
        let mut complete = raster();
        complete.draw_export(&stroke(8192.0, 4.0)).unwrap();
        let image = complete.finish(1.0).unwrap();
        let red = |x: usize| image.pixels[((4 * image.width as usize) + x) * 4];
        assert!(red(8190) < 200);
        assert_eq!(red(8191), 255);
        assert_eq!(raster().draw_export(&stroke(8192.25, 4.0)), Err(PageRasterError::Complexity));
        assert_eq!(raster().draw_export(&stroke(8192.25, 200.0)), Ok(0));
    }

    #[test]
    fn strict_export_rejects_only_contributing_unreadable_images() {
        let raster = || PageRaster::new(PageRaster::dimensions([0.0, 0.0, 20.0, 20.0], 20.0).unwrap(), None, true).unwrap();
        let image = |src: &str| json!({"image":{"src":src},"width":10.0,"height":10.0});
        for src in ["data:image/jpeg;base64,abc", "data:image/png;base64,broken", "data:image/webp;base64,abc"] {
            assert!(raster().draw_export(&image(src)).is_err());
            assert!(raster().draw(&image(src)).is_ok());
        }
        let valid = png_data_url(&semio_framework_pixels::RasterImage::new(1, 1)).unwrap();
        assert!(raster().draw_export(&image(&valid)).is_ok());
        let mut hidden = image("data:image/jpeg;base64,abc");
        hidden["opacity"] = json!(0.0);
        assert!(raster().draw_export(&hidden).is_ok());
        hidden["opacity"] = json!(1.0);
        hidden["transform"] = json!([1.0,0.0,0.0,1.0,30.0,0.0]);
        assert!(raster().draw_export(&hidden).is_ok());
        hidden["transform"] = json!([1.0,0.0,0.0,1.0,0.0,0.0]);
        hidden["clipPolygons"] = json!([[[12.0,12.0],[19.0,12.0],[19.0,19.0],[12.0,19.0]]]);
        assert!(raster().draw_export(&hidden).is_ok());
        hidden["clipPolygons"] = json!([[[0.0,0.0],[5.0,0.0],[5.0,5.0],[0.0,5.0]]]);
        assert!(raster().draw_export(&hidden).is_err());
        hidden["width"] = json!(0.0);
        assert!(raster().draw_export(&hidden).is_ok());
    }
}
