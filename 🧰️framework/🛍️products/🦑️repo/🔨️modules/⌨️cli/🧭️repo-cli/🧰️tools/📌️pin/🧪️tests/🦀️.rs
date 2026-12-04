//! 🧪️ Exercises captured tool pin documents.
use super::*;
#[test]
fn one_inventory_observes_one_revision_per_pin_document() {
    let case: Value = serde_json::from_str(include_str!("snapshot.json")).unwrap();
    let base = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let root = base.join(format!("pin-snapshot-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let file = root.join(text(&case["file"]));
    let rule = json!({"file":case["file"], "format":"json", "pointer":"/version"});
    fs::write(&file, case["initial"].to_string()).unwrap();
    let mut captured = Sources::default();
    assert_eq!(source(&rule, &root, &mut captured).as_deref(), case["initial"]["version"].as_str());
    fs::write(&file, case["updated"].to_string()).unwrap();
    let minimum = json!({"pointer":"/minimum", "format":"json", "file":case["file"]});
    assert_eq!(source(&minimum, &root, &mut captured).as_deref(), case["initial"]["minimum"].as_str());
    assert_eq!(source(&minimum, &root, &mut Sources::default()).as_deref(), case["updated"]["minimum"].as_str());
    for name in ["../outside", "/absolute", "C:/outside", "dir\\outside", "./nested"] {
        assert!(read_pin(&root, name, 65536).is_none(), "{name}");
    }
    assert!(read_pin(&root, text(&case["file"]), 1).is_none());
    fs::remove_dir_all(&root).unwrap();
}
