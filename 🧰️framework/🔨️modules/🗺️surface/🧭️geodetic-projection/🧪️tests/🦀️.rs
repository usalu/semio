//! 🧪️ The shared coordinate vectors, computed by the Python standard library (Snyder series, spherical Mercator) and swisstopo's
//! published example.

use super::*;

#[test]
fn projections_match_the_independent_vectors_and_invert() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let system = CoordinateSystem::from_epsg(case["epsg"].as_u64().unwrap() as u32).unwrap();
        let geographic: [f64; 2] = serde_json::from_value(case["geographic"].clone()).unwrap();
        let projected: [f64; 2] = serde_json::from_value(case["projected"].clone()).unwrap();
        let tolerance = case["tolerance"].as_f64().unwrap();
        let actual = system.from_geographic(geographic);
        assert!((actual[0] - projected[0]).abs() <= tolerance && (actual[1] - projected[1]).abs() <= tolerance, "{case}: {actual:?}");
        let back = system.from_geographic(system.to_geographic(projected));
        let inverse = fixture["inverseToleranceMetres"].as_f64().unwrap();
        assert!((back[0] - projected[0]).abs() <= inverse && (back[1] - projected[1]).abs() <= inverse, "{case}: {back:?}");
    }
    assert_eq!(CoordinateSystem::from_epsg(4149), None);
}
