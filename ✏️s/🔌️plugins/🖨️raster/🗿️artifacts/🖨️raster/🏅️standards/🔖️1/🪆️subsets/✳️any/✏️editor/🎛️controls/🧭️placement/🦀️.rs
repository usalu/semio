//! 🧭️ What the numeric transform fields add to a plain decomposition edit: a pivot that stays in place, kept
//! proportions and a relative vertical skew. Affines are `[a, b, c, d, x, y]` as in
//! [SVG](https://developer.mozilla.org/en-US/docs/Web/SVG/Attribute/transform#matrix).

/// 🧱️ A layer placement in parent coordinates.
pub type Affine = [f64; 6];

/// 📍️ The layer-local point a pivot preset names on a `width` by `height` layer centred on its origin.
pub fn pivot_point(preset: &str, width: f64, height: f64) -> Option<[f64; 2]> {
    let (x, y): (f64, f64) = match preset {
        "topLeft" => (-1.0, -1.0),
        "top" => (0.0, -1.0),
        "topRight" => (1.0, -1.0),
        "left" => (-1.0, 0.0),
        "center" => (0.0, 0.0),
        "right" => (1.0, 0.0),
        "bottomLeft" => (-1.0, 1.0),
        "bottom" => (0.0, 1.0),
        "bottomRight" => (1.0, 1.0),
        _ => return None,
    };
    Some([x * width / 2.0, y * height / 2.0])
}

/// 🔗️ `next` with the other axis scaled by the same factor as the one `field` rewrote.
pub fn proportional(previous: Affine, next: Affine, field: &str) -> Affine {
    let (edited, partner) = match field {
        "transformScaleX" => (0, 2),
        "transformScaleY" => (2, 0),
        _ => return next,
    };
    let length = previous[edited] * previous[edited] + previous[edited + 1] * previous[edited + 1];
    if length == 0.0 {
        return next;
    }
    let ratio = (next[edited] * previous[edited] + next[edited + 1] * previous[edited + 1]) / length;
    let mut result = next;
    result[partner] *= ratio;
    result[partner + 1] *= ratio;
    result
}

/// 📌️ `next` moved so `pivot` lands where `previous` put it.
pub fn pinned(previous: Affine, next: Affine, pivot: [f64; 2]) -> Affine {
    let [x, y] = pivot;
    let mut result = next;
    result[4] = previous[0] * x + previous[2] * y + previous[4] - next[0] * x - next[2] * y;
    result[5] = previous[1] * x + previous[3] * y + previous[5] - next[1] * x - next[3] * y;
    result
}

/// 📐️ `previous` skewed vertically by `degrees` in parent coordinates; `None` at or beyond 89 degrees.
pub fn skewed_vertically(previous: Affine, degrees: f64) -> Option<Affine> {
    if !degrees.is_finite() || degrees.abs() >= 89.0 {
        return None;
    }
    let slope = degrees.to_radians().tan();
    let [a, b, c, d, x, y] = previous;
    Some([a, b + slope * a, c, d + slope * c, x, y])
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
