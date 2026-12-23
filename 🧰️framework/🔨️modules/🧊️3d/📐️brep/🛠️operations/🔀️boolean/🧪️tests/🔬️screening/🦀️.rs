use super::classification_and_coincidence::{FaceClassification, PairCursor};
use super::fast_paths::ScreenState;
use super::*;
use semio_framework_3d_brep_construction::primitives::make_sphere;
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/screening/🔣️.json")).unwrap()
}

fn number(value: &Value) -> f64 {
    value.as_f64().expect("fixture number")
}

fn triple(value: &Value) -> Vec3 {
    Vec3::new(number(&value[0]), number(&value[1]), number(&value[2]))
}

fn solid(body: &mut Body, rec: &mut OpRecorder, spec: &Value) -> SolidId {
    let built = match spec.get("sphere") {
        Some(radius) => make_sphere(body, number(radius), rec).unwrap(),
        None => {
            let size = triple(&spec["box"]);
            make_box(body, size.x, size.y, size.z, rec).unwrap()
        }
    };
    let at = triple(&spec["at"]);
    if at.norm_sq() > 0.0 {
        transform_solid(body, built, &Affine3::translation(at), rec).unwrap()
    } else {
        built
    }
}

fn pair(body: &mut Body, rec: &mut OpRecorder, case: &Value) -> (SolidId, SolidId) {
    (solid(body, rec, &case["a"]), solid(body, rec, &case["b"]))
}

fn ladder(mut close: impl FnMut() -> bool) {
    assert!((0..1000).any(|_| close()), "close never finished");
    assert!(close(), "a closed state holds nothing");
}

/// 🎯️ One (point, face) test per unit, and the stepped verdict is the driven one.
#[test]
fn point_probe_steps_one_face_test_per_unit() {
    let fixture = fixture();
    let tol = number(&fixture["tolerance"]);
    for row in fixture["points"].as_array().unwrap() {
        let mut body = Body::new();
        let mut rec = OpRecorder::new();
        let target = solid(&mut body, &mut rec, &row["solid"]);
        let at = triple(&row["point"]);
        let point = Pnt3::new(at.x, at.y, at.z);
        let expected = match row["expected"].as_str().unwrap() {
            "inside" => PointClassification::Inside,
            "outside" => PointClassification::Outside,
            _ => PointClassification::OnBoundary,
        };
        let faces = body.solid_faces(target).len();
        let mut probe = PointProbe::new(&body, target, point, tol);
        let mut units = 0;
        let verdict = loop {
            units += 1;
            assert!(units <= faces * 7, "{row}: more units than face tests");
            if let Some(verdict) = probe.advance(&body) {
                break verdict.unwrap();
            }
        };
        assert!(units >= faces, "{row}: the boundary test visits every face");
        assert_eq!(verdict, expected, "{row}");
        assert_eq!(local_point_in_solid(&body, target, point, tol).unwrap(), expected, "{row}");
        ladder(|| probe.close());
    }
}

/// ⚡️ Screening unit by unit answers as the driven call does, with monotone progress, and can be closed at any unit.
#[test]
fn stepped_screening_matches_the_driven_screening() {
    let fixture = fixture();
    let tol = number(&fixture["tolerance"]);
    let tolerance = number(&fixture["volumeTolerance"]);
    for case in fixture["screens"].as_array().unwrap() {
        for (name, op) in [("union", BooleanOp::Unite), ("difference", BooleanOp::Cut), ("intersection", BooleanOp::Intersect)] {
            let id = format!("{} {name}", case["id"].as_str().unwrap());
            let mut driven_body = Body::new();
            let mut driven_rec = OpRecorder::new();
            let (a, b) = pair(&mut driven_body, &mut driven_rec, case);
            let driven = screen(&mut driven_body, a, b, op, tol, &mut driven_rec);

            let mut body = Body::new();
            let mut rec = OpRecorder::new();
            let (a, b) = pair(&mut body, &mut rec, case);
            let mut state = ScreenState::new(&body, a, b, op, tol);
            let mut units = 0;
            let stepped = loop {
                let (done, total) = state.progress();
                assert!(done == units && done < total, "{id}: progress {done}/{total} after {units}");
                let verdict = state.advance(&mut body, &mut rec);
                units += 1;
                assert_eq!(state.progress().0, units, "{id}");
                assert!(verdict.is_some() || state.progress().1 >= total, "{id}: total only grows");
                if let Some(verdict) = verdict {
                    break verdict;
                }
            };
            assert_eq!(state.progress(), (units, units), "{id}");
            assert_eq!(format!("{driven:?}"), format!("{stepped:?}"), "{id}");
            assert_eq!(driven_body.solids.iter().count(), body.solids.iter().count(), "{id}");
            assert_eq!(driven_body.faces.iter().count(), body.faces.iter().count(), "{id}");
            ladder(|| state.close());

            match (&case[name], stepped) {
                (Value::String(word), outcome) if word == "engine" => assert!(matches!(outcome, Ok(None)), "{id}: {outcome:?}"),
                (Value::String(_), outcome) => assert!(matches!(outcome, Err(KernelError::Boolean(BooleanError::EmptyResult))), "{id}: {outcome:?}"),
                (want, outcome) => {
                    let result = outcome.unwrap().unwrap_or_else(|| panic!("{id}: not answered"));
                    let volume = solid_volume(&body, result, 1e-4).unwrap();
                    assert!((volume - number(want)).abs() <= tolerance * number(want), "{id}: {volume} vs {want}");
                }
            }

            for stop in 0..units {
                let mut body = Body::new();
                let mut rec = OpRecorder::new();
                let (a, b) = pair(&mut body, &mut rec, case);
                let before = (body.solids.iter().count(), body.faces.iter().count());
                let mut state = ScreenState::new(&body, a, b, op, tol);
                for _ in 0..stop {
                    assert!(state.advance(&mut body, &mut rec).is_none(), "{id}");
                }
                ladder(|| state.close());
                assert_eq!((body.solids.iter().count(), body.faces.iter().count()), before, "{id}: cancelled at {stop}");
            }
        }
    }
}

/// 🧷️ One (fa, fb) test per unit.
#[test]
fn pair_cursor_tests_one_face_pair_per_unit() {
    let fixture = fixture();
    let tol = number(&fixture["tolerance"]);
    for case in fixture["coincidences"].as_array().unwrap() {
        let mut body = Body::new();
        let mut rec = OpRecorder::new();
        let (a, b) = pair(&mut body, &mut rec, case);
        let (faces_a, faces_b) = (body.solid_faces(a), body.solid_faces(b));
        let pairs = faces_a.len() * faces_b.len();
        let mut cursor = PairCursor::new(faces_a.clone(), faces_b.clone());
        let mut units = 0;
        let found = loop {
            assert_eq!(cursor.progress(), (units, pairs), "{case}");
            units += 1;
            if let Some(found) = cursor.advance(&body, tol) {
                break found;
            }
        };
        assert_eq!(units, pairs, "{case}");
        assert_eq!(found.iter().filter(|(_, _, aligned)| *aligned).count() as f64, number(&case["aligned"]), "{case}");
        assert_eq!(found.iter().filter(|(_, _, aligned)| !*aligned).count() as f64, number(&case["opposed"]), "{case}");
        assert_eq!(found, find_coincident_face_pairs(&body, &faces_a, &faces_b, tol), "{case}");
        ladder(|| cursor.close());
    }
}

/// 🏷️ Every face of one screened operand classifies the same stepped and driven.
#[test]
fn stepped_face_classification_matches_the_driven_one() {
    let fixture = fixture();
    let tol = number(&fixture["tolerance"]);
    for case in fixture["screens"].as_array().unwrap() {
        let mut body = Body::new();
        let mut rec = OpRecorder::new();
        let (a, b) = pair(&mut body, &mut rec, case);
        for face in body.solid_faces(a) {
            let mut classification = FaceClassification::new(face, b, tol);
            let mut units = 0;
            let stepped = loop {
                units += 1;
                if let Some(verdict) = classification.advance(&body) {
                    break verdict;
                }
            };
            assert!(units > 1, "{case}: the sample and the probe are separate units");
            assert_eq!(format!("{stepped:?}"), format!("{:?}", classify_face_against_solid(&body, face, b, tol)), "{case}");
            ladder(|| classification.close());
        }
    }
}
