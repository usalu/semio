//! 🤏️ Two fingers since touch-down as one similarity: shift of their midpoint, change of their distance and turn of the
//! line between them. All points are logical canvas pixels from the canvas top left; twin of `🟦️.ts`. A matrix is
//! `[a, b, c, d, e, f]` with `x' = a*x + c*y + e` and `y' = b*x + d*y + f`.

use std::f64::consts::{PI, TAU};

/// 🪫️ Turn that two fingers may drift before the content turns with them.
pub const ROTATION_DEAD_ZONE: f64 = PI / 36.0;
/// 🤝️ Fingers closer than this carry no usable distance or angle.
const MINIMUM_SPAN: f64 = 8.0;
const IDENTITY: [f64; 6] = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

/// 🧭️ The motion since touch-down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PinchMotion {
    /// 📍️ The midpoint of the two fingers now.
    pub midpoint: [f64; 2],
    pub scale: f64,
    /// 🧶️ How far the fingers have turned, past half and full turns.
    pub turn: f64,
    /// 🔄️ The turn the matrix applies: `turn` without the dead zone.
    pub rotation: f64,
    pub matrix: [f64; 6],
}

/// 🚚️ What one move adds: `matrix` takes `from` to `to`, the midpoints before and after it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PinchViewMove {
    pub matrix: [f64; 6],
    pub from: [f64; 2],
    pub to: [f64; 2],
}

fn middle([a, b]: [[f64; 2]; 2]) -> [f64; 2] {
    [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]
}

fn finite(values: &[f64]) -> bool {
    values.iter().all(|value| value.is_finite())
}

fn product(a: [f64; 6], b: [f64; 6]) -> [f64; 6] {
    [a[0] * b[0] + a[2] * b[1], a[1] * b[0] + a[3] * b[1], a[0] * b[2] + a[2] * b[3], a[1] * b[2] + a[3] * b[3], a[0] * b[4] + a[2] * b[5] + a[4], a[1] * b[4] + a[3] * b[5] + a[5]]
}

fn inverted([a, b, c, d, e, f]: [f64; 6]) -> Option<[f64; 6]> {
    let determinant = a * d - b * c;
    let output = [d / determinant, -b / determinant, -c / determinant, a / determinant, (c * f - d * e) / determinant, (b * e - a * f) / determinant];
    (determinant != 0.0 && finite(&output)).then_some(output)
}

impl PinchMotion {
    /// 🌱️ The motion at touch-down on `from`: nothing has moved.
    pub fn start(from: [[f64; 2]; 2]) -> Self {
        let midpoint = middle(from);
        Self { midpoint: if finite(&midpoint) { midpoint } else { [0.0; 2] }, scale: 1.0, turn: 0.0, rotation: 0.0, matrix: IDENTITY }
    }
}

/// 🤏️ The motion from the touch-down points `from` to the points `to`, finger by finger. `last` is the previous answer of
/// this gesture ([`PinchMotion::start`] at first): of all equivalent angles the one nearest to its turn is taken, so
/// nothing jumps at half a turn, and fingers too close to tell keep its scale and turn, so the matrix never becomes
/// singular. The turn beyond `dead_zone` counts. Input that is not finite answers `last`.
pub fn pinch_motion(from: [[f64; 2]; 2], to: [[f64; 2]; 2], last: &PinchMotion, dead_zone: f64) -> PinchMotion {
    if !from.iter().chain(&to).all(|point| finite(point)) || !dead_zone.is_finite() {
        return *last;
    }
    let line = |[a, b]: [[f64; 2]; 2]| [b[0] - a[0], b[1] - a[1]];
    let (start, midpoint) = (middle(from), middle(to));
    let (before, after) = (line(from), line(to));
    let (span, reach) = (before[0].hypot(before[1]), after[0].hypot(after[1]));
    let (mut scale, mut turn) = (last.scale, last.turn);
    if span >= MINIMUM_SPAN && reach >= MINIMUM_SPAN {
        scale = reach / span;
        let raw = after[1].atan2(after[0]) - before[1].atan2(before[0]);
        turn = raw + TAU * ((turn - raw) / TAU + 0.5).floor();
    }
    let rotation = turn.signum() * (turn.abs() - dead_zone.max(0.0)).max(0.0);
    let (sin, cos) = rotation.sin_cos();
    let spin = [scale * cos, scale * sin, -scale * sin, scale * cos, 0.0, 0.0];
    let matrix = product([1.0, 0.0, 0.0, 1.0, midpoint[0], midpoint[1]], product(spin, [1.0, 0.0, 0.0, 1.0, -start[0], -start[1]]));
    if !finite(&matrix) || inverted(matrix).is_none() {
        return *last;
    }
    PinchMotion { midpoint, scale, turn, rotation, matrix }
}

/// 🚚️ The step from `previous` to `next`, so that the steps of a gesture multiply to its motion.
pub fn pinch_view_move(previous: &PinchMotion, next: &PinchMotion) -> PinchViewMove {
    let matrix = inverted(previous.matrix).map_or(IDENTITY, |back| product(next.matrix, back));
    PinchViewMove { matrix, from: previous.midpoint, to: next.midpoint }
}

/// 📄️ A screen motion as the same motion of the document under `view`, the full document-to-screen matrix; `None` for a
/// view that cannot be inverted.
pub fn pinch_document_matrix(view: [f64; 6], matrix: [f64; 6]) -> Option<[f64; 6]> {
    let output = product(inverted(view)?, product(matrix, view));
    finite(&output).then_some(output)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
