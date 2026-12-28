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

#[test]
fn component_bounds_pivot_matches_the_document_space_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🔣️.json")).unwrap();
    let triple = |value: &serde_json::Value| std::array::from_fn(|axis| value[axis].as_f64().unwrap());
    for row in fixture["boundsPivots"].as_array().unwrap() {
        let object = LowpolyTransform { position: triple(&row["position"]).map(|value| value as f32), rotation: triple(&row["rotation"]).map(|value| value as f32), scale: triple(&row["scale"]).map(|value| value as f32) };
        let points: Vec<_> = row["points"].as_array().unwrap().iter().map(triple).collect();
        let mut reads = 0;
        let actual = LowpolyPivot::Bounds.component_pivot_in_mesh_iter(&object, points.iter().copied().inspect(|_| reads += 1), None);
        assert_eq!(reads, points.len());
        assert_eq!(actual, LowpolyPivot::Bounds.component_pivot_in_mesh(&object, &points, None));
        assert!(actual.into_iter().zip(triple(&row["local"])).all(|(value, expected)| (value - expected).abs() < 1e-8), "{actual:?}");
    }
}

#[test]
fn pivot_streams_large_selections_only_when_the_mode_needs_positions() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../🔣️.json")).unwrap();
    let data = &law["pivotStreams"];
    let triple = |value: &serde_json::Value| std::array::from_fn(|axis| value[axis].as_f64().unwrap());
    for row in data["samples"].as_array().unwrap() {
        let pivot = match row["kind"].as_str().unwrap() {
            "median" => LowpolyPivot::Median,
            "bounds" => LowpolyPivot::Bounds,
            "origin" => LowpolyPivot::Origin,
            "last" => LowpolyPivot::Last,
            "world" => LowpolyPivot::World,
            invalid => panic!("{invalid}"),
        };
        let mut reads = 0;
        let points = (0..data["points"].as_u64().unwrap()).map(|index| {
            reads += 1;
            let x = index as f64;
            [x, 3.0 * x + 1.0, -x]
        });
        assert_eq!(pivot.of_iter(points, triple(&data["origin"]), Some(triple(&data["last"])), [0.0; 3]), triple(&row["expected"]));
        assert_eq!(reads, row["reads"].as_u64().unwrap());
    }
}
