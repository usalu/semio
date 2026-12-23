//! 🌀️ Helices as C² quintic B-splines. A helix is transcendental, so no rational spline is exact: each
//! span is the two-point Hermite quintic of position, first and second derivative, whose pointwise
//! error is at most `radius · span⁶ / 46080`, and the span angle is chosen so that this bound stays
//! within [`HELIX_TOLERANCE`].

use super::bspline::KnotVector;
use super::NurbsCurve3;
use semio_framework_3d_brep_vector::matrix::Frame3;

/// 🎚️ The largest distance between [`helix_nurbs`] and the true helix at the same angle.
pub const HELIX_TOLERANCE: f64 = 1e-7;

/// 🧱️ The most spline spans one helix may need.
pub const HELIX_MAXIMUM_SPANS: usize = 65_536;

/// 🔢️ Spans needed to keep a helix of `radius` over `turns` within [`HELIX_TOLERANCE`], at least four per
/// turn; `None` for unusable dimensions or more than [`HELIX_MAXIMUM_SPANS`].
pub fn helix_span_count(radius: f64, turns: f64) -> Option<usize> {
    let sweep = turns.abs() * std::f64::consts::TAU;
    if !(radius.is_finite() && radius > 0.0 && sweep.is_finite() && sweep > 0.0) {
        return None;
    }
    let span = (46_080.0 * HELIX_TOLERANCE / radius).powf(1.0 / 6.0).min(std::f64::consts::FRAC_PI_2);
    let spans = (sweep / span).ceil().max(1.0);
    (spans <= HELIX_MAXIMUM_SPANS as f64).then_some(spans as usize)
}

/// 🌀️ The helix about `frame.z` starting on `frame.x`, advancing `pitch` per turn; negative `turns` run
/// clockwise and against the pitch direction. The parameter is the travelled angle in `[0, |turns|·2π]`.
pub fn helix_nurbs(frame: &Frame3, radius: f64, pitch: f64, turns: f64) -> Option<NurbsCurve3> {
    helix_spline(frame, radius, pitch, turns, helix_span_count(radius, turns)?)
}

/// 🪢️ The helix of [`helix_nurbs`] in [`HELIX_MAXIMUM_SPANS`] spans, for one that needs more, together with the largest
/// distance it may then have from the true helix; `None` for unusable dimensions or spans above a quarter turn.
pub fn helix_nurbs_coarsest(frame: &Frame3, radius: f64, pitch: f64, turns: f64) -> Option<(NurbsCurve3, f64)> {
    let span = turns.abs() * std::f64::consts::TAU / HELIX_MAXIMUM_SPANS as f64;
    if !(radius.is_finite() && radius > 0.0 && span > 0.0 && span <= std::f64::consts::FRAC_PI_2) {
        return None;
    }
    Some((helix_spline(frame, radius, pitch, turns, HELIX_MAXIMUM_SPANS)?, radius * span.powi(6) / 46_080.0))
}

/// 🧵️ The quintic Hermite spline of the helix over `spans` equal angles.
fn helix_spline(frame: &Frame3, radius: f64, pitch: f64, turns: f64, spans: usize) -> Option<NurbsCurve3> {
    if !pitch.is_finite() {
        return None;
    }
    let sweep = turns * std::f64::consts::TAU;
    let step = sweep / spans as f64;
    let rise = pitch / std::f64::consts::TAU;
    let jet = |angle: f64| {
        let (sin, cos) = angle.sin_cos();
        let position = frame.origin + frame.x * (radius * cos) + frame.y * (radius * sin) + frame.z * (rise * angle);
        let velocity = frame.x * (-radius * sin) + frame.y * (radius * cos) + frame.z * rise;
        let acceleration = frame.x * (-radius * cos) + frame.y * (-radius * sin);
        (position, velocity, acceleration)
    };
    let mut controls = Vec::with_capacity(5 * spans + 1);
    let mut knots = vec![0.0; 6];
    controls.push(jet(0.0).0);
    for index in 0..spans {
        let end = if index + 1 == spans { sweep } else { step * (index + 1) as f64 };
        let (start, velocity, acceleration) = jet(step * index as f64);
        let (finish, end_velocity, end_acceleration) = jet(end);
        controls.push(start + velocity * (step / 5.0));
        controls.push(start + velocity * (2.0 * step / 5.0) + acceleration * (step * step / 20.0));
        controls.push(finish + end_velocity * (-2.0 * step / 5.0) + end_acceleration * (step * step / 20.0));
        controls.push(finish + end_velocity * (-step / 5.0));
        controls.push(finish);
        knots.extend(std::iter::repeat_n(end.abs(), if index + 1 == spans { 6 } else { 5 }));
    }
    let knots = KnotVector::new(knots, 5, controls.len())?;
    let weights = vec![1.0; controls.len()];
    Some(NurbsCurve3 { knots, controls, weights })
}
