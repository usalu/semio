use super::*;

const FIXTURE: &str = include_str!("../../../../../../../../../🏛️ShellHost/🧪️tests/🧫️fixtures/📥️open-and-bind/🔣️.json");

#[test]
fn the_native_shell_offers_accepts_and_answers_like_the_web_shell() {
    let fixture: serde_json::Value = serde_json::from_str(FIXTURE).unwrap();
    let coordinate = fixture["dialect"].as_str().unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let expected = &case["expected"];
        let bind = NaturalBind::from_args(case["args"]["bindAction"].as_str(), case["args"]["extensions"].as_str());
        let Some(bind) = bind else {
            assert!(expected["offeredExtensions"].is_null(), "{name}");
            continue;
        };
        assert_eq!(serde_json::json!(bind.extensions), expected["offeredExtensions"], "{name}");
        let accepted = case["pickedName"].as_str().is_some_and(|picked| bind.accepts(picked));
        assert_eq!(accepted, expected["documentKept"].as_bool().unwrap(), "{name}");
        if !accepted {
            continue;
        }
        let dispatched = match bind.answer(case["documentId"].as_str().unwrap(), coordinate, case["invokingSessionAlive"].as_bool().unwrap()) {
            NaturalBindAnswer::Dispatch { action, value } => serde_json::json!({ "action": action, "args": { "value": value } }),
            NaturalBindAnswer::SessionGone => serde_json::Value::Null,
        };
        assert_eq!(dispatched, expected["dispatched"], "{name}");
    }
}
