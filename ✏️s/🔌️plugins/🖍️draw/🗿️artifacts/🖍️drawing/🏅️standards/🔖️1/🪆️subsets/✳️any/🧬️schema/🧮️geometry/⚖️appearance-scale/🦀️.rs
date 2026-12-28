//! ⚖️ "Scale strokes and effects": lengths of the appearance under a transform; twin of `🟦️.ts`. Stroke and effect
//! lengths are stored in layer units, so a layer transform already scales them. The setting is on unless a user turns it
//! off; off keeps the lengths as they look by storing them divided by the factor of the transform.
use semio_s_artifact_draw_drawing_model::compositing::{DrawingCompositing, DrawingDropShadow, MAX_EFFECT_BLUR, MAX_SHADOW_OFFSET};
use semio_s_artifact_draw_drawing_model::StrokeStyle;

const UNCHANGED: f64 = 1e-9;

/// 📏️ `sqrt(|det|)` of the linear part; `None` for a matrix that is singular or not finite.
pub fn transform_factor(matrix: [f64; 6]) -> Option<f64> {
    if !matrix.iter().all(|value| value.is_finite()) {
        return None;
    }
    let factor = (matrix[0] * matrix[3] - matrix[1] * matrix[2]).abs().sqrt();
    (factor > 0.0 && factor.is_finite()).then_some(factor)
}

/// 🧮️ The factor to apply to the stored lengths of a layer that `matrix` is about to transform: one while the
/// appearance scales along, and for moves, turns, mirrors and matrices without a factor.
pub fn stored_factor(matrix: [f64; 6], scaling: bool) -> f64 {
    let kept = transform_factor(matrix).map_or(1.0, f64::recip);
    if scaling || (kept - 1.0).abs() <= UNCHANGED || !kept.is_finite() { 1.0 } else { kept }
}

fn usable(factor: f64) -> bool {
    factor.is_finite() && factor > 0.0 && factor != 1.0
}

/// 🖊️ The stroke with width, dashes and dash offset times `factor`; `None` when nothing changes.
pub fn scaled_stroke(stroke: &StrokeStyle, factor: f64) -> Option<StrokeStyle> {
    if !usable(factor) {
        return None;
    }
    let length = |value: f64| (value * factor).clamp(-f64::MAX, f64::MAX);
    let mut next = stroke.clone();
    next.width = length(stroke.width);
    next.dash = stroke.dash.as_ref().map(|dash| dash.iter().map(|value| length(*value)).collect());
    next.dash_offset = stroke.dash_offset.map(length);
    (next != *stroke).then_some(next)
}

/// ✨️ The effects with blur and shadow lengths times `factor`, held inside their admitted ranges; `None` when nothing
/// changes.
pub fn scaled_compositing(compositing: &DrawingCompositing, factor: f64) -> Option<DrawingCompositing> {
    if !usable(factor) {
        return None;
    }
    let blur = |value: f64| (value * factor).clamp(0.0, MAX_EFFECT_BLUR);
    let offset = |value: f64| (value * factor).clamp(-MAX_SHADOW_OFFSET, MAX_SHADOW_OFFSET);
    let mut next = compositing.clone();
    next.blur = compositing.blur.map(blur);
    next.shadow = compositing.shadow.map(|shadow| DrawingDropShadow { dx: offset(shadow.dx), dy: offset(shadow.dy), blur: blur(shadow.blur), ..shadow });
    (next != *compositing).then_some(next)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
