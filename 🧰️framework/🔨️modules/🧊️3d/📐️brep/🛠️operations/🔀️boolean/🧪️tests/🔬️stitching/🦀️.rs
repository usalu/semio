use super::stitch_and_cleanup::{stitch, StitchInput, StitchState, SWEEP_SLOTS};
use super::*;
use semio_framework_3d_brep_queries::mass_properties::solid_surface_area;
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/stitching/🔣️.json")).unwrap()
}

fn number(value: &Value) -> f64 {
    value.as_f64().expect("fixture number")
}

fn triple(value: &Value) -> Vec3 {
    Vec3::new(number(&value[0]), number(&value[1]), number(&value[2]))
}

/// 🔎️ Whether `face` lies in the plane one fixture selector names.
fn lies(body: &Body, face: FaceId, selector: &Value) -> bool {
    let mut points = Vec::new();
    face_vertex_positions(body, face, &mut HashSet::new(), &mut points);
    let (axis, value) = (selector["axis"].as_u64().unwrap(), number(&selector["value"]));
    points.iter().all(|point| ([point.x, point.y, point.z][axis as usize] - value).abs() < 1e-9)
}

/// 🧱️ The body with both boxes and the input the classification would hand to the stitch.
fn planned(row: &Value, tol: f64) -> (Body, StitchInput) {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let operands: Vec<SolidId> = row["boxes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|spec| {
            let size = triple(&spec["size"]);
            let built = make_box(&mut body, size.x, size.y, size.z, &mut rec).unwrap();
            let at = triple(&spec["at"]);
            if at.norm_sq() > 0.0 {
                transform_solid(&mut body, built, &Affine3::translation(at), &mut rec).unwrap()
            } else {
                built
            }
        })
        .collect();
    let mut selected = Vec::new();
    for (index, &solid) in operands.iter().enumerate() {
        for face in body.solid_faces(solid) {
            let named = |key: &str| row[key].as_array().is_some_and(|selectors| selectors.iter().any(|selector| selector["box"].as_u64() == Some(index as u64) && lies(&body, face, selector)));
            let taken = if row["keep"].is_array() { named("keep") } else { !named("drop") };
            if taken {
                if row["inverted"].as_u64() == Some(index as u64) {
                    flip_face(&mut body, face);
                }
                selected.push(face);
            }
        }
    }
    let input = StitchInput { selected, operands: [operands[0], operands[1]], protected_edges: HashSet::new(), protected_vertices: HashSet::new(), tol, sheet: row["sheet"].as_bool().unwrap_or(false) };
    (body, input)
}

/// 🧵️ The driven stitch and the stepped one leave the same body, every unit removes a bounded amount and the result has the
/// fixture's faces, voids, volume and area.
#[test]
fn stitch_steps_give_the_driven_result() {
    let fixture = fixture();
    let tol = number(&fixture["tolerance"]);
    for row in fixture["cases"].as_array().unwrap() {
        let id = row["id"].as_str().unwrap();
        let (mut driven, input) = planned(row, tol);
        let expected_solid = stitch(&mut driven, input, &mut OpRecorder::new()).unwrap();
        let (mut body, input) = planned(row, tol);
        let mut rec = OpRecorder::new();
        let mut job = StitchState::new(input);
        let mut last = job.progress();
        let solid = loop {
            let (faces, edges) = (body.faces.len(), body.edges.len());
            let step = job.advance(&mut body, &mut rec).unwrap();
            let progress = job.progress();
            assert_eq!(progress.done, last.done + 1, "{id}: one unit per step");
            assert!(progress.total >= progress.done, "{id}: total covers done");
            assert!(faces.saturating_sub(body.faces.len()) <= 1, "{id}: at most one face leaves per unit");
            assert!(edges.saturating_sub(body.edges.len()) <= SWEEP_SLOTS, "{id}: at most one batch of edges leaves per unit");
            last = progress;
            if let StageStep::Done(StageOutput::Solid(solid)) = step {
                break solid;
            }
        };
        assert_eq!(last.total, last.done, "{id}: finished");
        assert_eq!(solid, expected_solid, "{id}");
        assert!(body == driven, "{id}: identical bodies");
        let expected = &row["expected"];
        assert_eq!(body.solids.len(), 1, "{id}: only the result remains");
        assert_eq!(body.solid_faces(solid).len() as u64, expected["faces"].as_u64().unwrap(), "{id}: faces");
        assert_eq!(body.solids.get(solid).unwrap().inners.len() as u64, expected["voids"].as_u64().unwrap(), "{id}: voids");
        let area = solid_surface_area(&body, solid, 1e-6).unwrap();
        assert!((area - number(&expected["area"])).abs() < 1e-6, "{id}: area {area}");
        if let Some(want) = expected["volume"].as_f64() {
            let volume = solid_volume(&body, solid, 1e-6).unwrap();
            assert!((volume - want).abs() < 1e-6, "{id}: volume {volume}");
        }
    }
}

/// 🪜️ A stitch stopped after any unit closes in a bounded ladder.
#[test]
fn stitch_closes_after_any_unit() {
    let fixture = fixture();
    let tol = number(&fixture["tolerance"]);
    for row in fixture["cases"].as_array().unwrap() {
        for stop in 0.. {
            let (mut body, input) = planned(row, tol);
            let mut rec = OpRecorder::new();
            let mut job = StitchState::new(input);
            let finished = (0..stop).any(|_| matches!(job.advance(&mut body, &mut rec).unwrap(), StageStep::Done(_)));
            assert!((0..64).any(|_| job.close()), "close never finished");
            assert!(job.close(), "a closed stitch holds nothing");
            if finished {
                break;
            }
        }
    }
}
