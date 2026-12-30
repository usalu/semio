use super::*;
#[test]
fn shared_staged_frame_matches_neutral_mixed_bays() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let host: Vec<[f64; 3]> = serde_json::from_value(fixture["host"].clone()).unwrap();
    let mut scan = OpeningFrameScan::new();
    let mut complete = false;
    for _ in 0..100 { if let Some(valid) = scan.advance_with(&HostRing(&host), semio_s_plugin_energy_engine_geometry::surface_triangle_area_m2).unwrap() { assert!(valid); complete = true; break; } }
    assert!(complete);
    let frame = scan.frame().unwrap();
    for (bay, key) in ["windows", "doors"].into_iter().enumerate() {
        let row = &fixture[key][0];
        let expected: Vec<[f64; 3]> = serde_json::from_value(fixture["expected"][bay]["polygon"].clone()).unwrap();
        let actual: Vec<[f64; 3]> = (0..4).map(|vertex| frame.derived(bay, 2, row["area"].as_f64().unwrap(), row["height"].as_f64().unwrap(), row["sill"].as_f64().unwrap(), vertex)).collect();
        for (a, b) in actual.iter().zip(expected.iter()) { for axis in 0..3 { assert!((a[axis] - b[axis]).abs() < 1e-9); } }
    }
}
