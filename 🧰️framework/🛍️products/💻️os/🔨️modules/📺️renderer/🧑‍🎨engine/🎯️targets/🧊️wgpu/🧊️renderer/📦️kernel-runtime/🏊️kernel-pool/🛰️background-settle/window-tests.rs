use super::*;

#[test]
fn replacement_revokes_storage_and_delivery() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("window-cases.json")).unwrap();
    for row in rows {
        let mut registry = WindowRegistry::default();
        let witness = registry.issue(7, "window").unwrap();
        assert!(!witness.matches(8, "window"));
        assert!(!witness.matches(7, "foreign"));
        if row["replaceBefore"] == "storage" { registry.revoke(); }
        assert_eq!(witness.matches(7, "window"), row["storage"].as_bool().unwrap());
        if row["replaceBefore"] == "delivery" { registry.revoke(); }
        assert_eq!(witness.matches(7, "window"), row["delivery"].as_bool().unwrap());
    }
}

#[test]
fn revocation_keeps_unrelated_windows_live() {
    let registry = WindowRegistry::default();
    let first = registry.issue(7, "first").unwrap();
    let second = registry.issue(8, "second").unwrap();
    registry.revoke_instance(7);
    assert!(!first.matches(7, "first"));
    assert!(second.matches(8, "second"));
    registry.revoke_window("second");
    assert!(!second.matches(8, "second"));
}
