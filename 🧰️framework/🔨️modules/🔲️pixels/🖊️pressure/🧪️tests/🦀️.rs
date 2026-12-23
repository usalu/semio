//! 🧪️ The pressure fixture through the Rust kernel.
use super::*;
use serde_json::Value;

#[test]
fn every_probe_of_the_fixture_has_its_coverage() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let number = |value: &Value| value.as_f64().unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let points: Vec<[f64; 2]> = case["points"].as_array().unwrap().iter().map(|point| [number(&point[0]), number(&point[1])]).collect();
        let pen = StrokePen::new(case["pressures"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8), case["pressureSize"].as_bool().unwrap(), case["pressureOpacity"].as_bool().unwrap());
        for probe in case["probes"].as_array().unwrap() {
            let (px, py) = (number(&probe[0]) + 0.5, number(&probe[1]) + 0.5);
            let coverage = (0..points.len()).map(|index| segment_coverage(&points, pen.as_ref(), number(&case["size"]), number(&case["hardness"]), px, py, index)).max().unwrap();
            assert_eq!(u64::from(coverage), probe[2].as_u64().unwrap(), "{} at {probe}", case["name"]);
        }
    }
    for row in fixture["quantize"].as_array().unwrap() {
        assert_eq!(u64::from(quantize_pressure(number(&row[0]))), row[1].as_u64().unwrap());
    }
}
