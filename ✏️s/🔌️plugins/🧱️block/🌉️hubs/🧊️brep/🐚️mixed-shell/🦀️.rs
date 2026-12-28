//! 🐚️ Shares sampled trim boundaries between an axial surface and the planar faces of its shell.

use super::{BrepSurface, PlanarFaceMesh, Refusal, SemioBrepSnapshot, axial_sheet::plan_axial_sheet, conic_trims::CHORDAL_DEFLECTION, topology, validate_body_labels, validate_planar_boundaries};
use semio_framework_3d_brep_tessellation::IndexedAxialFace;
use semio_s_artifact_stdio_semio_brep_schema::schema::snapshot::{BrepEdge, BrepLoop, BrepVertex};
use std::collections::{HashMap, HashSet};

/// 🪢️ Authenticates a bounded shell whose faces share the same sampled trim boundaries.
pub(super) fn indexed_shell(snapshot: &SemioBrepSnapshot, vertex_limit: usize, triangle_limit: usize) -> Result<IndexedAxialFace, Refusal> {
    if !(2..=16).contains(&snapshot.faces.len()) || snapshot.loops.len() > 21 || snapshot.coedges.len() > 64
        || snapshot.edges.len() > 64 || snapshot.vertices.len() > 64 || snapshot.shells.len() != 1 || snapshot.solids.len() != 1 {
        return Err(Refusal::Topology);
    }
    validate_body_labels(snapshot)?;
    let planes: HashSet<_> = snapshot.faces.iter().filter(|face| matches!(&face.surface, BrepSurface::Plane { .. }))
        .map(|face| face.id.as_str()).collect();
    let axials: HashSet<_> = snapshot.faces.iter().map(|face| face.id.as_str()).filter(|id| !planes.contains(id)).collect();
    if axials.is_empty() { return Err(Refusal::Topology); }

    let sides = open_faces(snapshot, &axials);
    let caps = open_faces(snapshot, &planes);
    let cover = |total, a, b, common| total == a + b - common;
    let side_edges: HashSet<_> = sides.edges.iter().map(|edge| edge.id.as_str()).collect();
    let side_vertices: HashSet<_> = sides.vertices.iter().map(|vertex| vertex.id.as_str()).collect();
    if !cover(snapshot.loops.len(), sides.loops.len(), caps.loops.len(), 0)
        || !cover(snapshot.coedges.len(), sides.coedges.len(), caps.coedges.len(), 0)
        || !cover(snapshot.edges.len(), sides.edges.len(), caps.edges.len(),
            caps.edges.iter().filter(|edge| side_edges.contains(edge.id.as_str())).count())
        || !cover(snapshot.vertices.len(), sides.vertices.len(), caps.vertices.len(),
            caps.vertices.iter().filter(|vertex| side_vertices.contains(vertex.id.as_str())).count()) {
        return Err(Refusal::Topology);
    }

    let loops: HashMap<_, _> = snapshot.loops.iter().map(|ring| (ring.id.as_str(), ring)).collect();
    if loops.len() != snapshot.loops.len() { return Err(Refusal::Topology); }
    let edges: HashMap<_, _> = snapshot.edges.iter().map(|edge| (edge.id.as_str(), edge)).collect();
    let vertices: HashMap<_, _> = snapshot.vertices.iter().map(|vertex| (vertex.id.as_str(), vertex)).collect();
    let mut shell = HashMap::new();
    let mut boundaries = HashMap::new();
    let mut mesh = IndexedAxialFace { positions: vec![], normals: vec![], triangles: vec![], trim_vertices: vec![] };
    let mut plans = Vec::new();
    let mut axis_uses = HashMap::<&str, Vec<(usize, usize)>>::new();
    for face in snapshot.faces.iter().filter(|face| axials.contains(face.id.as_str())) {
        let part = open_faces(snapshot, &HashSet::from([face.id.as_str()]));
        let plan = plan_axial_sheet(&part)?;
        let ring = *loops.get(face.outer_loop.as_str()).ok_or(Refusal::Topology)?;
        for (ordinal, trim) in ring.edges.iter().enumerate() {
            let axis = plan.trim_axis(ordinal).ok_or(Refusal::Topology)?;
            let uses = axis_uses.entry(trim.edge.as_str()).or_default();
            if uses.len() >= 2 { return Err(Refusal::Topology); }
            uses.push((plans.len(), axis));
        }
        plans.push((face, ring, plan));
    }
    let mut divisions: Vec<_> = plans.iter().map(|(_, _, plan)| plan.divisions()).collect();
    synchronize_divisions(&mut divisions, &axis_uses);
    for ((face, ring, plan), resolution) in plans.into_iter().zip(divisions) {
        let mut patch = plan.mesh(resolution, vertex_limit - mesh.positions.len(), triangle_limit - mesh.triangles.len())
            .map_err(|_| Refusal::Topology)?;
        share_boundaries(ring, &edges, &vertices, &mut patch, &mut boundaries)?;
        let base = mesh.positions.len() as u32;
        mesh.positions.extend_from_slice(&patch.positions);
        mesh.normals.extend(patch.normals);
        mesh.triangles.extend(patch.triangles.iter().map(|triangle| triangle.map(|index| base + index)));
        if !face.orientation { reverse(&mut patch.triangles); }
        shell.insert(face.id.as_str(), PlanarFaceMesh { points: patch.positions, triangles: patch.triangles });
    }
    if !caps.faces.is_empty() {
        validate_planar_boundaries(&caps, &boundaries, |face, points, triangles| {
            let BrepSurface::Plane { normal, .. } = &face.surface else { return Err(Refusal::Topology); };
            let norm = normal.x.hypot(normal.y).hypot(normal.z);
            let sign = if face.orientation { 1.0 } else { -1.0 };
            let normal = [normal.x, normal.y, normal.z].map(|value| sign * value / norm);
            let start = mesh.positions.len();
            if start + points.len() > vertex_limit || mesh.triangles.len() + triangles.len() > triangle_limit {
                return Err(Refusal::Topology);
            }
            let mut indices: Vec<_> = triangles.iter().map(|triangle| triangle.map(|index| start as u32 + index)).collect();
            if !face.orientation { reverse(&mut indices); }
            mesh.positions.extend_from_slice(points);
            mesh.normals.resize(mesh.positions.len(), normal);
            mesh.triangles.extend(indices);
            let source_id = snapshot.faces.iter().find(|original| original.id == face.id).ok_or(Refusal::Topology)?.id.as_str();
            shell.insert(source_id, PlanarFaceMesh { points: points.to_vec(), triangles: triangles.to_vec() });
            Ok(())
        })?;
    }
    topology::check_closed_solids(snapshot, &loops, &shell, 2)?;
    verify_closed_mesh(&mesh)?;
    Ok(mesh)
}

fn synchronize_divisions(divisions: &mut [[usize; 2]], edges: &HashMap<&str, Vec<(usize, usize)>>) {
    for _ in 0..divisions.len() * 2 {
        let mut changed = false;
        for uses in edges.values() {
            let &[(left, left_axis), (right, right_axis)] = uses.as_slice() else { continue; };
            let a = divisions[left][left_axis];
            let b = divisions[right][right_axis];
            if a != b {
                divisions[left][left_axis] = a.max(b);
                divisions[right][right_axis] = a.max(b);
                changed = true;
            }
        }
        if !changed { break; }
    }
}

fn reverse(triangles: &mut [[u32; 3]]) {
    triangles.iter_mut().for_each(|triangle| triangle.swap(1, 2));
}

fn open_faces(snapshot: &SemioBrepSnapshot, face_ids: &HashSet<&str>) -> SemioBrepSnapshot {
    let loops: HashSet<_> = snapshot.faces.iter().filter(|face| face_ids.contains(face.id.as_str()))
        .flat_map(topology::face_loop_ids).collect();
    let edges: HashSet<_> = snapshot.loops.iter().filter(|ring| loops.contains(ring.id.as_str()))
        .flat_map(|ring| ring.edges.iter().map(|edge| edge.edge.as_str())).collect();
    let vertices: HashSet<_> = snapshot.edges.iter().filter(|edge| edges.contains(edge.id.as_str()))
        .flat_map(|edge| [edge.start_vertex.as_str(), edge.end_vertex.as_str()]).collect();
    SemioBrepSnapshot {
        faces: snapshot.faces.iter().filter(|face| face_ids.contains(face.id.as_str())).cloned().collect(),
        loops: snapshot.loops.iter().filter(|ring| loops.contains(ring.id.as_str())).cloned().collect(),
        edges: snapshot.edges.iter().filter(|edge| edges.contains(edge.id.as_str())).cloned().collect(),
        vertices: snapshot.vertices.iter().filter(|vertex| vertices.contains(vertex.id.as_str())).cloned().collect(),
        coedges: snapshot.coedges.iter().filter(|coedge| loops.contains(coedge.loop_id.as_str())).cloned().collect(),
        schema: snapshot.schema.clone(), next_label: snapshot.next_label,
        ..Default::default()
    }
}

fn share_boundaries<'a>(
    ring: &'a BrepLoop,
    edges: &HashMap<&str, &BrepEdge>,
    vertices: &HashMap<&str, &BrepVertex>,
    mesh: &mut IndexedAxialFace,
    boundaries: &mut HashMap<&'a str, Vec<[f64; 3]>>,
) -> Result<(), Refusal> {
    if ring.edges.len() != mesh.trim_vertices.len() { return Err(Refusal::Topology); }
    for (use_, indices) in ring.edges.iter().zip(&mesh.trim_vertices) {
        let edge = edges[use_.edge.as_str()];
        let endpoints = [vertices[edge.start_vertex.as_str()], vertices[edge.end_vertex.as_str()]];
        let (first, last) = (*indices.first().ok_or(Refusal::Topology)?, *indices.last().ok_or(Refusal::Topology)?);
        let corners = if use_.orientation { [first, last] } else { [last, first] };
        for (index, vertex) in corners.into_iter().zip(endpoints) {
            let exact = [vertex.point.x, vertex.point.y, vertex.point.z];
            snap_boundary(&mut mesh.positions[index as usize], exact, edge.tol)?;
        }
    }
    for (use_, indices) in ring.edges.iter().zip(&mesh.trim_vertices) {
        let indices = if use_.orientation { indices.clone() } else { indices.iter().rev().copied().collect() };
        match boundaries.get(use_.edge.as_str()) {
            Some(shared) => {
                if indices.len() != shared.len() { return Err(Refusal::Topology); }
                for (&index, &point) in indices.iter().zip(shared) {
                    snap_boundary(&mut mesh.positions[index as usize], point, edges[use_.edge.as_str()].tol)?;
                }
            }
            None => {
                boundaries.insert(use_.edge.as_str(), indices.iter().map(|index| mesh.positions[*index as usize]).collect());
            }
        }
    }
    Ok(())
}

fn snap_boundary(stored: &mut [f64; 3], exact: [f64; 3], tolerance: f64) -> Result<(), Refusal> {
    let [x, y, z] = std::array::from_fn(|axis| exact[axis] - stored[axis]);
    if x.hypot(y).hypot(z) > tolerance.min(CHORDAL_DEFLECTION * 0.125) { return Err(Refusal::Topology); }
    *stored = exact;
    Ok(())
}

pub(super) fn verify_closed_mesh(mesh: &IndexedAxialFace) -> Result<(), Refusal> {
    let vertex = |index: u32| mesh.positions[index as usize].map(|value| if value == 0.0 { 0 } else { value.to_bits() });
    let mut edges = HashMap::new();
    for triangle in &mesh.triangles {
        for i in 0..3 {
            let a = vertex(triangle[i]);
            let b = vertex(triangle[(i + 1) % 3]);
            if a == b { return Err(Refusal::Topology); }
            let (key, direction) = if a < b { ((a, b), 1) } else { ((b, a), 2) };
            let mask = edges.entry(key).or_insert(0_u8);
            if *mask & direction != 0 { return Err(Refusal::Topology); }
            *mask |= direction;
        }
    }
    if edges.values().any(|&value| value != 3) { return Err(Refusal::Topology); }
    Ok(())
}
