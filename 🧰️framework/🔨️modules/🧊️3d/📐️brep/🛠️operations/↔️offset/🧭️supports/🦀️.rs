//! 🧭️ Exact rebuild of a boundary on new supports: the nearest point shared by the adjacent surfaces,
//! lines and circles that keep their parameterization, and p-curves that keep their seam side.

use super::*;
use semio_framework_3d_brep_surface::surface_ops::closest_uv;

const MEET_ITERATIONS: usize = 40;

/// 📏️ How far a rebuilt boundary may be from its supports.
const EXACT: f64 = 1e-7;

/// 🦶️ The nearest point of a support with its unit normal, or the apex of a cone for a point on its axis.
enum Foot {
    On(Pnt3, Vec3),
    Apex(Pnt3),
}

/// 🧭️ The unit vector along `vector`, `None` when it is too short to name a direction.
fn direction(vector: Vec3) -> Option<Vec3> {
    let length = vector.norm();
    (length > 1e-9).then(|| vector * (1.0 / length))
}

/// 🦶️ The nearest point of `surface` to `point`.
fn foot(surface: &Surface, point: Pnt3) -> Option<Foot> {
    match surface {
        Surface::Plane { frame } => Some(Foot::On(point - frame.z * (point - frame.origin).dot(frame.z), frame.z)),
        Surface::Cylinder { frame, radius } => {
            let delta = point - frame.origin;
            let axial = frame.z * delta.dot(frame.z);
            let normal = direction(delta - axial)?;
            Some(Foot::On(frame.origin + axial + normal * *radius, normal))
        }
        Surface::Sphere { frame, radius } => {
            let normal = direction(point - frame.origin)?;
            Some(Foot::On(frame.origin + normal * *radius, normal))
        }
        Surface::Torus { frame, major_radius, minor_radius } => {
            let delta = point - frame.origin;
            let ring = frame.origin + direction(delta - frame.z * delta.dot(frame.z))? * *major_radius;
            let normal = direction(point - ring)?;
            Some(Foot::On(ring + normal * *minor_radius, normal))
        }
        Surface::Cone { frame, half_angle } => {
            let delta = point - frame.origin;
            let height = delta.dot(frame.z);
            let across = delta - frame.z * height;
            let Some(radial) = direction(across) else { return Some(Foot::Apex(frame.origin)) };
            let (sin, cos) = half_angle.sin_cos();
            let along = (across.norm() * sin + height * cos).max(0.0);
            Some(Foot::On(frame.origin + radial * (along * sin) + frame.z * (along * cos), radial * cos - frame.z * sin))
        }
        Surface::Nurbs { .. } => {
            let nearest = closest_uv(surface, surface.domain(), point, OFFSET_TOL);
            Some(Foot::On(surface.eval(nearest.u, nearest.v), surface.normal(nearest.u, nearest.v)?))
        }
    }
}

/// 🎯️ The point reached from `start` that lies on every support, moving as little as possible and,
/// with `across`, staying in the plane through `start` normal to it; `None` when the supports share
/// no such point.
pub(super) fn meet(start: Pnt3, supports: &[Surface], across: Option<Vec3>) -> Option<Pnt3> {
    let tolerance = 1e-9 * start.to_vec().norm().max(1.0);
    let mut point = start;
    for _ in 0..MEET_ITERATIONS {
        let mut constraints: Vec<(Vec3, f64)> = Vec::with_capacity(supports.len() + 3);
        let mut worst = 0.0_f64;
        for support in supports {
            match foot(support, point)? {
                Foot::On(on, normal) => {
                    worst = worst.max(on.distance(point));
                    constraints.push((normal, normal.dot(on - point)));
                }
                Foot::Apex(apex) => {
                    worst = worst.max(apex.distance(point));
                    constraints.extend([Vec3::X, Vec3::Y, Vec3::Z].map(|axis| (axis, axis.dot(apex - point))));
                }
            }
        }
        if worst <= tolerance {
            return Some(point);
        }
        if let Some(normal) = across {
            constraints.push((normal, normal.dot(start - point)));
        }
        point = point + independent_displacement(&constraints);
    }
    None
}

/// 🤝️ Whether two faces touch without a crease at `point`.
pub(super) fn tangent_at(body: &Body, first: FaceId, second: FaceId, point: Pnt3) -> bool {
    let normal = |face: FaceId| {
        let surface = body.surfaces.get(body.faces.get(face)?.surface)?;
        match foot(surface, point)? {
            Foot::On(_, normal) => Some(normal),
            Foot::Apex(_) => None,
        }
    };
    matches!((normal(first), normal(second)), (Some(a), Some(b)) if a.dot(b).abs() > 1.0 - 1e-9)
}

/// 📐️ Whether any edge of the faces is a crease, i.e. has a corner a rounded offset could round.
pub(super) fn has_sharp_edge(body: &Body, faces: &[FaceId]) -> bool {
    let scope: HashSet<FaceId> = faces.iter().copied().collect();
    solid_edges(body, &scope).into_iter().any(|edge| {
        let adjacent = edge_unique_faces(body, &scope, edge);
        let Some((entity, curve)) = body.edges.get(edge).and_then(|entity| Some((entity, body.curves3.get(entity.curve)?))) else { return false };
        adjacent.len() == 2 && !tangent_at(body, adjacent[0], adjacent[1], curve.eval(0.5 * (entity.range.0 + entity.range.1)))
    })
}

/// 〰️ The line or circle that replaces `curve` on `supports` between the vertex positions `ends`,
/// with the trim on it. `Ok(None)` when the intersection is neither, so it has to be computed
/// surface against surface.
pub(super) fn line_or_circle(curve: &Curve3, range: (f64, f64), ends: [Pnt3; 2], closed: bool, supports: &[Surface]) -> Result<Option<(Curve3, (f64, f64))>, OffsetRefusal> {
    let span = range.1 - range.0;
    let parameters = [0.25, 0.5, 0.75].map(|fraction| range.0 + span * fraction);
    let mut samples = [Pnt3::new(0.0, 0.0, 0.0); 3];
    for (sample, t) in samples.iter_mut().zip(parameters) {
        let tangent = match curve {
            Curve3::Line { dir, .. } => direction(*dir),
            Curve3::Circle { frame, .. } => Some(frame.to_world_vector(Vec3::new(-t.sin(), t.cos(), 0.0))),
            _ => None,
        };
        let Some(point) = tangent.and_then(|tangent| meet(curve.eval(t), supports, Some(tangent))) else { return Ok(None) };
        *sample = point;
    }
    match curve {
        Curve3::Line { .. } => {
            let Some(along) = direction(samples[2] - samples[0]) else { return Ok(None) };
            let off = |point: Pnt3| (point - samples[0]).cross(along).norm();
            if closed || off(samples[1]) > EXACT || ends.iter().any(|&end| off(end) > EXACT) {
                return Ok(None);
            }
            let length = (ends[1] - ends[0]).dot(along);
            if length <= OFFSET_TOL {
                return Err(OffsetRefusal::EdgeCollapses);
            }
            Ok(Some((Curve3::Line { origin: ends[0], dir: along }, (0.0, length))))
        }
        Curve3::Circle { frame, .. } => {
            let center = frame.origin + frame.z * (samples[1] - frame.origin).dot(frame.z);
            let radius = (samples[1] - center).dot(frame.to_world_vector(Vec3::new(parameters[1].cos(), parameters[1].sin(), 0.0)));
            if radius <= OFFSET_TOL {
                return Err(OffsetRefusal::RadiusCollapses);
            }
            let moved = Curve3::Circle { frame: Frame3 { origin: center, ..*frame }, radius };
            if samples.iter().zip(parameters).any(|(&sample, t)| moved.eval(t).distance(sample) > EXACT) {
                return Ok(None);
            }
            let angle = |point: Pnt3, near: f64| {
                let local = point - center;
                nearest_turn(local.dot(frame.y).atan2(local.dot(frame.x)), near)
            };
            let first = angle(ends[0], range.0);
            let last = if closed { first + span } else { angle(ends[1], range.1) };
            if (last - first) * span <= 1e-12 {
                return Err(OffsetRefusal::EdgeCollapses);
            }
            if moved.eval(first).distance(ends[0]) > EXACT || moved.eval(last).distance(ends[1]) > EXACT {
                return Ok(None);
            }
            Ok(Some((moved, (first, last))))
        }
        _ => Ok(None),
    }
}

/// 🔁️ The representative of `angle` closest to `near`.
fn nearest_turn(angle: f64, near: f64) -> f64 {
    angle + std::f64::consts::TAU * ((near - angle) / std::f64::consts::TAU).round()
}

/// 📍️ The `(u, v)` of a point of a surface of revolution, on the branch closest to `near`.
fn revolution_parameters(surface: &Surface, point: Pnt3, near: Pnt2) -> Option<Pnt2> {
    let frame = match surface {
        Surface::Cylinder { frame, .. } | Surface::Cone { frame, .. } | Surface::Sphere { frame, .. } | Surface::Torus { frame, .. } => frame,
        Surface::Plane { .. } | Surface::Nurbs { .. } => return None,
    };
    let local = frame.to_local(point);
    let rho = local.x.hypot(local.y);
    let u = if rho <= 1e-9 { near.x } else { nearest_turn(local.y.atan2(local.x), near.x) };
    let v = match surface {
        Surface::Sphere { .. } => local.z.atan2(rho),
        Surface::Torus { major_radius, .. } => nearest_turn(local.z.atan2(rho - major_radius), near.y),
        _ => local.z,
    };
    Some(Pnt2::new(u, v))
}

/// 📎️ The straight p-curve of a rebuilt boundary that keeps the side of the seam `hint` was on;
/// `None` when the boundary is not straight in `(u, v)`.
pub(super) fn carried_pcurve(surface: &Surface, hint: &Curve2, hint_range: (f64, f64), curve: &Curve3, range: (f64, f64)) -> Option<Curve2> {
    let span = range.1 - range.0;
    if span.abs() <= 1e-15 {
        return None;
    }
    let at = |fraction: f64| revolution_parameters(surface, curve.eval(range.0 + span * fraction), hint.eval(hint_range.0 + (hint_range.1 - hint_range.0) * fraction));
    let (first, last) = (at(0.0)?, at(1.0)?);
    let dir = Vec2::new((last.x - first.x) / span, (last.y - first.y) / span);
    let line = Curve2::Line { origin: Pnt2::new(first.x - dir.x * range.0, first.y - dir.y * range.0), dir };
    [0.25, 0.5, 0.75]
        .into_iter()
        .all(|fraction| {
            let t = range.0 + span * fraction;
            let uv = line.eval(t);
            surface.eval(uv.x, uv.y).distance(curve.eval(t)) <= EXACT
        })
        .then_some(line)
}
