//! 🎚️ Filter kernels and the one rule that turns premultiplied sums back into straight RGBA8.
use crate::geometry::sin_cos_degrees;
use crate::schema::Filter;

pub(crate) fn support(filter: Filter) -> f64 {
    match filter {
        Filter::Nearest => 0.5,
        Filter::Bilinear => 1.0,
        Filter::Bicubic => 2.0,
        Filter::Lanczos3 => 3.0,
    }
}

fn sinc(t: f64) -> f64 {
    if t == 0.0 {
        return 1.0;
    }
    sin_cos_degrees(180.0 * t).0 / (std::f64::consts::PI * t)
}

pub(crate) fn weight(filter: Filter, offset: f64) -> f64 {
    let x = offset.abs();
    if x >= support(filter) {
        return 0.0;
    }
    match filter {
        Filter::Nearest => 1.0,
        Filter::Bilinear => 1.0 - x,
        Filter::Bicubic if x < 1.0 => (1.5 * x - 2.5) * x * x + 1.0,
        Filter::Bicubic => ((-0.5 * x + 2.5) * x - 4.0) * x + 2.0,
        Filter::Lanczos3 => sinc(x) * sinc(x / 3.0),
    }
}

pub(crate) fn byte(value: f64) -> u8 {
    value.clamp(0.0, 255.0).round() as u8
}

/// 🫥️ `sum` holds colour times alpha times weight and alpha times weight; transparent results are all zero.
pub(crate) fn resolve(sum: [f64; 4], total: f64) -> [u8; 4] {
    if sum[3] <= 0.0 {
        return [0; 4];
    }
    let alpha = byte(sum[3] / total);
    if alpha == 0 {
        return [0; 4];
    }
    [byte(sum[0] / sum[3]), byte(sum[1] / sum[3]), byte(sum[2] / sum[3]), alpha]
}
