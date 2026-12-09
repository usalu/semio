use super::*;

fn sandbox(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("semio-contract-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(path.join("m/d")).unwrap();
    std::fs::canonicalize(path).unwrap()
}

fn never(_: &Path, _: &Path) -> bool { false }

#[test]
fn the_protocol_constants_are_the_image_protocol_of_the_schema() {
    assert_eq!((mount_directory(), unit_bytes(), minimum_filesystem_bytes()), ("m", 1_048_576, 33_554_432));
    assert_eq!(image_root(Path::new("/pool/p")), PathBuf::from("/pool/p/m"));
    for name in [".fseventsd", ".metadata_never_index", ".semio-reserve", ".FSEVENTSD"] { assert!(service_entry(name), "{name}"); }
    assert!(!service_entry("src"));
}

#[test]
fn the_envelope_is_whole_units_in_range_with_one_unit_of_headroom() {
    assert!(require_envelope(33_554_432, 34_603_008).is_ok());
    for (filesystem, physical) in [(33_554_431, 40_000_000), (33_554_433, 50_000_000), (33_554_432, 34_603_007), (33_554_432, 33_554_432), (34_603_008, 34_603_008)] { assert!(require_envelope(filesystem, physical).is_err(), "{filesystem} {physical}"); }
}

#[test]
fn a_directory_inventory_is_bounded_and_physical() {
    let root = sandbox("names");
    let mut names = directory_names(&root.join("m"), 5).unwrap();
    names.sort();
    assert_eq!(names, ["d"]);
    for index in 0..4 { std::fs::write(root.join("m").join(format!("f{index}")), "x").unwrap(); }
    assert!(directory_names(&root.join("m"), 5).is_ok());
    assert!(directory_names(&root.join("m"), 3).unwrap_err().contains("exceeds"));
    assert!(directory_names(&root.join("m"), 6).unwrap_err().contains("Bounded"));
    assert!(directory_names(&root.join("m/f0"), 5).unwrap_err().contains("Bounded"));
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn an_application_path_stays_inside_its_boundary() {
    let root = sandbox("path");
    let mount = root.join("m");
    assert_eq!(require_path(&mount, &mount.join("d/new"), &never).unwrap(), mount.join("d/new"));
    assert!(require_path(&mount, &root.join("elsewhere"), &never).unwrap_err().contains("escapes"));
    assert!(require_path(&mount, &mount.join("../x"), &never).unwrap_err().contains("Materialized"));
    assert!(require_path(&mount, &mount.join(".fseventsd/x"), &never).unwrap_err().contains("service"));
    std::fs::write(mount.join("file"), "x").unwrap();
    assert!(require_path(&mount, &mount.join("file/under"), &never).unwrap_err().contains("ancestor"));
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("/tmp", mount.join("link")).unwrap();
        assert!(require_path(&mount, &mount.join("link/x"), &never).unwrap_err().contains("symlink"));
    }
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn a_child_is_only_the_sibling_of_its_parent_directory() {
    let hash = "b".repeat(40);
    let parent = PathBuf::from("/pool/p/m");
    assert_eq!(require_child_path(&parent, &PathBuf::from(format!("/pool/p-{hash}"))).unwrap(), hash);
    assert!(require_child_path(&parent, &PathBuf::from(format!("/pool/p/m/p-{hash}"))).is_err());
    assert!(require_child_path(&parent, &PathBuf::from(format!("/pool/q-{hash}"))).is_err());
    assert!(require_child_path(Path::new("/pool/p"), &PathBuf::from(format!("/pool/p-{hash}"))).is_err());
    assert!(require_child_path(&parent, Path::new("pool/p-x")).is_err());
}
