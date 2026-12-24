use super::*;
use serde_json::Value;

#[test]
fn the_ring_follows_the_grid_faces_of_the_shared_fixture() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let positions: Vec<f32> = serde_json::from_value(fixture["positions"].clone()).unwrap();
    let dimensions: [u32; 2] = serde_json::from_value(fixture["dimensions"].clone()).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let [column, row]: [u32; 2] = serde_json::from_value(case["sample"].clone()).unwrap();
        let topology = TerrainGridTopology::new(dimensions, None);
        let lines = outline(&positions, topology, [f64::from(column), f64::from(dimensions[1] - 1 - row)], case["radius"].as_u64().unwrap() as u32);
        assert_eq!(serde_json::to_value(lines.iter().map(Vec::len).collect::<Vec<_>>()).unwrap(), case["lineLengths"], "{}", case["name"]);
        for probe in case["probes"].as_array().unwrap() {
            let point = lines[probe["line"].as_u64().unwrap() as usize][probe["point"].as_u64().unwrap() as usize];
            let expected: [f32; 3] = serde_json::from_value(probe["position"].clone()).unwrap();
            assert!((0..3).all(|axis| (point[axis] - expected[axis]).abs() < 1e-4), "{}: {point:?} against {expected:?}", case["name"]);
        }
    }
}
