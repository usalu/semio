//! 📐️ Platform independent sine, cosine and arctangent: the same bits on native and wasm, which the
//! system maths library does not promise.

#![allow(clippy::excessive_precision)]

use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};

const SIN: [f64; 6] = [-1.66666666666666324348e-01, 8.33333333332248946124e-03, -1.98412698298579493134e-04, 2.75573137070700676789e-06, -2.50507602534068634195e-08, 1.58969099521155010221e-10];
const COS: [f64; 6] = [4.16666666666666019037e-02, -1.38888888888741095749e-03, 2.48015872894767294178e-05, -2.75573143513906633035e-07, 2.08757232129817482790e-09, -1.13596475577881948265e-11];
const PI_2_LO: f64 = 6.123_233_995_736_766e-17;

fn kernel(x: f64) -> (f64, f64) {
    let z = x * x;
    let sine = x + x * z * (SIN[0] + z * (SIN[1] + z * (SIN[2] + z * (SIN[3] + z * (SIN[4] + z * SIN[5])))));
    let cosine = 1.0 - 0.5 * z + z * z * (COS[0] + z * (COS[1] + z * (COS[2] + z * (COS[3] + z * (COS[4] + z * COS[5])))));
    (sine, cosine)
}

/// 🌀️ `(sin, cos)` of an angle in radians; exact for multiples of a quarter turn.
pub fn sin_cos(angle: f64) -> (f64, f64) {
    let quarter = (angle / FRAC_PI_2).round();
    let mut rest = (angle - quarter * FRAC_PI_2) - quarter * PI_2_LO;
    if rest.abs() < 4e-15 * (1.0 + quarter.abs()) {
        rest = 0.0;
    }
    let (s, c) = kernel(rest);
    match (quarter as i64).rem_euclid(4) {
        0 => (s, c),
        1 => (c, -s),
        2 => (-s, -c),
        _ => (-c, s),
    }
}

/// 🧭️ Angle of the vector `(x, y)` in radians, in `(-π, π]`.
pub fn atan2(y: f64, x: f64) -> f64 {
    if x == 0.0 && y == 0.0 {
        return 0.0;
    }
    let (ax, ay) = (x.abs(), y.abs());
    let ratio = ax.min(ay) / ax.max(ay);
    let mut angle = atan_unit(ratio);
    if ay > ax {
        angle = FRAC_PI_2 - angle;
    }
    if x < 0.0 {
        angle = PI - angle;
    }
    if y < 0.0 {
        -angle
    } else {
        angle
    }
}

fn atan_unit(x: f64) -> f64 {
    let (offset, t) = if x > 0.414_213_562_373_095_03 { (FRAC_PI_4, (x - 1.0) / (x + 1.0)) } else { (0.0, x) };
    let t2 = t * t;
    let mut term = t;
    let mut sum = t;
    let mut n = 1.0;
    while n < 45.0 {
        n += 2.0;
        term *= -t2;
        sum += term / n;
    }
    offset + sum
}
