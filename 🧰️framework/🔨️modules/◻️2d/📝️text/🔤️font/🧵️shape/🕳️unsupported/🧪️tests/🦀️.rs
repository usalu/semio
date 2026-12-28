//! 🕳️ The unsupported features of shipped fonts are the ones their own tables state.
use super::*;

#[test]
fn unsupported_features_are_named_from_the_font_tables_and_hostile_bytes_end_quietly() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let framework = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().find_map(|folder| Some(folder.join("🧰️framework")).filter(|found| found.is_dir())).unwrap();
    for row in law["fonts"].as_array().unwrap() {
        let bytes = std::fs::read(framework.join(row["font"].as_str().unwrap())).unwrap();
        assert_eq!(serde_json::to_value(unsupported_font_features(&bytes)).unwrap(), row["features"], "{}", row["font"]);
        let _ = unsupported_font_features(&bytes[..bytes.len() / 2]);
    }
    assert!(unsupported_font_features(&[0, 1, 0, 0, 255, 255]).is_empty());
}
