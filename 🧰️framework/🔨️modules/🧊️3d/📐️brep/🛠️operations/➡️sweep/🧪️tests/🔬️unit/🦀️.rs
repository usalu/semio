use super::*;
use semio_framework_3d_brep_construction::primitives::{make_box, make_planar_face_from_points, make_rectangle_wire, make_regular_polygon_wire};
use semio_framework_3d_brep_queries::mass_properties::{solid_signed_volume, solid_surface_area};
use semio_framework_3d_brep_tessellation::tessellate_solid;
use semio_framework_3d_brep_validation::{is_point_edge, validate_body};
use semio_framework_3d_brep_representation::arena::{ArenaId, FaceId, SolidId};
use semio_framework_3d_brep_vector::{Pnt2, Vec2};
use std::f64::consts::TAU;

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn solid_counts(body: &Body, solid: SolidId) -> (usize, usize, usize) {
    let faces = body.solid_faces(solid);
    let mut edge_ids = std::collections::HashSet::new();
    let mut vertex_ids = std::collections::HashSet::new();
    for face in &faces {
        for coedge in body.face_coedges(*face) {
            let edge = body.coedges.get(coedge).unwrap().edge;
            edge_ids.insert(edge);
            let e = body.edges.get(edge).unwrap();
            vertex_ids.insert(e.v0);
            vertex_ids.insert(e.v1);
        }
    }
    (vertex_ids.len(), edge_ids.len(), faces.len())
}

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn no_ring_issues(body: &Body) {
    let issues = validate_body(body);
    let ring: Vec<_> = issues.iter().filter(|i| matches!(i.code, "empty-loop" | "broken-ring" | "loop-not-closed" | "next-prev-mismatch")).collect();
    assert!(ring.is_empty(), "{ring:?}");
}

/// 🔺 Direct `surface.eval(pcurve(p)) ≈ curve3.eval(t)` check for every coedge of every face
/// of `solid` that carries a p-curve — the same invariant `validate_body`'s own
/// `check_same_parameter` enforces (independent `s ∈ [0,1]` fraction across both ranges,
/// `forward` irrelevant — see `📓️w1e-primitives.md` §pcurve convention), reimplemented here
/// directly against `Curve2`/`Surface`/`Curve3::eval` (no `mass_properties` involved, so this
/// stays a clean regression guard for `➡️sweep`'s own p-curve authoring regardless of any
/// separately-reported integrator bug elsewhere).
// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn assert_pcurves_consistent(body: &Body, solid: SolidId) {
    const SAMPLES: usize = 5;
    for face in body.solid_faces(solid) {
        let surface = body.surfaces.get(body.faces.get(face).unwrap().surface).unwrap();
        for coedge in body.face_coedges(face) {
            let co = body.coedges.get(coedge).unwrap();
            let Some(pc_id) = co.pcurve else { continue };
            let pcurve = body.curves2.get(pc_id).unwrap();
            let edge = body.edges.get(co.edge).unwrap();
            let curve3 = body.curves3.get(edge.curve).unwrap();
            let (p0, p1) = co.prange;
            let (t0, t1) = edge.range;
            for i in 0..=SAMPLES {
                let s = i as f64 / SAMPLES as f64;
                let uv = pcurve.eval(p0 + (p1 - p0) * s);
                let on_surface = surface.eval(uv.x, uv.y);
                let on_curve = curve3.eval(t0 + (t1 - t0) * s);
                assert!(on_surface.distance(on_curve) < 1e-6, "pcurve mismatch on face {face:?} coedge {coedge:?} s={s}: surface.eval(pcurve)={on_surface:?} vs curve3.eval(t)={on_curve:?}");
            }
        }
    }
}

/// 🧮 Regression for the `build_prism` rail/cap pcurve-authoring bug (the `Curve3::Line`
/// lateral frame using an arbitrary `x` unrelated to the profile edge's own direction, and
/// `bottom_pc`/`top_pc`/`left_pc`/`right_pc` all assuming `u = t` / a `v`-span of exactly `1`
/// regardless of the lateral surface's actual `u_domain`/`v_top - v_bottom`) — every coedge of
/// an extruded (non-axis-aligned, so the old arbitrary-`x` frame would have been wrong) rectangle
/// must satisfy `surface.eval(pcurve(t)) == curve3.eval(t)`.
#[semio_framework_async_macros::async_test]
async fn extrude_rectangle_pcurves_are_consistent() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let face = make_planar_face_from_points(&mut body, &[Pnt3::new(0.0, 0.0, 0.0), Pnt3::new(2.0, 0.0, 0.0), Pnt3::new(2.0, 3.0, 0.0), Pnt3::new(0.0, 3.0, 0.0)], &mut rec).unwrap();
    let solid = extrude_face(&mut body, face, Vec3::Z, 4.0, &mut rec).unwrap();
    assert_pcurves_consistent(&body, solid);
    no_ring_issues(&body);
}

/// 🧮 Regression for the same `build_prism` rail pcurve-authoring bug on the `Curve3::Circle`
/// lateral (a `Surface::Cylinder`, `v = height`): the shared rail edge (a circular profile
/// collapses `left_rail`/`right_rail` to one shared edge, used via two coedges) must satisfy
/// `surface.eval(pcurve(t)) == curve3.eval(t)` on BOTH its `forward=true` and `forward=false`
/// coedge, which needs `v_top - v_bottom` (not a hardcoded `1.0`) as the rail pcurve's slope.
#[semio_framework_async_macros::async_test]
async fn extrude_circle_pcurves_are_consistent() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let frame = semio_framework_3d_brep_vector::matrix::Frame3::WORLD;
    let circle = body.curves3.insert(Curve3::Circle { frame, radius: 1.5 });
    let v = semio_framework_3d_brep_construction::euler::make_vertex(&mut body, frame.to_world(Pnt3::new(1.5, 0.0, 0.0)), semio_framework_3d_brep_tolerance::Tol::DEFAULT, &mut rec);
    let edge = semio_framework_3d_brep_construction::euler::make_edge(&mut body, circle, (0.0, TAU), v, v, semio_framework_3d_brep_tolerance::Tol::DEFAULT, &mut rec);
    let surface = body.surfaces.insert(Surface::Plane { frame });
    let loop_id = semio_framework_3d_brep_representation::topology::make_loop(&mut body, ArenaId::from_raw(0, 0), &[(edge, true)]);
    let face = semio_framework_3d_brep_construction::euler::add_face(&mut body, surface, Some(loop_id), vec![], false, semio_framework_3d_brep_tolerance::Tol::DEFAULT, &mut rec);
    body.loops.get_mut(loop_id).unwrap().face = face;
    let pc = body.curves2.insert(semio_framework_3d_brep_curve::Curve2::Circle { center: Pnt2::new(0.0, 0.0), radius: 1.5 });
    body.coedges.get_mut(body.loop_coedges(loop_id)[0]).unwrap().pcurve = Some(pc);
    body.coedges.get_mut(body.loop_coedges(loop_id)[0]).unwrap().prange = (0.0, TAU);
    let solid = extrude_face(&mut body, face, Vec3::Z, 2.0, &mut rec).unwrap();
    assert_pcurves_consistent(&body, solid);
    no_ring_issues(&body);
}

#[semio_framework_async_macros::async_test]
async fn extrude_rectangle_matches_box_topology_and_volume() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let face = make_planar_face_from_points(&mut body, &[Pnt3::new(0.0, 0.0, 0.0), Pnt3::new(2.0, 0.0, 0.0), Pnt3::new(2.0, 3.0, 0.0), Pnt3::new(0.0, 3.0, 0.0)], &mut rec).unwrap();
    let solid = extrude_face(&mut body, face, Vec3::Z, 4.0, &mut rec).unwrap();
    let (v, e, f) = solid_counts(&body, solid);
    assert_eq!((v, e, f), (8, 12, 6));
    assert_eq!(v as i64 - e as i64 + f as i64, 2);
    let vol = solid_signed_volume(&body, solid, 0.1).unwrap();
    assert!((vol - 24.0).abs() < 1e-6, "expected volume 24, got {vol}");
    let mut ref_body = Body::new();
    let mut ref_rec = OpRecorder::new();
    let ref_solid = make_box(&mut ref_body, 2.0, 3.0, 4.0, &mut ref_rec).unwrap();
    let ref_vol = solid_signed_volume(&ref_body, ref_solid, 0.1).unwrap();
    assert!((vol - ref_vol).abs() < 1e-6, "extrude vol {vol} vs make_box {ref_vol}");
    no_ring_issues(&body);
}

#[semio_framework_async_macros::async_test]
async fn extrude_rejects_zero_direction_and_distance() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let face = make_planar_face_from_points(&mut body, &[Pnt3::new(0.0, 0.0, 0.0), Pnt3::new(1.0, 0.0, 0.0), Pnt3::new(0.0, 1.0, 0.0)], &mut rec).unwrap();
    assert!(extrude_face(&mut body, face, Vec3::ZERO, 1.0, &mut rec).is_err());
    assert!(extrude_face(&mut body, face, Vec3::Z, 0.0, &mut rec).is_err());
}

#[semio_framework_async_macros::async_test]
async fn extrude_circle_produces_analytic_cylinder() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let frame = semio_framework_3d_brep_vector::matrix::Frame3::WORLD;
    let circle = body.curves3.insert(Curve3::Circle { frame, radius: 1.5 });
    let v = semio_framework_3d_brep_construction::euler::make_vertex(&mut body, frame.to_world(Pnt3::new(1.5, 0.0, 0.0)), semio_framework_3d_brep_tolerance::Tol::DEFAULT, &mut rec);
    let edge = semio_framework_3d_brep_construction::euler::make_edge(&mut body, circle, (0.0, TAU), v, v, semio_framework_3d_brep_tolerance::Tol::DEFAULT, &mut rec);
    let surface = body.surfaces.insert(Surface::Plane { frame });
    let loop_id = semio_framework_3d_brep_representation::topology::make_loop(&mut body, ArenaId::from_raw(0, 0), &[(edge, true)]);
    let face = semio_framework_3d_brep_construction::euler::add_face(&mut body, surface, Some(loop_id), vec![], false, semio_framework_3d_brep_tolerance::Tol::DEFAULT, &mut rec);
    body.loops.get_mut(loop_id).unwrap().face = face;
    let pc = body.curves2.insert(semio_framework_3d_brep_curve::Curve2::Circle { center: Pnt2::new(0.0, 0.0), radius: 1.5 });
    body.coedges.get_mut(body.loop_coedges(loop_id)[0]).unwrap().pcurve = Some(pc);
    body.coedges.get_mut(body.loop_coedges(loop_id)[0]).unwrap().prange = (0.0, TAU);
    let solid = extrude_face(&mut body, face, Vec3::Z, 2.0, &mut rec).unwrap();
    let faces = body.solid_faces(solid);
    assert_eq!(faces.len(), 3);
    let has_cylinder = faces.iter().any(|&f| matches!(body.surfaces.get(body.faces.get(f).unwrap().surface), Some(Surface::Cylinder { .. })));
    assert!(has_cylinder, "expected one Surface::Cylinder lateral face");
    assert_signed_volume(&body, solid, 4.5 * std::f64::consts::PI, 1e-2);
    no_ring_issues(&body);
}

#[semio_framework_async_macros::async_test]
async fn extrude_rectangle_with_hole_has_ten_faces() {
    use semio_framework_3d_brep_construction::primitives::{make_polyline_wire, planar_pcurve};
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let face = make_planar_face_from_points(&mut body, &[Pnt3::new(0.0, 0.0, 0.0), Pnt3::new(4.0, 0.0, 0.0), Pnt3::new(4.0, 4.0, 0.0), Pnt3::new(0.0, 4.0, 0.0)], &mut rec).unwrap();
    let hole = make_polyline_wire(&mut body, &[Pnt3::new(1.5, 1.5, 0.0), Pnt3::new(1.5, 2.5, 0.0), Pnt3::new(2.5, 2.5, 0.0), Pnt3::new(2.5, 1.5, 0.0)], true, &mut rec).unwrap();
    let inner = semio_framework_3d_brep_representation::topology::make_loop(&mut body, face, &hole.members);
    let Some(Surface::Plane { frame }) = body.surfaces.get(body.faces.get(face).unwrap().surface).cloned() else { panic!("planar profile") };
    for coedge in body.loop_coedges(inner) {
        let edge = body.edges.get(body.coedges.get(coedge).unwrap().edge).unwrap().clone();
        let pcurve = planar_pcurve(body.curves3.get(edge.curve).unwrap(), frame);
        let pcurve = body.curves2.insert(pcurve);
        let entry = body.coedges.get_mut(coedge).unwrap();
        entry.pcurve = Some(pcurve);
        entry.prange = edge.range;
    }
    body.faces.get_mut(face).unwrap().inners.push(inner);
    let solid = extrude_face(&mut body, face, Vec3::Z, 1.0, &mut rec).unwrap();
    assert_eq!(body.solid_faces(solid).len(), 10);
    assert_signed_volume(&body, solid, 15.0, 1e-6);
}

fn assert_signed_volume(body: &Body, solid: SolidId, expected: f64, relative: f64) {
    let volume = solid_signed_volume(body, solid, 1e-3).unwrap();
    assert!((volume - expected).abs() <= relative * expected, "signed volume {volume}, expected {expected}");
}

/// 🔗️ Every edge of the shell is used exactly twice in opposite directions, and nothing else is wrong with the body.
fn assert_closed_and_valid(body: &Body, solid: SolidId, id: &str) {
    let mut uses = std::collections::HashMap::new();
    for face in body.solid_faces(solid) {
        let flipped = body.faces.get(face).unwrap().flipped;
        for coedge in body.face_coedges(face) {
            let coedge = body.coedges.get(coedge).unwrap();
            uses.entry(coedge.edge).or_insert_with(Vec::new).push(coedge.forward != flipped);
        }
    }
    for (edge, senses) in uses {
        if !is_point_edge(body, edge) {
            assert!(senses.len() == 2 && senses[0] != senses[1], "{id}: edge {edge:?} is used as {senses:?}");
        }
    }
    let errors: Vec<_> = validate_body(body).into_iter().filter(|issue| !issue.code.starts_with("warning-")).collect();
    assert!(errors.is_empty(), "{id}: {errors:?}");
}

type Outline = Vec<serde_json::Value>;

fn number(value: &serde_json::Value) -> f64 {
    value.as_f64().unwrap()
}

/// 📐️ Points along one `(radius, height)` segment of a fixture outline, without its end.
fn outline_points(segment: &serde_json::Value) -> Vec<[f64; 2]> {
    if let Some(line) = segment.get("line") {
        return vec![[number(&line[0][0]), number(&line[0][1])]];
    }
    let arc = &segment["arc"];
    let (from, sweep, radius) = (number(&arc["from"]).to_radians(), number(&arc["sweep"]).to_radians(), number(&arc["radius"]));
    (0..720).map(|step| from + sweep * f64::from(step) / 720.0).map(|angle| [number(&arc["center"][0]) + radius * angle.cos(), number(&arc["center"][1]) + radius * angle.sin()]).collect()
}

/// 🟦️ The planar face bounded by the outline's exact lines and arcs in the XZ plane through `origin`.
fn outline_face(body: &mut Body, rec: &mut OpRecorder, outline: &Outline, origin: Pnt3) -> FaceId {
    use semio_framework_3d_brep_construction::euler::{make_edge, make_vertex};
    use semio_framework_3d_brep_tolerance::Tol;
    use semio_framework_3d_brep_vector::matrix::Frame3;
    let place = |r: f64, z: f64| origin + Vec3::new(r, 0.0, z);
    let starts: Vec<Pnt3> = outline.iter().map(|segment| outline_points(segment)[0]).map(|[r, z]| place(r, z)).collect();
    let vertices: Vec<_> = starts.iter().map(|&point| make_vertex(body, point, Tol::DEFAULT, rec)).collect();
    let mut members = Vec::new();
    for (index, segment) in outline.iter().enumerate() {
        let next = (index + 1) % outline.len();
        let (curve, range) = match segment.get("line") {
            Some(_) => (Curve3::Line { origin: starts[index], dir: starts[next] - starts[index] }, (0.0, 1.0)),
            None => {
                let arc = &segment["arc"];
                let (from, sweep) = (number(&arc["from"]).to_radians(), number(&arc["sweep"]).to_radians());
                let x = Vec3::new(from.cos(), 0.0, from.sin());
                let y = Vec3::new(-from.sin(), 0.0, from.cos()) * sweep.signum();
                let frame = Frame3 { origin: place(number(&arc["center"][0]), number(&arc["center"][1])), x, y, z: x.cross(y) };
                (Curve3::Circle { frame, radius: number(&arc["radius"]) }, (0.0, sweep.abs()))
            }
        };
        let curve = body.curves3.insert(curve);
        members.push((make_edge(body, curve, range, vertices[index], vertices[next], Tol::DEFAULT, rec), true));
    }
    let points: Vec<[f64; 2]> = outline.iter().flat_map(outline_points).collect();
    let doubled: f64 = (0..points.len()).map(|at| (points[at], points[(at + 1) % points.len()])).map(|([x, y], [u, v])| x * v - u * y).sum();
    let wire = Wire { members, vertices, closed: true };
    make_planar_face_from_wire(body, &wire, starts[0], if doubled > 0.0 { -Vec3::Y } else { Vec3::Y }, rec).unwrap()
}

/// 🧭️ Every triangle that is large enough to probe has solid just behind it and nothing just in front of it.
fn assert_faces_point_outward(body: &Body, solid: SolidId, inside: impl Fn(Pnt3) -> bool, id: &str) {
    const PROBE: f64 = 5e-3;
    let mesh = tessellate_solid(body, solid, 1e-3).unwrap();
    let point = |index: u32| {
        let at = index as usize * 3;
        Pnt3::new(f64::from(mesh.position[at]), f64::from(mesh.position[at + 1]), f64::from(mesh.position[at + 2]))
    };
    let mut probed = 0;
    for triangle in mesh.index.chunks_exact(3) {
        let [a, b, c] = [point(triangle[0]), point(triangle[1]), point(triangle[2])];
        let doubled = (b - a).cross(c - a);
        let perimeter = (b - a).norm() + (c - b).norm() + (a - c).norm();
        if doubled.norm() / perimeter < 2.0 * PROBE {
            continue;
        }
        let normal = doubled.normalized().unwrap();
        let centre = a + ((b - a) + (c - a)) * (1.0 / 3.0);
        assert!(inside(centre + normal * -PROBE) && !inside(centre + normal * PROBE), "{id}: a face at {centre:?} does not point outward");
        probed += 1;
    }
    assert!(probed > 0, "{id}: no triangle was large enough to probe");
}

/// 🌀️ Every case of the language-agnostic fixture, which `manifold-3d` reproduces beside it: signed volume, area, closed
/// and valid topology, consistent parameter curves and outward faces.
#[semio_framework_async_macros::async_test]
async fn revolve_matches_the_closed_forms() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/revolve-closed-forms/🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        let outline = case["outline"].as_array().unwrap().clone();
        let origin = Pnt3::new(number(&case["origin"][0]), number(&case["origin"][1]), number(&case["origin"][2]));
        let angle = number(&case["angleDegrees"]).to_radians();
        let mut body = Body::new();
        let mut rec = OpRecorder::new();
        let face = outline_face(&mut body, &mut rec, &outline, origin);
        let solid = revolve_face(&mut body, face, origin, Vec3::Z, angle, &mut rec).unwrap_or_else(|error| panic!("{id}: {error}"));
        assert_closed_and_valid(&body, solid, id);
        assert_pcurves_consistent(&body, solid);
        let (volume, expected) = (solid_signed_volume(&body, solid, 1e-3).unwrap(), number(&case["volume"]));
        assert!((volume - expected).abs() <= 1e-3 * expected, "{id}: signed volume {volume}, expected {expected}");
        let (area, expected) = (solid_surface_area(&body, solid, 1e-3).unwrap(), number(&case["area"]));
        assert!((area - expected).abs() <= 1e-3 * expected, "{id}: area {area}, expected {expected}");
        let polygon: Vec<[f64; 2]> = outline.iter().flat_map(outline_points).collect();
        let inside = |at: Pnt3| {
            let offset = at - origin;
            let (r, z) = (offset.x.hypot(offset.y), offset.z);
            let turned = (offset.y.atan2(offset.x) * angle.signum()).rem_euclid(TAU);
            let crossings = (0..polygon.len()).map(|at| (polygon[at], polygon[(at + 1) % polygon.len()])).filter(|([x0, y0], [x1, y1])| (*y0 > z) != (*y1 > z) && r < x0 + (z - y0) * (x1 - x0) / (y1 - y0)).count();
            crossings % 2 == 1 && (angle.abs() >= TAU - 1e-9 || turned <= angle.abs())
        };
        assert_faces_point_outward(&body, solid, inside, id);
    }
}

/// 🚫️ A circle the axis cuts, a profile across the axis and an axis outside the profile plane are refused.
#[semio_framework_async_macros::async_test]
async fn revolve_refuses_what_it_cannot_sweep_exactly() {
    let through = serde_json::json!([{"arc": {"center": [0.5, 0.0], "radius": 1.0, "from": 0.0, "sweep": 360.0}}]);
    let spindle = serde_json::json!([{"arc": {"center": [0.5, 0.0], "radius": 1.0, "from": -60.0, "sweep": 120.0}}, {"line": [[1.0, 0.8660254037844386], [1.0, -0.8660254037844386]]}]);
    let washer = serde_json::json!([{"line": [[2.0, 0.0], [3.0, 0.0]]}, {"line": [[3.0, 0.0], [3.0, 1.0]]}, {"line": [[3.0, 1.0], [2.0, 0.0]]}]);
    for (outline, axis, reason) in [(through, Vec3::Z, "crosses the axis"), (spindle, Vec3::Z, "passes through the circle"), (washer, Vec3::Y, "does not lie in the profile plane")] {
        let mut body = Body::new();
        let mut rec = OpRecorder::new();
        let face = outline_face(&mut body, &mut rec, outline.as_array().unwrap(), Pnt3::new(0.0, 0.0, 0.0));
        let refused = revolve_face(&mut body, face, Pnt3::new(0.0, 0.0, 0.0), axis, TAU, &mut rec).unwrap_err().to_string();
        assert!(refused.contains(reason), "{refused}");
    }
}

#[semio_framework_async_macros::async_test]
async fn loft_two_rectangles_is_ruled() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let bottom = make_planar_face_from_points(&mut body, &[Pnt3::new(0.0, 0.0, 0.0), Pnt3::new(2.0, 0.0, 0.0), Pnt3::new(2.0, 2.0, 0.0), Pnt3::new(0.0, 2.0, 0.0)], &mut rec).unwrap();
    let top = make_planar_face_from_points(&mut body, &[Pnt3::new(0.0, 0.0, 3.0), Pnt3::new(2.0, 0.0, 3.0), Pnt3::new(2.0, 2.0, 3.0), Pnt3::new(0.0, 2.0, 3.0)], &mut rec).unwrap();
    let solid = loft_profiles(&mut body, &[bottom, top], false, &mut rec).unwrap();
    let faces = body.solid_faces(solid);
    assert_eq!(faces.len(), 6);
    let vol = solid_signed_volume(&body, solid, 1e-3).unwrap();
    assert!((vol - 12.0).abs() < 1e-1, "expected ~12, got {vol}");
}

/// ⏱️ A tapering loft (4x4 square at z=0 to an offset 2x2 square at z=3) has nonplanar-parametrised side patches: its volume is the prismatoid closed form `h/6 (A0 + A1 + 4 Am) = 28` and must come out within a fixed time budget.
#[semio_framework_async_macros::async_test]
async fn loft_of_unequal_squares_measures_its_prismatoid_volume_within_a_time_budget() {
    let square = |side: f64, offset: f64, z: f64| [Pnt3::new(offset, offset, z), Pnt3::new(offset + side, offset, z), Pnt3::new(offset + side, offset + side, z), Pnt3::new(offset, offset + side, z)];
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let bottom = make_planar_face_from_points(&mut body, &square(4.0, 0.0, 0.0), &mut rec).unwrap();
    let top = make_planar_face_from_points(&mut body, &square(2.0, 1.0, 3.0), &mut rec).unwrap();
    let solid = loft_profiles(&mut body, &[bottom, top], false, &mut rec).unwrap();
    let started = std::time::Instant::now();
    let volume = solid_signed_volume(&body, solid, 1e-6).unwrap();
    let elapsed = started.elapsed();
    assert!((volume - 28.0).abs() < 1e-6 * 28.0, "expected 28, got {volume}");
    assert!(elapsed < std::time::Duration::from_secs(5), "volume of a lofted solid took {elapsed:?}");
}

/// 🍩️ A closed ruled loft through four mitred sections is a square frame: `16·R·a·h` with half side `R`, half width `a` and height `h`.
#[semio_framework_async_macros::async_test]
async fn loft_ring_of_mitred_squares_is_a_frame() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let sections: Vec<_> = [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)]
        .into_iter()
        .map(|(x, y): (f64, f64)| {
            let corner = |reach: f64, z: f64| Pnt3::new(x * reach, y * reach, z);
            make_planar_face_from_points(&mut body, &[corner(1.5, 0.0), corner(2.5, 0.0), corner(2.5, 1.0), corner(1.5, 1.0)], &mut rec).unwrap()
        })
        .collect();
    let solid = loft_ring(&mut body, &sections, false, &mut rec).unwrap();
    assert_eq!(body.solid_faces(solid).len(), 4, "one lateral per section edge, no caps");
    let volume = solid_signed_volume(&body, solid, 1e-4).unwrap();
    assert!((volume - 16.0).abs() < 1e-2, "expected 16, got {volume}");
}

#[semio_framework_async_macros::async_test]
async fn loft_ring_needs_three_sections() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let face = make_planar_face_from_points(&mut body, &[Pnt3::new(0.0, 0.0, 0.0), Pnt3::new(1.0, 0.0, 0.0), Pnt3::new(1.0, 1.0, 0.0)], &mut rec).unwrap();
    assert!(loft_ring(&mut body, &[face, face], false, &mut rec).is_err());
}

#[semio_framework_async_macros::async_test]
async fn sweep_circle_along_line_is_a_cylinder() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let frame = semio_framework_3d_brep_vector::matrix::Frame3::WORLD;
    let circle = body.curves3.insert(Curve3::Circle { frame, radius: 1.0 });
    let v = semio_framework_3d_brep_construction::euler::make_vertex(&mut body, frame.to_world(Pnt3::new(1.0, 0.0, 0.0)), semio_framework_3d_brep_tolerance::Tol::DEFAULT, &mut rec);
    let edge = semio_framework_3d_brep_construction::euler::make_edge(&mut body, circle, (0.0, TAU), v, v, semio_framework_3d_brep_tolerance::Tol::DEFAULT, &mut rec);
    let surface = body.surfaces.insert(Surface::Plane { frame });
    let loop_id = semio_framework_3d_brep_representation::topology::make_loop(&mut body, ArenaId::from_raw(0, 0), &[(edge, true)]);
    let face = semio_framework_3d_brep_construction::euler::add_face(&mut body, surface, Some(loop_id), vec![], false, semio_framework_3d_brep_tolerance::Tol::DEFAULT, &mut rec);
    body.loops.get_mut(loop_id).unwrap().face = face;
    let pc = body.curves2.insert(semio_framework_3d_brep_curve::Curve2::Circle { center: Pnt2::new(0.0, 0.0), radius: 1.0 });
    body.coedges.get_mut(body.loop_coedges(loop_id)[0]).unwrap().pcurve = Some(pc);
    body.coedges.get_mut(body.loop_coedges(loop_id)[0]).unwrap().prange = (0.0, TAU);
    let path_line = body.curves3.insert(Curve3::Line { origin: Pnt3::new(0.0, 0.0, 0.0), dir: Vec3::Z });
    let pv0 = semio_framework_3d_brep_construction::euler::make_vertex(&mut body, Pnt3::new(0.0, 0.0, 0.0), semio_framework_3d_brep_tolerance::Tol::DEFAULT, &mut rec);
    let pv1 = semio_framework_3d_brep_construction::euler::make_vertex(&mut body, Pnt3::new(0.0, 0.0, 5.0), semio_framework_3d_brep_tolerance::Tol::DEFAULT, &mut rec);
    let path_edge = semio_framework_3d_brep_construction::euler::make_edge(&mut body, path_line, (0.0, 5.0), pv0, pv1, semio_framework_3d_brep_tolerance::Tol::DEFAULT, &mut rec);
    let path = Wire { members: vec![(path_edge, true)], vertices: vec![pv0, pv1], closed: false };
    let solid = sweep_along_path(&mut body, face, &path, &mut rec).unwrap();
    let faces = body.solid_faces(solid);
    assert_eq!(faces.len(), 3);
    let vol = solid_signed_volume(&body, solid, 1e-3).unwrap();
    let expected = std::f64::consts::PI * 1.0 * 5.0;
    assert!((vol - expected).abs() / expected < 1e-2, "expected {expected}, got {vol}");
}

#[semio_framework_async_macros::async_test]
async fn straight_guided_pipe_matches_the_exact_retained_envelope() {
    use semio_framework_3d_brep_representation::topology::EntityRef;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/🧪️tests/🔬️unit/🔣️original-straight-sweeps.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap().iter().filter(|row| row["guide"].is_array()) {
        let point = |value: &serde_json::Value| Pnt3::new(value[0].as_f64().unwrap(),
            value[1].as_f64().unwrap(), value[2].as_f64().unwrap());
        let rail = |name| [point(&row[name][0]), point(&row[name][1])];
        let mut body = Body::new();
        let mut rec = OpRecorder::new();
        let wire = make_rectangle_wire(&mut body, row["size"][0].as_f64().unwrap(),
            row["size"][1].as_f64().unwrap(), &mut rec).unwrap();
        let profile = make_planar_face_from_wire(&mut body, &wire, point(&row["profileFrame"][0]), Vec3::Z, &mut rec).unwrap();
        let path = make_polyline_wire_for_test(&mut body, &rail("path"), &mut rec);
        let guide = make_polyline_wire_for_test(&mut body, &rail("guide"), &mut rec);
        let solid = pipe(&mut body, profile, &path, Some(&guide), &mut rec).unwrap();
        let reached = body.reachable_from(&[EntityRef::Solid(solid)]);
        let [low, high] = rail("bounds");
        let mut min = [f64::INFINITY; 3];
        let mut max = [f64::NEG_INFINITY; 3];
        for id in reached.vertices {
            let p = body.vertices.get(id).unwrap().position;
            for (axis, value) in [p.x, p.y, p.z].into_iter().enumerate() {
                min[axis] = min[axis].min(value);
                max[axis] = max[axis].max(value);
            }
        }
        for (value, expected) in min.into_iter().chain(max).zip([low.x, low.y, low.z, high.x, high.y, high.z]) {
            assert!((value - expected).abs() < 1e-10);
        }
        assert!((solid_signed_volume(&body, solid, 1e-3).unwrap() - row["volume"].as_f64().unwrap()).abs() < 1e-8);
    }
}

#[semio_framework_async_macros::async_test]
async fn pipe_polygon_along_polyline_with_guide_stays_valid() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let profile_wire = make_regular_polygon_wire(&mut body, 0.3, 4, &mut rec).unwrap();
    let profile = make_planar_face_from_wire(&mut body, &profile_wire, Pnt3::new(0.0, 0.0, 0.0), Vec3::Z, &mut rec).unwrap();
    let path_wire = make_polyline_wire_for_test(&mut body, &[Pnt3::new(0.0, 0.0, 0.0), Pnt3::new(0.0, 0.0, 2.0), Pnt3::new(2.0, 0.0, 2.0)], &mut rec);
    let guide_wire = make_polyline_wire_for_test(&mut body, &[Pnt3::new(1.0, 0.0, 0.0), Pnt3::new(1.0, 1.0, 2.0), Pnt3::new(3.0, 1.0, 2.0)], &mut rec);
    let solid = pipe(&mut body, profile, &path_wire, Some(&guide_wire), &mut rec).unwrap();
    assert_signed_volume(&body, solid, 0.72, 0.2);
}

// 🚫️async: E1 pure inherent-impl helper (file verified I/O-free, consumed via opaque-type-hostile call site) — see R9
fn make_polyline_wire_for_test(body: &mut Body, points: &[Pnt3], rec: &mut OpRecorder) -> Wire {
    semio_framework_3d_brep_construction::primitives::make_polyline_wire(body, points, false, rec).unwrap()
}

/// 🧬️ Pappus along a helix: the centroid runs on it, so the volume is the section area times the helix length.
#[semio_framework_async_macros::async_test]
async fn helical_sweep_volume_is_area_times_helix_length() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let corners: Vec<Pnt3> = (0..6).map(|k| f64::from(k) * TAU / 6.0).map(|angle| Pnt3::new(2.0, 0.2 * angle.cos(), 0.2 * angle.sin())).collect();
    let wire = semio_framework_3d_brep_construction::primitives::make_polyline_wire(&mut body, &corners, true, &mut rec).unwrap();
    let profile = make_planar_face_from_wire(&mut body, &wire, Pnt3::new(2.0, 0.0, 0.0), Vec3::X, &mut rec).unwrap();
    let (radius, pitch, turns) = (2.0, 1.0, 3.0);
    let solid = helical_sweep(&mut body, profile, (Pnt3::new(0.0, 0.0, 0.0), Vec3::Z), radius, pitch, turns, &mut rec).unwrap();
    assert_signed_volume(&body, solid, 0.06 * 3.0_f64.sqrt() * turns * (TAU * radius).hypot(pitch), 0.05);
}

fn placement_fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️placement.json")).unwrap()
}

fn fixture_point(value: &serde_json::Value) -> Pnt3 {
    Pnt3::new(value[0].as_f64().unwrap(), value[1].as_f64().unwrap(), value[2].as_f64().unwrap())
}

/// 🔺 The planar face of one fixture profile in a plane normal to Z.
fn fixture_profile(body: &mut Body, profile: &serde_json::Value, rec: &mut OpRecorder) -> FaceId {
    if let Some(corners) = profile["polygon"].as_array() {
        let corners: Vec<Pnt3> = corners.iter().map(fixture_point).collect();
        return make_planar_face_from_points(body, &corners, rec).unwrap();
    }
    if profile["regular"].is_object() {
        let wire = make_regular_polygon_wire(body, profile["regular"]["radius"].as_f64().unwrap(), profile["regular"]["sides"].as_u64().unwrap() as usize, rec).unwrap();
        return make_planar_face_from_wire(body, &wire, Pnt3::new(0.0, 0.0, 0.0), Vec3::Z, rec).unwrap();
    }
    let conic = if profile["circle"].is_object() { &profile["circle"] } else { &profile["ellipse"] };
    let center = fixture_point(&conic["center"]);
    let frame = semio_framework_3d_brep_vector::matrix::Frame3 { origin: center, x: Vec3::X, y: Vec3::Y, z: Vec3::Z };
    let curve = match conic["radius"].as_f64() {
        Some(radius) => Curve3::Circle { frame, radius },
        None => Curve3::Ellipse { frame, major_radius: conic["major"].as_f64().unwrap(), minor_radius: conic["minor"].as_f64().unwrap() },
    };
    let wire = semio_framework_3d_brep_construction::primitives::make_curve_wire(body, curve, rec).unwrap();
    make_planar_face_from_wire(body, &wire, center, Vec3::Z, rec).unwrap()
}

#[semio_framework_async_macros::async_test]
async fn swept_profiles_keep_their_place_and_match_the_oracle_fixture() {
    let fixture = placement_fixture();
    let tolerance = fixture["tolerance"].as_f64().unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let mut body = Body::new();
        let mut rec = OpRecorder::new();
        let face = fixture_profile(&mut body, &case["profile"], &mut rec);
        let corners: Vec<Pnt3> = case["path"].as_array().unwrap().iter().map(fixture_point).collect();
        let path = make_polyline_wire_for_test(&mut body, &corners, &mut rec);
        let solid = sweep_along_path(&mut body, face, &path, &mut rec).unwrap();
        assert_eq!(body.solid_faces(solid).len() as u64, case["faces"].as_u64().unwrap(), "{case}");
        assert_pcurves_consistent(&body, solid);
        no_ring_issues(&body);
        let volume = solid_signed_volume(&body, solid, 1e-5).unwrap();
        let expected = case["volume"].as_f64().unwrap();
        assert!((volume - expected).abs() <= tolerance * expected, "{case}: volume {volume}");
        if case["bounds"].is_array() && case["profile"]["polygon"].is_array() {
            let (low, high) = (fixture_point(&case["bounds"][0]), fixture_point(&case["bounds"][1]));
            for coedge in body.solid_faces(solid).into_iter().flat_map(|face| body.face_coedges(face)) {
                let (start, _) = body.coedge_endpoints(coedge).unwrap();
                let point = body.vertices.get(start).unwrap().position;
                assert!(point.x >= low.x - 1e-9 && point.y >= low.y - 1e-9 && point.z >= low.z - 1e-9, "{case}: {point:?}");
                assert!(point.x <= high.x + 1e-9 && point.y <= high.y + 1e-9 && point.z <= high.z + 1e-9, "{case}: {point:?}");
            }
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn helical_sweeps_match_the_analytic_tube_volume() {
    let fixture = placement_fixture();
    let tolerance = fixture["helicalTolerance"].as_f64().unwrap();
    for case in fixture["helical"].as_array().unwrap() {
        let mut body = Body::new();
        let mut rec = OpRecorder::new();
        let face = fixture_profile(&mut body, &case["profile"], &mut rec);
        let number = |key: &str| case[key].as_f64().unwrap();
        let solid = helical_sweep(&mut body, face, (Pnt3::new(0.0, 0.0, 0.0), Vec3::Z), number("radius"), number("pitch"), number("turns"), &mut rec).unwrap();
        let volume = solid_signed_volume(&body, solid, 1e-3).unwrap();
        assert!((volume - number("volume")).abs() <= tolerance * number("volume"), "{case}: volume {volume}");
    }
}

#[semio_framework_async_macros::async_test]
async fn a_path_starting_in_the_profile_plane_turns_the_profile() {
    let fixture = placement_fixture();
    let tolerance = fixture["tolerance"].as_f64().unwrap();
    for case in fixture["turned"].as_array().unwrap() {
        let mut body = Body::new();
        let mut rec = OpRecorder::new();
        let face = fixture_profile(&mut body, &case["profile"], &mut rec);
        let corners: Vec<Pnt3> = case["path"].as_array().unwrap().iter().map(fixture_point).collect();
        let path = make_polyline_wire_for_test(&mut body, &corners, &mut rec);
        let mut job = SweepJob::pipe(&body, face, &path, None).unwrap();
        assert_eq!(job.adjustment(), Some(PrimitiveAdjustment::ProfileTurnedToPath), "{case}");
        let solid = drive_solid(&mut job, &mut body, &mut rec).unwrap();
        assert_eq!(body.solid_faces(solid).len() as u64, case["faces"].as_u64().unwrap(), "{case}");
        let volume = solid_signed_volume(&body, solid, 1e-5).unwrap();
        let expected = case["volume"].as_f64().unwrap();
        assert!((volume - expected).abs() <= tolerance * expected, "{case}: volume {volume}");
        if case["bounds"].is_array() && case["profile"]["polygon"].is_array() {
            let (low, high) = (fixture_point(&case["bounds"][0]), fixture_point(&case["bounds"][1]));
            for coedge in body.solid_faces(solid).into_iter().flat_map(|face| body.face_coedges(face)) {
                let (start, _) = body.coedge_endpoints(coedge).unwrap();
                let point = body.vertices.get(start).unwrap().position;
                assert!(point.x >= low.x - 1e-9 && point.y >= low.y - 1e-9 && point.z >= low.z - 1e-9, "{case}: {point:?}");
                assert!(point.x <= high.x + 1e-9 && point.y <= high.y + 1e-9 && point.z <= high.z + 1e-9, "{case}: {point:?}");
            }
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn an_arc_path_in_the_profile_plane_revolves_the_turned_profile() {
    use semio_framework_3d_brep_construction::euler::{make_edge, make_vertex};
    let fixture = placement_fixture();
    let case = &fixture["turnedArc"];
    let number = |key: &str| case[key].as_f64().unwrap();
    let (radius, angle) = (number("pathRadius"), number("angle"));
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let profile = serde_json::json!({"circle": {"center": [radius, 0.0, 0.0], "radius": number("radius")}});
    let face = fixture_profile(&mut body, &profile, &mut rec);
    let frame = semio_framework_3d_brep_vector::matrix::Frame3 { origin: Pnt3::new(0.0, 0.0, 0.0), x: Vec3::X, y: Vec3::Y, z: Vec3::Z };
    let curve = Curve3::Circle { frame, radius };
    let ends = [curve.eval(0.0), curve.eval(angle)];
    let curve = body.curves3.insert(curve);
    let vertices = ends.map(|point| make_vertex(&mut body, point, semio_framework_3d_brep_tolerance::Tol::DEFAULT, &mut rec));
    let edge = make_edge(&mut body, curve, (0.0, angle), vertices[0], vertices[1], semio_framework_3d_brep_tolerance::Tol::DEFAULT, &mut rec);
    let path = Wire { members: vec![(edge, true)], vertices: vertices.to_vec(), closed: false };
    let solid = sweep_along_path(&mut body, face, &path, &mut rec).unwrap();
    assert_eq!(body.solid_faces(solid).len() as u64, case["faces"].as_u64().unwrap());
    assert_signed_volume(&body, solid, number("volume"), 1e-3);
}
