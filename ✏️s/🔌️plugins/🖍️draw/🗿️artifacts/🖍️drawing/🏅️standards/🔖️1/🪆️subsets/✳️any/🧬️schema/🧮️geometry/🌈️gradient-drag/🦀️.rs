//! 🌈️ The gradient tool: one drag over a layer gives its gradient fill in layer coordinates; twin of `🟦️.ts`. It follows
//! [`crate::handles::gradient`]: a radial radius is measured in layer units.
use crate::pen::constrain_angle;
use semio_s_artifact_draw_drawing_model::fill::{edit_fill, stops, FillEdit, FillType};
use semio_s_artifact_draw_drawing_model::FillStyle;

const MINIMUM_LENGTH: f64 = 1e-6;

/// 🧭️ Which gradient a drag lays down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GradientKind {
    Linear,
    Radial,
}

fn placed([a, b, c, d, e, f]: [f64; 6], [x, y]: [f64; 2]) -> [f64; 2] {
    [a * x + c * y + e, b * x + d * y + f]
}

/// 🌈️ The fill a drag from `start` to `end` (world) gives a layer placed by `matrix`: the stops of an existing gradient
/// are kept, otherwise they run from the solid colour (black without one) to white. `constrained` snaps the drag to 45°.
/// `None` for a drag without length, a matrix that cannot be inverted, invalid stops or no change.
pub fn drawn_gradient(source: Option<&FillStyle>, kind: GradientKind, matrix: [f64; 6], start: [f64; 2], end: [f64; 2], constrained: bool) -> Option<FillStyle> {
    if !start.iter().chain(&end).all(|value| value.is_finite()) || (end[0] - start[0]).hypot(end[1] - start[1]) < MINIMUM_LENGTH {
        return None;
    }
    let local = crate::inverse(matrix)?;
    let end = if constrained { constrain_angle(start, end) } else { end };
    let (from, to) = (placed(local, start), placed(local, end));
    let radius = (to[0] - from[0]).hypot(to[1] - from[1]);
    if !from.iter().chain(&to).all(|value| value.is_finite()) || !(radius > 0.0 && radius.is_finite()) {
        return None;
    }
    let existing = source.filter(|fill| !stops(fill).is_empty());
    let kept = match existing {
        Some(fill) => stops(fill).clone(),
        None => stops(&edit_fill(source, &FillEdit::Type { value: FillType::LinearGradient }).ok()??).clone(),
    };
    let next = match kind {
        GradientKind::Linear => FillStyle::LinearGradient { x1: from[0], y1: from[1], x2: to[0], y2: to[1], stops: kept },
        GradientKind::Radial => FillStyle::RadialGradient { cx: from[0], cy: from[1], r: radius, stops: kept },
    };
    (source != Some(&next)).then_some(next)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
