//! 🧪️ Exercises the physical generator boundary using only disposable directories.

use super::{ensure_private_root, fixture_directory, platform::foreign_refused, retire_generation, Directory};
use serde_json::{json, Value};
use std::io::Write;
use std::{fs, path::PathBuf, time::{SystemTime, UNIX_EPOCH}};

struct Root(PathBuf);

impl Drop for Root {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
}

#[test]
fn private_root_creation_and_retirement_preserve_unverified_generations() {
    let contract: Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/root-retirement.json")).unwrap();
    let parent = std::env::var_os("SEMIO_TEST_SERVE_JOURNAL_ROOT").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let path = parent.canonicalize().unwrap().join(format!("serve-retirement-{}-{nonce}", std::process::id()));
    fixture_directory(&path).unwrap();
    let root = Root(path);
    let shared = root.0.join("shared");
    fs::create_dir(&shared).unwrap();
    #[cfg(unix)] {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&shared, fs::Permissions::from_mode(0o755)).unwrap();
    }
    let shared_refused = ensure_private_root(&shared).is_err();
    let directory = root.0.join("cache").join("local").join("serve");
    ensure_private_root(&directory).unwrap();
    let reopened = ensure_private_root(&directory).is_ok();
    let parent = Directory::open(&directory).unwrap();
    let source = directory.join("scratch");
    let generation = parent.create("scratch").unwrap();
    generation.file("events.jsonl").unwrap().write_all(b"terminal proof").unwrap();
    drop(generation);
    let verifies = |held: &Directory| {
        if held.read_bounded("events.jsonl", 32)? == b"terminal proof" { Ok(()) }
        else { Err(std::io::ErrorKind::InvalidData.into()) }
    };
    let refused = retire_generation(&source, ".retired-aa", |_| Err(std::io::ErrorKind::PermissionDenied.into())).is_err();
    let unverified_preserved = refused && source.is_dir() && !directory.join(".retired-aa").exists();
    drop(parent.create(".retired-aa").unwrap());
    let occupied = retire_generation(&source, ".retired-aa", verifies).is_err()
        && source.is_dir() && !directory.join(".retired-aa/events.jsonl").exists();
    retire_generation(&source, ".retired-bb", verifies).unwrap();
    let actual = json!({
        "missingParentsCreated": directory.is_dir(),
        "privateRootReopened": reopened,
        "sharedRootRefused": shared_refused,
        "unverifiedPreserved": unverified_preserved,
        "occupiedDestinationPreserved": occupied,
        "terminalPayloadRetired": fs::read(directory.join(".retired-bb/events.jsonl")).unwrap() == b"terminal proof",
        "publicNameAvailable": !source.exists() && parent.create("scratch").is_ok(),
    });
    assert_eq!(actual, contract);
}

#[test]
fn generation_admission_preserves_its_physical_authority() {
    let contract: Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/start-custody.json")).unwrap();
    let parent = std::env::var_os("SEMIO_TEST_SERVE_JOURNAL_ROOT").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let path = parent.canonicalize().unwrap().join(format!("serve-owner-{}-{nonce}", std::process::id()));
    fixture_directory(&path).unwrap();
    let root = Root(path);
    let parent = Directory::open(&root.0).unwrap();
    let path = root.0.join("owned");
    let owned = parent.create("owned").unwrap();
    let outside = root.0.join("outside");
    let _outside = parent.create("outside").unwrap();
    let shared = root.0.join("shared");
    fs::create_dir(&shared).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&shared, fs::Permissions::from_mode(0o770)).unwrap();
    }
    let shared_refused = Directory::open(&shared).is_err();
    let foreign = foreign_refused(&path);
    let mut staged = owned.file(".stage").unwrap();
    staged.write_all(b"own generation").unwrap();
    staged.sync_all().unwrap();
    drop(staged);
    let retired = root.0.join("retired");
    #[cfg(unix)]
    let (reparse, substituted) = {
        use std::os::unix::fs::symlink;
        let alias = root.0.join("alias");
        let _nested = _outside.create("nested").unwrap();
        symlink(&outside, &alias).unwrap();
        let reparse = Directory::open(&alias).is_err() && Directory::open(&alias.join("nested")).is_err();
        fs::rename(&path, &retired).unwrap();
        symlink(&outside, &path).unwrap();
        let refused = owned.publish(".stage", "custody.json", false).is_err();
        assert_eq!(fs::read(retired.join(".stage")).unwrap(), b"own generation");
        (reparse, refused)
    };
    #[cfg(windows)]
    let (reparse, substituted) = {
        let renamed = fs::rename(&path, &retired);
        assert!(path.is_dir());
        owned.publish(".stage", "custody.json", false).unwrap();
        (super::platform::reparse_refused(), renamed.is_err())
    };
    let result = json!({"privateAdmitted":true,"foreignRefused":foreign,"sharedRefused":shared_refused,
        "reparseRefused":reparse,"substitutedRefused":substituted,"outsideUntouched":!outside.join("custody.json").exists() && !outside.join(".stage").exists()});
    assert_eq!(result, contract["directory"]);
    if let Some(proof) = std::env::var_os("SEMIO_TEST_SERVE_DIRECTORY_PROOF") {
        fs::write(proof, serde_json::to_vec(&result).unwrap()).unwrap();
    }
}
