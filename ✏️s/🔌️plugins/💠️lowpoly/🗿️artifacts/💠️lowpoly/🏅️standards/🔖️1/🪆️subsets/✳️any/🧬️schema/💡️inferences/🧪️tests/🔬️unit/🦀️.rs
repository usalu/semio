use super::*;
use protocol::Inference;
use semio_framework_test_fixtures::fixture_path;

//#region 🧪️InferenceLaws
#[semio_framework_async_macros::async_test]
async fn inference_determinism_law() {
    let snapshot = semio_s_artifact_lowpoly_lowpoly_model::standards::v1::subsets::any::io::text::snapshot::snapshot_from_mesh_json("{}", "o1", "Object 1");
    assert_eq!(LowpolyInference::infer(&snapshot).expect("valid materialized inference fixture"), LowpolyInference::infer(&snapshot).expect("valid materialized inference fixture"));
}

#[semio_framework_async_macros::async_test]
async fn inference_default_law() {
    assert_eq!(LowpolyInference::infer(&LowpolySnapshot::default()).expect("valid materialized inference fixture"), LowpolyInference::default());
}
//#endregion 🧪️InferenceLaws

/// 🔮️ Neutral vectors independently checked with Three XYZ Euler/quaternion mathematics.
#[semio_framework_async_macros::async_test]
async fn semantic_transform_neutral_three_oracle_law() {
    let fixture: serde_json::Value = serde_json::from_str(std::fs::read_to_string(fixture_path!("../../../../🧪️tests/🧫️fixtures/💡️inferences/🔬️unit/🔄️transform.json")).expect("../../../../🧪️tests/🧫️fixtures/💡️inferences/🔬️unit/🔄️transform.json").leak()).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let triple = |value: &serde_json::Value| -> [f32; 3] { std::array::from_fn(|i| value[i].as_f64().unwrap() as f32) };
        let transform = LowpolyTransform { position: triple(&case["transform"]["position"]), rotation: triple(&case["transform"]["rotation"]), scale: triple(&case["transform"]["scale"]) };
        let quaternion = euler_degrees_to_quaternion(transform.rotation);
        let local = triple(&case["local"]);
        let world = apply_transform(&transform, local);
        let placement = transform.mesh_placement();
        let kernel_world = placement.apply(local);
        let kernel_local = placement.invert(kernel_world);
        for axis in 0..3 {
            assert!((f64::from(kernel_world[axis]) - world[axis]).abs() < 4e-6, "{} kernel world {axis}", case["id"]);
            assert!((kernel_local[axis] - local[axis]).abs() < 4e-6, "{} kernel local {axis}", case["id"]);
        }
        for (index, value) in quaternion.iter().enumerate() {
            assert!((value - case["quaternion"][index].as_f64().unwrap()).abs() < 1e-12, "{} quaternion {index}", case["id"]);
        }
        for (index, value) in world.iter().enumerate() {
            assert!((value - case["world"][index].as_f64().unwrap()).abs() < 1e-10, "{} world {index}", case["id"]);
        }
    }
    assert_eq!(triangle_normal([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]), [0.0, 0.0, 1.0]);
    assert_eq!(triangle_normal([0.0; 3], [0.0; 3], [0.0; 3]), [0.0; 3]);
}
