//! 🎯️ Robust planar `orient2d` and `incircle`: a static floating-point filter with an exact expansion-arithmetic fallback, so the sign is always right. After Shewchuk, <https://www.cs.cmu.edu/~quake/robust.html>.

const EPSILON: f64 = f64::EPSILON * 0.5;
const ORIENT_BOUND: f64 = (3.0 + 16.0 * EPSILON) * EPSILON;
const INCIRCLE_BOUND: f64 = (10.0 + 96.0 * EPSILON) * EPSILON;

fn two_sum(a: f64, b: f64) -> (f64, f64) {
    let x = a + b;
    let virtual_b = x - a;
    (x, (a - (x - virtual_b)) + (b - virtual_b))
}

fn two_product(a: f64, b: f64) -> (f64, f64) {
    let x = a * b;
    (x, a.mul_add(b, -x))
}

fn grow(expansion: &[f64], b: f64) -> Vec<f64> {
    let mut out = Vec::with_capacity(expansion.len() + 1);
    let mut carry = b;
    for &component in expansion {
        let (sum, error) = two_sum(carry, component);
        carry = sum;
        if error != 0.0 {
            out.push(error);
        }
    }
    if carry != 0.0 || out.is_empty() {
        out.push(carry);
    }
    out
}

fn add(a: &[f64], b: &[f64]) -> Vec<f64> {
    b.iter().fold(a.to_vec(), |acc, &component| grow(&acc, component))
}

fn negate(a: &[f64]) -> Vec<f64> {
    a.iter().map(|component| -component).collect()
}

fn multiply(a: &[f64], b: &[f64]) -> Vec<f64> {
    let mut acc = vec![0.0];
    for &x in a {
        for &y in b {
            let (high, low) = two_product(x, y);
            acc = grow(&grow(&acc, low), high);
        }
    }
    acc
}

fn difference(a: f64, b: f64) -> Vec<f64> {
    let (high, low) = two_sum(a, -b);
    vec![low, high]
}

fn sign_value(expansion: &[f64]) -> f64 {
    expansion.iter().rev().copied().find(|component| *component != 0.0).unwrap_or(0.0)
}

/// 🎯️ Positive when `a`, `b`, `c` turn counter-clockwise, negative when clockwise and exactly zero when collinear; the sign is exact.
pub fn orient2d(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> f64 {
    let left = (a[0] - c[0]) * (b[1] - c[1]);
    let right = (a[1] - c[1]) * (b[0] - c[0]);
    let det = left - right;
    let sum = if left > 0.0 {
        if right <= 0.0 {
            return det;
        }
        left + right
    } else if left < 0.0 {
        if right >= 0.0 {
            return det;
        }
        -left - right
    } else {
        return det;
    };
    let bound = ORIENT_BOUND * sum;
    if det >= bound || -det >= bound {
        return det;
    }
    let (acx, bcy, acy, bcx) = (difference(a[0], c[0]), difference(b[1], c[1]), difference(a[1], c[1]), difference(b[0], c[0]));
    sign_value(&add(&multiply(&acx, &bcy), &negate(&multiply(&acy, &bcx))))
}

/// 🎯️ Positive when `d` lies strictly inside the circle through the counter-clockwise `a`, `b`, `c`, negative when outside and exactly zero when on it; the sign is exact.
pub fn incircle(a: [f64; 2], b: [f64; 2], c: [f64; 2], d: [f64; 2]) -> f64 {
    let (adx, ady, bdx, bdy, cdx, cdy) = (a[0] - d[0], a[1] - d[1], b[0] - d[0], b[1] - d[1], c[0] - d[0], c[1] - d[1]);
    let (alift, blift, clift) = (adx * adx + ady * ady, bdx * bdx + bdy * bdy, cdx * cdx + cdy * cdy);
    let det = alift * (bdx * cdy - cdx * bdy) + blift * (cdx * ady - adx * cdy) + clift * (adx * bdy - bdx * ady);
    let permanent = ((bdx * cdy).abs() + (cdx * bdy).abs()) * alift + ((cdx * ady).abs() + (adx * cdy).abs()) * blift + ((adx * bdy).abs() + (bdx * ady).abs()) * clift;
    let bound = INCIRCLE_BOUND * permanent;
    if det > bound || -det > bound {
        return det;
    }
    let (ax, ay, bx, by, cx, cy) = (difference(a[0], d[0]), difference(a[1], d[1]), difference(b[0], d[0]), difference(b[1], d[1]), difference(c[0], d[0]), difference(c[1], d[1]));
    let lift = |x: &[f64], y: &[f64]| add(&multiply(x, x), &multiply(y, y));
    let cross = |px: &[f64], py: &[f64], qx: &[f64], qy: &[f64]| add(&multiply(px, qy), &negate(&multiply(qx, py)));
    let term_a = multiply(&lift(&ax, &ay), &cross(&bx, &by, &cx, &cy));
    let term_b = multiply(&lift(&bx, &by), &cross(&cx, &cy, &ax, &ay));
    let term_c = multiply(&lift(&cx, &cy), &cross(&ax, &ay, &bx, &by));
    sign_value(&add(&add(&term_a, &term_b), &term_c))
}
