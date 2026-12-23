//! 🧪️ Gumball orientations on the fixture `../🔣️.json`; its TypeScript runner holds the same rows to three.js.

use super::*;

fn quaternion(value: &serde_json::Value) -> [f64; 4] {
    std::array::from_fn(|at| value[at].as_f64().expect("component"))
}

#[test]
fn normal_and_local_orientations_follow_the_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🔣️.json")).expect("gumball fixture");
    let same = |a: [f64; 4], b: [f64; 4]| a.iter().zip(b).map(|(x, y)| x * y).sum::<f64>().abs() > 1.0 - 1e-9;
    for row in fixture["normals"].as_array().expect("normals") {
        let normal: [f64; 3] = std::array::from_fn(|at| row["normal"][at].as_f64().expect("normal"));
        assert!(same(normal_frame(normal), quaternion(&row["frame"])), "{row}: {:?}", normal_frame(normal));
    }
    for row in fixture["locals"].as_array().expect("locals") {
        assert!(same(local_frame(quaternion(&row["rotation"])), quaternion(&row["frame"])), "{row}");
    }
}

#[test]
fn every_pivot_word_names_its_point_and_the_world_origin_maps_into_object_space() {
    let points = [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [2.0, 6.0, 0.0], [0.0, 2.0, 0.0]];
    let (origin, last, world) = ([9.0, 9.0, 9.0], Some([2.0, 6.0, 0.0]), [-1.0, 0.0, 0.0]);
    let expected = [[1.0, 2.0, 0.0], [1.0, 3.0, 0.0], origin, [2.0, 6.0, 0.0], world];
    for (kind, expected) in [LowpolyPivot::Median, LowpolyPivot::Bounds, LowpolyPivot::Origin, LowpolyPivot::Last, LowpolyPivot::World].into_iter().zip(expected) {
        assert_eq!(kind.of(&points, origin, last, world), expected, "{kind:?}");
    }
    let transform = semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolyTransform { position: [1.0, 0.0, 0.0], rotation: [0.0, 0.0, 90.0], scale: [2.0, 1.0, 1.0] };
    let back = world_origin_in(&transform);
    assert!(back[0].abs() < 1e-6 && (back[1] - 1.0).abs() < 1e-6 && back[2].abs() < 1e-6, "{back:?}");
    let turned = semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolyTransform { position: [1.0, 2.0, 3.0], rotation: [30.0, 40.0, 50.0], scale: [1.0, 1.0, 1.0] };
    let origin = world_origin_in(&turned);
    assert!(origin.iter().zip([-2.308, -2.278, -1.867]).all(|(found, expected)| (found - expected).abs() < 1e-3), "{origin:?}");
}
