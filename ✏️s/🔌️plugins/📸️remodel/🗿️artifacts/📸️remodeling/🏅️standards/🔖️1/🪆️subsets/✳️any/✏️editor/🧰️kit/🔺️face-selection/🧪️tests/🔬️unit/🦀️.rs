//! 🧪️ Laws of the face selection over the language-neutral fixture.

use super::*;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("fixture")
}

fn numbers(value: &serde_json::Value) -> Vec<u32> {
    value.as_array().expect("list").iter().map(|number| number.as_u64().expect("number") as u32).collect()
}

fn mesh(fixture: &serde_json::Value) -> (Vec<f32>, Vec<u32>) {
    let positions = fixture["positions"].as_array().expect("positions").iter().flat_map(|row| row.as_array().expect("triple").iter()).map(|value| value.as_f64().expect("number") as f32).collect();
    let indices = fixture["triangles"].as_array().expect("triangles").iter().flat_map(numbers).collect();
    (positions, indices)
}

#[test]
fn growing_adds_one_ring_and_connected_completes_the_part() {
    let fixture = fixture();
    let (positions, indices) = mesh(&fixture);
    for case in fixture["cases"].as_array().expect("cases") {
        let selected = numbers(&case["selected"]);
        assert_eq!(grown(&positions, &indices, &selected), numbers(&case["grown"]), "{case}");
        assert_eq!(connected(&positions, &indices, &selected), numbers(&case["connected"]), "{case}");
    }
}

#[test]
fn face_bitsets_round_trip_within_their_bound_and_foreign_text_is_refused() {
    let fixture = fixture();
    for case in fixture["encodings"].as_array().expect("encodings") {
        let faces = numbers(&case["faces"]);
        assert_eq!(encode_faces(&faces).as_deref(), case["text"].as_str());
        assert_eq!(decode_faces(case["text"].as_str().expect("text")), Some(faces));
    }
    for text in fixture["refused"].as_array().expect("refused") {
        assert_eq!(decode_faces(text.as_str().expect("text")), None, "{text}");
    }
    let many: Vec<u32> = (0..100_000).map(|face| face + face / 7).collect();
    let text = encode_faces(&many).expect("within the bound");
    assert!(text.len() <= FACES_MAX / 4);
    assert_eq!(decode_faces(&text), Some(many));
    assert_eq!(encode_faces(&[FACES_MAX as u32]), None);
    assert_eq!(decode_faces(&"1".repeat(FACES_MAX / 4 + 1)), None);
}

#[test]
fn held_keys_merge_the_covered_faces() {
    for case in fixture()["merges"].as_array().expect("merges") {
        let merge = FaceMerge::of(case["shift"].as_bool().expect("shift"), case["ctrl"].as_bool().expect("ctrl"));
        assert_eq!(merge.apply(&numbers(&case["selected"]), &numbers(&case["hits"])), numbers(&case["result"]), "{case}");
    }
}

fn point(value: &serde_json::Value) -> [f64; 3] {
    std::array::from_fn(|axis| value[axis].as_f64().expect("number"))
}

/// 🧱️ A back wall of `side` by `side` cells and a nearer wall over its first `front` columns.
fn walls(side: u32, front: u32, back: f64) -> (Vec<[f64; 3]>, Vec<u32>) {
    let (mut positions, mut indices) = (Vec::new(), Vec::new());
    for (columns, depth) in [(side, back), (front, 0.0)] {
        let base = positions.len() as u32;
        positions.extend((0..=side).flat_map(|row| (0..=columns).map(move |column| [f64::from(column), f64::from(row), depth])));
        for row in 0..side {
            for column in 0..columns {
                let at = base + row * (columns + 1) + column;
                indices.extend([at, at + 1, at + columns + 1, at + 1, at + columns + 2, at + columns + 1]);
            }
        }
    }
    (positions, indices)
}

#[test]
fn gestures_over_a_hundred_thousand_faces_match_the_oracle_counts() {
    let fixture = fixture();
    let scene = &fixture["scene"];
    let number = |key: &str| scene[key].as_f64().expect("number");
    let (positions, indices) = walls(number("side") as u32, number("frontColumns") as u32, number("backDepth"));
    let camera = FaceCamera { eye: point(&scene["eye"]), target: point(&scene["target"]), up: point(&scene["up"]), orthographic: false };
    for gesture in scene["gestures"].as_array().expect("gestures") {
        let points: Vec<[f64; 3]> = gesture["points"].as_array().expect("points").iter().map(point).collect();
        let stroke = FaceStroke { points: &points, lasso: gesture["lasso"].as_bool().expect("lasso"), units_per_pixel: 0.25 };
        let hits = covered(&camera, &positions, &indices, &stroke, gesture["through"].as_bool().expect("through"));
        assert_eq!(hits.len() as u64, gesture["faces"].as_u64().expect("count"), "{gesture}");
        assert_eq!(hits.iter().map(|&face| u64::from(face)).sum::<u64>(), gesture["sum"].as_u64().expect("sum"), "{gesture}");
    }
    let click = [[64.3, 64.1, 0.0]];
    let front = covered(&camera, &positions, &indices, &FaceStroke { points: &click, lasso: false, units_per_pixel: 0.25 }, false);
    assert_eq!(front, [2 * 256 * 256 + 2 * (64 * 128 + 64)]);
}

#[test]
fn a_click_patch_stays_connected_near_and_facing_alike() {
    let fixture = fixture();
    let check = |mesh: &serde_json::Value, expected: &serde_json::Value| {
        let positions: Vec<[f64; 3]> = mesh["positions"].as_array().expect("positions").iter().map(point).collect();
        let indices: Vec<u32> = mesh["triangles"].as_array().expect("triangles").iter().flat_map(numbers).collect();
        let face = expected["face"].as_u64().expect("face") as u32;
        assert_eq!(patch(&positions, &indices, face, expected["radius"].as_f64().expect("radius")), numbers(&expected["faces"]), "{expected}");
    };
    for case in fixture["patches"].as_array().expect("patches") {
        check(&fixture, case);
    }
    check(&fixture["fold"], &fixture["fold"]);
}
