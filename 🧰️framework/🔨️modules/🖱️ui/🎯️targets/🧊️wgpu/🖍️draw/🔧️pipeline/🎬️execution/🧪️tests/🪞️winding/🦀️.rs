use super::*;

#[test]
fn winding_follows_the_oracle_for_every_fixture_model() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let values = case["matrix"].as_array().unwrap();
        let matrix = std::array::from_fn(|index| values[index].as_f64().unwrap() as f32);
        assert_eq!(world_model_mirrors(matrix), case["mirrored"].as_bool().unwrap(), "{}", case["id"]);
    }
}

#[test]
fn mirrored_routing_keeps_the_authored_triangle_front_facing() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap().iter().filter(|case| case["id"] != "singular") {
        let values = case["matrix"].as_array().unwrap();
        let matrix: [f32; 16] = std::array::from_fn(|index| values[index].as_f64().unwrap() as f32);
        let signed_area = matrix[0] * matrix[5] - matrix[1] * matrix[4];
        let front = if world_model_mirrors(matrix) { signed_area < 0.0 } else { signed_area > 0.0 };
        assert!(front, "authored front face: {}", case["id"]);
    }
}
