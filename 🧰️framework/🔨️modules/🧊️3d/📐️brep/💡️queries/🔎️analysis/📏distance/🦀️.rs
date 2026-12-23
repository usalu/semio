//! 📏 Minimum distance between two shapes and between a point and a shape, with the witness points.
//!
//! Point-to-shape distance is exact per face (analytic closest point with the trim test) and prunes faces
//! by the lower bound their bounding boxes give. Shape-to-shape distance is the stepped branch and bound of
//! [`SeparationJob`]: `distance` is realised by the two points and `lower` is proven.

use super::{ScopeMembers, ShapeKind, ShapeScope};
use semio_framework_3d_brep_queries::bounding_volume::face_aabb;
use semio_framework_3d_brep_queries::classification::point_in_solid;
use semio_framework_3d_brep_queries::mass_properties::{closest_point_on_face, Separation, SeparationJob, SeparationOperand};
use semio_framework_3d_brep_representation::arena::FaceId;
use semio_framework_3d_brep_curve::curve_ops;
use semio_framework_3d_brep_representation::error::KernelError;
use semio_framework_3d_brep_representation::topology::Body;
use semio_framework_3d_brep_vector::Pnt3;

/// 📍 The nearest pair of points between two shapes.
#[derive(Clone, Copy, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue)]
#[value(crate = "::semio_framework_value")]
pub struct ClosestPair {
    pub distance: f64,
    pub lower: f64,
    pub point_a: [f64; 3],
    pub point_b: [f64; 3],
}

/// 🧲 The nearest point of a shape to a query point; `signed` is negative inside a solid or compound.
#[derive(Clone, Copy, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue)]
#[value(crate = "::semio_framework_value")]
pub struct PointDistance {
    pub distance: f64,
    pub closest: [f64; 3],
    pub signed: Option<f64>,
}

fn array(p: Pnt3) -> [f64; 3] {
    [p.x, p.y, p.z]
}

fn box_gap(min: [f64; 3], max: [f64; 3], p: Pnt3) -> f64 {
    let gap = |axis: usize, value: f64| (min[axis] - value).max(value - max[axis]).max(0.0);
    (gap(0, p.x).powi(2) + gap(1, p.y).powi(2) + gap(2, p.z).powi(2)).sqrt()
}

fn nearest_on_faces(body: &Body, faces: &[FaceId], p: Pnt3) -> Result<Option<(Pnt3, f64)>, KernelError> {
    let mut ranked = Vec::with_capacity(faces.len());
    for &face in faces {
        let bound = face_aabb(body, face).map_or(0.0, |b| box_gap(b.min, b.max, p));
        ranked.push((bound, face));
    }
    ranked.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut best: Option<(Pnt3, f64)> = None;
    for (bound, face) in ranked {
        if best.is_some_and(|(_, d)| bound >= d) {
            break;
        }
        let (point, distance) = closest_point_on_face(body, face, p)?;
        if best.is_none_or(|(_, d)| distance < d) {
            best = Some((point, distance));
        }
    }
    Ok(best)
}

fn nearest_on_wires(body: &Body, members: &ScopeMembers, p: Pnt3) -> Option<(Pnt3, f64)> {
    let mut best: Option<(Pnt3, f64)> = None;
    for &edge in &members.edges {
        let Some(edge_ent) = body.edges.get(edge) else { continue };
        let Some(curve) = body.curves3.get(edge_ent.curve) else { continue };
        let closest = curve_ops::closest_parameter(curve, edge_ent.range, p, 1e-9);
        if best.is_none_or(|(_, d)| closest.distance < d) {
            best = Some((closest.point, closest.distance));
        }
    }
    for &vertex in &members.vertices {
        let Some(v) = body.vertices.get(vertex) else { continue };
        let distance = (v.position - p).norm();
        if best.is_none_or(|(_, d)| distance < d) {
            best = Some((v.position, distance));
        }
    }
    best
}

fn nearest(body: &Body, members: &ScopeMembers, p: Pnt3) -> Result<Option<(Pnt3, f64)>, KernelError> {
    if members.faces.is_empty() { Ok(nearest_on_wires(body, members, p)) } else { nearest_on_faces(body, &members.faces, p) }
}

/// 📌 Nearest point of `scope` to `point`, and the signed distance for solids and compounds.
pub fn point_distance(body: &Body, scope: &ShapeScope, point: Pnt3) -> Result<PointDistance, KernelError> {
    let members = scope.members(body)?;
    let (closest, distance) = nearest(body, &members, point)?.ok_or_else(|| KernelError::InvalidInput("shape has no geometry to measure against".into()))?;
    let signed = if matches!(scope.kind, ShapeKind::Solid | ShapeKind::Compound) {
        let mut inside = false;
        for &solid in &members.solids {
            if matches!(point_in_solid(body, solid, point, 1e-9)?, semio_framework_3d_brep_representation::contract::PointClassification::Inside) {
                inside = true;
            }
        }
        Some(if inside { -distance } else { distance })
    } else {
        None
    };
    Ok(PointDistance { distance, closest: array(closest), signed })
}

/// 🧺️ What a scope contributes to a separation query.
pub fn separation_operand(body: &Body, scope: &ShapeScope) -> Result<SeparationOperand, KernelError> {
    let members = scope.members(body)?;
    Ok(SeparationOperand { solids: members.solids, faces: members.faces, edges: members.edges, vertices: members.vertices, curves: Vec::new() })
}

impl From<Separation> for ClosestPair {
    fn from(found: Separation) -> Self {
        Self { distance: found.upper, lower: found.lower, point_a: found.point_a, point_b: found.point_b }
    }
}

/// 📏 Minimum distance between `a` and `b` with the nearest point on each and the proven lower bound.
///
/// Fails when either shape has no geometry. Touching or nested solids give `0` with `point_a == point_b`.
pub fn shape_distance(body: &Body, a: &ShapeScope, b: &ShapeScope) -> Result<ClosestPair, KernelError> {
    Ok(SeparationJob::new(body, separation_operand(body, a)?, separation_operand(body, b)?)?.run(body)?.into())
}
