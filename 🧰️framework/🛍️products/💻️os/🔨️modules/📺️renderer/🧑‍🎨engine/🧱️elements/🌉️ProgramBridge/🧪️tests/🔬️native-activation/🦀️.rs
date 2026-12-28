use super::native_artifact_kinds;

#[test]
fn descriptor_activation_projection_matches_portable_cases() {
    let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for case in cases {
        let events: Vec<semio_framework::kernel::ActivationEvent> = serde_json::from_value(case["events"].clone()).unwrap();
        let expected: Vec<String> = serde_json::from_value(case["kinds"].clone()).unwrap();
        assert_eq!(native_artifact_kinds(&events), expected, "{}", case["name"]);
    }
}
