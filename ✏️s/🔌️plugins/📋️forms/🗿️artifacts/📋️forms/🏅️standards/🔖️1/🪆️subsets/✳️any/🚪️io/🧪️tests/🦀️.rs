use semio_framework_artifact_reference::io::text::artifact_reference::DialectCoordinateText;
use semio_framework_artifact_reference::ArtifactDialect;
use semio_framework_test_fixtures::fixture_text;

/// 🛤️ `io()` registers exactly the hops of the shared registry fixture, which the TypeScript registry is held to as well.
#[test]
fn io_registers_the_shared_registry_rows() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../🚪️io/🧪️tests/🧫️fixtures/🔣️registry.json")).unwrap();
    let mut expected: Vec<String> = fixture["entries"].as_array().unwrap().iter().map(|entry| format!("{}>{} {} {}", entry["from"].as_str().unwrap(), entry["into"].as_str().unwrap(), entry["fidelity"].as_str().unwrap(), entry["sniffs"])).collect();
    let mut registered: Vec<String> = super::io().entries.iter().map(|entry| format!("{}>{} {:?} {}", ArtifactDialect::from(entry.from).to_coordinate(), ArtifactDialect::from(entry.into).to_coordinate(), entry.fidelity, entry.sniff.is_some())).collect();
    expected.sort();
    registered.sort();
    assert_eq!(registered, expected);
}
