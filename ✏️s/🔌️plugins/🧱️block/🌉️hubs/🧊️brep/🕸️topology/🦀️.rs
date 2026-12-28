//! 🕸️ Validates the closed, linear subset before the preview reconstructs the native body.

use super::{Refusal, SemioBrepSnapshot};
use semio_framework_3d_brep_representation::topology::Body;
use semio_s_artifact_stdio_semio_brep_schema::schema::snapshot::{BrepCoedge, BrepCurve2, BrepLoop};
use std::collections::{HashMap, HashSet};

pub(super) fn check_coedges(snapshot: &SemioBrepSnapshot, loops: &HashMap<&str, &BrepLoop>) -> Result<(), Refusal> {
    if snapshot.coedges.is_empty() { return Ok(()); }

    let mut identities = HashSet::new();
    let mut rings: HashMap<&str, Vec<&BrepCoedge>> = HashMap::new();
    for coedge in &snapshot.coedges {
        if coedge.id.is_empty() || !identities.insert(coedge.id.as_str()) || !loops.contains_key(coedge.loop_id.as_str()) {
            return Err(Refusal::Topology);
        }
        let (start, end) = coedge.prange;
        match &coedge.pcurve {
            None if start.is_finite() && end.is_finite() => (),
            Some(BrepCurve2::Line { origin, direction }) if
                [origin.x, origin.y, direction.x, direction.y, start, end].into_iter().all(f64::is_finite)
                    && direction.x.hypot(direction.y).is_finite()
                    && direction.x.hypot(direction.y) > 0.0 && start != end => (),
            _ => return Err(Refusal::Topology),
        }
        rings.entry(coedge.loop_id.as_str()).or_default().push(coedge);
    }
    for (loop_id, ring) in loops {
        let coedges = rings.get(loop_id).ok_or(Refusal::Topology)?;
        let count = ring.edges.len();
        if count == 0 || count != coedges.len() { return Err(Refusal::Topology); }
        for (index, (coedge, member)) in coedges.iter().zip(&ring.edges).enumerate() {
            if coedge.edge != member.edge || coedge.forward != member.orientation
                || coedge.next != coedges[(index + 1) % count].id
                || coedge.prev != coedges[(index + count - 1) % count].id
            {
                return Err(Refusal::Topology);
            }
        }
    }
    Ok(())
}

pub(super) fn check_closed_solids(
    snapshot: &SemioBrepSnapshot,
    loops: &HashMap<&str, &BrepLoop>,
    rings: &HashMap<&str, Vec<[f64; 3]>>,
) -> Result<(), Refusal> {
    if snapshot.solids.len() != snapshot.shells.len() { return Err(Refusal::Topology); }
    if snapshot.solids.is_empty() { return Ok(()); }

    let shells: HashMap<_, _> = snapshot.shells.iter().map(|shell| (shell.id.as_str(), shell)).collect();
    let faces: HashMap<_, _> = snapshot.faces.iter().map(|face| (face.id.as_str(), face)).collect();
    let mut used_shells = HashSet::new();
    let mut used_faces = HashSet::new();
    for solid in &snapshot.solids {
        let [outer] = solid.shells.as_slice() else { return Err(Refusal::Topology); };
        if outer.is_void || !used_shells.insert(outer.shell.as_str()) { return Err(Refusal::Topology); }
        let shell = shells.get(outer.shell.as_str()).ok_or(Refusal::Topology)?;
        if !(4..=faces.len()).contains(&shell.faces.len()) { return Err(Refusal::Topology); }

        let mut uses = HashMap::<&str, [Option<&str>; 2]>::new();
        for member in &shell.faces {
            if !member.orientation || !used_faces.insert(member.face.as_str()) { return Err(Refusal::Topology); }
            let face = faces.get(member.face.as_str()).ok_or(Refusal::Topology)?;
            let ring = loops.get(face.outer_loop.as_str()).ok_or(Refusal::Topology)?;
            for edge in &ring.edges {
                let direction = usize::from(edge.orientation == face.orientation);
                if uses.entry(edge.edge.as_str()).or_default()[direction].replace(face.id.as_str()).is_some() {
                    return Err(Refusal::Topology);
                }
            }
        }
        if uses.values().any(|pair| pair.iter().any(Option::is_none)) { return Err(Refusal::Topology); }
        let mut visited = HashSet::new();
        let mut pending = vec![shell.faces[0].face.as_str()];
        while let Some(face_id) = pending.pop() {
            if !visited.insert(face_id) { continue; }
            let face = faces.get(face_id).ok_or(Refusal::Topology)?;
            let ring = loops.get(face.outer_loop.as_str()).ok_or(Refusal::Topology)?;
            for edge in &ring.edges {
                pending.extend(uses.get(edge.edge.as_str()).ok_or(Refusal::Topology)?.iter().flatten().copied());
            }
        }
        if visited.len() != shell.faces.len() { return Err(Refusal::Topology); }
        let origin = rings.get(shell.faces[0].face.as_str()).and_then(|ring| ring.first()).ok_or(Refusal::Topology)?;
        let mut scale = 0.0_f64;
        for member in &shell.faces {
            for point in rings.get(member.face.as_str()).ok_or(Refusal::Topology)? {
                scale = scale.max((0..3).map(|axis| (point[axis] - origin[axis]).abs()).fold(0.0_f64, f64::max));
            }
        }
        if !scale.is_finite() || scale <= 0.0 { return Err(Refusal::Topology); }
        let mut volume = 0.0_f64;
        for member in &shell.faces {
            let face = faces.get(member.face.as_str()).ok_or(Refusal::Topology)?;
            let ring = rings.get(member.face.as_str()).ok_or(Refusal::Topology)?;
            volume += signed_volume(ring, origin, scale, face.orientation);
        }
        if !volume.is_finite() || volume <= 1e-12 { return Err(Refusal::Topology); }
    }
    if used_faces.len() != faces.len() { return Err(Refusal::Topology); }
    Ok(())
}

fn signed_volume(ring: &[[f64; 3]], origin: &[f64; 3], scale: f64, forward: bool) -> f64 {
    let relative = |point: &[f64; 3]| -> [f64; 3] { std::array::from_fn(|axis| (point[axis] - origin[axis]) / scale) };
    let a = relative(&ring[0]);
    let volume: f64 = ring[1..].windows(2).map(|triangle| {
        let b = relative(&triangle[0]);
        let c = relative(&triangle[1]);
        (0..3).map(|axis| a[axis] * (b[(axis + 1) % 3] * c[(axis + 2) % 3] - b[(axis + 2) % 3] * c[(axis + 1) % 3])).sum::<f64>()
    }).sum();
    if forward { volume / 6.0 } else { -volume / 6.0 }
}

pub(super) fn check_planar_trims(body: &Body) -> Result<(), Refusal> {
    for (face_id, face) in body.faces.iter() {
        let surface = body.surfaces.get(face.surface).ok_or(Refusal::Topology)?;
        for loop_id in body.face_loops(face_id) {
            for coedge_id in body.loop_coedges(loop_id) {
                let coedge = body.coedges.get(coedge_id).ok_or(Refusal::Topology)?;
                let Some(curve_id) = coedge.pcurve else { continue; };
                let curve = body.curves2.get(curve_id).ok_or(Refusal::Topology)?;
                let edge = body.edges.get(coedge.edge).ok_or(Refusal::Topology)?;
                for (vertex_id, parameter) in [(edge.v0, coedge.prange.0), (edge.v1, coedge.prange.1)] {
                    let vertex = body.vertices.get(vertex_id).ok_or(Refusal::Topology)?;
                    let uv = curve.eval(parameter);
                    let distance = vertex.position.distance(surface.eval(uv.x, uv.y));
                    if !distance.is_finite() || distance > face.tol.0.max(edge.tol.0).max(vertex.tol.0) {
                        return Err(Refusal::Topology);
                    }
                }
            }
        }
    }
    Ok(())
}
