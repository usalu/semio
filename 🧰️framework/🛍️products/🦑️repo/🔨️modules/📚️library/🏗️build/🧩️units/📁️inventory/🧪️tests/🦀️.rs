use super::*;
use std::cell::Cell;
use std::path::PathBuf;

#[test]
fn the_physical_inventory_matches_the_shared_language_sources_and_cancels() {
    let fixture = parse(include_str!("🔣️.json"));
    let base = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map_or_else(std::env::temp_dir, PathBuf::from);
    let box_ = base.join(format!("units-inventory-{}", std::process::id()));
    let root = box_.join("root");
    let other = box_.join("other");
    fs::create_dir_all(&root).unwrap();
    fs::create_dir_all(&other).unwrap();
    fs::write(other.join("must-not-read.py"), "").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(&other, root.join("redirect")).unwrap();
    let root = root.canonicalize().unwrap();
    for path in strings(&fixture["files"]) {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "").unwrap();
    }
    fs::write(root.join(".gitignore"), strings(&fixture["ignore"]).collect::<Vec<_>>().join("
")).unwrap();
    let checks = Cell::new(0);
    for (language, files) in fixture["expected"].as_object().unwrap() {
        assert_eq!(inspect(&root, &SELECTORS[language], &|| false, 1 << 20).unwrap(), strings(files).collect::<Vec<_>>(), "{language}");
    }
    let stopped = inspect(&root, &SELECTORS["python"], &|| { checks.set(checks.get() + 1); checks.get() == 5 }, 1 << 20);
    assert_eq!(stopped.unwrap_err().kind(), io::ErrorKind::Interrupted);
    let bounded = inspect(&root, &SELECTORS["python"], &|| false, 1);
    assert_eq!(bounded.unwrap_err().kind(), io::ErrorKind::Unsupported);
    fs::write(root.join("mix.py"), "").unwrap();
    fs::write(root.join("MIX.PY"), "").unwrap();
    if fs::read_dir(&root).unwrap().filter_map(Result::ok).filter(|entry| entry.file_name().to_string_lossy().eq_ignore_ascii_case("mix.py")).count() == 2 {
        assert_eq!(inspect(&root, &SELECTORS["python"], &|| false, 1 << 20).unwrap_err().kind(), io::ErrorKind::Unsupported);
        fs::write(root.join(".gitignore"), strings(&fixture["ignore"]).chain(["MIX.PY"]).collect::<Vec<_>>().join("\n")).unwrap();
        assert!(inspect(&root, &SELECTORS["python"], &|| false, 1 << 20).unwrap().contains(&"mix.py".into()));
    }
    fs::remove_dir_all(box_).unwrap();
}
