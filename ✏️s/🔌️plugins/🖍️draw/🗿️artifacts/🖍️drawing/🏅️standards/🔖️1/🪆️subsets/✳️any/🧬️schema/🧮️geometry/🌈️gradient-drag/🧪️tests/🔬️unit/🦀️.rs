//! 🧪️ Drawn gradients against the shared cases; the expected coordinates are closed form.
use super::*;
use serde_json::Value;

fn assert_close(actual: &Value, expected: &Value, name: &Value) {
    match expected {
        Value::Number(number) => assert!((actual.as_f64().unwrap() - number.as_f64().unwrap()).abs() < 1e-9, "{name}: {actual} {expected}"),
        Value::Array(items) => {
            assert_eq!(actual.as_array().map(Vec::len), Some(items.len()), "{name}");
            items.iter().enumerate().for_each(|(at, item)| assert_close(&actual[at], item, name));
        }
        Value::Object(members) => members.iter().for_each(|(key, member)| assert_close(&actual[key], member, name)),
        other => assert_eq!(actual, other, "{name}"),
    }
}

#[test]
fn drawn_gradients_match_the_shared_cases() {
    let cases: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    for row in cases.as_array().unwrap() {
        let source: Option<FillStyle> = serde_json::from_value(row["fill"].clone()).unwrap();
        let kind = if row["gradient"] == "linear" { GradientKind::Linear } else { GradientKind::Radial };
        let view: Option<[f64; 6]> = serde_json::from_value(row["view"].clone()).unwrap();
        let point = |key: &str| {
            let [x, y]: [f64; 2] = serde_json::from_value(row[key].clone()).unwrap();
            view.map_or([x, y], |view| {
                let [a, b, c, d, e, f] = crate::inverse(view).unwrap();
                [a * x + c * y + e, b * x + d * y + f]
            })
        };
        let after = drawn_gradient(
            source.as_ref(),
            kind,
            serde_json::from_value(row["matrix"].clone()).unwrap(),
            point("start"),
            point("end"),
            row["constrained"].as_bool().unwrap(),
        );
        assert_close(&serde_json::to_value(&after).unwrap(), &row["after"], &row["name"]);
    }
}

#[test]
fn refuses_what_is_not_a_number() {
    let identity = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
    assert!(drawn_gradient(None, GradientKind::Linear, identity, [f64::NAN, 0.0], [1.0, 1.0], false).is_none());
    assert!(drawn_gradient(None, GradientKind::Linear, [f64::NAN, 0.0, 0.0, 1.0, 0.0, 0.0], [0.0, 0.0], [1.0, 1.0], false).is_none());
}
