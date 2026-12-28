//! 🧪️ Measure labels against the shared cases.
use super::*;
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap()
}

#[test]
fn sentences_for_screen_readers() {
    for row in fixture()["sentences"].as_array().unwrap() {
        let read = |key: &str| serde_json::from_value::<[f64; 4]>(row[key].clone()).unwrap();
        let lines = measure_lines(read("selection"), read("target"), [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], 1.0, "px");
        let text = |key: &str| row["words"][key].as_str().unwrap();
        let sides = std::array::from_fn(|at| row["words"]["sides"][at].as_str().unwrap());
        assert_eq!(measure_sentence(&lines, row["name"].as_str().unwrap(), &MeasureWords { distance: text("distance"), none: text("none"), sides }), row["text"].as_str().unwrap());
    }
}

#[test]
fn refuses_a_unit_factor_that_is_not_finite() {
    for factor in [f64::NAN, f64::INFINITY] {
        assert!(measure_lines([0.0, 0.0, 10.0, 10.0], [30.0, 0.0, 40.0, 10.0], [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], factor, "px").is_empty());
    }
}

#[test]
fn measure_lines_match_the_shared_cases() {
    for row in fixture()["cases"].as_array().unwrap() {
        let read = |key: &str| serde_json::from_value::<[f64; 4]>(row[key].clone()).unwrap();
        let lines = measure_lines(read("selection"), read("target"), serde_json::from_value(row["view"].clone()).unwrap(), row["unitFactor"].as_f64().unwrap(), row["unit"].as_str().unwrap());
        let expected = row["lines"].as_array().unwrap();
        assert_eq!(lines.len(), expected.len(), "{}", row["name"]);
        for (line, expected) in lines.iter().zip(expected) {
            assert_eq!((line.label.as_str(), line.side), (expected["label"].as_str().unwrap(), expected["side"].as_str().unwrap()), "{}", row["name"]);
            let numbers = |key: &str| serde_json::from_value::<Vec<f64>>(expected[key].clone()).unwrap();
            let wanted = [numbers("from"), numbers("to"), numbers("transform")].concat();
            assert!(line.from.iter().chain(&line.to).chain(&line.transform).zip(&wanted).all(|(a, b)| (a - b).abs() < 1e-9), "{}: {line:?}", row["name"]);
        }
    }
}
