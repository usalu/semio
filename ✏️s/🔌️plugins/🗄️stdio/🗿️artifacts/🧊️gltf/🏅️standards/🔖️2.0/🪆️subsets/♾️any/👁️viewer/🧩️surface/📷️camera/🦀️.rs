//! 📷️ The Z-up viewport camera: framing bounds from a preset direction.

/// 🎥️ Vertical field of view in degrees of the editor camera.
pub const FIELD_OF_VIEW: f64 = 45.0;

/// 🧭️ The direction from the target to the eye of a view preset.
pub fn preset_direction(preset: &str) -> [f64; 3] {
    match preset {
        "front" => [0.0, -1.0, 0.0],
        "back" => [0.0, 1.0, 0.0],
        "right" => [1.0, 0.0, 0.0],
        "left" => [-1.0, 0.0, 0.0],
        "top" => [0.0, -1e-3, 1.0],
        "bottom" => [0.0, -1e-3, -1.0],
        _ => [1.2, -1.2, 0.9],
    }
}

/// 🖼️ `[eye, target, fov]` as seven numbers so that the bounding sphere of `bounds` fills the view from `direction`.
pub fn framing(bounds: ([f64; 3], [f64; 3]), direction: [f64; 3]) -> Vec<f64> {
    let (lower, upper) = bounds;
    let centre: [f64; 3] = std::array::from_fn(|axis| (lower[axis] + upper[axis]) / 2.0);
    let radius = (0..3).map(|axis| (upper[axis] - lower[axis]).powi(2)).sum::<f64>().sqrt() / 2.0;
    let distance = if radius.is_finite() && radius > 1e-9 { radius } else { 0.5 } / (FIELD_OF_VIEW.to_radians() / 2.0).sin() * 1.1;
    let length = direction.iter().map(|v| v * v).sum::<f64>().sqrt().max(1e-12);
    let eye: [f64; 3] = std::array::from_fn(|axis| centre[axis] + direction[axis] / length * distance);
    vec![eye[0], eye[1], eye[2], centre[0], centre[1], centre[2], FIELD_OF_VIEW]
}

/// 📄️ The camera lane of seven numbers.
pub fn camera_json(camera: &[f64]) -> String {
    let number = |at: usize| camera.get(at).copied().filter(|value| value.is_finite()).unwrap_or_default();
    format!("{{\"position\":[{},{},{}],\"target\":[{},{},{}],\"fov\":{}}}", number(0), number(1), number(2), number(3), number(4), number(5), if number(6) > 0.0 { number(6) } else { FIELD_OF_VIEW })
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
