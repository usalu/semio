#[test]
fn linked_archive_arms_before_empty_member_projection() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("🔣️archive-arming.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let value = |key: &str| row[key].as_bool().unwrap();
        assert_eq!(super::mounted_archive_arming_blocked(value("linked"), value("armed"), value("cancelled"), value("closing")), value("blocked"));
    }
    let source = include_str!("../🦀️.rs");
    assert!(source.find("if mounted_archive_arming_blocked(awaiting_archive_authority").unwrap() < source.find("if projection.get(0).is_none()").unwrap());
    assert!(source.contains("handle.operation.0 == operation_id && handle.generation == replacement_generation"));
}
