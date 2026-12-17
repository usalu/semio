//! 🪚️ Exact tapered capsule boundary for the dovetail router's edge-entering sweep.
use semio_framework_3d_brep_construction::euler::{add_face, add_shell, add_solid, make_edge, make_vertex};
use semio_framework_3d_brep_curve::{Curve2, Curve3};
use semio_framework_3d_brep_representation::{arena::{ArenaId, EdgeId, FaceId}, topology::{Body, history::OpRecorder, make_loop}};
use semio_framework_3d_brep_surface::Surface;
use semio_framework_3d_brep_tolerance::Tol;
use semio_framework_3d_brep_vector::{Pnt2, Pnt3, Vec2, Vec3, matrix::Frame3};
use std::f64::consts::FRAC_PI_2;

type Trim = (usize, bool, Curve2, bool);

fn plane_line(frame: Frame3, a: Pnt3, b: Pnt3) -> Curve2 {
    let a = frame.to_local(a);
    let b = frame.to_local(b);
    Curve2::Line { origin: Pnt2::new(a.x, a.y), dir: Vec2::new(b.x - a.x, b.y - a.y) }
}

fn capsule_face(body: &mut Body, recorder: &mut OpRecorder, edges: &[(EdgeId, (f64, f64))], surface: Surface, trims: Vec<Trim>) -> Option<FaceId> {
    let members: Vec<_> = trims.iter().map(|(i, forward, _, _)| (edges[*i].0, *forward)).collect();
    let ring = make_loop(body, FaceId::from_raw(0, 0), &members);
    for (coedge, (i, _, curve, reflect)) in body.loop_coedges(ring).into_iter().zip(trims) {
        let pcurve = body.curves2.insert(curve);
        let coedge = body.coedges.get_mut(coedge)?;
        coedge.pcurve = Some(pcurve);
        let (low, high) = edges[i].1;
        coedge.prange = if reflect { (-low, -high) } else { (low, high) };
    }
    let surface = body.surfaces.insert(surface);
    let face = add_face(body, surface, Some(ring), vec![], false, Tol::DEFAULT, recorder);
    body.loops.get_mut(ring)?.face = face;
    Some(face)
}

/// 🧱️ Builds a private tapered capsule with two analytic semicones and four planar faces.
pub fn build_dovetail_capsule(length: f64, bottom_radius: f64, top_radius: f64, height: f64) -> Option<Body> {
    let tolerance = Tol::DEFAULT.value();
    let taper = (bottom_radius - top_radius) / height;
    let apex = bottom_radius / taper;
    if ![length, bottom_radius, top_radius, height, taper, apex].into_iter().all(f64::is_finite)
        || length <= tolerance || height <= tolerance || top_radius <= tolerance || bottom_radius - top_radius <= tolerance { return None; }

    let point = |index: usize| {
        let radius = if index < 4 { bottom_radius } else { top_radius };
        Pnt3::new(if matches!(index % 4, 1 | 2) { length } else { 0.0 }, if index % 4 < 2 { -radius } else { radius }, if index < 4 { 0.0 } else { height })
    };
    let center = |i: usize| if i % 4 == 1 { length } else { 0.0 };
    let angular_range = |i: usize| if i % 4 == 1 { (-FRAC_PI_2, FRAC_PI_2) } else { (FRAC_PI_2, 3.0 * FRAC_PI_2) };
    let endpoints = |i: usize| if i < 8 { [i, i / 4 * 4 + (i + 1) % 4] } else { [i - 8, i - 4] };
    let mut body = Body::new();
    let mut recorder = OpRecorder::new();
    let vertices: Vec<_> = (0..8).map(|i| make_vertex(&mut body, point(i), Tol::DEFAULT, &mut recorder)).collect();
    let edges: Vec<_> = (0..12).map(|i| {
        let [a, b] = endpoints(i);
        let (curve, range) = if i < 8 && i % 2 == 1 {
            let frame = Frame3 { origin: Pnt3::new(center(i), 0.0, point(i).z), ..Frame3::WORLD };
            (Curve3::Circle { frame, radius: point(i).y.abs() }, angular_range(i))
        } else {
            (Curve3::Line { origin: point(a), dir: point(b) - point(a) }, (0.0, 1.0))
        };
        let curve = body.curves3.insert(curve);
        (make_edge(&mut body, curve, range, vertices[a], vertices[b], Tol::DEFAULT, &mut recorder), range)
    }).collect();
    let planar_trims = |frame: Frame3, order: &[(usize, bool)]| order.iter().map(|&(i, forward)| {
        let [a, b] = endpoints(i);
        let curve = if i < 8 && i % 2 == 1 {
            Curve2::Circle { center: Pnt2::new(center(i), 0.0), radius: point(i).y.abs() }
        } else {
            plane_line(frame, point(a), point(b))
        };
        (i, forward, curve, i < 8 && i % 2 == 1 && frame.z.z < 0.0)
    }).collect();
    let mut faces = Vec::with_capacity(6);
    let base = Frame3 { origin: Pnt3::new(0.0, 0.0, 0.0), x: Vec3::X, y: -Vec3::Y, z: -Vec3::Z };
    let top = Frame3 { origin: Pnt3::new(0.0, 0.0, height), ..Frame3::WORLD };
    faces.push(capsule_face(&mut body, &mut recorder, &edges, Surface::Plane { frame: base }, planar_trims(base, &[(3, false), (2, false), (1, false), (0, false)]))?);
    faces.push(capsule_face(&mut body, &mut recorder, &edges, Surface::Plane { frame: top }, planar_trims(top, &[(4, true), (5, true), (6, true), (7, true)]))?);
    for start in 0..4 {
        let end = (start + 1) % 4;
        let order = [(start, true), (8 + end, true), (4 + start, false), (8 + start, false)];
        let (surface, trims) = if start % 2 == 0 {
            let x = (point(end) - point(start)).normalized()?;
            let y = (point(start + 4) - point(start)).normalized()?;
            let frame = Frame3 { origin: point(start), x, y, z: x.cross(y) };
            (Surface::Plane { frame }, planar_trims(frame, &order))
        } else {
            let frame = Frame3 { origin: Pnt3::new(center(start), 0.0, apex), x: Vec3::X, y: -Vec3::Y, z: -Vec3::Z };
            let (low, high) = angular_range(start);
            let fixed_u = |theta: f64| Curve2::Line { origin: Pnt2::new(-theta, apex), dir: Vec2::new(0.0, -height) };
            let arc = |z: f64| Curve2::Line { origin: Pnt2::new(0.0, apex - z), dir: Vec2::new(-1.0, 0.0) };
            let curves = [arc(0.0), fixed_u(high), arc(height), fixed_u(low)];
            let trims = order.into_iter().zip(curves).map(|((i, forward), curve)| (i, forward, curve, false)).collect();
            (Surface::Cone { frame, half_angle: taper.atan() }, trims)
        };
        faces.push(capsule_face(&mut body, &mut recorder, &edges, surface, trims)?);
    }
    let shell = add_shell(&mut body, faces, &mut recorder);
    add_solid(&mut body, shell, vec![], &mut recorder);
    Some(body)
}
