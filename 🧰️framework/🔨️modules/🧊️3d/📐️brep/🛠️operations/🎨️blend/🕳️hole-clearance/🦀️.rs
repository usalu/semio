//! 🕳️ Proves that the holes and pockets of a solid stay clear of every blended region, so a blend may
//! carry them over unchanged. See [`super`].

use super::*;
use semio_framework_3d_brep_representation::arena::LoopId;

/// 🕳️ How far a hole edge must keep from a blended region.
const CLEARANCE: f64 = 1e-7;

/// 🕳️ Every edge of the solid's holes and pockets: the inner loops and the faces reached from them
/// without crossing a face that has a hole. A selected edge on an inner loop, or a curved hole face
/// whose boundary does not bound its own extent, is refused.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn hole_feature_edges(body: &Body, solid_faces: &BTreeSet<FaceId>, selected: &BTreeSet<EdgeId>) -> Result<Vec<EdgeId>, KernelError> {
    let ring_edges = |ring: LoopId| body.loop_coedges(ring).into_iter().filter_map(|c| body.coedges.get(c).map(|c| c.edge)).collect::<Vec<_>>();
    let inners: Vec<LoopId> = solid_faces.iter().filter_map(|&f| body.faces.get(f)).flat_map(|f| f.inners.iter().copied()).collect();
    let mut edges: BTreeSet<EdgeId> = inners.into_iter().flat_map(ring_edges).collect();
    if selected.iter().any(|edge| edges.contains(edge)) {
        return Err(BlendRefusal::HoleRim.into());
    }
    let mut open: Vec<FaceId> = solid_faces.iter().copied().filter(|&f| body.faces.get(f).is_some_and(|f| f.inners.is_empty())).collect();
    loop {
        let mut remaining = Vec::with_capacity(open.len());
        for &face in &open {
            let boundary: Vec<EdgeId> = body.face_coedges(face).into_iter().filter_map(|c| body.coedges.get(c).map(|c| c.edge)).collect();
            if !boundary.iter().any(|edge| edges.contains(edge)) {
                remaining.push(face);
                continue;
            }
            let surface = body.faces.get(face).and_then(|f| body.surfaces.get(f.surface)).ok_or_else(|| KernelError::MissingEntity("surface".into()))?;
            if !matches!(surface, Surface::Plane { .. } | Surface::Cylinder { .. } | Surface::Cone { .. }) {
                return Err(BlendRefusal::HoleSurface.into());
            }
            edges.extend(boundary);
        }
        if remaining.len() == open.len() {
            return Ok(edges.into_iter().collect());
        }
        open = remaining;
    }
}

/// 🕳️ The smallest signed distance of a curve from the plane through `origin` with unit `normal`, or a
/// lower bound of it.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn lowest(curve: &Curve3, range: (f64, f64), origin: Pnt3, normal: Vec3) -> f64 {
    let height = |p: Pnt3| (p - origin).dot(normal);
    match curve {
        Curve3::Line { .. } => height(curve.eval(range.0)).min(height(curve.eval(range.1))),
        Curve3::Circle { frame, radius } => height(frame.origin) - radius * frame.x.dot(normal).hypot(frame.y.dot(normal)),
        Curve3::Ellipse { frame, major_radius, minor_radius } => height(frame.origin) - (major_radius * frame.x.dot(normal)).hypot(minor_radius * frame.y.dot(normal)),
        Curve3::Nurbs { controls, .. } => controls.iter().map(|&p| height(p)).fold(f64::INFINITY, f64::min),
    }
}

/// 🕳️ The largest distance of a curve from the axis through `center` with unit direction `axis`, or an
/// upper bound of it.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn widest(curve: &Curve3, range: (f64, f64), center: Pnt3, axis: Vec3) -> f64 {
    let radial = |p: Pnt3| {
        let offset = p - center;
        (offset - axis * offset.dot(axis)).norm()
    };
    match curve {
        Curve3::Line { .. } => radial(curve.eval(range.0)).max(radial(curve.eval(range.1))),
        Curve3::Circle { frame, radius } => radial(frame.origin) + radius,
        Curve3::Ellipse { frame, major_radius, .. } => radial(frame.origin) + major_radius,
        Curve3::Nurbs { controls, .. } => controls.iter().map(|&p| radial(p)).fold(0.0, f64::max),
    }
}

/// 🕳️ Refuses a blend whose removed region a hole edge reaches. Between two planes that region lies
/// behind the plane through both tangency lines; at a cap it is the ring outside the cap's tangency
/// circle and above the lateral one. Edges at a blended vertex are trimmed by the corner instead.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn require_hole_clearance(body: &Body, patch: &Patch, hole_edges: &[EdgeId], reached: &BTreeSet<VertexId>) -> Result<(), KernelError> {
    let mut holes = Vec::new();
    for &id in hole_edges {
        let edge = body.edges.get(id).ok_or_else(|| KernelError::MissingEntity("edge".into()))?;
        if reached.contains(&edge.v0) || reached.contains(&edge.v1) {
            continue;
        }
        holes.push((body.curves3.get(edge.curve).ok_or_else(|| KernelError::MissingEntity("curve".into()))?, edge.range));
    }
    if holes.is_empty() || (!patch.closed && (patch.run[0].1 - patch.run[0].0).abs() <= WELD) {
        return Ok(());
    }
    let clear = if patch.closed {
        let (plane, (_, normal)) = match face_plane(body, patch.faces[0]) {
            Ok(plane) => (0, plane),
            Err(_) => (1, face_plane(body, patch.faces[1])?),
        };
        let (Curve3::Circle { frame: cap, radius }, Curve3::Circle { frame: lateral, .. }) = (patch.tangency(plane), patch.tangency(1 - plane)) else {
            return Err(BlendRefusal::HoleSurface.into());
        };
        let depth = (cap.origin - lateral.origin).dot(normal);
        holes.iter().all(|&(curve, range)| widest(curve, range, cap.origin, normal) < radius - CLEARANCE || lowest(curve, range, cap.origin, -normal) > depth + CLEARANCE)
    } else if !matches!(patch.tangency(0), Curve3::Line { .. }) {
        return Err(BlendRefusal::HoleInBlendRegion.into());
    } else {
        let first = patch.tangency(0);
        let (a, b) = (first.eval(patch.run[0].0), first.eval(patch.run[0].1));
        let c = patch.tangency(1).eval(patch.run[1].0);
        let entity = body.edges.get(patch.edge).ok_or_else(|| KernelError::MissingEntity("edge".into()))?;
        let middle = body.curves3.get(entity.curve).ok_or_else(|| KernelError::MissingEntity("curve".into()))?.eval(0.5 * (entity.range.0 + entity.range.1));
        let normal = unit((b - a).cross(c - a), "blend chord plane")?;
        let inward = if (middle - a).dot(normal) > 0.0 { -normal } else { normal };
        holes.iter().all(|&(curve, range)| lowest(curve, range, a, inward) > CLEARANCE)
    };
    if clear { Ok(()) } else { Err(BlendRefusal::HoleInBlendRegion.into()) }
}
