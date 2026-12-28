//! 🧪️ The language-neutral caption vectors, reproduced by the Python fixture writer.
use super::{caption, restore, CAPTION_MEMBER};
use serde_json::Value;

#[test]
fn a_label_is_taken_from_the_naming_attributes_and_the_rest_stays() {
    for case in serde_json::from_str::<Vec<Value>>(include_str!("🔣️.json")).expect("vectors") {
        let mut properties = case["properties"].as_object().expect("properties").clone();
        caption(&mut properties, case["language"].as_str().expect("language"));
        assert_eq!(properties.get("label"), case.get("label"), "{case}");
        for (key, value) in case["properties"].as_object().expect("properties").iter().filter(|(key, _)| *key != "label") {
            assert_eq!(properties.get(key), Some(value), "{case}");
        }
        let original = case["properties"].as_object().expect("properties");
        assert_eq!(properties.contains_key(CAPTION_MEMBER), properties.get("label") != original.get("label"), "{case}");
        if let Some(renamed) = case.get("rename") {
            properties.insert("label".into(), renamed.clone());
            if properties.contains_key("name") {
                properties.insert("name".into(), renamed.clone());
            }
        }
        restore(&mut properties);
        assert_eq!(&properties, case.get("exported").and_then(Value::as_object).unwrap_or(original), "{case}");
    }
}
