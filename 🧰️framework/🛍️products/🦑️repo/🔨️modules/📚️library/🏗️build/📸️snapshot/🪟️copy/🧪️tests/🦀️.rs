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

