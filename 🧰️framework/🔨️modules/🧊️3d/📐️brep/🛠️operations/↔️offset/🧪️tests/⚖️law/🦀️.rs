//! ⚖️ The language-neutral offset, shell and draft law of `🧫️fixtures/⚖️offset-law`: analytic
//! volumes and typed refusals, shared with the Manifold oracle in `🟦️.test.ts`.

use super::*;
use semio_framework_3d_brep_construction::primitives::{make_box, make_cone, make_cylinder, make_sphere, make_torus};
use semio_framework_3d_brep_construction::transform::transform_solid_in_place;
use semio_framework_3d_brep_queries::mass_properties::solid_volume;
use serde_json::Value;

const LAW: &str = include_str!("../🧫️fixtures/⚖️offset-law/🔣️.json");

fn law() -> Value {
    serde_json::from_str(LAW).unwrap()
}

fn number(value: &Value) -> f64 {
    value.as_f64().unwrap()
}

fn triple(value: &Value) -> [f64; 3] {
    std::array::from_fn(|i| number(&value[i]))
}

/// 🫧️ A cube of edge `outer` with a centred cubic cavity of edge `void`.
fn hollow_box(body: &mut Body, outer: f64, void: f64, rec: &mut OpRecorder) -> SolidId {
    let solid = make_box(body, outer, outer, outer, rec).unwrap();
    let cavity = make_box(body, void, void, void, rec).unwrap();
    let shift = 0.5 * (outer - void);
    transform_solid_in_place(body, cavity, &Affine3 { linear: Mat3::IDENTITY, translation: Vec3::new(shift, shift, shift) }, rec).unwrap();
    let faces = body.solid_faces(cavity);
    for &face in &faces {
        body.faces.get_mut(face).unwrap().flipped ^= true;
    }
    retire_solid_scaffold(body, cavity, rec);
    let shell = add_shell(body, faces, rec);
    body.solids.get_mut(solid).unwrap().inners.push(shell);
    solid
}

/// 🕳️ A box with a round hole through its middle along `z`: inner loops on the caps and one inward
/// cylinder face.
fn drilled_box(body: &mut Body, [a, b, c]: [f64; 3], radius: f64, rec: &mut OpRecorder) -> SolidId {
    let solid = make_box(body, a, b, c, rec).unwrap();
    let frames = [0.0, c].map(|z| Frame3 { origin: Pnt3::new(0.5 * a, 0.5 * b, z), ..Frame3::WORLD });
    let rims = frames.map(|frame| {
        let vertex = make_vertex(body, frame.to_world(Pnt3::new(radius, 0.0, 0.0)), Tol::DEFAULT, rec);
        let curve = body.curves3.insert(Curve3::Circle { frame, radius });
        (vertex, semio_framework_3d_brep_construction::euler::make_edge(body, curve, (0.0, std::f64::consts::TAU), vertex, vertex, Tol::DEFAULT, rec))
    });
    for (normal, (_, edge)) in [-Vec3::Z, Vec3::Z].into_iter().zip(rims) {
        let cap = face(body, solid, &serde_json::json!(normal.to_array()));
        let hole = make_loop(body, cap, &[(edge, false)]);
        body.faces.get_mut(cap).unwrap().inners.push(hole);
    }
    let [low, high] = rims;
    let seam = line_edge(body, frames[0].to_world(Pnt3::new(radius, 0.0, 0.0)), frames[1].to_world(Pnt3::new(radius, 0.0, 0.0)), low.0, high.0, Tol::DEFAULT, rec);
    let surface = body.surfaces.insert(Surface::Cylinder { frame: frames[0], radius });
    let wall = attach_face(body, surface, &[(low.1, true), (seam, true), (high.1, false), (seam, false)], true, Tol::DEFAULT, rec);
    let shell = body.solids.get(solid).unwrap().outer;
    body.shells.get_mut(shell).unwrap().faces.push(wall);
    solid
}

/// 🧱️ The fixture solid in its placement.
fn build(body: &mut Body, row: &Value, rec: &mut OpRecorder) -> SolidId {
    let spec = &row["solid"];
    let solid = match spec["kind"].as_str().unwrap() {
        "box" => {
            let [a, b, c] = triple(&spec["size"]);
            make_box(body, a, b, c, rec)
        }
        "cylinder" => make_cylinder(body, number(&spec["radius"]), number(&spec["height"]), rec),
        "sphere" => make_sphere(body, number(&spec["radius"]), rec),
        "torus" => make_torus(body, number(&spec["major"]), number(&spec["minor"]), rec),
        "cone" => make_cone(body, number(&spec["radius"]), number(&spec["height"]), rec),
        "hollow-box" => Ok(hollow_box(body, number(&spec["outer"]), number(&spec["void"]), rec)),
        "drilled-box" => Ok(drilled_box(body, triple(&spec["size"]), number(&spec["radius"]), rec)),
        "planar" => {
            let polygons: Vec<Vec<Pnt3>> = spec["faces"]
                .as_array()
                .unwrap()
                .iter()
                .map(|face| face.as_array().unwrap().iter().map(|index| triple(&spec["vertices"][index.as_u64().unwrap() as usize])).map(|[x, y, z]| Pnt3::new(x, y, z)).collect())
                .collect();
            Ok(planar_solid(body, &polygons, rec).unwrap().solid)
        }
        other => panic!("unknown solid {other}"),
    }
    .unwrap();
    if let Some(origin) = spec.get("origin") {
        let [x, y, z] = triple(origin);
        transform_solid_in_place(body, solid, &Affine3 { linear: Mat3::IDENTITY, translation: Vec3::new(x, y, z) }, rec).unwrap();
    }
    if row["mirror"].as_bool() == Some(true) {
        transform_solid_in_place(body, solid, &Affine3::mirror(Pnt3::new(0.0, 0.0, 0.0), Vec3::X), rec).unwrap();
    }
    solid
}

/// 🎯️ The planar face whose outward normal is `normal`.
fn face(body: &Body, solid: SolidId, normal: &Value) -> FaceId {
    let [x, y, z] = triple(normal);
    body.solid_faces(solid)
        .into_iter()
        .find(|&id| {
            let data = body.faces.get(id).unwrap();
            matches!(body.surfaces.get(data.surface), Some(Surface::Plane { frame }) if (if data.flipped { -frame.z } else { frame.z }).dot(Vec3::new(x, y, z)) > 0.999)
        })
        .unwrap()
}

fn run(body: &mut Body, row: &Value, operation: &str, rec: &mut OpRecorder) -> Result<SolidId, KernelError> {
    let solid = build(body, row, rec);
    match operation {
        "offset" => offset_solid(body, solid, number(&row["distance"]), rec),
        "shell" => {
            let open: Vec<FaceId> = match row["open"].as_array() {
                Some(normals) => normals.iter().map(|normal| face(body, solid, normal)).collect(),
                None => body.solid_faces(solid),
            };
            shell_solid_with_open_faces(body, solid, number(&row["thickness"]), &open, rec)
        }
        "draft" => {
            let faces = [face(body, solid, &row["face"])];
            let [x, y, z] = triple(&row["pull"]);
            let [a, b, c] = triple(&row["neutralPoint"]);
            draft_angle(body, solid, &faces, Vec3::new(x, y, z), (Pnt3::new(a, b, c), Vec3::Z), number(&row["angle"]), rec)
        }
        other => panic!("unknown operation {other}"),
    }
}

#[semio_framework_async_macros::async_test]
async fn offsets_shells_and_drafts_match_the_analytic_volumes() {
    let law = law();
    for (operation, relative) in [("offset", 1e-2), ("shell", 1e-2), ("draft", 1e-6)] {
        for row in law[operation].as_array().unwrap() {
            let mut body = Body::new();
            let mut rec = OpRecorder::new();
            let result = run(&mut body, row, operation, &mut rec).unwrap_or_else(|error| panic!("{}: {error}", row["id"]));
            let volume = solid_volume(&body, result, 1e-4).unwrap();
            let expected = number(&row["volume"]);
            assert!((volume - expected).abs() < relative * expected, "{}: {volume} expected {expected}", row["id"]);
        }
    }
}

/// 🎨️ The fixture solid after the fillet or chamfer a row asks for, on every edge or on one rim.
fn blended(body: &mut Body, row: &Value, rec: &mut OpRecorder) -> SolidId {
    let solid = build(body, row, rec);
    let blend = &row["blend"];
    let which = blend["edges"].as_str().unwrap();
    let height = if which == "top" { number(&row["solid"]["height"]) } else { 0.0 };
    let upright = |curve: Option<&Curve3>| matches!(curve, Some(Curve3::Line { dir, .. }) if dir.x.abs() + dir.y.abs() < 1e-9);
    let mut edges: Vec<_> = body
        .solid_faces(solid)
        .into_iter()
        .flat_map(|face| body.face_coedges(face))
        .map(|coedge| body.coedges.get(coedge).unwrap().edge)
        .filter(|&edge| {
            let curve = body.curves3.get(body.edges.get(edge).unwrap().curve);
            match which {
                "all" => true,
                "upright" => upright(curve),
                _ => matches!(curve, Some(Curve3::Circle { frame, .. }) if (frame.origin.z - height).abs() < 1e-9),
            }
        })
        .collect();
    edges.sort_unstable();
    edges.dedup();
    let amount = number(&blend["amount"]);
    match blend["kind"].as_str().unwrap() {
        "fillet" => blend::fillet_edges(body, solid, &edges, amount, rec),
        "chamfer" => blend::chamfer_edges(body, solid, &edges, amount, amount, rec),
        other => panic!("unknown blend {other}"),
    }
    .unwrap()
}

/// 🐚️ Shells `solid` with the open faces the row names by their outward normals.
fn shell_row(body: &mut Body, solid: SolidId, row: &Value, rec: &mut OpRecorder) -> Result<SolidId, KernelError> {
    let open: Vec<FaceId> = row["open"].as_array().unwrap().iter().map(|normal| face(body, solid, normal)).collect();
    shell_solid_with_open_faces(body, solid, number(&row["thickness"]), &open, rec)
}

#[semio_framework_async_macros::async_test]
async fn offsets_and_shells_of_seamed_solids_are_exact() {
    let law = law();
    for row in law["blended"].as_array().unwrap() {
        let mut body = Body::new();
        let mut rec = OpRecorder::new();
        let solid = blended(&mut body, row, &mut rec);
        let result = match row["operation"].as_str().unwrap() {
            "offset" if row["corner"].as_str() == Some("sharp") => offset_solid_with_corner(&mut body, solid, number(&row["distance"]), OffsetCorner::Sharp, &mut rec),
            "offset" => offset_solid(&mut body, solid, number(&row["distance"]), &mut rec),
            _ => shell_row(&mut body, solid, row, &mut rec),
        }
        .unwrap_or_else(|error| panic!("{}: {error}", row["id"]));
        let volume = solid_volume(&body, result, 1e-4).unwrap();
        let expected = number(&row["volume"]);
        assert!((volume - expected).abs() < 1e-2 * expected, "{}: {volume} expected {expected}", row["id"]);
    }
    let row = &law["coneOpenBase"];
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let solid = build(&mut body, row, &mut rec);
    let result = shell_row(&mut body, solid, row, &mut rec).unwrap();
    let volume = solid_volume(&body, result, 1e-4).unwrap();
    assert!((volume - number(&row["volume"])).abs() < 1e-2 * number(&row["volume"]), "{volume}");
}

#[semio_framework_async_macros::async_test]
async fn drafts_beside_curved_faces_taper_and_say_what_changed() {
    for row in law()["curvedDrafts"].as_array().unwrap() {
        let mut body = Body::new();
        let mut rec = OpRecorder::new();
        let solid = match row.get("blend") {
            Some(_) => blended(&mut body, row, &mut rec),
            None => build(&mut body, row, &mut rec),
        };
        let selected = match row["face"].as_str() {
            Some("lateral") => body.solid_faces(solid).into_iter().find(|&id| matches!(body.surfaces.get(body.faces.get(id).unwrap().surface), Some(Surface::Cylinder { .. }))).unwrap(),
            _ => face(&body, solid, &row["face"]),
        };
        let [x, y, z] = triple(&row["pull"]);
        let [a, b, c] = triple(&row["neutralPoint"]);
        let mut job = DraftJob::new(&body, solid, &[selected], Vec3::new(x, y, z), (Pnt3::new(a, b, c), Vec3::Z), number(&row["angle"])).unwrap();
        let reported: Vec<&str> = job.adjustments().iter().map(|adjustment| adjustment.code()).collect();
        let expected: Vec<&str> = row["adjusted"].as_array().unwrap().iter().map(|code| code.as_str().unwrap()).collect();
        assert_eq!(reported, expected, "{}", row["id"]);
        let result = drive_solid(&mut job, &mut body, &mut rec).unwrap_or_else(|error| panic!("{}: {error}", row["id"]));
        let volume = solid_volume(&body, result, 1e-4).unwrap();
        let wanted = number(&row["volume"]);
        assert!((volume - wanted).abs() < 1e-2 * wanted, "{}: {volume} expected {wanted}", row["id"]);
    }
}

#[semio_framework_async_macros::async_test]
async fn offsets_and_shells_that_change_shape_say_what_changed() {
    for row in law()["reshaped"].as_array().unwrap() {
        let mut body = Body::new();
        let mut rec = OpRecorder::new();
        let solid = match row.get("blend") {
            Some(_) => blended(&mut body, row, &mut rec),
            None => build(&mut body, row, &mut rec),
        };
        let (result, reported) = match row["operation"].as_str().unwrap() {
            "offset" => {
                let mut job = OffsetSolidJob::new(&body, solid, number(&row["distance"]), if row["corner"] == "round" { OffsetCorner::Round } else { OffsetCorner::Sharp }).unwrap();
                let result = drive_solid(&mut job, &mut body, &mut rec);
                (result, job.adjustments().iter().map(|adjustment| adjustment.code()).collect::<Vec<_>>())
            }
            _ => {
                let open: Vec<FaceId> = row["open"].as_array().unwrap().iter().map(|normal| face(&body, solid, normal)).collect();
                let mut job = ShellJob::new(&body, solid, number(&row["thickness"]), &open).unwrap();
                let result = drive_solid(&mut job, &mut body, &mut rec);
                (result, job.adjustments().iter().map(|adjustment| adjustment.code()).collect())
            }
        };
        let result = result.unwrap_or_else(|error| panic!("{}: {error}", row["id"]));
        let expected: Vec<&str> = row["adjusted"].as_array().unwrap().iter().map(|code| code.as_str().unwrap()).collect();
        assert_eq!(reported, expected, "{}", row["id"]);
        let volume = solid_volume(&body, result, 1e-4).unwrap();
        let wanted = number(&row["volume"]);
        assert!((volume - wanted).abs() < 1e-2 * wanted, "{}: {volume} expected {wanted}", row["id"]);
    }
}

#[semio_framework_async_macros::async_test]
async fn impossible_requests_return_the_typed_refusal() {
    for row in law()["refusals"].as_array().unwrap() {
        let mut body = Body::new();
        let mut rec = OpRecorder::new();
        let operation = row["operation"].as_str().unwrap();
        let error = run(&mut body, row, operation, &mut rec).expect_err(row["id"].as_str().unwrap());
        let refusal = OffsetRefusal::ALL.into_iter().find(|refusal| refusal.code() == row["refusal"].as_str().unwrap()).unwrap();
        assert_eq!(error, KernelError::from(refusal), "{}", row["id"]);
    }
}

#[semio_framework_async_macros::async_test]
async fn every_refusal_speaks_english_and_german() {
    let texts = &law()["texts"];
    assert_eq!(texts.as_object().unwrap().len(), OffsetRefusal::ALL.len());
    for refusal in OffsetRefusal::ALL {
        let (english, german) = refusal.text();
        assert_eq!(texts[refusal.code()]["en"].as_str(), Some(english));
        assert_eq!(texts[refusal.code()]["de"].as_str(), Some(german));
    }
}
