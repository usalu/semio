//! 🌐️ Two whole spheres, combined from their centres and radii alone, so their seam orientations never matter. See [`super`].

use super::*;
use semio_framework_3d_brep_construction::primitives::attach_face;
use semio_framework_3d_brep_curve::Curve3;
use std::f64::consts::{FRAC_PI_2, TAU};

/// 🌐️ A solid that is one entire ball: a single spherical face bounded by nothing but its own seam and pole edges.
#[derive(Clone, Copy)]
struct Ball {
    centre: Pnt3,
    radius: f64,
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn whole_ball(body: &Body, solid: SolidId, tol: f64) -> Option<Ball> {
    let data = body.solids.get(solid)?;
    if !data.inners.is_empty() {
        return None;
    }
    let &[face] = body.shells.get(data.outer)?.faces.as_slice() else { return None };
    let face_data = body.faces.get(face)?;
    if !face_data.inners.is_empty() {
        return None;
    }
    let Surface::Sphere { frame, radius } = body.surfaces.get(face_data.surface)? else { return None };
    let edges: Vec<EdgeId> = body.face_coedges(face).into_iter().filter_map(|coedge| body.coedges.get(coedge).map(|coedge| coedge.edge)).collect();
    let closed = !edges.is_empty()
        && edges.iter().all(|&edge| {
            edges.iter().filter(|&&other| other == edge).count() == 2 || body.edges.get(edge).is_some_and(|edge| body.curves3.get(edge.curve).is_some_and(|curve| curve3_extent(curve, edge.range) <= tol))
        });
    closed.then_some(Ball { centre: frame.origin, radius: *radius })
}

/// 🧢️ The part of the sphere `(frame, radius)` on one side of the circle `rim` at `latitude`: towards `frame.z` when `north`,
/// otherwise away from it. Both caps of a result use the same `rim` edge, so they are stitched by construction.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn spherical_cap(body: &mut Body, (frame, radius): (Frame3, f64), (latitude, north, flipped): (f64, bool, bool), (rim, rim_vertex): (EdgeId, VertexId), rec: &mut OpRecorder) -> FaceId {
    let pole_point = frame.origin + frame.z * if north { radius } else { -radius };
    let pole = make_vertex(body, pole_point, Tol::DEFAULT, rec);
    let (from, to, low, high) = if north { (rim_vertex, pole, latitude, FRAC_PI_2) } else { (pole, rim_vertex, -FRAC_PI_2, latitude) };
    let meridian = body.curves3.insert(Curve3::Circle { frame: Frame3 { origin: frame.origin, x: frame.x, y: frame.z, z: -frame.y }, radius });
    let seam = make_edge(body, meridian, (low, high), from, to, Tol::DEFAULT, rec);
    let point = body.curves3.insert(Curve3::Line { origin: pole_point, dir: Vec3::ZERO });
    let collapsed = make_edge(body, point, (0.0, TAU), pole, pole, Tol::DEFAULT, rec);
    let ring = if north { [(rim, true), (seam, true), (collapsed, false), (seam, false)] } else { [(collapsed, true), (seam, true), (rim, false), (seam, false)] };
    let surface = body.surfaces.insert(Surface::Sphere { frame, radius });
    let face = attach_face(body, surface, &ring, flipped, Tol::DEFAULT, rec);
    let trims = [
        (Pnt2::new(0.0, low), Vec2::new(1.0, 0.0), (0.0, TAU)),
        (Pnt2::new(TAU, 0.0), Vec2::new(0.0, 1.0), (low, high)),
        (Pnt2::new(0.0, high), Vec2::new(1.0, 0.0), (0.0, TAU)),
        (Pnt2::new(0.0, 0.0), Vec2::new(0.0, 1.0), (low, high)),
    ];
    if let Some(outer) = body.faces.get(face).and_then(|face| face.outer) {
        for (coedge, (origin, dir, range)) in body.loop_coedges(outer).into_iter().zip(trims) {
            let pcurve = body.curves2.insert(Curve2::Line { origin, dir });
            if let Some(entry) = body.coedges.get_mut(coedge) {
                entry.pcurve = Some(pcurve);
                entry.prange = range;
            }
        }
    }
    face
}

/// 🌗️ Two spheres whose surfaces cross in a circle: the result is one cap of each, both charted around the line of centres,
/// where that circle is a parallel of latitude.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn crossing_spheres(body: &mut Body, a: Ball, b: Ball, op: BooleanOp, rec: &mut OpRecorder) -> Result<SolidId, KernelError> {
    let axis = b.centre - a.centre;
    let distance = axis.norm();
    let frame = Frame3::from_normal(a.centre, axis).ok_or_else(|| KernelError::Boolean(BooleanError::InvalidResult("sphere centres define no axis".into())))?;
    let offset = (a.radius * a.radius - b.radius * b.radius + distance * distance) / (2.0 * distance);
    let rim_radius = (a.radius * a.radius - offset * offset).max(0.0).sqrt();
    let rim_frame = Frame3 { origin: a.centre + frame.z * offset, ..frame };
    let rim_vertex = make_vertex(body, rim_frame.origin + frame.x * rim_radius, Tol::DEFAULT, rec);
    let circle = body.curves3.insert(Curve3::Circle { frame: rim_frame, radius: rim_radius });
    let rim = make_edge(body, circle, (0.0, TAU), rim_vertex, rim_vertex, Tol::DEFAULT, rec);
    let first = spherical_cap(body, (frame, a.radius), (offset.atan2(rim_radius), matches!(op, BooleanOp::Intersect), false), (rim, rim_vertex), rec);
    let second = spherical_cap(body, (Frame3 { origin: b.centre, ..frame }, b.radius), ((offset - distance).atan2(rim_radius), matches!(op, BooleanOp::Unite), matches!(op, BooleanOp::Cut)), (rim, rim_vertex), rec);
    solid_from_outer_faces(body, vec![first, second], vec![], rec)
}

/// ⚡️ Exact answer for two whole spheres in every position: coincident, nested, touching, crossing or apart. Contacts within
/// `tol` count as touching without overlap. `None` when an operand is not a whole sphere.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn whole_sphere_fast_path(body: &mut Body, a: SolidId, b: SolidId, op: BooleanOp, tol: f64, rec: &mut OpRecorder) -> Result<Option<SolidId>, KernelError> {
    let (Some(first), Some(second)) = (whole_ball(body, a, tol), whole_ball(body, b, tol)) else { return Ok(None) };
    let distance = (second.centre - first.centre).norm();
    let (ra, rb) = (first.radius, second.radius);
    let solid = if (ra - rb).abs() <= tol && distance <= 2.0 * tol {
        match op {
            BooleanOp::Unite | BooleanOp::Intersect => copy_solid(body, a, rec)?,
            BooleanOp::Cut => return Err(KernelError::Boolean(BooleanError::EmptyResult)),
        }
    } else if distance >= ra + rb - tol {
        match op {
            BooleanOp::Unite => {
                let mut faces = detached_copy_of_outer_faces(body, a, rec)?;
                faces.extend(detached_copy_of_outer_faces(body, b, rec)?);
                solid_from_outer_faces(body, faces, vec![], rec)?
            }
            BooleanOp::Cut => copy_solid(body, a, rec)?,
            BooleanOp::Intersect => return Err(KernelError::Boolean(BooleanError::EmptyResult)),
        }
    } else if distance + rb <= ra + tol {
        match op {
            BooleanOp::Unite => copy_solid(body, a, rec)?,
            BooleanOp::Intersect => copy_solid(body, b, rec)?,
            BooleanOp::Cut => {
                let outer = detached_copy_of_outer_faces(body, a, rec)?;
                let inner = detached_copy_of_outer_faces(body, b, rec)?;
                for &face in &inner {
                    flip_face(body, face);
                }
                solid_from_outer_faces(body, outer, vec![inner], rec)?
            }
        }
    } else if distance + ra <= rb + tol {
        match op {
            BooleanOp::Unite => copy_solid(body, b, rec)?,
            BooleanOp::Intersect => copy_solid(body, a, rec)?,
            BooleanOp::Cut => return Err(KernelError::Boolean(BooleanError::EmptyResult)),
        }
    } else {
        crossing_spheres(body, first, second, op, rec)?
    };
    Ok(Some(solid))
}
