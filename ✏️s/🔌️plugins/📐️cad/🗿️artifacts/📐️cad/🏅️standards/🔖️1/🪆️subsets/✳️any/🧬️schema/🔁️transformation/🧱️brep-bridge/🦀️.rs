//! 🧱️ `brep-bridge` — persisted primitive edits. The topology children (`s.stdio.semio` brep snapshots) of a CAD document are read as hashed geometry ([`cad_geometry_of_brep`]), a primitive move is carried across them with [`crate::linked_edit::apply_linked_edit`], and every child that changed leaves as the brep leaves that reproduce the edit: `move-vertex` (absolute point), `replace-curve` (re-fitted line edges) and `replace-surface` (re-fitted planes) — the event the history records, never the hash.

use crate::linked_edit::{apply_linked_edit, CadGeometryEdit, CadLinkedEditError, CadLinkedEditOutcome, CadLinkedModel, CadPrimitiveMove};
use crate::primitive_hash::primitive_vertex_ids;
use semio_s_artifact_cad_cad_model::geometry::{CadEdge, CadEdgeCurve, CadFace, CadGeometry, CadPlaneSurface, CadShell, CadSolid, CadVertex, CadWire};
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint3;
use semio_s_artifact_stdio_semio_brep::schema::mutations::{move_vertex::MoveVertex, replace_curve::ReplaceCurve, replace_surface::ReplaceSurface, SemioBrepMutation};
use semio_s_artifact_stdio_semio_brep::schema::snapshot::{BrepCurve, BrepSurface, SemioBrepSnapshot};
use std::collections::BTreeMap;

//#region 📖️Read
fn array(point: &SemioPoint3) -> [f64; 3] {
    [point.x, point.y, point.z]
}

fn point(values: [f64; 3]) -> SemioPoint3 {
    SemioPoint3 { x: values[0], y: values[1], z: values[2] }
}

fn curve_of(curve: &BrepCurve) -> CadEdgeCurve {
    match curve {
        BrepCurve::Line { .. } => CadEdgeCurve { kind: "line".into(), ..CadEdgeCurve::default() },
        BrepCurve::Circle { center, axis, radius } => CadEdgeCurve { kind: "circle".into(), center: Some(array(center)), normal: Some(array(axis)), radius: Some(*radius), ..CadEdgeCurve::default() },
        BrepCurve::Ellipse { center, axis, radius_major, radius_minor } => CadEdgeCurve { kind: "ellipse".into(), center: Some(array(center)), normal: Some(array(axis)), major_radius: Some(*radius_major), minor_radius: Some(*radius_minor), ..CadEdgeCurve::default() },
        BrepCurve::Nurbs { control_points, degree, .. } => CadEdgeCurve { kind: "nurbs".into(), poles: control_points.iter().map(array).collect(), degree: Some(*degree), ..CadEdgeCurve::default() },
    }
}

fn surface_of(surface: &BrepSurface) -> CadPlaneSurface {
    let (kind, origin, normal) = match surface {
        BrepSurface::Plane { origin, normal } => ("plane", array(origin), array(normal)),
        BrepSurface::Cylinder { origin, axis, .. } => ("cylinder", array(origin), array(axis)),
        BrepSurface::Cone { origin, axis, .. } => ("cone", array(origin), array(axis)),
        BrepSurface::Sphere { center, .. } => ("sphere", array(center), [0.0; 3]),
        BrepSurface::Torus { center, axis, .. } => ("torus", array(center), array(axis)),
        BrepSurface::Nurbs { .. } => ("nurbs", [0.0; 3], [0.0; 3]),
    };
    CadPlaneSurface { kind: kind.into(), origin, normal }
}

/// 📖️ The hashed geometry view of one topology child: its vertices, edges, loops as wires, faces (outer loop first), shells and solids, under the child's own ids.
pub fn cad_geometry_of_brep(brep: &SemioBrepSnapshot) -> CadGeometry {
    CadGeometry {
        vertices: brep.vertices.iter().map(|vertex| CadVertex { id: vertex.id.clone(), position: array(&vertex.point) }).collect(),
        edges: brep.edges.iter().map(|edge| CadEdge { id: edge.id.clone(), vertex_ids: vec![edge.start_vertex.clone(), edge.end_vertex.clone()], curve: curve_of(&edge.curve) }).collect(),
        wires: brep.loops.iter().map(|ring| CadWire { id: ring.id.clone(), edge_ids: ring.edges.iter().map(|entry| entry.edge.clone()).collect() }).collect(),
        faces: brep.faces.iter().map(|face| CadFace { id: face.id.clone(), wire_ids: std::iter::once(face.outer_loop.clone()).chain(face.inner_loops.iter().cloned()).collect(), surface: surface_of(&face.surface) }).collect(),
        shells: brep.shells.iter().map(|shell| CadShell { id: shell.id.clone(), face_ids: shell.faces.iter().map(|entry| entry.face.clone()).collect() }).collect(),
        solids: brep.solids.iter().map(|solid| CadSolid { id: solid.id.clone(), shell_ids: solid.shells.iter().map(|entry| entry.shell.clone()).collect() }).collect(),
        ..CadGeometry::default()
    }
}

fn clamped_knots(count: usize, degree: usize) -> Vec<f64> {
    let interior = count.saturating_sub(degree + 1);
    let top = (interior + 1) as f64;
    std::iter::repeat(0.0).take(degree + 1).chain((1..=interior).map(|index| index as f64 / top)).chain(std::iter::repeat(1.0).take(degree + 1)).collect()
}

fn brep_curve_of(edge: &CadEdge, position_of: &dyn Fn(&str) -> [f64; 3]) -> BrepCurve {
    let (start, end) = match edge.vertex_ids.as_slice() {
        [start, end, ..] => (position_of(start), position_of(end)),
        _ => ([0.0; 3], [0.0; 3]),
    };
    let line = || BrepCurve::Line { origin: point(start), direction: point([end[0] - start[0], end[1] - start[1], end[2] - start[2]]) };
    let curve = &edge.curve;
    match curve.kind.as_str() {
        "circle" | "arc" => match (curve.center, curve.normal, curve.radius) {
            (Some(center), Some(axis), Some(radius)) => BrepCurve::Circle { center: point(center), axis: point(axis), radius },
            _ => line(),
        },
        "ellipse" => match (curve.center, curve.normal, curve.major_radius, curve.minor_radius) {
            (Some(center), Some(axis), Some(radius_major), Some(radius_minor)) => BrepCurve::Ellipse { center: point(center), axis: point(axis), radius_major, radius_minor },
            _ => line(),
        },
        "nurbs" if !curve.through => match curve.degree.map(|degree| degree as usize).filter(|degree| *degree >= 1 && curve.poles.len() > *degree) {
            Some(degree) => BrepCurve::Nurbs { control_points: curve.poles.iter().copied().map(point).collect(), weights: vec![1.0; curve.poles.len()], degree: degree as u32, knots: clamped_knots(curve.poles.len(), degree) },
            None => line(),
        },
        _ => line(),
    }
}

/// 🌱️ The topology child a hashed geometry is born as — the initial create event of a bundled pane's topology child: vertices, edges (lines from their ends; circle, arc, ellipse and nurbs from their parameters), loops from the wires (all positively oriented), planar faces (the geometry carries planes only), shells and solids, under the geometry's own ids so hashes and primitive ids survive the birth. Anchors and sampled polylines have no topology and stay with the geometry ([`overlay_brep_on_geometry`]).
pub fn brep_of_geometry(geometry: &CadGeometry) -> SemioBrepSnapshot {
    use semio_s_artifact_stdio_semio_brep::schema::snapshot::{BrepFace, BrepLoop, BrepLoopEdge, BrepShell, BrepShellFace, BrepSolid, BrepSolidShell, BrepVertex, STDIO_SEMIOBREP_DOCUMENT_SCHEMA};
    let positions: BTreeMap<&str, [f64; 3]> = geometry.vertices.iter().map(|vertex| (vertex.id.as_str(), vertex.position)).collect();
    let position_of = |id: &str| positions.get(id).copied().unwrap_or([0.0; 3]);
    SemioBrepSnapshot {
        schema: STDIO_SEMIOBREP_DOCUMENT_SCHEMA.into(),
        vertices: geometry.vertices.iter().map(|vertex| BrepVertex { id: vertex.id.clone(), point: point(vertex.position), tol: 0.0 }).collect(),
        edges: geometry
            .edges
            .iter()
            .filter(|edge| edge.vertex_ids.len() >= 2)
            .map(|edge| semio_s_artifact_stdio_semio_brep::schema::snapshot::BrepEdge { id: edge.id.clone(), start_vertex: edge.vertex_ids[0].clone(), end_vertex: edge.vertex_ids[1].clone(), curve: brep_curve_of(edge, &position_of), tol: 0.0 })
            .collect(),
        loops: geometry.wires.iter().map(|wire| BrepLoop { id: wire.id.clone(), edges: wire.edge_ids.iter().map(|edge| BrepLoopEdge { edge: edge.clone(), orientation: true }).collect() }).collect(),
        faces: geometry
            .faces
            .iter()
            .filter_map(|face| {
                let (outer, inner) = face.wire_ids.split_first()?;
                Some(BrepFace { id: face.id.clone(), outer_loop: outer.clone(), inner_loops: inner.to_vec(), surface: BrepSurface::Plane { origin: point(face.surface.origin), normal: point(face.surface.normal) }, orientation: true, tol: 0.0 })
            })
            .collect(),
        shells: geometry.shells.iter().map(|shell| BrepShell { id: shell.id.clone(), faces: shell.face_ids.iter().map(|face| BrepShellFace { face: face.clone(), orientation: true }).collect() }).collect(),
        solids: geometry.solids.iter().map(|solid| BrepSolid { id: solid.id.clone(), shells: solid.shell_ids.iter().map(|shell| BrepSolidShell { shell: shell.clone(), is_void: false }).collect() }).collect(),
        coedges: Vec::new(),
        next_label: 0,
    }
}

/// 🪟️ Writes what a topology child holds now onto the geometry it was born from: vertex positions, plane origins and normals, and the centers and poles of circle, ellipse and nurbs edges; everything the child does not own (anchors, sampled polylines, ids of primitives it has no row for) stays.
pub fn overlay_brep_on_geometry(geometry: &mut CadGeometry, brep: &SemioBrepSnapshot) {
    let vertices: BTreeMap<&str, [f64; 3]> = brep.vertices.iter().map(|vertex| (vertex.id.as_str(), array(&vertex.point))).collect();
    for vertex in geometry.vertices.iter_mut() {
        if let Some(position) = vertices.get(vertex.id.as_str()) {
            vertex.position = *position;
        }
    }
    let edges: BTreeMap<&str, &BrepCurve> = brep.edges.iter().map(|edge| (edge.id.as_str(), &edge.curve)).collect();
    for edge in geometry.edges.iter_mut() {
        match edges.get(edge.id.as_str()) {
            Some(BrepCurve::Circle { center, axis, radius }) => {
                edge.curve.center = Some(array(center));
                edge.curve.normal = Some(array(axis));
                edge.curve.radius = Some(*radius);
            }
            Some(BrepCurve::Ellipse { center, axis, radius_major, radius_minor }) => {
                edge.curve.center = Some(array(center));
                edge.curve.normal = Some(array(axis));
                edge.curve.major_radius = Some(*radius_major);
                edge.curve.minor_radius = Some(*radius_minor);
            }
            Some(BrepCurve::Nurbs { control_points, .. }) if !edge.curve.through => edge.curve.poles = control_points.iter().map(array).collect(),
            _ => {}
        }
    }
    let faces: BTreeMap<&str, &BrepSurface> = brep.faces.iter().map(|face| (face.id.as_str(), &face.surface)).collect();
    for face in geometry.faces.iter_mut() {
        if let Some(BrepSurface::Plane { origin, normal }) = faces.get(face.id.as_str()) {
            face.surface.origin = array(origin);
            face.surface.normal = array(normal);
        }
    }
}
//#endregion 📖️Read

//#region ✏️Write
fn differs(a: [f64; 3], b: [f64; 3]) -> bool {
    (0..3).any(|axis| (a[axis] - b[axis]).abs() > 1e-12)
}

/// 🧭️ How the vertices a curve or surface is bounded by followed an edit.
enum Follow {
    Unmoved,
    Translated([f64; 3]),
    Deformed,
}

fn follow_of<'a>(before: &SemioBrepSnapshot, vertex_ids: impl Iterator<Item = &'a str>, position_of: &dyn Fn(&str, [f64; 3]) -> [f64; 3]) -> Follow {
    let deltas: Vec<[f64; 3]> = vertex_ids
        .filter_map(|id| before.vertices.iter().find(|vertex| vertex.id == id))
        .map(|vertex| {
            let from = array(&vertex.point);
            let to = position_of(&vertex.id, from);
            [to[0] - from[0], to[1] - from[1], to[2] - from[2]]
        })
        .collect();
    let Some(first) = deltas.first().copied() else { return Follow::Unmoved };
    if deltas.iter().any(|delta| differs(*delta, first)) {
        return Follow::Deformed;
    }
    if differs(first, [0.0; 3]) { Follow::Translated(first) } else { Follow::Unmoved }
}

fn shifted(value: &SemioPoint3, delta: [f64; 3]) -> SemioPoint3 {
    point([value.x + delta[0], value.y + delta[1], value.z + delta[2]])
}

fn face_vertex_ids<'a>(before: &'a SemioBrepSnapshot, face: &'a semio_s_artifact_stdio_semio_brep::schema::snapshot::BrepFace) -> impl Iterator<Item = &'a str> {
    std::iter::once(&face.outer_loop)
        .chain(face.inner_loops.iter())
        .filter_map(|loop_id| before.loops.iter().find(|ring| ring.id == *loop_id))
        .flat_map(|ring| ring.edges.iter())
        .filter_map(|entry| before.edges.iter().find(|edge| edge.id == entry.edge))
        .flat_map(|edge| [edge.start_vertex.as_str(), edge.end_vertex.as_str()])
}

/// ✏️ The brep leaves that turn `before` into `after`: `move-vertex` for every moved vertex, then `replace-curve` and `replace-surface` for every curve and surface that has to follow, in that order. A line follows its two ends and a plane its re-fit; every other kind (circle, ellipse, nurbs curve; cylinder, cone, sphere, torus, nurbs surface) is carried as a whole only when all vertices it is bounded by moved by the same offset (a rigid translation of its origin, center or control points); a curve or surface that would have to deform is not representable by its kind and is refused as [`CadLinkedEditError::Unrepresentable`] naming it.
pub fn brep_leaves_of_edit(before: &SemioBrepSnapshot, after: &CadGeometry) -> Result<Vec<SemioBrepMutation>, CadLinkedEditError> {
    let positions: BTreeMap<&str, [f64; 3]> = after.vertices.iter().map(|vertex| (vertex.id.as_str(), vertex.position)).collect();
    let position_of = |id: &str, fallback: [f64; 3]| positions.get(id).copied().unwrap_or(fallback);
    let moves = before.vertices.iter().filter(|vertex| differs(array(&vertex.point), position_of(&vertex.id, array(&vertex.point)))).map(|vertex| SemioBrepMutation::MoveVertex(MoveVertex { vertex_id: vertex.id.clone(), new_point: point(position_of(&vertex.id, array(&vertex.point))) }));
    let start_of = |id: &str| before.vertices.iter().find(|vertex| vertex.id == id).map(|vertex| array(&vertex.point)).unwrap_or([0.0; 3]);
    let mut curves: Vec<SemioBrepMutation> = Vec::new();
    for edge in &before.edges {
        let ends = [edge.start_vertex.as_str(), edge.end_vertex.as_str()];
        let replacement = match &edge.curve {
            BrepCurve::Line { origin, direction } => {
                let start = position_of(&edge.start_vertex, start_of(&edge.start_vertex));
                let end = position_of(&edge.end_vertex, start_of(&edge.end_vertex));
                let line = [end[0] - start[0], end[1] - start[1], end[2] - start[2]];
                (differs(array(origin), start) || differs(array(direction), line)).then(|| BrepCurve::Line { origin: point(start), direction: point(line) })
            }
            other => match follow_of(before, ends.into_iter(), &position_of) {
                Follow::Unmoved => None,
                Follow::Deformed => return Err(CadLinkedEditError::Unrepresentable(edge.id.clone())),
                Follow::Translated(delta) => Some(match other {
                    BrepCurve::Circle { center, axis, radius } => BrepCurve::Circle { center: shifted(center, delta), axis: axis.clone(), radius: *radius },
                    BrepCurve::Ellipse { center, axis, radius_major, radius_minor } => BrepCurve::Ellipse { center: shifted(center, delta), axis: axis.clone(), radius_major: *radius_major, radius_minor: *radius_minor },
                    BrepCurve::Nurbs { control_points, weights, degree, knots } => BrepCurve::Nurbs { control_points: control_points.iter().map(|pole| shifted(pole, delta)).collect(), weights: weights.clone(), degree: *degree, knots: knots.clone() },
                    BrepCurve::Line { .. } => unreachable!("lines are handled above"),
                }),
            },
        };
        curves.extend(replacement.map(|new_curve| SemioBrepMutation::ReplaceCurve(ReplaceCurve { edge_id: edge.id.clone(), new_curve })));
    }
    let mut surfaces: Vec<SemioBrepMutation> = Vec::new();
    for face in &before.faces {
        let replacement = match &face.surface {
            BrepSurface::Plane { origin, normal } => {
                let fitted = after.faces.iter().find(|candidate| candidate.id == face.id);
                fitted.filter(|fitted| differs(array(origin), fitted.surface.origin) || differs(array(normal), fitted.surface.normal)).map(|fitted| BrepSurface::Plane { origin: point(fitted.surface.origin), normal: point(fitted.surface.normal) })
            }
            other => match follow_of(before, face_vertex_ids(before, face), &position_of) {
                Follow::Unmoved => None,
                Follow::Deformed => return Err(CadLinkedEditError::Unrepresentable(face.id.clone())),
                Follow::Translated(delta) => Some(match other {
                    BrepSurface::Cylinder { origin, axis, radius } => BrepSurface::Cylinder { origin: shifted(origin, delta), axis: axis.clone(), radius: *radius },
                    BrepSurface::Cone { origin, axis, radius, half_angle } => BrepSurface::Cone { origin: shifted(origin, delta), axis: axis.clone(), radius: *radius, half_angle: *half_angle },
                    BrepSurface::Sphere { center, radius } => BrepSurface::Sphere { center: shifted(center, delta), radius: *radius },
                    BrepSurface::Torus { center, axis, major_radius, minor_radius } => BrepSurface::Torus { center: shifted(center, delta), axis: axis.clone(), major_radius: *major_radius, minor_radius: *minor_radius },
                    BrepSurface::Nurbs { control_points, weights, u_count, v_count, degree_u, degree_v, knots_u, knots_v } => BrepSurface::Nurbs { control_points: control_points.iter().map(|pole| shifted(pole, delta)).collect(), weights: weights.clone(), u_count: *u_count, v_count: *v_count, degree_u: *degree_u, degree_v: *degree_v, knots_u: knots_u.clone(), knots_v: knots_v.clone() },
                    BrepSurface::Plane { .. } => unreachable!("planes are handled above"),
                }),
            },
        };
        surfaces.extend(replacement.map(|new_surface| SemioBrepMutation::ReplaceSurface(ReplaceSurface { face_id: face.id.clone(), new_surface })));
    }
    Ok(moves.chain(curves).chain(surfaces).collect())
}
//#endregion ✏️Write

//#region 🔗️Move
/// 🧱️ The leaves one topology child receives.
#[derive(Clone, Debug, PartialEq)]
pub struct CadBrepChildLeaves {
    pub child_id: String,
    pub leaves: Vec<SemioBrepMutation>,
}

/// 🔗️ A primitive move carried across topology children: the leaves of every child that changed (in child order) and what the edit reached or could not reach.
#[derive(Clone, Debug, PartialEq)]
pub struct CadBrepLinkedMove {
    pub children: Vec<CadBrepChildLeaves>,
    pub outcome: CadLinkedEditOutcome,
}

/// 🔗️ Translates the primitives `moves` name in the first child of `breps` that holds them and in every primitive of the other children with the same hash; `breps` pairs a child id with its content. A move naming a primitive no child holds is [`CadLinkedEditError::UnknownPrimitive`].
pub fn linked_brep_move(breps: &[(String, SemioBrepSnapshot)], moves: &[CadPrimitiveMove]) -> Result<CadBrepLinkedMove, CadLinkedEditError> {
    let mut models: Vec<CadLinkedModel> = breps.iter().map(|(id, brep)| CadLinkedModel { id: id.clone(), geometry: cad_geometry_of_brep(brep) }).collect();
    let first = moves.first().ok_or_else(|| CadLinkedEditError::UnknownPrimitive(String::new()))?;
    let origin = models.iter().find(|model| primitive_vertex_ids(&model.geometry, &first.primitive_id).is_some()).map(|model| model.id.clone()).ok_or_else(|| CadLinkedEditError::UnknownPrimitive(first.primitive_id.clone()))?;
    let outcome = apply_linked_edit(&mut models, &origin, &CadGeometryEdit::TranslatePrimitives { moves: moves.to_vec() })?;
    let children = breps
        .iter()
        .zip(models.iter())
        .map(|((child_id, brep), model)| brep_leaves_of_edit(brep, &model.geometry).map(|leaves| (!leaves.is_empty()).then(|| CadBrepChildLeaves { child_id: child_id.clone(), leaves })))
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .flatten()
        .collect();
    Ok(CadBrepLinkedMove { children, outcome })
}
//#endregion 🔗️Move

#[cfg(test)]
include!("../🧪️tests/🔬️brep-bridge-unit/🦀️.rs");
