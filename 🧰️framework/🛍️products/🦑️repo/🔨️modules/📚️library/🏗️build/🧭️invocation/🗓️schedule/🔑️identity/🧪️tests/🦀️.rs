use super::*;

fn fixture() -> Value { serde_json::from_str(include_str!("🔣️observation.json")).unwrap() }

#[test]
fn authorized_entry_budget_scales_with_the_preparation_booking() {
    for row in fixture()["reservations"].as_array().unwrap() {
        let booked = fingerprint_reservation(row["asked"].as_u64()).unwrap();
        assert_eq!(Some(booked), row["booked"].as_u64());
        assert_eq!(Some(entry_budget(booked) as u64), row["entries"].as_u64());
    }
}

#[test]
fn skipped_entries_and_directories_consume_the_walk_budget() {
    let path = std::env::temp_dir().join(format!("repo-fingerprint-{}", std::process::id()));
    fs::create_dir(&path).unwrap();
    struct Scratch(std::path::PathBuf);
    impl Drop for Scratch {
        fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
    }
    let root = Scratch(path);
    for dir in [".cache", "target-cache", "sub"] { fs::create_dir(root.0.join(dir)).unwrap(); }
    for file in ["visible", "sub/leaf", ".cache/ignored", "target-cache/ignored"] {
        fs::write(root.0.join(file), "data").unwrap();
    }
    for row in fixture()["walk"].as_array().unwrap() {
        let rows = collect(&root.0, &POLICY, row["limit"].as_u64().unwrap() as usize, &|| false, &mut |_| {}).unwrap();
        assert_eq!(rows.map(|rows| rows.len() as u64), row["rows"].as_u64());
    }
    assert_eq!(collect(&root.0, &POLICY, 8, &|| true, &mut |_| {}).unwrap_err().kind(), io::ErrorKind::Interrupted);
}

#[test]
fn absent_or_undersized_booking_keeps_the_filesystem_unobserved() {
    let absent = std::env::temp_dir().join(format!("repo-absent-fingerprint-{}", std::process::id()));
    let read = |requested, reserved| fingerprint(&absent, "unique", requested, reserved, &|| false, &mut |_| {}).unwrap();
    assert_eq!(read(96, None), None);
    assert_eq!(read(96, Some(95)), None);
    assert_eq!(read(513, Some(513)), None);
    assert_eq!(read(96, Some(96)).as_deref(), Some("unreadable:unique"));
    let cancelled = fingerprint(&absent, "unique", 96, Some(96), &|| true, &mut |_| {});
    assert_eq!(cancelled.unwrap_err().kind(), io::ErrorKind::Interrupted);
}
