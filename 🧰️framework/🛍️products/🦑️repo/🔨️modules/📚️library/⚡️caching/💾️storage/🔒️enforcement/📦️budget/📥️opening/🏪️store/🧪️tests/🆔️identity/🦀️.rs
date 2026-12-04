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

#[test]
fn namespace_identity_across_callback() {
    use crate::{request::with_namespace_identity, GraphReservationError as Error};
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../🔒️custody/🧪️tests/namespace.json")).unwrap();
    let scratch = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let home = scratch.join(format!("ns-{}", std::process::id()));
    fs::create_dir(&home).unwrap();
    for row in cases.as_array().unwrap() {
        let base = home.join(row["name"].as_str().unwrap());
        fs::create_dir(&base).unwrap();
        let data = base.join("data");
        let old = base.join("old");
        let foreign = base.join("foreign");
        fs::create_dir(&foreign).unwrap();
        match row["before"].as_str().unwrap() {
            "missing" => (),
            "symlink" => link(&foreign, &data, true),
            "file" => fs::write(&data, b"file").unwrap(),
            "directory" => fs::create_dir(&data).unwrap(),
            other => panic!("{other}"),
        }
        let cancel = std::cell::Cell::new(false);
        let outcome = with_namespace_identity(&data, &|| cancel.get(), || {
            match row["during"].as_str().unwrap() {
                "none" => (),
                "error" => return Err(Error::Invalid),
                "cancel" => cancel.set(true),
                "image-fail" => return Err(Error::Unsupported),
                "replace" => { fs::rename(&data, &old).unwrap(); fs::create_dir(&data).unwrap(); }
                "remove" => fs::remove_dir(&data).unwrap(),
                "symlink" => { fs::rename(&data, &old).unwrap(); link(&old, &data, true); }
                other => panic!("{other}"),
            }
            Ok(())
        });
        let result = match outcome {
            Ok(()) => "accepted", Err(Error::Unavailable) => "unavailable", Err(Error::Changed) => "changed",
            Err(Error::Cancelled) => "cancelled", Err(Error::Invalid) => "callback-error", Err(Error::Unsupported) => "image-error",
        };
        assert_eq!(Some(result), row["outcome"].as_str(), "{row}");
    }
    fs::remove_dir_all(home).unwrap();
}
