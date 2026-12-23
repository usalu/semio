//! 🌟️ Drawing tool generators: drag constraints and the exact line and cubic outlines of the parametric drawing tools.

use semio_s_artifact_draw_drawing_model::PathSegment;
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, TAU};

/// 🧰️ The utility ids whose release yields a generated path layer.
pub const GENERATOR_UTILITIES: [&str; 5] = ["shapeRoundedRect", "shapeRegularPolygon", "shapeStar", "shapeArc", "shapeSpiral"];

/// 🎚️ The local tool parameters of the generated shapes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GeneratorOptions {
    pub corner_radius: f64,
    pub polygon_sides: f64,
    pub star_points: f64,
    pub star_inner_ratio: f64,
    pub arc_sweep: f64,
    pub spiral_turns: f64,
}

impl Default for GeneratorOptions {
    fn default() -> Self {
        Self { corner_radius: 12.0, polygon_sides: 6.0, star_points: 5.0, star_inner_ratio: 0.5, arc_sweep: 270.0, spiral_turns: 3.0 }
    }
}

fn bounded(value: f64, minimum: f64, maximum: f64, fallback: f64) -> f64 {
    if value.is_finite() { value.clamp(minimum, maximum) } else { fallback }
}

impl GeneratorOptions {
    /// 📏️ Every parameter inside its admitted range.
    pub fn normalized(self) -> Self {
        let default = Self::default();
        Self {
            corner_radius: bounded(self.corner_radius, 0.0, 100_000.0, default.corner_radius),
            polygon_sides: bounded(self.polygon_sides, 3.0, 64.0, default.polygon_sides).round(),
            star_points: bounded(self.star_points, 3.0, 64.0, default.star_points).round(),
            star_inner_ratio: bounded(self.star_inner_ratio, 0.05, 0.95, default.star_inner_ratio),
            arc_sweep: bounded(self.arc_sweep, 1.0, 360.0, default.arc_sweep),
            spiral_turns: bounded(self.spiral_turns, 0.25, 32.0, default.spiral_turns),
        }
    }
}

/// 📐️ The drag a creation tool draws: `constrained` squares a box or steps a line by 45°, `centered` mirrors about the press.
pub fn constrain_drag(utility: &str, start: [f64; 2], end: [f64; 2], constrained: bool, centered: bool) -> ([f64; 2], [f64; 2]) {
    let mut delta = [end[0] - start[0], end[1] - start[1]];
    if constrained {
        if utility == "shapeLine" {
            let length = delta[0].hypot(delta[1]);
            let angle = (delta[1].atan2(delta[0]) / FRAC_PI_4).round() * FRAC_PI_4;
            delta = [length * angle.cos(), length * angle.sin()].map(|value| if value.abs() < length * 1e-12 { 0.0 } else { value });
        } else {
            let side = delta[0].abs().max(delta[1].abs());
            delta = delta.map(|value| if value < 0.0 { -side } else { side });
        }
    }
    let end = [start[0] + delta[0], start[1] + delta[1]];
    let start = if centered { [start[0] - delta[0], start[1] - delta[1]] } else { start };
    (start, end)
}

#[derive(Clone, Copy)]
struct Ellipse {
    center: [f64; 2],
    radii: [f64; 2],
}

impl Ellipse {
    fn point(self, angle: f64, factor: f64) -> [f64; 2] {
        [self.center[0] + self.radii[0] * factor * angle.cos(), self.center[1] + self.radii[1] * factor * angle.sin()]
    }
}

fn ring(ellipse: Ellipse, corners: usize, factor: impl Fn(usize) -> f64) -> Vec<PathSegment> {
    let mut segments = (0..corners).map(|index| {
        let to = ellipse.point(-FRAC_PI_2 + TAU * index as f64 / corners as f64, factor(index));
        if index == 0 { PathSegment::Move { to } } else { PathSegment::Line { to } }
    }).collect::<Vec<_>>();
    segments.push(PathSegment::Close);
    segments
}

fn arc(ellipse: Ellipse, sweep: f64) -> Vec<PathSegment> {
    let pieces = (sweep / 90.0).ceil().max(1.0) as usize;
    let step = sweep.to_radians() / pieces as f64;
    let handle = 4.0 / 3.0 * (step / 4.0).tan();
    let tangent = |angle: f64| [-ellipse.radii[0] * angle.sin(), ellipse.radii[1] * angle.cos()];
    let mut segments = vec![PathSegment::Move { to: ellipse.point(-FRAC_PI_2, 1.0) }];
    for piece in 0..pieces {
        let (from, to) = (-FRAC_PI_2 + step * piece as f64, -FRAC_PI_2 + step * (piece + 1) as f64);
        let (start, end, out, back) = (ellipse.point(from, 1.0), ellipse.point(to, 1.0), tangent(from), tangent(to));
        segments.push(PathSegment::Cubic { ctrl1: [start[0] + out[0] * handle, start[1] + out[1] * handle], ctrl2: [end[0] - back[0] * handle, end[1] - back[1] * handle], to: end });
    }
    if sweep >= 360.0 { segments.push(PathSegment::Close); }
    segments
}

fn spiral(ellipse: Ellipse, turns: f64) -> Vec<PathSegment> {
    let total = TAU * turns;
    let pieces = (turns * 8.0).ceil() as usize;
    let step = total / pieces as f64;
    let at = |theta: f64| {
        let (factor, angle) = (theta / total, -FRAC_PI_2 + theta);
        let point = ellipse.point(angle, factor);
        let slope = [ellipse.radii[0] * (angle.cos() / total - factor * angle.sin()), ellipse.radii[1] * (angle.sin() / total + factor * angle.cos())];
        (point, slope)
    };
    let mut segments = vec![PathSegment::Move { to: ellipse.center }];
    for piece in 0..pieces {
        let ((start, out), (end, back)) = (at(step * piece as f64), at(step * (piece + 1) as f64));
        segments.push(PathSegment::Cubic { ctrl1: [start[0] + out[0] * step / 3.0, start[1] + out[1] * step / 3.0], ctrl2: [end[0] - back[0] * step / 3.0, end[1] - back[1] * step / 3.0], to: end });
    }
    segments
}

fn rounded_rect([x, y, width, height]: [f64; 4], radius: f64) -> Vec<PathSegment> {
    let radius = radius.min(width / 2.0).min(height / 2.0);
    let (right, bottom) = (x + width, y + height);
    let handle = radius * (1.0 - 4.0 / 3.0 * (std::f64::consts::PI / 8.0).tan());
    let corners = [
        ([right - radius, y], [right - handle, y], [right, y + handle], [right, y + radius]),
        ([right, bottom - radius], [right, bottom - handle], [right - handle, bottom], [right - radius, bottom]),
        ([x + radius, bottom], [x + handle, bottom], [x, bottom - handle], [x, bottom - radius]),
        ([x, y + radius], [x, y + handle], [x + handle, y], [x + radius, y]),
    ];
    let mut previous = [x + radius, y];
    let mut segments = vec![PathSegment::Move { to: previous }];
    for (enter, ctrl1, ctrl2, leave) in corners {
        if (enter[0] - previous[0]).hypot(enter[1] - previous[1]) > 1e-9 { segments.push(PathSegment::Line { to: enter }); }
        if radius > 0.0 { segments.push(PathSegment::Cubic { ctrl1, ctrl2, to: leave }); }
        previous = leave;
    }
    segments.push(PathSegment::Close);
    segments
}

/// 🌟️ The outline a generator tool draws in the box of `start` and `end`, `None` for a box below one world unit.
pub fn generator_segments(utility: &str, start: [f64; 2], end: [f64; 2], options: GeneratorOptions) -> Option<Vec<PathSegment>> {
    let [width, height] = [(end[0] - start[0]).abs(), (end[1] - start[1]).abs()];
    if !(width.is_finite() && height.is_finite()) || (width < 1.0 && height < 1.0) { return None; }
    let [x, y] = [start[0].min(end[0]), start[1].min(end[1])];
    let ellipse = Ellipse { center: [x + width / 2.0, y + height / 2.0], radii: [width / 2.0, height / 2.0] };
    let options = options.normalized();
    match utility {
        "shapeRoundedRect" => Some(rounded_rect([x, y, width, height], options.corner_radius)),
        "shapeRegularPolygon" => Some(ring(ellipse, options.polygon_sides as usize, |_| 1.0)),
        "shapeStar" => Some(ring(ellipse, options.star_points as usize * 2, |index| if index % 2 == 0 { 1.0 } else { options.star_inner_ratio })),
        "shapeArc" => Some(arc(ellipse, options.arc_sweep)),
        "shapeSpiral" => Some(spiral(ellipse, options.spiral_turns)),
        _ => None,
    }
}

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
