//! ⭕️ Bounded sampling of planar conic trims with the native BRep increasing-axis convention.

use super::{BrepCurve, Refusal};
use semio_s_artifact_stdio_semio_brep_schema::schema::snapshot::body::brep_curve_to_native;

pub(super) const CHORDAL_DEFLECTION: f64 = 0.01;
pub(super) const MAX_RING_POINTS: usize = 64;

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a.into_iter().zip(b).map(|(x, y)| x * y).sum()
}

fn cross([a, b, c]: [f64; 3], [x, y, z]: [f64; 3]) -> [f64; 3] {
    [b * z - c * y, c * x - a * z, a * y - b * x]
}

fn length([x, y, z]: [f64; 3]) -> f64 { x.hypot(y).hypot(z) }

fn radial(point: [f64; 3], center: [f64; 3], axis: [f64; 3], radius: f64, tolerance: f64) -> Result<[f64; 3], Refusal> {
    let relative = std::array::from_fn(|i| point[i] - center[i]);
    let height = dot(relative, axis);
    let direction = std::array::from_fn(|i| relative[i] - height * axis[i]);
    let extent = length(direction);
    if !height.is_finite() || !extent.is_finite() || extent <= 0.0 || height.hypot(extent - radius) > tolerance {
        return Err(Refusal::Topology);
    }
    Ok(direction.map(|component| component / extent))
}

/// 🧮️ Appends a trim in traversal order, including its authored first vertex and excluding its last.
pub(super) fn append_circle(
    points: &mut Vec<[f64; 3]>,
    center: [f64; 3],
    axis: [f64; 3],
    radius: f64,
    tolerance: f64,
    start: [f64; 3],
    end: [f64; 3],
    closed: bool,
    forward: bool,
) -> Result<(), Refusal> {
    let axis_length = length(axis);
    if !axis_length.is_finite() || axis_length <= 0.0 || !radius.is_finite() || radius <= 0.0 {
        return Err(Refusal::Topology);
    }
    let axis = axis.map(|component| component / axis_length);
    let u = radial(start, center, axis, radius, tolerance)?;
    let v = cross(axis, u);
    let end_radial = radial(end, center, axis, radius, tolerance)?;
    let sweep = increasing_sweep(0.0, dot(v, end_radial).atan2(dot(u, end_radial)), closed)?;
    append_span(points, start, end, forward, sweep, radius, |angle| {
        let (sin, cos) = angle.sin_cos();
        std::array::from_fn(|i| center[i] + radius * (cos * u[i] + sin * v[i]))
    })
}

/// 🧮️ Samples the exact ellipse frame reconstructed by the native snapshot codec.
pub(super) fn append_ellipse(
    points: &mut Vec<[f64; 3]>,
    curve: &BrepCurve,
    tolerance: f64,
    [start, end]: [[f64; 3]; 2],
    closed: bool,
    forward: bool,
) -> Result<(), Refusal> {
    let BrepCurve::Ellipse { center, axis, radius_major, radius_minor } = curve else { return Err(Refusal::Topology); };
    let center = [center.x, center.y, center.z];
    let axis = [axis.x, axis.y, axis.z];
    let extent = length(axis);
    let (major, minor) = (*radius_major, *radius_minor);
    if !extent.is_finite() || extent <= 0.0 || !major.is_finite() || !minor.is_finite()
        || minor <= 0.0 || major < minor || center.iter().any(|value| !value.is_finite())
    {
        return Err(Refusal::Topology);
    }
    let axis = axis.map(|component| component / extent);
    let curve = brep_curve_to_native(curve);
    let origin_zero = curve.eval(0.0).to_array();
    let origin_quarter = curve.eval(std::f64::consts::FRAC_PI_2).to_array();
    let u = std::array::from_fn(|i| (origin_zero[i] - center[i]) / major);
    let v = std::array::from_fn(|i| (origin_quarter[i] - center[i]) / minor);
    if [length(u) - 1.0, length(v) - 1.0, dot(u, v), dot(u, axis), dot(v, axis)]
        .iter().any(|component| !component.is_finite() || component.abs() > 1e-8)
    {
        return Err(Refusal::Topology);
    }
    let parameter = |point: [f64; 3]| {
        let offset = std::array::from_fn(|i| point[i] - center[i]);
        let angle = (dot(offset, v) / minor).atan2(dot(offset, u) / major);
        let on_curve = curve.eval(angle).to_array();
        let gap = length(std::array::from_fn(|i| point[i] - on_curve[i]));
        if !gap.is_finite() || gap > tolerance { return Err(Refusal::Topology); }
        Ok(angle)
    };
    let origin = parameter(start)?;
    let sweep = increasing_sweep(origin, parameter(end)?, closed)?;
    append_span(points, start, end, forward, sweep, major, |angle| curve.eval(origin + angle).to_array())
}

fn increasing_sweep(origin: f64, end: f64, closed: bool) -> Result<f64, Refusal> {
    if closed { return Ok(std::f64::consts::TAU); }
    let sweep = (end - origin).rem_euclid(std::f64::consts::TAU);
    if sweep <= 0.0 || sweep >= std::f64::consts::TAU || !sweep.is_finite() { return Err(Refusal::Topology); }
    Ok(sweep)
}

fn append_span(
    points: &mut Vec<[f64; 3]>, start: [f64; 3], end: [f64; 3], forward: bool, sweep: f64, radius: f64,
    evaluate: impl Fn(f64) -> [f64; 3],
) -> Result<(), Refusal> {
    let max_angle = (4.0 * (CHORDAL_DEFLECTION / radius / 2.0).sqrt().min(1.0).asin()).min(std::f64::consts::FRAC_PI_2);
    let divisions = (sweep / max_angle).ceil();
    if !divisions.is_finite() || divisions > MAX_RING_POINTS.saturating_sub(points.len()) as f64 {
        return Err(Refusal::Topology);
    }
    let divisions = divisions as usize;
    points.push(if forward { start } else { end });
    for index in 1..divisions {
        let sample = if forward { index } else { divisions - index };
        points.push(evaluate(sweep * sample as f64 / divisions as f64));
    }
    Ok(())
}
