//! 🔬️ The `file` argument over the language-agnostic fixture: one text format (SVG) and one binary format (PNG).

use super::*;

#[test]
fn a_file_becomes_the_payload_the_shell_would_hand_over_or_is_refused_by_name() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/file-argument.json")).expect("fixture");
    for case in fixture["pickers"].as_array().expect("pickers") {
        let schema = &fixture["ports"][case["port"].as_str().expect("port")];
        assert_eq!(serde_json::json!(import_capability(schema, case["capability"].as_str().expect("capability"))), case["imports"], "{}", case["id"]);
    }
    for case in fixture["cases"].as_array().expect("cases") {
        let schema = &fixture["ports"][case["port"].as_str().expect("port")];
        match resolve(schema, case["input"].clone()) {
            Ok(value) => assert_eq!(value, case["resolved"], "{}", case["id"]),
            Err(error) => assert_eq!(serde_json::to_value(&error.code).expect("code"), case["refused"], "{}", case["id"]),
        }
    }
}
