//! 🕸️ Validates bounded planar topology and trimming curves before the preview reconstructs the native body.

use super::{PlanarFaceMesh, Refusal, SemioBrepSnapshot};
use semio_framework_3d_brep_representation::topology::Body;
use semio_s_artifact_stdio_semio_brep_schema::schema::snapshot::{BrepCoedge, BrepCurve, BrepCurve2, BrepFace, BrepLoop};
use std::collections::{HashMap, HashSet};
use semio_s_artifact_stdio_semio_brep_schema::schema::snapshot::body::matching_planar_spline_trim;

/// 🔁️ The authored boundary order whose rings the mesher and topology check share.
pub(super) fn face_loop_ids(face: &BrepFace) -> impl Iterator<Item = &str> {
    std::iter::once(face.outer_loop.as_str()).chain(face.inner_loops.iter().map(String::as_str))
}

pub(super) fn check_coedges(snapshot: &SemioBrepSnapshot, loops: &HashMap<&str, &BrepLoop>, axial: bool) -> Result<(), Refusal> {
    if snapshot.coedges.is_empty() { return Ok(()); }

    let curves: HashMap<_, _> = snapshot.edges.iter().map(|edge| (edge.id.as_str(), &edge.curve)).collect();
    let mut identities = HashSet::new();
    let mut rings: HashMap<&str, Vec<&BrepCoedge>> = HashMap::new();
    for coedge in &snapshot.coedges {
        if coedge.id.is_empty() || !identities.insert(coedge.id.as_str()) || !loops.contains_key(coedge.loop_id.as_str()) {
            return Err(Refusal::Topology);
        }
        let (start, end) = coedge.prange;
        let spatial = curves.get(coedge.edge.as_str()).copied();
        let conic_span = (end - start).abs();
        match &coedge.pcurve {
            None if start.is_finite() && end.is_finite() => (),
            Some(BrepCurve2::Line { origin, direction }) if
                (axial || matches!(spatial, Some(BrepCurve::Line { .. })))
                    && [origin.x, origin.y, direction.x, direction.y, start, end].into_iter().all(f64::is_finite)
                    && direction.x.hypot(direction.y).is_finite()
                    && direction.x.hypot(direction.y) > 0.0 && start != end => (),
            Some(BrepCurve2::Circle { center, radius }) if
                matches!(spatial, Some(BrepCurve::Circle { .. }))
                    && [center.x, center.y, *radius, start, end].into_iter().all(f64::is_finite)
                    && *radius > 0.0 && conic_span > 0.0 && conic_span <= std::f64::consts::TAU + 1e-9 => (),
            Some(BrepCurve2::Ellipse { center, x_axis, radius_major, radius_minor }) if
                matches!(spatial, Some(BrepCurve::Ellipse { .. }))
                    && [center.x, center.y, x_axis.x, x_axis.y, *radius_major, *radius_minor, start, end].into_iter().all(f64::is_finite)
                    && x_axis.x.hypot(x_axis.y).is_finite() && x_axis.x.hypot(x_axis.y) > 0.0
                    && *radius_minor > 0.0 && *radius_major >= *radius_minor && conic_span > 0.0 && conic_span <= std::f64::consts::TAU + 1e-9 => (),
            Some(BrepCurve2::Nurbs { control_points, weights, degree, knots }) if
                matches!(spatial, Some(BrepCurve::Nurbs {
                    control_points: spatial_points, weights: spatial_weights, degree: spatial_degree, knots: spatial_knots,
                }) if spatial_points.len() == control_points.len() && weights == spatial_weights && degree == spatial_degree && knots == spatial_knots)
                    && control_points.iter().all(|p| p.x.is_finite() && p.y.is_finite())
                    && start.is_finite() && end.is_finite() && start != end => (),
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
    meshes: &HashMap<&str, PlanarFaceMesh>,
    minimum_faces: usize,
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
        if !(minimum_faces..=faces.len()).contains(&shell.faces.len()) { return Err(Refusal::Topology); }

        let mut uses = HashMap::<&str, [Option<&str>; 2]>::new();
        for member in &shell.faces {
            if !member.orientation || !used_faces.insert(member.face.as_str()) { return Err(Refusal::Topology); }
            let face = faces.get(member.face.as_str()).ok_or(Refusal::Topology)?;
            for id in face_loop_ids(face) {
                let ring = loops.get(id).ok_or(Refusal::Topology)?;
                for edge in &ring.edges {
                    let direction = usize::from(edge.orientation == face.orientation);
                    if uses.entry(edge.edge.as_str()).or_default()[direction].replace(face.id.as_str()).is_some() {
                        return Err(Refusal::Topology);
                    }
                }
            }
        }
        if uses.values().any(|pair| pair.iter().any(Option::is_none)) { return Err(Refusal::Topology); }
        let mut visited = HashSet::new();
        let mut pending = vec![shell.faces[0].face.as_str()];
        while let Some(face_id) = pending.pop() {
            if !visited.insert(face_id) { continue; }
            let face = faces.get(face_id).ok_or(Refusal::Topology)?;
            for id in face_loop_ids(face) {
                let ring = loops.get(id).ok_or(Refusal::Topology)?;
                for edge in &ring.edges {
                    pending.extend(uses.get(edge.edge.as_str()).ok_or(Refusal::Topology)?.iter().flatten().copied());
                }
            }
        }
        if visited.len() != shell.faces.len() { return Err(Refusal::Topology); }
        let origin = meshes.get(shell.faces[0].face.as_str()).and_then(|mesh| mesh.points.first()).ok_or(Refusal::Topology)?;
        let mut scale = 0.0_f64;
        for member in &shell.faces {
            for point in &meshes.get(member.face.as_str()).ok_or(Refusal::Topology)?.points {
                scale = scale.max((0..3).map(|axis| (point[axis] - origin[axis]).abs()).fold(0.0_f64, f64::max));
            }
        }
        if !scale.is_finite() || scale <= 0.0 { return Err(Refusal::Topology); }
        let mut volume = 0.0_f64;
        for member in &shell.faces {
            let face = faces.get(member.face.as_str()).ok_or(Refusal::Topology)?;
            let mesh = meshes.get(member.face.as_str()).ok_or(Refusal::Topology)?;
            volume += signed_volume(mesh, origin, scale, face.orientation);
        }
        if !volume.is_finite() || volume <= 1e-12 { return Err(Refusal::Topology); }
    }
    if used_faces.len() != faces.len() { return Err(Refusal::Topology); }
    Ok(())
}

fn signed_volume(mesh: &PlanarFaceMesh, origin: &[f64; 3], scale: f64, forward: bool) -> f64 {
    let relative = |index: u32| -> [f64; 3] { std::array::from_fn(|axis| (mesh.points[index as usize][axis] - origin[axis]) / scale) };
    let volume: f64 = mesh.triangles.iter().map(|triangle| {
        let [a, b, c] = triangle.map(relative);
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
                if matching_planar_spline_trim(body, face_id, coedge_id) != Some(true) { return Err(Refusal::Topology); }
                let curve = body.curves2.get(curve_id).ok_or(Refusal::Topology)?;
                let edge = body.edges.get(coedge.edge).ok_or(Refusal::Topology)?;
                let spatial = body.curves3.get(edge.curve).ok_or(Refusal::Topology)?;
                if spatial.period().is_some() {
                    let tolerance = face.tol.0.max(edge.tol.0);
                    for fraction in [0.25, 0.5, 0.75] {
                        let parameter = coedge.prange.0 + fraction * (coedge.prange.1 - coedge.prange.0);
                        let edge_parameter = edge.range.0 + fraction * (edge.range.1 - edge.range.0);
                        let uv = curve.eval(parameter);
                        let distance = spatial.eval(edge_parameter).distance(surface.eval(uv.x, uv.y));
                        if !distance.is_finite() || distance > tolerance { return Err(Refusal::Topology); }
                    }
                }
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
