//! 🧭️ A pattern's tile transform `[a, b, c, d, e, f]` (SVG order) as the fields a person edits: move, rotate, skew, scale; twin of `🟦️.ts`.

/// 🧭️ Translate by `x`, `y`, then rotate by `angle`, then skew along x by `skew`, then scale. Angles are degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PatternPlacement {
    pub x: f64,
    pub y: f64,
    pub angle: f64,
    pub skew: f64,
    pub scale_x: f64,
    pub scale_y: f64,
}

/// ✍️ The transform of a placement; `None` for a value that is not finite, a zero scale or a skew of 90 degrees or more.
pub fn compose_pattern_transform(placement: PatternPlacement) -> Option<[f64; 6]> {
    let PatternPlacement { x, y, angle, skew, scale_x, scale_y } = placement;
    if ![x, y, angle, skew, scale_x, scale_y].iter().all(|value| value.is_finite()) || scale_x == 0.0 || scale_y == 0.0 || skew.abs() >= 90.0 {
        return None;
    }
    let (sine, cosine) = angle.to_radians().sin_cos();
    let shear = skew.to_radians().tan() * scale_y;
    Some([cosine * scale_x, sine * scale_x, cosine * shear - sine * scale_y, sine * shear + cosine * scale_y, x, y])
}

/// 👁️ The placement of an invertible finite transform; a mirrored tile reads as a negative `scale_y`.
pub fn decompose_pattern_transform(transform: [f64; 6]) -> Option<PatternPlacement> {
    let [a, b, c, d, x, y] = transform;
    let scale_x = a.hypot(b);
    if !transform.iter().all(|value| value.is_finite()) || scale_x == 0.0 {
        return None;
    }
    let (sine, cosine) = (b / scale_x, a / scale_x);
    let scale_y = cosine * d - sine * c;
    if scale_y == 0.0 {
        return None;
    }
    let skew = ((cosine * c + sine * d) / scale_y).atan().to_degrees();
    Some(PatternPlacement { x, y, angle: b.atan2(a).to_degrees(), skew, scale_x, scale_y })
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
