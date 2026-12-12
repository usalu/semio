#[test]
fn discarded_stage_removes_read_only_directories() {
    let root = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map_or_else(std::env::temp_dir,PathBuf::from);
    fs::create_dir_all(&root).unwrap();
    let held = stage(&root).unwrap();
    let path = held.0.clone();
    let directory = path.join("read-only");
    fs::create_dir(&directory).unwrap();
    fs::write(directory.join("file"), b"retained source bytes").unwrap();
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o555)).unwrap();
    drop(held);
    let removed = !path.exists();
    if !removed {
        fs::set_permissions(&directory, fs::Permissions::from_mode(0o700)).unwrap();
        fs::remove_dir_all(&path).unwrap();
    }
    assert!(removed);
}


#[test]
fn walk_heals_owned_directory_without_owner_access_and_names_foreign_mode() {
    let root = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map_or_else(std::env::temp_dir,PathBuf::from);
    fs::create_dir_all(&root).unwrap();
    let held = stage(&root).unwrap();
    let directory = held.0.join("blocked");
    fs::create_dir(&directory).unwrap();
    fs::write(directory.join("Cargo.toml"), b"[package]").unwrap();
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o000)).unwrap();
    let names: Vec<_> = open_directory(&directory).unwrap().flatten().map(|entry| entry.file_name()).collect();
    assert_eq!(names, vec![std::ffi::OsString::from("Cargo.toml")]);
    assert_eq!(fs::symlink_metadata(&directory).unwrap().mode() & 0o700, 0o500);
    let missing = open_directory(&directory.join("absent"));
    assert_eq!(missing.unwrap_err().kind(), io::ErrorKind::NotFound);
}
