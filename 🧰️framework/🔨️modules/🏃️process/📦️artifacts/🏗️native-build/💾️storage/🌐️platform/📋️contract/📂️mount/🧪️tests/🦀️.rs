use super::*;
use serde_json::json;

const FIXTURE: &str = include_str!("🔣️.json");

fn sandbox(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("semio-mount-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(path.join("m")).unwrap();
    std::fs::canonicalize(path).unwrap()
}

#[test]
fn the_mode_cases_equal_the_authored_table_and_the_guard_withdraws_write_bits_only() {
    let fixture: Value = serde_json::from_str(FIXTURE).unwrap();
    for row in fixture["modes"].as_array().unwrap() { assert_eq!(mode_admitted(row["held"].as_u64().unwrap() as u32, row["actual"].as_u64().unwrap() as u32), row["expected"].as_bool().unwrap(), "{}", row["id"]); }
    assert_eq!(guarded_mode(0o40755).unwrap(), 0o40755 & !0o222);
    assert!(guarded_mode(4_294_967_296).is_err());
}

#[test]
fn a_published_identity_binds_to_the_renumbered_backing_device_as_authored() {
    let fixture: Value = serde_json::from_str(FIXTURE).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let input = &row["input"];
        let strings = |key: &str| input[key].as_str().unwrap_or("").to_owned();
        let result = if input.as_object().unwrap().len() != 3 { Err("closed".to_owned()) } else { read(&input["published"]).and_then(|published| bind_published(&published, &strings("publishedBackingDevice"), &strings("currentBackingDevice"))) };
        match row.get("expected").filter(|expected| !expected.is_null()) { Some(expected) => assert_eq!(serde_json::to_value(result.unwrap()).unwrap(), *expected, "{}", row["id"]), None => assert!(result.is_err(), "{}", row["id"]) }
    }
}

#[test]
fn the_receipt_shape_is_closed() {
    assert!(read(&json!({"dev": "0", "ino": "1", "mode": 16877})).is_ok());
    for bad in [json!({"dev": "01", "ino": "1", "mode": 1}), json!({"dev": "1", "ino": "0", "mode": 1}), json!({"dev": "1", "ino": "1", "mode": -1}), json!({"dev": "1", "ino": "1"}), json!({"dev": "1", "ino": "1", "mode": 1, "extra": 1})] { assert!(read(&bad).is_err(), "{bad}"); }
}

#[cfg(unix)]
#[test]
fn an_underlying_directory_guarded_after_detach_reopens_and_a_replaced_one_refuses() {
    use std::os::unix::fs::PermissionsExt;
    let root = sandbox("guard");
    let path = root.join("m");
    let held = observe(&path).unwrap();
    require(&path, &held).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o555)).unwrap();
    assert!(require(&path, &held).is_ok());
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o777)).unwrap();
    assert!(require(&path, &held).unwrap_err().contains("changed"));
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::fs::remove_dir(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    assert!(require(&path, &held).is_err());
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn the_preflight_refuses_unknown_entries_and_the_ancestry_check_refuses_a_replaced_ancestor() {
    let root = sandbox("empty");
    let (path, ok): (_, &dyn Fn() -> Result<(), String>) = (root.join("m"), &|| Ok(()));
    let held = observe(&path).unwrap();
    require_empty(&path, &held, ok).unwrap();
    std::fs::write(path.join("stray"), "x").unwrap();
    assert!(require_empty(&path, &held, ok).unwrap_err().contains("Unknown entry"));
    std::fs::remove_file(path.join("stray")).unwrap();
    let check = capture_ancestry(&path).unwrap();
    check().unwrap();
    assert!(require_empty(&path, &held, &|| Err("cancelled".to_owned())).unwrap_err() == "cancelled");
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn a_bare_mount_point_with_entries_is_refused_and_a_missing_or_empty_one_passes() {
    let root = sandbox("bare");
    let path = root.join("m");
    assert!(require_bare(&path).is_ok() && require_bare(&root.join("absent")).is_ok());
    std::fs::write(path.join("stray"), "x").unwrap();
    assert!(require_bare(&path).unwrap_err().contains("stray-entries"));
    assert!(!mounted(&path) && require_mounted(&path).unwrap_err().contains("not-mounted"));
    let _ = std::fs::remove_dir_all(root);
}
