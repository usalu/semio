//! 💧️ Watertightness, chordal deviation, volume and refusals against analytic solids (`🧫️fixtures/💧️watertight`).

use super::*;
use semio_framework_3d_brep_construction::primitives::{make_box, make_cone, make_planar_face_from_points};
use semio_framework_3d_brep_representation::topology::dummy_coedge;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../🧫️fixtures/💧️watertight/🔣️.json")).unwrap()
}

fn number(row: &serde_json::Value, key: &str) -> f64 {
    row[key].as_f64().unwrap()
}

fn surface_distance(row: &serde_json::Value, p: [f64; 3]) -> f64 {
    let rho = p[0].hypot(p[1]);
    match row["kind"].as_str().unwrap() {
        "sphere" => (rho.hypot(p[2]) - number(row, "radius")).abs(),
        "cylinder" => (rho - number(row, "radius")).abs().min(p[2].abs()).min((p[2] - number(row, "height")).abs()),
        "cone" => {
            let (r, h) = (number(row, "radius"), number(row, "height"));
            ((h * rho + r * p[2] - r * h).abs() / h.hypot(r)).min(p[2].abs())
        }
        _ => 0.0,
    }
}

#[test]
fn analytic_solids_are_watertight_within_their_deflection() {
    for row in fixture()["shapes"].as_array().unwrap() {
        let id = row["id"].as_str().unwrap();
        let mut body = Body::new();
        let mut rec = OpRecorder::new();
        let solid = match row["kind"].as_str().unwrap() {
            "box" => make_box(&mut body, row["size"][0].as_f64().unwrap(), row["size"][1].as_f64().unwrap(), row["size"][2].as_f64().unwrap(), &mut rec),
            "cylinder" => make_cylinder(&mut body, number(row, "radius"), number(row, "height"), &mut rec),
            "sphere" => make_sphere(&mut body, number(row, "radius"), &mut rec),
            _ => make_cone(&mut body, number(row, "radius"), number(row, "height"), &mut rec),
        }
        .unwrap();
        let deflection = number(row, "deflection");
        let (mesh, report) = tessellate_solid_with_report(&body, solid, deflection).unwrap_or_else(|error| panic!("{id}: {error}"));
        let converged = report.unconverged_faces == 0;
        assert!(!converged || report.max_chordal <= deflection * 1.001, "{id}: reported {}", report.max_chordal);
        let mut welded = std::collections::HashMap::<[u32; 3], u32>::new();
        let mut positions = Vec::new();
        let corners: Vec<u32> = mesh.position.chunks_exact(3).map(|p| *welded.entry(std::array::from_fn(|axis| (p[axis] + 0.0).to_bits())).or_insert_with(|| {
            positions.extend_from_slice(p);
            (positions.len() / 3 - 1) as u32
        })).collect();
        let indices: Vec<u32> = mesh.index.iter().map(|&i| corners[i as usize]).collect();
        let point = |i: u32| -> [f64; 3] { std::array::from_fn(|axis| f64::from(positions[i as usize * 3 + axis])) };
        let mut edges = std::collections::HashMap::<(u32, u32), usize>::new();
        let mut volume = 0.0;
        for triangle in indices.chunks_exact(3) {
            let [a, b, c] = [point(triangle[0]), point(triangle[1]), point(triangle[2])];
            let v = |p: [f64; 3]| Vec3::new(p[0], p[1], p[2]);
            volume += v(a).dot(v(b).cross(v(c))) / 6.0;
            for [p, q] in [[a, b], [b, c], [c, a]] {
                let distance = surface_distance(row, std::array::from_fn(|axis| 0.5 * (p[axis] + q[axis])));
                assert!(!converged || distance <= deflection * 1.001, "{id}: edge midpoint deviates by {distance}");
            }
            for k in 0..3 {
                *edges.entry((triangle[k], triangle[(k + 1) % 3])).or_default() += 1;
            }
        }
        for (&(a, b), &uses) in &edges {
            assert_eq!(uses, 1, "{id}: directed edge ({a}, {b}) used {uses} times");
            assert_eq!(edges.get(&(b, a)), Some(&1), "{id}: edge ({a}, {b}) is open");
        }
        assert!((volume - number(row, "volume")).abs() <= deflection * number(row, "area") + 1e-5, "{id}: volume {volume}");
    }
}

#[test]
fn impossible_deflections_are_refused_in_both_languages() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let solid = make_cylinder(&mut body, 1.0, 2.0, &mut rec).unwrap();
    for row in fixture()["refusals"].as_array().unwrap() {
        let message = tessellate_solid(&body, solid, number(row, "deflection")).unwrap_err().to_string();
        for language in ["english", "german"] {
            assert!(message.contains(row[language].as_str().unwrap()), "{}: {message}", row["id"]);
        }
    }
}

#[test]
fn a_degenerate_inner_loop_is_refused_instead_of_filled() {
    let row = &fixture()["degenerateHole"];
    let points = |key: &str| -> Vec<Pnt3> { row[key].as_array().unwrap().iter().map(|p| Pnt3::new(p[0].as_f64().unwrap(), p[1].as_f64().unwrap(), p[2].as_f64().unwrap())).collect() };
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let face = make_planar_face_from_points(&mut body, &points("outer"), &mut rec).unwrap();
    let hole = points("hole");
    let tol = Tol::DEFAULT;
    let v: Vec<_> = hole.iter().map(|&p| make_vertex(&mut body, p, tol, &mut rec)).collect();
    let members: Vec<(EdgeId, bool)> = (0..2).map(|i| {
        let curve = body.curves3.insert(Curve3::Line { origin: hole[i], dir: hole[1 - i] - hole[i] });
        (make_edge(&mut body, curve, (0.0, 1.0), v[i], v[1 - i], tol, &mut rec), true)
    }).collect();
    let inner = make_loop(&mut body, face, &members);
    assert_ne!(body.loops.get(inner).unwrap().first, dummy_coedge());
    body.faces.get_mut(face).unwrap().inners.push(inner);
    let message = tessellate_face(&body, face, 0.1).unwrap_err().to_string();
    for language in ["english", "german"] {
        assert!(message.contains(row[language].as_str().unwrap()), "{message}");
    }
}
