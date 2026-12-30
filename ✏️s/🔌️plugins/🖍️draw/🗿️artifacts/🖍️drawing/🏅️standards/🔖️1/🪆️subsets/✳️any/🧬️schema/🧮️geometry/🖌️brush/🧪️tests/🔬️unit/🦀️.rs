use super::*;
use semio_framework_test_fixtures::fixture_text;

#[test]
fn neutral_strokes_have_the_fixture_radii_bounds_and_area() {
    let cases: serde_json::Value = serde_json::from_str(fixture_text!("../../../../🧪️tests/🧫️fixtures/🧮️geometry/🖌️brush/🔣️.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let number = |key: &str| case[key].as_f64().unwrap();
        let mut stroke = BrushStroke::new(BrushOptions { size: number("size"), smoothing: number("smoothing"), thinning: number("thinning") }, number("pixel"));
        for (sample, pressure) in case["samples"].as_array().unwrap().iter().zip(case["pressures"].as_array().unwrap()) {
            stroke.push([sample[0].as_f64().unwrap(), sample[1].as_f64().unwrap()], pressure.as_f64());
        }
        if let Some(end) = case["end"].as_array() {
            stroke.end([end[0].as_f64().unwrap(), end[1].as_f64().unwrap()]);
        }
        let radii = case["radii"].as_array().unwrap();
        assert_eq!(stroke.nodes().len(), radii.len(), "{name}");
        for (node, radius) in stroke.nodes().iter().zip(radii) {
            assert!((node[2] - radius.as_f64().unwrap()).abs() < 1e-9, "{name}: {node:?}");
        }
        let ring = stroke.outline();
        let bounds = ring.iter().fold([f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY], |all, point| [all[0].min(point[0]), all[1].min(point[1]), all[2].max(point[0]), all[3].max(point[1])]);
        for (actual, expected) in bounds.iter().zip(case["bounds"].as_array().unwrap()) {
            assert!((actual - expected.as_f64().unwrap()).abs() < 1e-9, "{name}: {bounds:?}");
        }
        if let Some(area) = case["area"].as_f64() {
            let twice: f64 = (0..ring.len()).map(|index| { let (a, b) = (ring[index], ring[(index + 1) % ring.len()]); a[0] * b[1] - b[0] * a[1] }).sum();
            assert!((twice.abs() / 2.0 - area).abs() < 1e-3, "{name}: {}", twice.abs() / 2.0);
        }
    }
}

#[test]
fn a_long_stroke_keeps_accepting_samples() {
    let mut stroke = BrushStroke::new(BrushOptions { size: 4.0, smoothing: 0.0, thinning: 0.0 }, 1.0);
    for index in 0..20_000 { stroke.push([f64::from(index), 0.0], None); }
    stroke.end([20_000.5, 0.0]);
    assert!(stroke.nodes().len() < BRUSH_NODE_CAPACITY * 4);
    assert_eq!(stroke.nodes().last().unwrap()[0], 20_000.5);
}
