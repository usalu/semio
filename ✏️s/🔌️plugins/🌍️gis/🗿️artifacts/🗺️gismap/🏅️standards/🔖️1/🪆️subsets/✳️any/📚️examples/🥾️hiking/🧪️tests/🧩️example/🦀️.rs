use semio_framework_test_fixtures::fixture_text;

/// 🥾️ The hiking example's identity, labels and features match the neutral fixtures, and its DSL round-trips.
#[semio_framework_async_macros::async_test]
async fn hiking_asset_parses_and_round_trips_like_the_neutral_fixtures() {
    use store::snapshot::ArtifactDsl;
    let catalogue: serde_json::Value = serde_json::from_str(fixture_text!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🥾️hiking/🧪️tests/🧫️fixtures/📇️catalogue/🔣️.json")).unwrap();
    let document: serde_json::Value = serde_json::from_str(fixture_text!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🥾️hiking/🧪️tests/🧫️fixtures/🪪️document/🔣️.json")).unwrap();
    assert_eq!((crate::examples::hiking::ID, crate::examples::hiking::ICON), (catalogue["id"].as_str().unwrap(), catalogue["icon"].as_str().unwrap()));
    for (locale, code) in [(semio_ui_locale::Locale::En, "en"), (semio_ui_locale::Locale::De, "de")] {
        assert_eq!(crate::examples::hiking::label().resolve(semio_ui_locale::Terminology::Native, locale), catalogue["label"][code].as_str().unwrap());
    }
    let snapshot = crate::GisMapSnapshot::parse_dsl(crate::examples::hiking::PRIMARY_TEXT).expect("typed hiking example parses");
    let descriptor: serde_json::Value = serde_json::from_str(&crate::standards::v1::subsets::any::io::text::snapshot::gis_map_descriptor_json(&snapshot)).unwrap();
    for field in ["positions", "routes", "regions"] {
        let expected: Vec<serde_json::Value> = document["features"][field].as_array().unwrap().iter().map(|feature| feature["data"].clone()).collect();
        assert_eq!(descriptor[field], serde_json::Value::Array(expected), "{field}");
    }
    assert_eq!(crate::GisMapSnapshot::parse_dsl(&snapshot.print_dsl()).expect("printed hiking example parses"), snapshot);
}
