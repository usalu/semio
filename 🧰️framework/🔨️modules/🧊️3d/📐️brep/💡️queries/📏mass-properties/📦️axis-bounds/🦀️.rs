//! 📦️ Axis bounds: the world-axis extrema of a solid from its trim curves and the interior extrema of its curved faces. See [`super`].

use super::*;
use crate::classification::point_in_face_uv_closure;
use std::f64::consts::{PI, TAU};

/// 📦️ Smallest world-axis box of `solid`: exact for planar, cylindrical, conical, spherical and toroidal faces bounded by lines and conics; a spline curve or surface contributes its control net, which contains it.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn solid_axis_bounds(body: &Body, solid: SolidId) -> Result<AxisAlignedBox, KernelError> {
    let faces = body.solid_faces(solid);
    if faces.is_empty() {
        return Err(KernelError::MissingEntity("solid has no faces".into()));
    }
    if let Some(bounds) = full_sphere_bounds(body, solid) {
        return Ok(bounds);
    }
    let mut points = Vec::new();
    for face in faces {
        boundary_extrema(body, face, &mut points)?;
        surface_extrema(body, face, &mut points)?;
    }
    bounds_of(&points).ok_or_else(|| KernelError::InvalidInput("solid has no geometry samples".into()))
}

/// 🔮️ The box of a solid that is one entire sphere, `None` for any other solid.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn full_sphere_bounds(body: &Body, solid: SolidId) -> Option<AxisAlignedBox> {
    let (center, radius, _) = full_sphere(body, solid)?;
    let reach = Vec3::new(radius, radius, radius);
    bounds_of(&[center + reach, center - reach])
}

/// 🧩️ The share of one face in [`solid_axis_bounds`], for callers that bound a solid one face at a time: the union over its
/// faces is the solid's box unless [`full_sphere_bounds`] answers. `None` when the face has no geometry samples.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn face_axis_bounds(body: &Body, face: FaceId) -> Result<Option<AxisAlignedBox>, KernelError> {
    let mut points = Vec::new();
    boundary_extrema(body, face, &mut points)?;
    surface_extrema(body, face, &mut points)?;
    Ok(bounds_of(&points))
}

fn bounds_of(points: &[Pnt3]) -> Option<AxisAlignedBox> {
    let &first = points.first()?;
    let (mut min, mut max) = (first, first);
    for p in points {
        min = Pnt3::new(min.x.min(p.x), min.y.min(p.y), min.z.min(p.z));
        max = Pnt3::new(max.x.max(p.x), max.y.max(p.y), max.z.max(p.z));
    }
    Some(AxisAlignedBox { min, max })
}

fn boundary_extrema(body: &Body, face: FaceId, points: &mut Vec<Pnt3>) -> Result<(), KernelError> {
    for loop_id in body.face_loops(face) {
        for coedge in body.loop_coedges(loop_id) {
            let edge_id = body.coedges.get(coedge).ok_or_else(|| KernelError::MissingEntity("coedge".into()))?.edge;
            let edge = body.edges.get(edge_id).ok_or_else(|| KernelError::MissingEntity("edge".into()))?;
            let curve = body.curves3.get(edge.curve).ok_or_else(|| KernelError::MissingEntity("curve".into()))?;
            for vertex in [edge.v0, edge.v1] {
                points.push(body.vertices.get(vertex).ok_or_else(|| KernelError::MissingEntity("vertex".into()))?.position);
            }
            curve_extrema(curve, edge.range, points);
        }
    }
    Ok(())
}

fn curve_extrema(curve: &Curve3, range: (f64, f64), points: &mut Vec<Pnt3>) {
    let (frame, major, minor) = match curve {
        Curve3::Line { .. } => return points.extend([curve.eval(range.0), curve.eval(range.1)]),
        Curve3::Nurbs { controls, .. } => return points.extend(controls.iter().copied()),
        Curve3::Circle { frame, radius } => (frame, *radius, *radius),
        Curve3::Ellipse { frame, major_radius, minor_radius } => (frame, *major_radius, *minor_radius),
    };
    points.extend([curve.eval(range.0), curve.eval(range.1)]);
    let (low, high) = (range.0.min(range.1), range.0.max(range.1));
    for (x, y) in frame.x.to_array().into_iter().zip(frame.y.to_array()) {
        let turn = (minor * y).atan2(major * x);
        for angle in [turn, turn + PI] {
            if (angle - low).rem_euclid(TAU) <= high - low + 1e-12 {
                points.push(curve.eval(angle));
            }
        }
    }
}

fn surface_extrema(body: &Body, face: FaceId, points: &mut Vec<Pnt3>) -> Result<(), KernelError> {
    let surface = face_surface(body, face)?;
    let frame = match surface {
        Surface::Plane { .. } | Surface::Cylinder { .. } | Surface::Cone { .. } => return Ok(()),
        Surface::Nurbs { controls, .. } => {
            points.extend(controls.iter().flatten().copied());
            return Ok(());
        }
        Surface::Sphere { frame, .. } | Surface::Torus { frame, .. } => frame,
    };
    for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
        for side in [axis, -axis] {
            let local = frame.to_local_vector(side);
            let mut candidates = Vec::new();
            match surface {
                Surface::Sphere { radius, .. } => candidates.push((local.y.atan2(local.x), local.z.clamp(-1.0, 1.0).asin(), frame.origin + side * *radius)),
                _ => {
                    let planar = local.x.hypot(local.y);
                    let turns = if planar < 1e-12 { vec![(0.0, planar)] } else { vec![(local.y.atan2(local.x), planar), ((-local.y).atan2(-local.x), -planar)] };
                    for (u, cosine) in turns {
                        let v = local.z.atan2(cosine);
                        candidates.push((u, v, surface.eval(u, v)));
                    }
                }
            }
            for (u, v, point) in candidates {
                if face_reaches(body, face, u.rem_euclid(TAU), v, surface.is_v_periodic())? {
                    points.push(point);
                }
            }
        }
    }
    Ok(())
}

fn face_reaches(body: &Body, face: FaceId, u: f64, v: f64, v_periodic: bool) -> Result<bool, KernelError> {
    let trimmed = body.faces.get(face).is_some_and(|f| f.outer.is_some()) && body.face_coedges(face).into_iter().all(|coedge| body.coedges.get(coedge).is_some_and(|c| c.pcurve.is_some()));
    if !trimmed {
        return Ok(true);
    }
    let v = if v_periodic { v.rem_euclid(TAU) } else { v };
    let turns: &[f64] = if v_periodic { &[-TAU, 0.0, TAU] } else { &[0.0] };
    for du in [-TAU, 0.0, TAU] {
        for dv in turns {
            if point_in_face_uv_closure(body, face, Pnt2::new(u + du, v + dv), 1e-9)? {
                return Ok(true);
            }
        }
    }
    Ok(false)
}
