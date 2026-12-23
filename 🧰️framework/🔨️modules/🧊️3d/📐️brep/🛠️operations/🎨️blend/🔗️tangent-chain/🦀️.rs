//! 🔗️ Tangent chains: the edges that continue a selected edge without a kink. See [`super`].

use super::*;

/// 📐️ The largest sine of the angle between two directions taken as one.
const TANGENT: f64 = 1e-6;

/// 🧭️ The unit direction in which `edge` leaves `vertex`.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn leaving(body: &Body, edge: EdgeId, vertex: VertexId) -> Option<Vec3> {
    let entity = body.edges.get(edge)?;
    let curve = body.curves3.get(entity.curve)?;
    let sense = (entity.range.1 - entity.range.0).signum();
    let tangent = if entity.v0 == vertex {
        curve.d1(entity.range.0) * sense
    } else if entity.v1 == vertex {
        -(curve.d1(entity.range.1) * sense)
    } else {
        return None;
    };
    tangent.normalized()
}

/// 🔪️ Whether the two faces of `edge` meet at an angle, so that there is something to blend.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn sharp(body: &Body, solid_faces: &BTreeSet<FaceId>, edge: EdgeId) -> bool {
    let faces = edge_faces(body, solid_faces, edge);
    let Some(entity) = body.edges.get(edge) else { return false };
    let Some(curve) = body.curves3.get(entity.curve) else { return false };
    let middle = curve.eval(0.5 * (entity.range.0 + entity.range.1));
    match faces.as_slice() {
        &[first, second] => matches!((outward_normal_at(body, first, middle), outward_normal_at(body, second, middle)), (Ok(a), Ok(b)) if a.cross(b).norm() > TANGENT),
        _ => false,
    }
}

/// 🔗️ `edges` of `solid` together with every sharp outer edge that runs tangentially out of them, and
/// how many were added. A vertex with two tangential continuations ends the chain.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn tangent_chain(body: &Body, solid: SolidId, edges: &[EdgeId]) -> Result<(Vec<EdgeId>, usize), KernelError> {
    let record = body.solids.get(solid).ok_or_else(|| KernelError::MissingEntity("solid".into()))?;
    let solid_faces: BTreeSet<FaceId> = body.shell_faces(record.outer).into_iter().collect();
    let mut at: BTreeMap<VertexId, BTreeSet<EdgeId>> = BTreeMap::new();
    for coedge in solid_faces.iter().flat_map(|&face| body.face_coedges(face)) {
        let Some(edge) = body.coedges.get(coedge).map(|c| c.edge) else { continue };
        let Some(entity) = body.edges.get(edge) else { continue };
        if entity.v0 != entity.v1 {
            at.entry(entity.v0).or_default().insert(edge);
            at.entry(entity.v1).or_default().insert(edge);
        }
    }
    let mut chain: BTreeSet<EdgeId> = edges.iter().copied().collect();
    let requested = chain.len();
    let mut open: Vec<EdgeId> = chain.iter().copied().collect();
    while let Some(edge) = open.pop() {
        let Some(entity) = body.edges.get(edge) else { continue };
        for vertex in [entity.v0, entity.v1] {
            let (Some(here), Some(away)) = (at.get(&vertex), leaving(body, edge, vertex)) else { continue };
            if !here.contains(&edge) {
                continue;
            }
            let mut next = here.iter().copied().filter(|&other| {
                other != edge && leaving(body, other, vertex).is_some_and(|direction| direction.dot(away) < 0.0 && direction.cross(away).norm() <= TANGENT) && sharp(body, &solid_faces, other)
            });
            if let (Some(other), None) = (next.next(), next.next()) {
                if chain.insert(other) {
                    open.push(other);
                }
            }
        }
    }
    let added = chain.len() - requested;
    Ok((chain.into_iter().collect(), added))
}
