use super::*;
use semio_framework_3d_brep_construction::primitives::{make_cone, make_cylinder, make_planar_face_from_points, make_sphere, make_torus};
use semio_framework_3d_brep_sweep::{extrude_face, revolve_face};
use semio_framework_3d_brep_analysis::{manifold_report, mass_properties, topology_counts, validity, ShapeScope, Watertightness};
use semio_framework_3d_brep_tessellation::tessellate_solid;
use semio_framework_3d_brep_representation::contract::SurfaceKind;
use semio_framework_3d_brep_vector::matrix::Affine3;
use semio_framework_3d_brep_mesh_io::import_obj_to_body;
use semio_framework_test_fixtures::fixture_path;
use serde_json::Value;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

fn number(value: &Value) -> f64 {
    value.as_f64().expect("fixture number")
}

fn triple(value: &Value) -> [f64; 3] {
    [number(&value[0]), number(&value[1]), number(&value[2])]
}

fn build_operand(body: &mut Body, rec: &mut OpRecorder, spec: &Value) -> Result<SolidId, KernelError> {
    let solid = match spec["kind"].as_str().expect("fixture kind") {
        "box" => {
            let [w, d, h] = triple(&spec["size"]);
            make_box(body, w, d, h, rec)?
        }
        "sphere" => make_sphere(body, number(&spec["radius"]), rec)?,
        "cylinder" => make_cylinder(body, number(&spec["radius"]), number(&spec["height"]), rec)?,
        "cone" => make_cone(body, number(&spec["radius"]), number(&spec["height"]), rec)?,
        "torus" => make_torus(body, number(&spec["major"]), number(&spec["minor"]), rec)?,
        "prism" => {
            let points: Vec<Pnt3> = spec["polygon"].as_array().expect("polygon").iter().map(|p| Pnt3::new(number(&p[0]), number(&p[1]), 0.0)).collect();
            let face = make_planar_face_from_points(body, &points, rec)?;
            extrude_face(body, face, Vec3::Z, number(&spec["height"]), rec)?
        }
        "revolved" => {
            let points: Vec<Pnt3> = spec["profile"].as_array().expect("profile").iter().map(|p| Pnt3::new(number(&p[0]), 0.0, number(&p[1]))).collect();
            let face = make_planar_face_from_points(body, &points, rec)?;
            revolve_face(body, face, Pnt3::new(0.0, 0.0, 0.0), Vec3::Z, std::f64::consts::TAU, rec)?
        }
        other => return Err(KernelError::InvalidInput(format!("fixture kind {other}"))),
    };
    let mut solid = solid;
    if !spec["rotate"].is_null() {
        for (axis, degrees) in [Vec3::X, Vec3::Y, Vec3::Z].into_iter().zip(triple(&spec["rotate"])) {
            if degrees != 0.0 {
                solid = transform_solid(body, solid, &Affine3::rotation_axis_angle(axis, degrees.to_radians()), rec)?;
            }
        }
    }
    if !spec["translate"].is_null() {
        let [x, y, z] = triple(&spec["translate"]);
        solid = transform_solid(body, solid, &Affine3::translation(Vec3::new(x, y, z)), rec)?;
    }
    Ok(solid)
}

/// 📐 The chord deflection every result is tessellated at; an inscribed mesh loses at most this much thickness over its curved area (planar faces have no chord error), so its volume may differ from the exact one by `DEFLECTION · curved area` and no more.
const DEFLECTION: f64 = 0.01;

fn mesh_measures(mesh: &MeshTransfer) -> (f64, f64) {
    let point = |i: u32| {
        let k = i as usize * 3;
        [f64::from(mesh.position[k]), f64::from(mesh.position[k + 1]), f64::from(mesh.position[k + 2])]
    };
    let (mut volume, mut area) = (0.0, 0.0);
    for tri in mesh.index.chunks_exact(3) {
        let (a, b, c) = (point(tri[0]), point(tri[1]), point(tri[2]));
        let cross = [(b[1] - a[1]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[1] - a[1]), (b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2]), (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])];
        area += 0.5 * (cross[0] * cross[0] + cross[1] * cross[1] + cross[2] * cross[2]).sqrt();
        volume += (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6.0;
    }
    (volume, area)
}

fn run_case(entry: &Value, tolerance: &Value) -> Result<String, String> {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let a = build_operand(&mut body, &mut rec, &entry["a"]).map_err(|e| format!("operand a: {e:?}"))?;
    let b = build_operand(&mut body, &mut rec, &entry["b"]).map_err(|e| format!("operand b: {e:?}"))?;
    let op = match entry["operation"].as_str().expect("operation") {
        "fuse" => BooleanOp::Unite,
        "cut" => BooleanOp::Cut,
        _ => BooleanOp::Intersect,
    };
    let expected = &entry["expected"];
    let outcome = boolean_solid(&mut body, a, b, op, 1e-6, &mut rec);
    if expected["empty"].as_bool().expect("empty") {
        return match outcome {
            Err(KernelError::Boolean(BooleanError::EmptyResult)) => Ok("empty".into()),
            other => Err(format!("expected an empty result, got {:?}", other.map(|_| "a solid"))),
        };
    }
    let result = outcome.map_err(|e| format!("boolean failed: {e:?}"))?;
    let scope = ShapeScope::solid(result);
    let mut failures = Vec::new();
    let mut note = |ok: bool, text: String| {
        if !ok {
            failures.push(text);
        }
    };
    let rel = |got: f64, want: f64, tol: f64| (got - want).abs() <= tol * want.abs().max(1.0);
    let mass = mass_properties(&body, &scope, 1e-4).map_err(|e| format!("mass: {e:?}"))?;
    let volume = mass.volumetric.map_or(f64::NAN, |v| v.volume);
    note(rel(volume, number(&expected["volume"]), number(&tolerance["volume"])), format!("volume {volume} vs {}", expected["volume"]));
    note(rel(mass.area, number(&expected["area"]), number(&tolerance["area"])), format!("area {} vs {}", mass.area, expected["area"]));
    let report = validity(&body, &scope).map_err(|e| format!("validity: {e:?}"))?;
    note(report.ok, format!("validity {:?}", report.issues.iter().map(|i| format!("{}:{}", i.code, i.message)).collect::<Vec<_>>()));
    let closed = manifold_report(&body, &scope).map_err(|e| format!("manifold: {e:?}"))?;
    note(closed.verdict == Watertightness::Watertight, format!("manifold {closed:?}"));
    let counts = topology_counts(&body, &scope).map_err(|e| format!("topology: {e:?}"))?;
    if entry["compareTopology"].as_bool().expect("compareTopology") {
        note(counts.euler_characteristic == number(&expected["euler"]) as i64, format!("euler {} vs {}", counts.euler_characteristic, expected["euler"]));
        note(counts.shells == expected["shells"].as_u64().expect("shells") as usize, format!("shells {} vs {}", counts.shells, expected["shells"]));
    }
    match tessellate_solid(&body, result, DEFLECTION) {
        Ok(mesh) => {
            let (mesh_volume, mesh_area) = mesh_measures(&mesh);
            let curved_area: f64 = mesh.face_infos.iter().filter(|face| face.surface_kind != SurfaceKind::Plane).map(|face| face.area).sum();
            let sag_bound = DEFLECTION * curved_area / number(&expected["volume"]).abs().max(1e-9);
            note(rel(mesh_volume, number(&expected["volume"]), (3.0 * number(&tolerance["volume"]).max(1e-2)).max(sag_bound)), format!("tessellated volume {mesh_volume} vs {}", expected["volume"]));
            note(rel(mesh_area, number(&expected["area"]), 3.0 * number(&tolerance["area"]).max(1e-2)), format!("tessellated area {mesh_area} vs {}", expected["area"]));
        }
        Err(e) => note(false, format!("tessellation: {e:?}")),
    }
    if failures.is_empty() { Ok(format!("volume={volume:.5} area={:.5}", mass.area)) } else { Err(failures.join("; ")) }
}

/// ⏱️ Per-case budget with optimisations: the slowest cases (sphere-cylinder-offset and torus-box-offset-x fuse) take about 20 s for both together in an optimised build (`kernel-20.log`), so 120 s is a hang guard with a wide margin.
#[cfg(not(debug_assertions))]
const CASE_BUDGET_SECONDS: u64 = 120;

/// ⏱️ Per-case budget without optimisations: the slowest measured cases need 180 s and 261 s unoptimised (`kernel-15.log`: boolean 76 to 114 s, mass properties 56 to 86 s, validity 47 to 61 s), so the budget is twice the worst, rounded up to 600 s.
#[cfg(debug_assertions)]
const CASE_BUDGET_SECONDS: u64 = 600;

/// 🧪 Every case of the language-agnostic differential fixture, run in parallel: `manifold-3d` measured the expected volume,
/// area, Euler characteristic and shell count of each `a op b`, and the exact kernel must reproduce them with a valid,
/// watertight result whose tessellation agrees too. `KB1_ONLY` narrows the run to ids containing any of its comma-separated texts; `KB1_LIMIT` overrides the per-case budget [`CASE_BUDGET_SECONDS`]. Run it optimised: `cargo test --release -p semio-framework-3d-brep-boolean --lib boolean_differential_matrix` (the sphere-cylinder and torus-box offset cases take 180 to 260 s unoptimised and about 20 s optimised).
#[test]
fn boolean_differential_matrix_matches_manifold_oracle() {
    let fixture: Value = serde_json::from_str(&std::fs::read_to_string(fixture_path!("../../🧪️tests/🧫️fixtures/differential-matrix/🔣️.json")).unwrap()).unwrap();
    let only = std::env::var("KB1_ONLY").ok();
    let cases: Vec<&Value> = fixture["cases"].as_array().unwrap().iter().filter(|c| only.as_ref().is_none_or(|text| text.split(',').any(|part| c["id"].as_str().unwrap().contains(part)))).collect();
    let threads = std::env::var("KB1_THREADS").ok().and_then(|t| t.parse().ok()).unwrap_or(4usize);
    let limit = std::env::var("KB1_LIMIT").ok().and_then(|t| t.parse().ok()).unwrap_or(CASE_BUDGET_SECONDS);
    let next = AtomicUsize::new(0);
    let results: Mutex<Vec<(String, Result<String, String>)>> = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| loop {
                let index = next.fetch_add(1, Ordering::SeqCst);
                let Some(entry) = cases.get(index) else { break };
                let id = entry["id"].as_str().unwrap().to_string();
                let (sender, receiver) = std::sync::mpsc::channel();
                std::thread::Builder::new()
                    .stack_size(64 << 20)
                    .spawn({
                        let entry = (*entry).clone();
                        let tolerance = fixture["tolerance"].clone();
                        move || {
                            let outcome = std::panic::catch_unwind(|| run_case(&entry, &tolerance)).unwrap_or_else(|_| Err("panicked".into()));
                            let _ = sender.send(outcome);
                        }
                    })
                    .unwrap();
                let outcome = receiver.recv_timeout(std::time::Duration::from_secs(limit)).unwrap_or_else(|_| Err(format!("did not finish within {limit}s")));
                results.lock().unwrap().push((id, outcome));
            });
        }
    });
    let results = results.into_inner().unwrap();
    let failed: Vec<String> = results.iter().filter_map(|(id, outcome)| outcome.as_ref().err().map(|e| format!("{id}: {e}"))).collect();
    assert!(failed.is_empty(), "{} of {} cases failed:\n{}", failed.len(), results.len(), failed.join("\n"));
}

/// 🧊 A box `[0,w]×[0,d]×[0,h]` as an outward-wound soup of 12 triangles, the faceting an OBJ or STL box imports as.
fn faceted_box_triangles([w, d, h]: [f64; 3]) -> Vec<[Pnt3; 3]> {
    let p = |x: f64, y: f64, z: f64| Pnt3::new(x * w, y * d, z * h);
    let quads = [
        [p(0.0, 0.0, 0.0), p(0.0, 1.0, 0.0), p(1.0, 1.0, 0.0), p(1.0, 0.0, 0.0)],
        [p(0.0, 0.0, 1.0), p(1.0, 0.0, 1.0), p(1.0, 1.0, 1.0), p(0.0, 1.0, 1.0)],
        [p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0), p(1.0, 0.0, 1.0), p(0.0, 0.0, 1.0)],
        [p(0.0, 1.0, 0.0), p(0.0, 1.0, 1.0), p(1.0, 1.0, 1.0), p(1.0, 1.0, 0.0)],
        [p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0), p(0.0, 1.0, 1.0), p(0.0, 1.0, 0.0)],
        [p(1.0, 0.0, 0.0), p(1.0, 1.0, 0.0), p(1.0, 1.0, 1.0), p(1.0, 0.0, 1.0)],
    ];
    quads.iter().flat_map(|q| [[q[0], q[1], q[2]], [q[0], q[2], q[3]]]).collect()
}

/// 📥 The OBJ text of [`faceted_box_triangles`]: eight shared `v` records and twelve `f` triangles.
fn faceted_box_obj(size: [f64; 3]) -> String {
    let mut points: Vec<Pnt3> = Vec::new();
    let mut faces = String::new();
    for triangle in faceted_box_triangles(size) {
        let ids: Vec<usize> = triangle.iter().map(|&p| points.iter().position(|q| q.distance(p) < 1e-12).unwrap_or_else(|| { points.push(p); points.len() - 1 }) + 1).collect();
        faces.push_str(&format!("f {} {} {}\n", ids[0], ids[1], ids[2]));
    }
    let vertices: String = points.iter().map(|p| format!("v {} {} {}\n", p.x, p.y, p.z)).collect();
    vertices + &faces
}

/// 🧪 Subtracting the identical tool twice is a no-op: for every box saw cut and cylindrical drill of the language-agnostic `repeated-subtract` fixture, on an analytic stock and on the same stock imported as 12 unmerged coplanar triangles (OBJ, STL), `(stock − tool) − tool` succeeds, is watertight and valid, and reproduces the volume and area `manifold-3d` measured for the same two subtractions (and the single subtraction's own volume).
#[test]
fn repeated_subtraction_of_an_identical_tool_matches_manifold_oracle() {
    let fixture: Value = serde_json::from_str(&std::fs::read_to_string(fixture_path!("../../🧪️tests/🧫️fixtures/repeated-subtract/🔣️.json")).unwrap()).unwrap();
    let tolerance = &fixture["tolerance"];
    let mut failed = Vec::new();
    for faceted in [false, true] {
        for entry in fixture["cases"].as_array().unwrap() {
            let id = format!("{}{}", entry["id"].as_str().unwrap(), if faceted { " (faceted stock)" } else { "" });
            let outcome: Result<(), String> = (|| {
                let mut body = Body::new();
                let mut rec = OpRecorder::new();
                let stock = if faceted {
                    match import_obj_to_body(&mut body, &faceted_box_obj(triple(&entry["stock"]["size"])), 1e-6).map_err(|e| format!("stock import {e:?}"))? {
                        semio_framework_3d_brep_representation::topology::EntityRef::Solid(solid) => solid,
                        other => return Err(format!("OBJ box imported as {other:?}")),
                    }
                } else {
                    build_operand(&mut body, &mut rec, &entry["stock"]).map_err(|e| format!("stock {e:?}"))?
                };
                let tool = build_operand(&mut body, &mut rec, &entry["tool"]).map_err(|e| format!("tool {e:?}"))?;
                let once = boolean_solid(&mut body, stock, tool, BooleanOp::Cut, 1e-6, &mut rec).map_err(|e| format!("first cut {e:?}"))?;
                let twice = boolean_solid(&mut body, once, tool, BooleanOp::Cut, 1e-6, &mut rec).map_err(|e| format!("second cut {e:?}"))?;
                let rel = |got: f64, want: f64, tol: f64| (got - want).abs() <= tol * want.abs().max(1.0);
                let scope = ShapeScope::solid(twice);
                let mass = mass_properties(&body, &scope, 1e-4).map_err(|e| format!("mass {e:?}"))?;
                let volume = mass.volumetric.map_or(f64::NAN, |v| v.volume);
                let expected = &entry["expected"];
                let single = solid_volume(&body, once, 1e-4).map_err(|e| format!("single volume {e:?}"))?;
                if !rel(volume, number(&expected["volume"]), number(&tolerance["volume"])) {
                    return Err(format!("volume {volume} vs oracle {}", expected["volume"]));
                }
                if !rel(volume, single, 1e-6) {
                    return Err(format!("volume {volume} differs from the single cut {single}"));
                }
                if !rel(mass.area, number(&expected["area"]), number(&tolerance["area"])) {
                    return Err(format!("area {} vs oracle {}", mass.area, expected["area"]));
                }
                let report = validity(&body, &scope).map_err(|e| format!("validity {e:?}"))?;
                if !report.ok {
                    return Err(format!("validity {:?}", report.issues.iter().map(|i| format!("{}:{}", i.code, i.message)).collect::<Vec<_>>()));
                }
                let closed = manifold_report(&body, &scope).map_err(|e| format!("manifold {e:?}"))?;
                if closed.verdict != Watertightness::Watertight {
                    return Err(format!("manifold {closed:?}"));
                }
                Ok(())
            })();
            if let Err(message) = outcome {
                failed.push(format!("{id}: {message}"));
            }
        }
    }
    assert!(failed.is_empty(), "{} repeated-subtraction cases failed:\n{}", failed.len(), failed.join("\n"));
}

/// 🧪 The traced intersection of a sphere and a pierced cylinder must be one curve the validator's same-parameter check can accept: every dense sample of the 3D fit lies on both supports and both p-curves land on the 3D curve, all within `1e-7`.
#[test]
fn traced_sphere_cylinder_curve_agrees_with_both_supports_and_pcurves() {
    use semio_framework_3d_brep_intersect::intersect_surface_surface;
    use semio_framework_3d_brep_surface::Surface;
    use semio_framework_3d_brep_vector::matrix::Frame3;
    let sphere = Surface::Sphere { frame: Frame3::WORLD, radius: 1.0 };
    let cylinder = Surface::Cylinder { frame: Frame3 { origin: Pnt3::new(0.4, 0.0, 0.0), ..Frame3::WORLD }, radius: 0.5 };
    let curves = intersect_surface_surface(&sphere, &cylinder, 1e-6).expect("trace");
    let mut worst = [0.0f64; 4];
    for curve in &curves {
        for i in 0..=4000 {
            let t = curve.domain.min + (curve.domain.max - curve.domain.min) * i as f64 / 4000.0;
            let p = curve.curve3.eval(t);
            let (a, b) = (curve.pcurve_a.eval(t), curve.pcurve_b.eval(t));
            worst[0] = worst[0].max((p.distance(Pnt3::new(0.0, 0.0, 0.0)) - 1.0).abs());
            worst[1] = worst[1].max((((p.x - 0.4).powi(2) + p.y.powi(2)).sqrt() - 0.5).abs());
            worst[2] = worst[2].max(sphere.eval(a.x, a.y).distance(p));
            worst[3] = worst[3].max(cylinder.eval(b.x, b.y).distance(p));
        }
    }
    assert!(worst.iter().all(|&w| w < 1e-7), "worst deviations {worst:?}");
}

/// 🧪 A full-turn revolve of the rectangle `[1,2]×[0,1]` about the Z axis is a watertight, valid tube of volume `3π` and area `12π`; every face's own area and the validator's orientation checks must agree with the closed forms.
#[test]
fn revolved_tube_is_valid_and_has_the_analytic_volume_and_area() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let solid = build_operand(&mut body, &mut rec, &serde_json::json!({"kind": "revolved", "profile": [[1, 0], [2, 0], [2, 1], [1, 1]]})).unwrap();
    let scope = ShapeScope::solid(solid);
    let mut per_face = Vec::new();
    for face in body.solid_faces(solid) {
        let mass = mass_properties(&body, &ShapeScope::face(face), 1e-4).unwrap();
        per_face.push(format!("{:?} flipped={} area={:.4}", std::mem::discriminant(body.surfaces.get(body.faces.get(face).unwrap().surface).unwrap()), body.faces.get(face).unwrap().flipped, mass.area));
    }
    let mass = mass_properties(&body, &scope, 1e-4).unwrap();
    let volume = mass.volumetric.map_or(f64::NAN, |v| v.volume);
    let closed = manifold_report(&body, &scope).unwrap();
    assert!(closed.verdict == Watertightness::Watertight && closed.consistently_oriented, "manifold {closed:?}");
    assert!((volume - 3.0 * std::f64::consts::PI).abs() < 1e-3, "volume {volume}; faces {per_face:?}");
    assert!((mass.area - 12.0 * std::f64::consts::PI).abs() < 1e-3, "area {}; faces {per_face:?}", mass.area);
}

/// 🧪 Every parameter point strictly inside the unit cone's lateral face, however close to the apex, lies inside its trim, and the apex row itself lies on it: the apex is a degenerate chart line, not a hole in the trim.
#[test]
fn cone_lateral_trim_accepts_every_interior_point_down_to_the_apex() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let solid = make_cone(&mut body, 2.0, 3.0, &mut rec).unwrap();
    let lateral = body.solid_faces(solid).into_iter().find(|&f| matches!(body.surfaces.get(body.faces.get(f).unwrap().surface), Some(semio_framework_3d_brep_surface::Surface::Cone { .. }))).unwrap();
    let mut outside = Vec::new();
    for u in [0.3, 1.57, 3.1, 4.71, 6.0] {
        for v in [1e-6, 1e-4, 1e-2, 0.05, 0.2, 1.0, 2.9] {
            if !semio_framework_3d_brep_queries::classification::point_in_face_uv_closure(&body, lateral, semio_framework_3d_brep_vector::Pnt2::new(u, v), 1e-6).unwrap() {
                outside.push((u, v));
            }
        }
    }
    assert!(outside.is_empty(), "interior points rejected by the trim: {outside:?}");
}

/// 🧪 The p-curve of a circle in a plane is the exact image of the circle over the circle's own parameter, in a chart of either handedness: every sample lies on the circle to rounding, which a fitted interpolation reaches only to its fit tolerance and which decides the rotation order of an arc that touches a straight boundary edge.
#[test]
fn a_plane_circle_has_an_exact_pcurve_over_its_own_parameter() {
    use semio_framework_3d_brep_curve::Curve3;
    use semio_framework_3d_brep_surface::Surface;
    use semio_framework_3d_brep_vector::matrix::Frame3;
    let plane = Surface::Plane { frame: Frame3 { origin: Pnt3::new(0.0, 0.0, 2.0), ..Frame3::WORLD } };
    let mut worst = 0.0f64;
    for (normal, range) in [(Vec3::Z, (0.3, 2.0)), (-Vec3::Z, (0.0, std::f64::consts::TAU))] {
        let circle = Curve3::Circle { frame: Frame3::from_normal(Pnt3::new(1.0, 1.0, 2.0), normal).unwrap(), radius: 1.5 };
        let (pcurve, prange) = arrangement::fitted_pcurve(&plane, &circle, range, 1e-9);
        for k in 0..=64 {
            let f = k as f64 / 64.0;
            let uv = pcurve.eval(prange.0 + (prange.1 - prange.0) * f);
            worst = worst.max(plane.eval(uv.x, uv.y).distance(circle.eval(range.0 + (range.1 - range.0) * f)));
        }
    }
    assert!(worst < 1e-13, "worst deviation {worst:e}");
}

/// 🧪 The parameter at which a circle touches a straight line is found to the last digit, not to the square root of the machine precision a search on the distance reaches: the tangent of the imprint arc that starts there must be the line's, because the rotation order of the two at the node decides which face each side belongs to.
#[test]
fn a_circle_touching_a_line_is_located_to_the_last_digit() {
    use semio_framework_3d_brep_curve::Curve3;
    use semio_framework_3d_brep_vector::matrix::Frame3;
    let circle = Curve3::Circle { frame: Frame3::WORLD, radius: 1.0 };
    let line = Curve3::Line { origin: Pnt3::new(1.0, -1.0, 0.0), dir: Vec3::new(0.0, 1.0, 0.0) };
    let turn = |t: f64| {
        let point = circle.eval(t);
        Some(circle.d1(t).cross(line.d1(closest_parameter(&line, (-5.0, 5.0), point, 1e-9).t)))
    };
    let found = clip_endpoint_snapping::tangent_contact_parameter(&turn, (-0.02, 0.0123)).unwrap();
    assert!(found.abs() < 1e-14, "touch at {found:e}");
}

/// 🧪 Two circles that cross at a shallow angle (14 degrees, as the sphere's section and a cone's base circle do in the differential matrix) meet to rounding from a start a few thousandths away: Gauss-Newton converges quadratically where alternating projection contracts by `cos²` of the angle (0.94) per step.
#[test]
fn circles_crossing_at_a_shallow_angle_meet_to_rounding() {
    use semio_framework_3d_brep_curve::Curve3;
    use semio_framework_3d_brep_vector::matrix::Frame3;
    let big = Curve3::Circle { frame: Frame3::WORLD, radius: 3.75f64.sqrt() };
    let small = Curve3::Circle { frame: Frame3 { origin: Pnt3::new(1.0, 0.0, 0.0), ..Frame3::WORLD }, radius: 1.0 };
    let (t, s) = clip_endpoint_snapping::crossing_parameters(&big, &small, (0.2523, 0.5), 0.1).unwrap();
    assert!(big.eval(t).distance(small.eval(s)) < 1e-13, "gap {:e}", big.eval(t).distance(small.eval(s)));
    assert!((t - (3.75f64 - 1.875f64.powi(2)).sqrt().atan2(1.875)).abs() < 1e-12, "t = {t}");
}

/// 🧪 Four 2x2x2 blocks turned a quarter turn about Z around an uncovered centre fuse into 12 outer walls, 4 walls of the central hole and
/// two caps whose merged outline has 12 sides and one hole: 18 faces, whatever the order of the folded unions.
#[test]
fn fused_pinwheel_merges_coplanar_pieces_into_holed_caps() {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let base = make_box(&mut body, 2.0, 2.0, 2.0, &mut rec).unwrap();
    let base = transform_solid(&mut body, base, &Affine3::translation(Vec3::new(0.5, -1.0, 0.0)), &mut rec).unwrap();
    let mut current = base;
    for quarter in 1..4 {
        let copy = transform_solid(&mut body, base, &Affine3::rotation_axis_angle(Vec3::Z, f64::from(quarter) * std::f64::consts::FRAC_PI_2), &mut rec).unwrap();
        current = boolean_solid(&mut body, current, copy, BooleanOp::Unite, 1e-6, &mut rec).unwrap();
    }
    let faces = body.solid_faces(current);
    assert_eq!(faces.len(), 18);
    let capped: Vec<(usize, usize)> = faces.iter().map(|&f| body.faces.get(f).unwrap()).filter(|face| !face.inners.is_empty()).map(|face| (body.loop_coedges(face.outer.unwrap()).len(), face.inners.len())).collect();
    assert_eq!(capped, vec![(12, 1), (12, 1)]);
    let mass = mass_properties(&body, &ShapeScope::solid(current), 1e-6).unwrap();
    assert!((mass.volumetric.unwrap().volume - 30.0).abs() < 1e-9 && (mass.area - 78.0).abs() < 1e-9);
}
