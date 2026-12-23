//! 📐️ Exact matrices from numeric controls, destination bounds and canvas anchors.
use crate::schema::{Anchor, Matrix, Rect, ResampleError, TransformControls, MAXIMUM_PIXELS, MAXIMUM_SIDE};

/// 📐️ Sine and cosine of degrees from basic operations only: exact quarter turns, then Taylor series within ±45°.
pub fn sin_cos_degrees(degrees: f64) -> (f64, f64) {
    let turn = degrees % 360.0;
    let quarter = (turn / 90.0 + 0.5).floor();
    let r = (turn - quarter * 90.0) * (std::f64::consts::PI / 180.0);
    let z = r * r;
    let s = r * (1.0 - z / 6.0 * (1.0 - z / 20.0 * (1.0 - z / 42.0 * (1.0 - z / 72.0 * (1.0 - z / 110.0 * (1.0 - z / 156.0 * (1.0 - z / 210.0 * (1.0 - z / 272.0))))))));
    let c = 1.0 - z / 2.0 * (1.0 - z / 12.0 * (1.0 - z / 30.0 * (1.0 - z / 56.0 * (1.0 - z / 90.0 * (1.0 - z / 132.0 * (1.0 - z / 182.0 * (1.0 - z / 240.0)))))));
    match (quarter as i64).rem_euclid(4) {
        0 => (s, c),
        1 => (c, -s),
        2 => (-s, -c),
        _ => (-c, s),
    }
}

/// 🔒️ Whether the linear part only swaps and mirrors axes.
pub(crate) fn permutes(m: Matrix) -> bool {
    let unit = |v: f64| v == 1.0 || v == -1.0;
    (unit(m[0]) && unit(m[3]) && m[1] == 0.0 && m[2] == 0.0) || (unit(m[1]) && unit(m[2]) && m[0] == 0.0 && m[3] == 0.0)
}

/// 🎛️ Composes the source to destination matrix. A quarter turn or flip lands on whole pixels, so it stays exact.
pub fn compose(controls: &TransformControls) -> Result<Matrix, ResampleError> {
    let c = controls;
    let within = |v: f64, limit: f64| v.is_finite() && v.abs() <= limit;
    let scales = |v: f64| within(v, 1000.0) && v.abs() >= 0.001;
    if ![c.pivot_x, c.pivot_y, c.translate_x, c.translate_y].iter().all(|v| within(*v, 1e6)) || !scales(c.scale_x) || !scales(c.scale_y) || !within(c.rotation_degrees, 36000.0) || !within(c.skew_x_degrees, 85.0) || !within(c.skew_y_degrees, 85.0) {
        return Err(ResampleError::Matrix);
    }
    let mut sx = c.scale_x;
    let mut sy = if !c.constrain_proportions { c.scale_y } else if c.scale_y < 0.0 { -sx.abs() } else { sx.abs() };
    if c.flip_horizontal {
        sx = -sx;
    }
    if c.flip_vertical {
        sy = -sy;
    }
    let tangent = |degrees: f64| {
        let (s, c) = sin_cos_degrees(degrees);
        s / c
    };
    let (kx, ky) = (tangent(c.skew_x_degrees), tangent(c.skew_y_degrees));
    let (s, co) = sin_cos_degrees(c.rotation_degrees);
    let (a0, b0, c0, d0) = (sx, ky * sx, kx * sy, sy);
    let (a, b, cc, d) = (co * a0 - s * b0, s * a0 + co * b0, co * c0 - s * d0, s * c0 + co * d0);
    let mut m = [a, b, cc, d, c.pivot_x + c.translate_x - (a * c.pivot_x + cc * c.pivot_y), c.pivot_y + c.translate_y - (b * c.pivot_x + d * c.pivot_y)];
    if permutes(m) && !(a == 1.0 && d == 1.0) {
        m[4] = (m[4] + 0.5).floor();
        m[5] = (m[5] + 0.5).floor();
    }
    let m = m.map(|v| v + 0.0);
    if (a * d - b * cc).abs() < 1e-6 {
        return Err(ResampleError::Matrix);
    }
    Ok(m)
}

/// 🔄️ The destination to source matrix.
pub fn invert(m: Matrix) -> Result<Matrix, ResampleError> {
    let [a, b, c, d, e, f] = m;
    let det = a * d - b * c;
    let inverse = [d / det, -b / det, -c / det, a / det, (c * f - d * e) / det, (b * e - a * f) / det];
    if det == 0.0 || !m.iter().chain(&inverse).all(|v| v.is_finite() && v.abs() <= 1e9) {
        return Err(ResampleError::Matrix);
    }
    Ok(inverse.map(|v| v + 0.0))
}

pub(crate) fn extent(width: u32, height: u32) -> Result<(), ResampleError> {
    if width == 0 || height == 0 || width > MAXIMUM_SIDE || height > MAXIMUM_SIDE || u64::from(width) * u64::from(height) > MAXIMUM_PIXELS {
        return Err(ResampleError::Extent);
    }
    Ok(())
}

pub(crate) fn corners(m: Matrix, left: f64, top: f64, right: f64, bottom: f64) -> [f64; 4] {
    let mut out = [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
    for (x, y) in [(left, top), (right, top), (right, bottom), (left, bottom)] {
        let (u, v) = (m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]);
        out = [out[0].min(u), out[1].min(v), out[2].max(u), out[3].max(v)];
    }
    out
}

/// 🗺️ The whole-pixel rectangle that a `width` × `height` source covers after `m`.
pub fn bounds(m: Matrix, width: u32, height: u32) -> Result<Rect, ResampleError> {
    extent(width, height)?;
    invert(m)?;
    let [left, top, right, bottom] = corners(m, 0.0, 0.0, f64::from(width), f64::from(height));
    let (x, y) = ((left + 1e-7).floor(), (top + 1e-7).floor());
    let (w, h) = (((right - 1e-7).ceil() - x).max(1.0), ((bottom - 1e-7).ceil() - y).max(1.0));
    if x.abs() > 1e9 || y.abs() > 1e9 || w > f64::from(MAXIMUM_SIDE) || h > f64::from(MAXIMUM_SIDE) {
        return Err(ResampleError::Extent);
    }
    extent(w as u32, h as u32)?;
    Ok(Rect { x: x as i32, y: y as i32, width: w as u32, height: h as u32 })
}

/// ⚓️ Where the old canvas lands in the new one; an odd centred difference leaves the extra pixel right and bottom.
pub fn canvas_offset(old: (u32, u32), new: (u32, u32), anchor: Anchor) -> (i32, i32) {
    use Anchor as A;
    let column = match anchor { A::TopLeft | A::Left | A::BottomLeft => 0, A::Top | A::Center | A::Bottom => 1, A::TopRight | A::Right | A::BottomRight => 2 };
    let row = match anchor { A::TopLeft | A::Top | A::TopRight => 0, A::Left | A::Center | A::Right => 1, A::BottomLeft | A::Bottom | A::BottomRight => 2 };
    let shift = |old: u32, new: u32, place: i32| ((new as i32 - old as i32) * place).div_euclid(2);
    (shift(old.0, new.0, column), shift(old.1, new.1, row))
}

/// 🔗️ The other side that keeps the proportions of `width` × `height` when one side becomes `side`.
pub fn constrained_side(side: u32, width: u32, height: u32) -> u32 {
    ((u64::from(side) * u64::from(height) + u64::from(width) / 2) / u64::from(width.max(1))).clamp(1, u64::from(MAXIMUM_SIDE)) as u32
}
