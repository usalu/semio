use super::*;

#[test]
fn a_notice_names_its_object_in_every_language() {
    let skipped = notice("idf.object.unknown-type", "Boiler:HotWater", "Main Boiler", "skipped", "übersprungen");
    assert_eq!(object_of(&skipped), ("Boiler:HotWater", "Main Boiler"));
    assert_eq!(summary(&[skipped.clone(), skipped.clone()], false), format!("{0}; {0}", "Boiler:HotWater \"Main Boiler\": skipped"));
    assert_eq!(summary(std::slice::from_ref(&skipped), true), "Boiler:HotWater \"Main Boiler\": übersprungen");
    assert_eq!(object(&skipped), "Boiler:HotWater \"Main Boiler\" (idf.object.unknown-type)");
    assert_eq!((line(&skipped, false), line(&skipped, true)), ("Boiler:HotWater \"Main Boiler\": skipped".to_string(), "Boiler:HotWater \"Main Boiler\": übersprungen".to_string()));
    let read: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_string(&to_json(&skipped))).expect("JSON");
    assert_eq!(read, serde_json::json!({"code": "idf.object.unknown-type", "kind": "Boiler:HotWater", "name": "Main Boiler", "text": {"en": "skipped", "de": "übersprungen"}}));
}
