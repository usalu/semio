use super::*;
use semio_framework_test_fixtures::fixture_text;

fn close(actual: &serde_json::Value, expected: &serde_json::Value, name: &str) {
    match (actual, expected) {
        (serde_json::Value::Array(left), serde_json::Value::Array(right)) => {
            assert_eq!(left.len(), right.len(), "{name}");
            left.iter().zip(right).for_each(|(left, right)| close(left, right, name));
        }
        (serde_json::Value::Object(left), serde_json::Value::Object(right)) => {
            assert_eq!(left.len(), right.len(), "{name}");
            right.iter().for_each(|(key, value)| close(&left[key], value, name));
        }
        (serde_json::Value::Number(left), serde_json::Value::Number(right)) => assert!((left.as_f64().unwrap() - right.as_f64().unwrap()).abs() < 1e-7, "{name}: {left} {right}"),
        (left, right) => assert_eq!(left, right, "{name}"),
    }
}

fn cases() -> serde_json::Value {
    serde_json::from_str(fixture_text!("../../../../🧪️tests/🧫️fixtures/🧮️geometry/🌟️generators/🔣️.json")).unwrap()
}

fn point(value: &serde_json::Value) -> [f64; 2] {
    serde_json::from_value(value.clone()).unwrap()
}

#[test]
fn neutral_drag_constraints() {
    for sample in cases()["drags"].as_array().unwrap() {
        let (start, end) = constrain_drag(sample["utility"].as_str().unwrap(), point(&sample["start"]), point(&sample["end"]), sample["constrained"].as_bool().unwrap(), sample["centered"].as_bool().unwrap());
        close(&serde_json::json!([start, end]), &sample["expected"], sample["name"].as_str().unwrap());
    }
}

#[test]
fn neutral_generated_outlines() {
    for sample in cases()["shapes"].as_array().unwrap() {
        let number = |key: &str| sample["options"][key].as_f64().unwrap();
        let options = GeneratorOptions { corner_radius: number("cornerRadius"), polygon_sides: number("polygonSides"), star_points: number("starPoints"), star_inner_ratio: number("starInnerRatio"), arc_sweep: number("arcSweep"), spiral_turns: number("spiralTurns") };
        let actual = generator_segments(sample["utility"].as_str().unwrap(), point(&sample["start"]), point(&sample["end"]), options);
        let actual = actual.map_or(serde_json::Value::Null, |segments| serde_json::from_str(&semio_framework_pack_json::to_json_string(&segments)).unwrap());
        close(&actual, &sample["expected"], sample["name"].as_str().unwrap());
    }
}
