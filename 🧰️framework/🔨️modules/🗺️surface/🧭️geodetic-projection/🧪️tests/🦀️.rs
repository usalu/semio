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

#[test]
fn file_definitions_are_recognised_or_refused_under_their_name() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for case in fixture["definitions"].as_array().unwrap() {
        let read = CoordinateSystem::from_definition(case["prj"].as_str().unwrap());
        match case["system"].as_str() {
            Some(name) => assert_eq!(read.map(CoordinateSystem::name), Ok(name.to_string()), "{case}"),
            None => assert_eq!(read, Err(case["refused"].as_str().unwrap().to_string())),
        }
        let text = case["prj"].as_str().unwrap();
        for length in (0..text.len()).filter(|length| text.is_char_boundary(*length)) {
            let _ = CoordinateSystem::from_definition(&text[..length]);
        }
    }
    let _ = CoordinateSystem::from_definition(&"A[".repeat(100_000));
    assert_eq!(CoordinateSystem::from_name("urn:ogc:def:crs:EPSG::2056"), Ok(CoordinateSystem::Lv95));
    assert_eq!(CoordinateSystem::from_name("urn:ogc:def:crs:OGC:1.3:CRS84"), Ok(CoordinateSystem::Geographic));
    assert_eq!(CoordinateSystem::from_name("EPSG:27700"), Err("EPSG:27700".to_string()));
}
