use super::*;
use std::cell::Cell;

fn sandbox(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("semio-metadata-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(path.join("a/b")).unwrap();
    std::fs::canonicalize(path).unwrap()
}

fn ok() -> Result<(), String> { Ok(()) }

#[test]
fn a_physical_directory_inside_the_backing_is_flushed_and_the_root_itself_is() {
    let root = sandbox("ok");
    sync_directory(&root, &root.join("a/b"), &ok).unwrap();
    sync_directory(&root, &root, &ok).unwrap();
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn escaping_relative_and_missing_directories_are_refused() {
    let root = sandbox("refuse");
    assert!(sync_directory(&root.join("a"), &root, &ok).unwrap_err().contains("escapes"));
    assert!(sync_directory(&root, Path::new("a/b"), &ok).unwrap_err().contains("Canonical"));
    assert!(sync_directory(&root, &root.join("a/../a"), &ok).unwrap_err().contains("Canonical"));
    assert!(sync_directory(&root, &root.join("a/missing"), &ok).is_err());
    std::fs::write(root.join("file"), "x").unwrap();
    assert!(sync_directory(&root, &root.join("file"), &ok).unwrap_err().contains("ancestry"));
    let _ = std::fs::remove_dir_all(root);
}

#[cfg(unix)]
#[test]
fn a_symlinked_ancestor_is_refused() {
    let root = sandbox("link");
    std::os::unix::fs::symlink(root.join("a"), root.join("alias")).unwrap();
    assert!(sync_directory(&root, &root.join("alias/b"), &ok).unwrap_err().contains("ancestry"));
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn cancellation_stops_the_flush_at_the_next_check() {
    let root = sandbox("cancel");
    let calls = Cell::new(0);
    let cancel = || { calls.set(calls.get() + 1); if calls.get() > 3 { Err("cancelled".to_owned()) } else { Ok(()) } };
    assert_eq!(sync_directory(&root, &root.join("a/b"), &cancel).unwrap_err(), "cancelled");
    let _ = std::fs::remove_dir_all(root);
}
