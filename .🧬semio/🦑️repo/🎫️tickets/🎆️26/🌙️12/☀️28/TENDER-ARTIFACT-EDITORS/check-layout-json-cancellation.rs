#[path = "../../../../../../../✏️s/🔌️plugins/📑️tender/🗿️artifacts/tendering/layout_json.rs"]
mod layout_json;

#[test]
fn cancellation_inside_nested_tree() {
    let source = br#"{"rows":[{"text":"a"},{"text":"b"},{"text":"c"}],"tail":true}"#;
    let ordinary: serde_json::Value = serde_json::from_slice(source).unwrap();
    let mut total = 0;
    let checked = layout_json::parse_checked(source, &mut || {
        total += 1;
        Ok(())
    }).unwrap();
    assert_eq!(checked, ordinary);
    assert!(total > 5);
    let mut visits = 0;
    let failure = layout_json::parse_checked(source, &mut || {
        visits += 1;
        if visits == 5 { Err("stopped by caller".into()) } else { Ok(()) }
    }).unwrap_err();
    assert_eq!(visits, 5);
    assert!(failure.contains("stopped by caller"));
}

#[test]
fn strict_member_and_trailing_checks_remain() {
    let duplicate = br#"{"rows":[{"text":1,"\u0074ext":2}]}"#;
    assert!(layout_json::parse(duplicate).unwrap_err().contains("duplicate Layout JSON member"));
    assert!(layout_json::parse(br#"{"rows":[]} null"#).is_err());
    assert_eq!(layout_json::parse(b"[false,6e-2,null]").unwrap(), serde_json::json!([false,0.06,null]));
}
