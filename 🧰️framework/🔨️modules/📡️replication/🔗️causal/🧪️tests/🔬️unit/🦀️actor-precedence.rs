use super::canonical_envelope_actor;

#[test]
fn envelope_actor_precedence_matches_neutral_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️actor-precedence.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let metadata = case["metadata"].as_str();
        let operation = case["operation"].as_str();
        let edit = case["edit"].as_str();
        assert_eq!(canonical_envelope_actor(metadata, || operation, edit), case["expected"].as_str().unwrap());
    }
}

#[test]
fn metadata_does_not_evaluate_operation_fallback() {
    assert_eq!(canonical_envelope_actor(Some("metadata"), || panic!("operation must remain lazy"), Some("edit")), "metadata");
}
