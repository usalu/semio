#[test]
fn exported_catalogue_is_the_authored_multilingual_json() {
    let authored = include_str!("../../../🔣️catalog.json");
    let catalogue: serde_json::Value = serde_json::from_str(authored).unwrap();
    assert_eq!(serde_json::from_str::<serde_json::Value>(semio_framework_repo_build_catalogue::JSON).unwrap(), catalogue);
    assert_eq!(catalogue["version"], 1);
    assert_eq!(catalogue["languages"], serde_json::json!(["en", "de"]));
}
