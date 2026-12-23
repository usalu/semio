//! 🧪️ Face picking against the shared cases.
use super::*;

#[test]
fn picks_and_trails_match_the_shared_cases() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let point = |value: &serde_json::Value| [value[0].as_f64().unwrap(), value[1].as_f64().unwrap()];
    let points = |value: &serde_json::Value| value.as_array().unwrap().iter().map(point).collect::<Vec<_>>();
    let faces: Vec<Rings> = fixture["faces"].as_array().unwrap().iter().map(|face| face.as_array().unwrap().iter().map(points).collect()).collect();
    for row in fixture["points"].as_array().unwrap() {
        assert_eq!(face_at(&faces, point(&row["at"])), row["face"].as_u64().map(|face| face as usize), "{row}");
    }
    for row in fixture["trails"].as_array().unwrap() {
        let expected: Vec<usize> = row["faces"].as_array().unwrap().iter().map(|face| face.as_u64().unwrap() as usize).collect();
        assert_eq!(faces_along(&faces, &points(&row["trail"]), row["spacing"].as_f64().unwrap()), expected, "{row}");
    }
    let members: Vec<Vec<usize>> = fixture["members"].as_array().unwrap().iter().map(|row| row.as_array().unwrap().iter().map(|id| id.as_u64().unwrap() as usize).collect()).collect();
    for row in fixture["picks"].as_array().unwrap() {
        let expected = (!row["pick"].is_null()).then(|| Pick {
            faces: row["pick"]["faces"].as_array().unwrap().iter().map(|face| face.as_u64().unwrap() as usize).collect(),
            action: if row["pick"]["action"] == "remove" { FaceAction::Remove } else { FaceAction::Unite },
            owner: row["pick"]["owner"].as_u64().unwrap() as usize,
            touched: row["pick"]["touched"].as_array().unwrap().iter().map(|id| id.as_u64().unwrap() as usize).collect(),
        });
        assert_eq!(pick(&faces, &members, &points(&row["trail"]), row["spacing"].as_f64().unwrap(), row["alternate"].as_bool().unwrap()), expected, "{row}");
    }
    let view = &fixture["view"];
    let [a, b, c, d, e, f] = crate::inverse(std::array::from_fn(|at| view["matrix"][at].as_f64().unwrap())).unwrap();
    let document = |[x, y]: [f64; 2]| [a * x + c * y + e, b * x + d * y + f];
    assert_eq!(face_at(&faces, document(point(&view["press"]))), view["face"].as_u64().map(|face| face as usize));
    let trail: Vec<[f64; 2]> = points(&view["screen"]).into_iter().map(document).collect();
    let picked = pick(&faces, &members, &trail, view["spacing"].as_f64().unwrap() * a.hypot(b), false).unwrap();
    assert_eq!((picked.faces, picked.action, picked.owner, picked.touched), (vec![0, 2, 1], FaceAction::Unite, 0, vec![0, 1, 2]));
}

