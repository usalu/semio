//! ⚪️ The exact corner of variable-radius fillets: a ball tangent to all three faces that every one of the
//! three canal cones also contains. Each cone touches it along a circle of constant cone height, so the
//! corner face is that ball's piece between three small circles, tangent to all three blends. See
//! [`super`] and https://en.wikipedia.org/wiki/Canal_surface.

use super::*;

/// 📐️ The largest relative difference of two values taken as one.
const SAME: f64 = 1e-9;

/// ⚪️ Whether the three edges `here`, running `r0 → r1` from their own start, rest on one common ball at
/// `vertex`: all three start there or all three end there, between planar faces, and the ball of radius
/// `ρ` sits `λρ` along each edge with one `λ / length` for all, so that each radius law passes through `ρ`.
/// Corners too sharp for the ball face to stay clear of its sphere's poles are left out.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn shares_ball(body: &Body, solid_faces: &BTreeSet<FaceId>, vertex: VertexId, here: &[EdgeId], r0: f64, r1: f64) -> bool {
    if here.len() != 3 {
        return false;
    }
    let faces: BTreeSet<FaceId> = here.iter().flat_map(|&edge| edge_faces(body, solid_faces, edge)).collect();
    let normals: Vec<Vec3> = faces.iter().filter_map(|&face| face_plane(body, face).ok().map(|(_, normal)| normal)).collect();
    let &[a, b, c] = normals.as_slice() else { return false };
    let volume = a.dot(b.cross(c));
    if faces.len() != 3 || volume.abs() <= DIR_EPS {
        return false;
    }
    let Some(middle) = (a + b + c).normalized() else { return false };
    if [a, b, c].iter().any(|normal| normal.dot(middle) <= 0.5) {
        return false;
    }
    let offset = -(b.cross(c) + c.cross(a) + a.cross(b)) * (1.0 / volume);
    let mut shared: Option<(bool, f64)> = None;
    here.iter().all(|&edge| {
        let Some(entity) = body.edges.get(edge) else { return false };
        if !matches!(body.curves3.get(entity.curve), Some(Curve3::Line { .. })) {
            return false;
        }
        let starts = entity.v0 == vertex;
        let far = if starts { entity.v1 } else { entity.v0 };
        let (Some(from), Some(to)) = (body.vertices.get(vertex), body.vertices.get(far)) else { return false };
        let along = to.position - from.position;
        let length = along.norm();
        let station = offset.dot(along) / length;
        let rate = station / length;
        let (near, away) = if starts { (r0, r1) } else { (r1, r0) };
        let denominator = 1.0 - (away - near) * rate;
        if station <= 0.0 || denominator <= DIR_EPS || near / denominator * station >= length {
            return false;
        }
        let (first_starts, first_rate) = *shared.get_or_insert((starts, rate));
        first_starts == starts && (rate - first_rate).abs() <= SAME * first_rate.abs()
    })
}

/// ⚪️ The ball through the three corner points that touches the faces there.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn ball_surface(points: &BTreeMap<FaceId, Pnt3>, normals: &BTreeMap<FaceId, Vec3>) -> Result<Surface, KernelError> {
    let mismatch = || KernelError::Operation("blend: the three corner points do not share one rolling-ball centre".into());
    let faces: Vec<FaceId> = points.keys().copied().collect();
    let &[a, b, _] = faces.as_slice() else { return Err(mismatch()) };
    let spread = normals[&a] - normals[&b];
    let radius = (points[&a] - points[&b]).dot(spread) / spread.norm_sq();
    let center = points[&a] - normals[&a] * radius;
    if !(radius > 0.0) || faces.iter().any(|face| (center + normals[face] * radius).distance(points[face]) > WELD) {
        return Err(mismatch());
    }
    let x = unit(faces.iter().fold(Vec3::ZERO, |sum, face| sum + normals[face]), "corner direction")?;
    let z = unit(x.cross(normals[&a]), "corner axis")?;
    Ok(Surface::Sphere { frame: Frame3 { origin: center, x, y: z.cross(x), z }, radius })
}
