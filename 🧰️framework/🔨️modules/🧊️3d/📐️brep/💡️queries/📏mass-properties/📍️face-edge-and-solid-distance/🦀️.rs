//! 📍️ Face, edge and solid distance: face area, edge length, and the exact solid to solid distance and overlap tests. See [`super`].

use super::*;

// #region 🔖️FaceEdge
/// 📐 Area of one face (`outer` minus `inner` loops).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn face_area(body: &Body, face: FaceId, chord_tol: f64) -> Result<f64, KernelError> {
    let Some(face_ent) = body.faces.get(face) else {
        return Err(KernelError::MissingEntity("face".into()));
    };
    let mut area = 0.0;
    if let Some(outer) = face_ent.outer {
        area += loop_area(body, face, outer, chord_tol)?;
    }
    for &inner in &face_ent.inners {
        area -= loop_area(body, face, inner, chord_tol)?;
    }
    Ok(area.abs())
}

/// 📐 Arc length of an edge over its trimmed parameter range.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn edge_length(body: &Body, edge: EdgeId) -> Result<f64, KernelError> {
    let edge_ent = body.edges.get(edge).ok_or_else(|| KernelError::MissingEntity("edge".into()))?;
    let curve = body.curves3.get(edge_ent.curve).ok_or_else(|| KernelError::MissingEntity("curve".into()))?;
    Ok(curve_ops::arc_length(curve, edge_ent.range.0, edge_ent.range.1, 1e-9))
}
// #endregion 🔖️FaceEdge

// #region 🔖️Distance
/// 📏 Minimum distance between two solid regions, `0.0` when they touch or overlap or one contains the other: exact for
/// planar-faced solids with straight edges, full spheres and a full sphere beside such a solid, otherwise the realised
/// upper bound of a [`SeparationJob`].
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn distance_solid_solid(body: &Body, a: SolidId, b: SolidId) -> Result<f64, KernelError> {
    match (full_sphere(body, a), full_sphere(body, b)) {
        (Some((ca, ra, _)), Some((cb, rb, _))) => Ok((ca.distance(cb) - ra - rb).max(0.0)),
        (Some((center, radius, _)), None) if is_polyhedron(body, b)? => ball_distance(body, center, radius, b),
        (None, Some((center, radius, _))) if is_polyhedron(body, a)? => ball_distance(body, center, radius, a),
        (None, None) if is_polyhedron(body, a)? && is_polyhedron(body, b)? => polyhedron_distance(body, a, b),
        _ => Ok(SeparationJob::new(body, SeparationOperand::solid(body, a), SeparationOperand::solid(body, b))?.run(body)?.upper),
    }
}

fn ball_distance(body: &Body, center: Pnt3, radius: f64, solid: SolidId) -> Result<f64, KernelError> {
    use semio_framework_3d_brep_representation::contract::PointClassification;
    if !matches!(crate::classification::point_in_solid(body, solid, center, 1e-9)?, PointClassification::Outside) {
        return Ok(0.0);
    }
    Ok((closest_point_on_solid(body, solid, center)?.1 - radius).max(0.0))
}

fn is_polyhedron(body: &Body, solid: SolidId) -> Result<bool, KernelError> {
    let faces = body.solid_faces(solid);
    if faces.is_empty() {
        return Err(KernelError::MissingEntity("solid has no faces".into()));
    }
    for face in faces {
        let planar = matches!(face_surface(body, face)?, Surface::Plane { .. });
        let straight = body.face_coedges(face).into_iter().all(|coedge| {
            body.coedges.get(coedge).and_then(|c| body.edges.get(c.edge)).and_then(|edge| body.curves3.get(edge.curve)).is_some_and(|curve| matches!(curve, Curve3::Line { .. }))
        });
        if !planar || !straight {
            return Ok(false);
        }
    }
    Ok(true)
}

fn polyhedron_distance(body: &Body, a: SolidId, b: SolidId) -> Result<f64, KernelError> {
    use semio_framework_3d_brep_representation::contract::PointClassification;
    let (edges_a, edges_b) = (segments(body, a)?, segments(body, b)?);
    if pierces(body, &edges_a, b)? || pierces(body, &edges_b, a)? {
        return Ok(0.0);
    }
    let mut best = f64::INFINITY;
    for (edges, other) in [(&edges_a, b), (&edges_b, a)] {
        for &(vertex, _) in edges.iter() {
            if matches!(crate::classification::point_in_solid(body, other, vertex, 1e-9)?, PointClassification::Inside) {
                return Ok(0.0);
            }
            best = best.min(closest_point_on_solid(body, other, vertex)?.1);
        }
    }
    for &(p, q) in &edges_a {
        for &(r, s) in &edges_b {
            best = best.min(segment_distance(p, q, r, s));
        }
    }
    if !best.is_finite() {
        return Err(KernelError::Operation("distance_solid_solid: no finite candidate distance found".into()));
    }
    Ok(best)
}

/// ✂️ Both directed ends of every edge, so each vertex leads one segment.
fn segments(body: &Body, solid: SolidId) -> Result<Vec<(Pnt3, Pnt3)>, KernelError> {
    let mut out = Vec::new();
    for id in solid_unique_edges(body, solid) {
        let edge = body.edges.get(id).ok_or_else(|| KernelError::MissingEntity("edge".into()))?;
        let curve = body.curves3.get(edge.curve).ok_or_else(|| KernelError::MissingEntity("curve".into()))?;
        let (start, end) = (curve.eval(edge.range.0), curve.eval(edge.range.1));
        out.extend([(start, end), (end, start)]);
    }
    Ok(out)
}

fn pierces(body: &Body, edges: &[(Pnt3, Pnt3)], solid: SolidId) -> Result<bool, KernelError> {
    for face in body.solid_faces(solid) {
        let Surface::Plane { frame } = face_surface(body, face)? else { continue };
        let Some(normal) = frame.z.normalized() else { continue };
        for &(p, q) in edges {
            let (from, to) = ((p - frame.origin).dot(normal), (q - frame.origin).dot(normal));
            if from < -1e-9 && to > 1e-9 && closest_point_on_face(body, face, p + (q - p) * (from / (from - to)))?.1 <= 1e-9 {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

fn segment_distance(p: Pnt3, q: Pnt3, r: Pnt3, s: Pnt3) -> f64 {
    let (first, second, offset) = (q - p, s - r, p - r);
    let (a, e, f) = (first.dot(first), second.dot(second), second.dot(offset));
    let (u, v) = if a <= 1e-30 {
        (0.0, if e <= 1e-30 { 0.0 } else { (f / e).clamp(0.0, 1.0) })
    } else {
        let c = first.dot(offset);
        if e <= 1e-30 {
            ((-c / a).clamp(0.0, 1.0), 0.0)
        } else {
            let b = first.dot(second);
            let denominator = a * e - b * b;
            let u = if denominator > 1e-14 * a * e { ((b * f - c * e) / denominator).clamp(0.0, 1.0) } else { 0.0 };
            let v = (b * u + f) / e;
            if v < 0.0 {
                ((-c / a).clamp(0.0, 1.0), 0.0)
            } else if v > 1.0 {
                (((b - c) / a).clamp(0.0, 1.0), 1.0)
            } else {
                (u, v)
            }
        }
    };
    (p + first * u).distance(r + second * v)
}

/// 📏 `true` when a sample point on either solid's boundary is genuinely `Inside` the other, per
/// the one authoritative classifier — not a bounding-box or sample-distance proxy for overlap.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn solids_overlap(body: &Body, a: SolidId, b: SolidId) -> Result<bool, KernelError> {
    use semio_framework_3d_brep_representation::contract::PointClassification;
    use crate::classification::point_in_solid;
    for face in body.solid_faces(a) {
        for p in face_sample_points(body, face)? {
            if matches!(point_in_solid(body, b, p, 1e-9)?, PointClassification::Inside) {
                return Ok(true);
            }
        }
    }
    for face in body.solid_faces(b) {
        for p in face_sample_points(body, face)? {
            if matches!(point_in_solid(body, a, p, 1e-9)?, PointClassification::Inside) {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn solid_unique_edges(body: &Body, solid: SolidId) -> Vec<EdgeId> {
    let mut seen = std::collections::HashSet::new();
    for face in body.solid_faces(solid) {
        for coedge in body.face_coedges(face) {
            if let Some(c) = body.coedges.get(coedge) {
                seen.insert(c.edge);
            }
        }
    }
    seen.into_iter().collect()
}
// #endregion 🔖️Distance
