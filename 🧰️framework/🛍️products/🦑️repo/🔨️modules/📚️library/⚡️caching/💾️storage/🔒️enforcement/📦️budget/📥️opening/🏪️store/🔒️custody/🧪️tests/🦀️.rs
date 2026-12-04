use super::*;
#[test]
fn original_image_and_mapping_resources() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("bindings.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let keys = GraphStoreLeaseKeys::from_names(case["directory"].as_str().unwrap(), case["root"].as_str().unwrap());
        assert_eq!(keys.image(), case["image"].as_str().unwrap());
        assert_eq!(keys.mapping(), case["mapping"].as_str().unwrap());
    }
}
#[test]
fn rejects_alias_spellings_that_name_another_queue() {
    let image = std::env::temp_dir().join("graph");
    assert!(GraphStoreLeaseKeys::for_image(&image).is_ok());
    let separator = std::path::MAIN_SEPARATOR;
    for suffix in [format!("{separator}."), format!("{separator}"), format!("{separator}..{separator}graph")] {
        let path = format!("{}{suffix}", image.display());
        assert!(GraphStoreLeaseKeys::for_image(Path::new(&path)).is_err(), "{path}");
    }
}
