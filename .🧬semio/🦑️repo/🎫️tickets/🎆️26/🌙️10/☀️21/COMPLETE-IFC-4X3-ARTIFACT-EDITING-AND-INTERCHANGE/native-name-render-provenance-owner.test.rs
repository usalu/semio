#[test]
fn ui_revision_cannot_recover_the_admitted_full_artifact_revision() {
    let fixture: serde_json::Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../🧪️tests/🧫️fixtures/🪪️render-revision/🔣️.json")).unwrap();
    let left = context(&fixture["base"], &serde_json::json!({}), 0);
    let mut right = left;
    right.canonical_base_revision[31] ^= 1;
    assert_ne!(left.canonical_base_revision, right.canonical_base_revision);
    assert_eq!(render_operation_publication_revision(left), render_operation_publication_revision(right));
    assert!(!left.matches_revision(right.app_instance_id, right.base_revision, right.generation, &right.canonical_base_revision));
}
