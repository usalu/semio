//! 🎀️ Turns an authored rational spline trim into a bounded polyline using exact Bézier subdivision.

use super::{Body, BrepCurve, FaceId, Surface, edge_range};
use semio_framework_3d_brep_representation::arena::CoedgeId;
use semio_framework_3d_brep_curve::{Curve2, Curve3, bezier::RationalBezier3, bspline::KnotVector, curve_ops::bezier_spans_within};
use semio_framework_3d_brep_vector::Pnt3;

const INVALID: &str = "invalid or unsupported BRep spline trim";
const LIMIT: &str = "BRep spline preview budget exceeded";

/// 📏️ Samples a clamped, positive-weight spline over its native edge range while bounding chord error.
pub fn bounded_spline_polyline(
    source: &BrepCurve, endpoints: [[f64; 3]; 2], closed: bool, tolerance: f64, deflection: f64, max_points: usize,
) -> Result<Vec<[f64; 3]>, &'static str> {
    let BrepCurve::Nurbs { control_points, weights, degree, knots } = source else { return Err(INVALID); };
    let degree = *degree as usize;
    let count = control_points.len();
    if !(1..=5).contains(&degree) || count <= degree || count > 24 || knots.len() != count + degree + 1
        || weights.len() != count || weights.iter().any(|w| !w.is_finite() || *w <= 0.0)
        || knots.iter().any(|k| !k.is_finite()) || !(2..=65).contains(&max_points)
        || !tolerance.is_finite() || tolerance <= 0.0 || !deflection.is_finite() || deflection <= 0.0
        || control_points.iter().any(|p| ![p.x, p.y, p.z].into_iter().all(f64::is_finite))
    {
        return Err(INVALID);
    }
    let lo = knots[degree];
    let hi = knots[count];
    let span = hi - lo;
    if !span.is_finite() || span <= 0.0 || knots[..=degree].iter().any(|k| *k != lo)
        || knots[count..].iter().any(|k| *k != hi) { return Err(INVALID); }
    let normalized: Vec<_> = knots.iter().map(|k| (k - lo) / span).collect();
    if knots.windows(2).zip(normalized.windows(2)).any(|(source, mapped)| source[0] != source[1] && mapped[1] - mapped[0] <= 1e-10) {
        return Err(INVALID);
    }
    let mut previous = 0.0;
    let mut multiplicity = 0;
    for &k in &normalized[degree + 1..count] {
        if k <= 1e-10 || k >= 1.0 - 1e-10 || k < previous { return Err(INVALID); }
        if k == previous {
            multiplicity += 1;
            if multiplicity > degree { return Err(INVALID); }
        } else {
            if k - previous <= 1e-10 { return Err(INVALID); }
            previous = k;
            multiplicity = 1;
        }
    }

    let [start, end] = endpoints.map(|[x, y, z]| Pnt3::new(x, y, z));
    let max_weight = weights.iter().copied().fold(0.0, f64::max);
    let weights: Vec<_> = weights.iter().map(|w| w / max_weight).collect();
    if weights.iter().any(|w| *w < 1e-12) { return Err(INVALID); }
    let curve = Curve3::Nurbs {
        knots: KnotVector::new(normalized, degree, count).ok_or(INVALID)?,
        controls: control_points.iter().map(|p| Pnt3::new(p.x, p.y, p.z)).collect(),
        weights,
    };
    let mut range = edge_range(&curve, start, end, closed);
    let reverse = range.1 < range.0;
    if reverse { range = (range.1, range.0); }
    if !range.0.is_finite() || !range.1.is_finite() || range.0 < 0.0 || range.1 > 1.0 || range.1 - range.0 <= 1e-10 {
        return Err(INVALID);
    }
    let boundary = [curve.eval(range.0), curve.eval(range.1)];
    let gaps = [boundary[0].distance(if reverse { end } else { start }), boundary[1].distance(if reverse { start } else { end })];
    if gaps.iter().any(|gap| !gap.is_finite() || *gap > tolerance) { return Err(INVALID); }
    let target = deflection - gaps[0].max(gaps[1]);
    if target <= 0.0 { return Err(LIMIT); }

    let spans = bezier_spans_within(&curve.to_nurbs(range), range);
    let mut points = vec![boundary[0].to_array()];
    for (s0, s1, mut segment) in spans {
        let start = range.0.max(s0);
        let end = range.1.min(s1);
        if end <= start { continue; }
        if start > s0 { segment = segment.subdivide((start - s0) / (s1 - s0)).1; }
        if end < s1 { segment = segment.subdivide((end - start) / (s1 - start)).0; }
        flatten(segment, target, max_points, 0, &mut points)?;
    }
    if points.len() <= 1 { return Err(INVALID); }
    if reverse { points.reverse(); }
    points[0] = endpoints[0];
    *points.last_mut().ok_or(INVALID)? = endpoints[1];
    Ok(points)
}

fn flatten(segment: RationalBezier3, deflection: f64, limit: usize, depth: u8, points: &mut Vec<[f64; 3]>) -> Result<(), &'static str> {
    if points.len() >= limit { return Err(LIMIT); }
    let start = segment.controls[0];
    let end = *segment.controls.last().ok_or(INVALID)?;
    let chord = end - start;
    let length2 = chord.dot(chord);
    if !length2.is_finite() { return Err(INVALID); }
    let mut maximum = 0.0_f64;
    for &control in &segment.controls {
        let t = if length2 > 0.0 { ((control - start).dot(chord) / length2).clamp(0.0, 1.0) } else { 0.0 };
        let distance = control.distance(start + chord * t);
        if !distance.is_finite() { return Err(INVALID); }
        maximum = maximum.max(distance);
    }
    if maximum <= deflection {
        points.push(end.to_array());
        return Ok(());
    }
    if depth == 16 { return Err(LIMIT); }
    let (left, right) = segment.subdivide(0.5);
    flatten(left, deflection, limit, depth + 1, points)?;
    flatten(right, deflection, limit, depth + 1, points)
}

/// 🗺️ Verifies a planar spline parameter curve by comparing its entire affine lift and parameter range.
pub fn matching_planar_spline_trim(body: &Body, face: FaceId, coedge: CoedgeId) -> Option<bool> {
    let face = body.faces.get(face)?;
    let coedge = body.coedges.get(coedge)?;
    let edge = body.edges.get(coedge.edge)?;
    let Curve3::Nurbs { knots, controls, weights } = body.curves3.get(edge.curve)? else { return Some(true); };
    let Curve2::Nurbs { knots: uv_knots, controls: uv_controls, weights: uv_weights } = body.curves2.get(coedge.pcurve?)?
        else { return Some(false); };
    let surface = body.surfaces.get(face.surface)?;
    let tolerance = edge.tol.0.max(face.tol.0);
    Some(matches!(surface, Surface::Plane { .. }) && edge.range == coedge.prange
        && knots.degree == uv_knots.degree && knots.knots == uv_knots.knots && weights == uv_weights
        && controls.len() == uv_controls.len()
        && controls.iter().zip(uv_controls).all(|(point, uv)| {
            let distance = point.distance(surface.eval(uv.x, uv.y));
            distance.is_finite() && distance <= tolerance
        }))
}
