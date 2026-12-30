//! 🪟️ Admits exact standalone axial and spherical sheets before producing the bounded indexed preview.

use super::{BrepCurve, BrepSurface, Refusal, SemioBrepSnapshot, STDIO_SEMIOBREP_DOCUMENT_SCHEMA, body_from_snapshot_with_face_ids, conic_trims, topology, validate_body_labels};
use semio_framework_3d_brep_tessellation::{IndexedAxialFace, IndexedAxialPlan, plan_indexed_axial_face};
use std::collections::{HashMap, HashSet};

fn valid_axis([x, y, z]: [f64; 3]) -> bool {
    let squared = x * x + y * y + z * z;
    squared.is_finite() && squared > f64::EPSILON
}

fn finite_point(point: [f64; 3]) -> bool { point.into_iter().all(f64::is_finite) }

/// 🎟️ Validates the complete standalone sheet and uses the kernel's authored UV trim and mesh.
pub(super) fn bounded_axial_sheet(snapshot: &SemioBrepSnapshot, vertex_limit: usize, triangle_limit: usize) -> Result<IndexedAxialFace, Refusal> {
    let plan = plan_axial_sheet(snapshot)?;
    let mesh = plan.mesh(plan.divisions(), vertex_limit, triangle_limit).map_err(|_| Refusal::Topology)?;
    if !snapshot.solids.is_empty() {
        super::mixed_shell::verify_closed_mesh(&mesh)?;
    }
    Ok(mesh)
}

/// 📏️ Reads the topology and trim before any preview vertices are allocated.
pub(super) fn plan_axial_sheet(snapshot: &SemioBrepSnapshot) -> Result<IndexedAxialPlan, Refusal> {
    let [face] = snapshot.faces.as_slice() else { return Err(Refusal::Topology); };
    let [ring] = snapshot.loops.as_slice() else { return Err(Refusal::Topology); };
    let closed = !snapshot.shells.is_empty() || !snapshot.solids.is_empty();
    if closed {
        let [shell] = snapshot.shells.as_slice() else { return Err(Refusal::Topology); };
        let [solid] = snapshot.solids.as_slice() else { return Err(Refusal::Topology); };
        let [member] = shell.faces.as_slice() else { return Err(Refusal::Topology); };
        let [outer] = solid.shells.as_slice() else { return Err(Refusal::Topology); };
        if !matches!(&face.surface, BrepSurface::Sphere { .. })
            || !face.orientation || !member.orientation || member.face != face.id
            || outer.is_void || outer.shell != shell.id
        {
            return Err(Refusal::Topology);
        }
    }
    if snapshot.schema != STDIO_SEMIOBREP_DOCUMENT_SCHEMA || snapshot.next_label > u64::MAX - 5000
        || !face.inner_loops.is_empty()
        || face.outer_loop != ring.id || ring.id.is_empty() || !(3..=4).contains(&ring.edges.len())
        || snapshot.coedges.len() != ring.edges.len() || snapshot.vertices.len() > 4 || snapshot.edges.len() > 4
        || !face.tol.is_finite() || face.tol <= 0.0
    {
        return Err(Refusal::Topology);
    }
    let supported = match &face.surface {
        BrepSurface::Cylinder { origin, axis, radius } => {
            radius.is_finite() && *radius > 0.0 && finite_point([origin.x, origin.y, origin.z])
                && valid_axis([axis.x, axis.y, axis.z])
        }
        BrepSurface::Cone { origin, axis, radius, half_angle } => {
            radius.is_finite() && *radius >= 0.0 && *half_angle > 0.0 && *half_angle < std::f64::consts::FRAC_PI_2 && finite_point([origin.x, origin.y, origin.z])
                && valid_axis([axis.x, axis.y, axis.z])
        }
        BrepSurface::Sphere { center, radius } => {
            radius.is_finite() && *radius > 0.0 && finite_point([center.x, center.y, center.z])
        }
        _ => false,
    };
    if !supported { return Err(Refusal::Topology); }
    validate_body_labels(snapshot)?;
    let vertices: HashSet<_> = snapshot.vertices.iter().map(|vertex| vertex.id.as_str()).collect();
    if snapshot.vertices.iter().any(|vertex| ![vertex.point.x, vertex.point.y, vertex.point.z, vertex.tol].into_iter().all(f64::is_finite) || vertex.tol <= 0.0) {
        return Err(Refusal::Topology);
    }
    let mut edges = HashMap::new();
    let mut poles = HashSet::new();
    for edge in &snapshot.edges {
        if !vertices.contains(edge.start_vertex.as_str()) || !vertices.contains(edge.end_vertex.as_str()) || !edge.tol.is_finite() || edge.tol <= 0.0 {
            return Err(Refusal::Topology);
        }
        let valid = match &edge.curve {
            BrepCurve::Line { origin, direction } => {
                let position = [origin.x, origin.y, origin.z];
                let axis = [direction.x, direction.y, direction.z];
                if edge.start_vertex != edge.end_vertex {
                    finite_point(position) && valid_axis(axis)
                } else if let BrepSurface::Sphere { center, radius } = &face.surface {
                    let radial = (origin.x - center.x).hypot(origin.y - center.y);
                    let height = (origin.z - center.z).abs();
                    let tolerance = edge.tol.min(radius * 1e-8);
                    let pole = finite_point(position) && axis == [0.0; 3] && radial.hypot(height - radius) <= tolerance
                        && snapshot.vertices.iter().any(|vertex| vertex.id == edge.start_vertex
                            && (vertex.point.x - origin.x).hypot(vertex.point.y - origin.y).hypot(vertex.point.z - origin.z) <= tolerance);
                    if pole { poles.insert(edge.id.as_str()); }
                    pole
                } else {
                    false
                }
            }
            BrepCurve::Circle { center, axis, radius } => [center.x, center.y, center.z, *radius].into_iter().all(f64::is_finite)
                && *radius > 0.0 && valid_axis([axis.x, axis.y, axis.z]),
            _ => false,
        };
        if !valid { return Err(Refusal::Topology); }
        edges.insert(edge.id.as_str(), edge);
    }
    let mut uses = HashMap::new();
    let mut touched = HashSet::new();
    let mut chain = Vec::with_capacity(ring.edges.len());
    for link in &ring.edges {
        let edge = edges.get(link.edge.as_str()).ok_or(Refusal::Topology)?;
        let direction = 1u8 << u8::from(link.orientation);
        let used = uses.entry(edge.id.as_str()).or_insert(0);
        if *used & direction != 0 { return Err(Refusal::Topology); }
        *used |= direction;
        let (start, end) = (edge.start_vertex.as_str(), edge.end_vertex.as_str());
        touched.extend([start, end]);
        chain.push(if link.orientation { (start, end) } else { (end, start) });
    }
    if uses.len() != edges.len() || touched != vertices
        || chain.iter().enumerate().any(|(i, link)| link.1 != chain[(i + 1) % chain.len()].0)
    {
        return Err(Refusal::Topology);
    }
    if closed {
        let BrepSurface::Sphere { center, radius } = &face.surface else { return Err(Refusal::Topology); };
        let mut seams = uses.iter().filter(|(_, directions)| **directions == 3).map(|(id, _)| edges[id]);
        let Some(seam) = seams.next() else { return Err(Refusal::Topology); };
        let BrepCurve::Circle { center: seam_center, axis, radius: seam_radius } = &seam.curve else { return Err(Refusal::Topology); };
        let tolerance = seam.tol.min(radius * 1e-8);
        if poles.len() != 2 || edges.len() != 3 || vertices.len() != 2 || seams.next().is_some()
            || seam.start_vertex == seam.end_vertex
            || (snapshot.vertices[0].point.z > center.z) == (snapshot.vertices[1].point.z > center.z)
            || (seam_center.x - center.x).hypot(seam_center.y - center.y).hypot(seam_center.z - center.z) > tolerance
            || (seam_radius - radius).abs() > tolerance || axis.z.abs() > axis.x.hypot(axis.y) * 1e-8
        {
            return Err(Refusal::Topology);
        }
    }
    topology::check_coedges(snapshot, &HashMap::from([(ring.id.as_str(), ring)]), true)?;
    let (body, faces) = body_from_snapshot_with_face_ids(snapshot).map_err(|_| Refusal::Topology)?;
    let [(_, face_id)] = faces.as_slice() else { return Err(Refusal::Topology); };
    plan_indexed_axial_face(&body, *face_id, conic_trims::CHORDAL_DEFLECTION)
        .map_err(|_| Refusal::Topology)?.ok_or(Refusal::Topology)
}
