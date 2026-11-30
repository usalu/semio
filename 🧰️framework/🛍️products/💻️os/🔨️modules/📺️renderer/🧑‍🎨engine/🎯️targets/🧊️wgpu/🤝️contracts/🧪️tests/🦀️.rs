//! 🤝️ Unit tests of contracts; the work package moves the tests of its sources here.

/// ⏳️ The progress-group key rows the React interpreter and the wgpu reconcile share (`🖱️ui/🧪️tests/🧫️fixtures/⏳️operation-reveal-grace/🔣️.json`) are named by the engine's own predicate.
#[test]
fn only_an_operation_progress_group_key_is_held_back_by_the_reveal_grace() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/⏳️operation-reveal-grace/🔣️.json")).expect("operation reveal grace fixture");
    for row in law["keys"].as_array().expect("key rows") {
        let key = row["key"].as_str().expect("key");
        assert_eq!(crate::is_operation_progress_group_key(key), row["graced"].as_bool().expect("graced"), "{}: {key}", row["id"]);
    }
}
