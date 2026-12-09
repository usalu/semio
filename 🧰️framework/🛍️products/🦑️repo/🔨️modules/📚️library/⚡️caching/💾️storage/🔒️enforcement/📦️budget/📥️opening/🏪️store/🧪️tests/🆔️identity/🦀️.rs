use super::StoreIdentity;
use std::{fs, path::Path};

#[cfg(unix)]
fn link(source: &Path, target: &Path, _: bool) { std::os::unix::fs::symlink(source, target).unwrap(); }
#[cfg(windows)]
fn link(source: &Path, target: &Path, directory: bool) {
    if directory { std::os::windows::fs::symlink_dir(source, target).unwrap(); }
    else { std::os::windows::fs::symlink_file(source, target).unwrap(); }
}

#[test]
fn original_store_follows_the_physical_identity_corpus() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let scratch = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let base = scratch.join(format!("cache-identity-{}", std::process::id()));
    fs::create_dir(&base).unwrap();
    for row in corpus["rows"].as_array().unwrap() {
        let home = base.join(row["change"].as_str().unwrap());
        let root = home.join("m");
        let backing = home.join("fixed.img");
        let old = home.join("old");
        fs::create_dir_all(&root).unwrap();
        fs::write(&backing, [1; 128]).unwrap();
        let original = StoreIdentity::observe(&root, &backing, &|| false).unwrap();
        match row["change"].as_str().unwrap() {
            "none" => (),
            "write-below-root" => fs::write(root.join("payload"), [2; 128]).unwrap(),
            "rewrite-backing" => fs::write(&backing, [2; 128]).unwrap(),
            "grow-backing" => fs::write(&backing, [2; 129]).unwrap(),
            "remove-backing" => fs::remove_file(&backing).unwrap(),
            "replace-backing" => { fs::rename(&backing, &old).unwrap(); fs::write(&backing, [1; 128]).unwrap(); }
            "replace-root" => { fs::rename(&root, &old).unwrap(); fs::create_dir(&root).unwrap(); }
            "root-symlink" => { fs::rename(&root, &old).unwrap(); link(&old, &root, true); }
            "backing-symlink" => { fs::rename(&backing, &old).unwrap(); link(&old, &backing, false); }
            other => panic!("unknown identity change {other}"),
        }
        let accepted = original.recheck(&root, &backing, &|| false).is_ok();
        assert_eq!(accepted, row["accepted"].as_bool().unwrap(), "{row}");
        assert!(original.recheck(&root, &backing, &|| true).is_err());
    }
    fs::remove_dir_all(base).unwrap();
}
