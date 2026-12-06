//! 🧪️ Exercises captured tool pin documents.
use super::*;
#[test]
fn one_inventory_observes_one_revision_per_pin_document() {
    let case: Value = serde_json::from_str(include_str!("snapshot.json")).unwrap();
    let base = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let root = base.join(format!("pin-snapshot-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let file = root.join(text(&case["file"]));
    let rule = json!({"file":case["file"], "format":"json", "pointer":"/version"});
    fs::write(&file, case["initial"].to_string()).unwrap();
    let mut captured = Sources::new(&root);
    assert_eq!(source(&rule, &mut captured).as_deref(), case["initial"]["version"].as_str());
    fs::write(&file, case["updated"].to_string()).unwrap();
    let minimum = json!({"pointer":"/minimum", "format":"json", "file":case["file"]});
    assert_eq!(source(&minimum, &mut captured).as_deref(), case["initial"]["minimum"].as_str());
    assert_eq!(source(&minimum, &mut Sources::new(&root)).as_deref(), case["updated"]["minimum"].as_str());
    for name in ["../outside", "/absolute", "C:/outside", "dir\\outside", "./nested"] {
        assert!(captured.read_pin(name).is_none(), "{name}");
    }
    assert!(Sources { maximum: 1, ..Sources::new(&root) }.read_pin(text(&case["file"])).is_none());
    drop(captured);
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn inventory_reads_toml_strings_from_the_declared_table() {
    let cases: Value = serde_json::from_str(include_str!("toml-string-fields.json")).unwrap();
    let base = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let root = base.join(format!("pin-toml-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    for case in array(&cases) {
        fs::write(root.join("pin.toml"), text(&case["source"])).unwrap();
        let rule = json!({"file":"pin.toml","format":"toml","table":case["table"],"key":case["key"]});
        assert_eq!(bounded_version(&root, &rule).as_deref(), case["value"].as_str(), "{}", case["name"]);
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_pin_inventory_reads_distinct_files_from_one_physical_checkout() {
    let case: Value = serde_json::from_str(include_str!("checkout.json")).unwrap();
    let base = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let dir = base.join(format!("pin-root-{}", std::process::id()));
    let live = dir.join("current");
    let staged = dir.join("staged");
    for (directory, values) in [(&live, &case["original"]), (&staged, &case["replacement"])] {
        fs::create_dir_all(directory).unwrap();
        for (index, field) in ["first", "second"].iter().enumerate() {
            fs::write(directory.join(text(&case[*field])), text(&values[index])).unwrap();
        }
    }
    #[cfg(unix)]
    {
        fs::write(dir.join("foreign.version"), "foreign").unwrap();
        for (name, target) in case["aliases"].as_object().unwrap() {
            std::os::unix::fs::symlink(text(target), live.join(name)).unwrap();
        }
        let snapshot = Sources::new(&live);
        assert_eq!(snapshot.read_pin("inside").as_deref(), case["original"][1].as_str());
        assert!(snapshot.read_pin("outside").is_none());
    }
    let first = json!({"file":case["first"], "format":"text"});
    let second = json!({"file":case["second"], "format":"text"});
    let mut captured = Sources::new(&live);
    assert_eq!(source(&first, &mut captured).as_deref(), case["original"][0].as_str());
    fs::rename(&live, dir.join("previous")).unwrap();
    fs::rename(staged, &live).unwrap();
    assert_eq!(source(&second, &mut captured).as_deref(), case["original"][1].as_str());
    assert_eq!(source(&second, &mut Sources::new(&live)).as_deref(), case["replacement"][1].as_str());
    drop(captured);
    fs::remove_dir_all(dir).unwrap();
}
