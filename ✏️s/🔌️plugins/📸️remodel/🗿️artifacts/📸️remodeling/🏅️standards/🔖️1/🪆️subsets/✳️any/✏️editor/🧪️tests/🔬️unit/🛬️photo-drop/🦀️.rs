#[test]
fn photo_drop_keeps_launcher_and_window_payload_separate() {
    use semio_framework::manifest::ArgSchema;
    use semio_s_artifact_remodel_remodeling_editor::editor::remodeling::create_remodeling_app;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let app = create_remodeling_app();
    let launcher = fixture["launcher"].as_str().unwrap();
    let payload = fixture["payload"].as_str().unwrap();
    assert!(app.actions.iter().any(|entry| entry.id == payload));
    assert!(!app.commands.iter().any(|entry| entry.id == payload));
    let command = app.commands.iter().find(|entry| entry.id == launcher).unwrap();
    let ArgSchema::Number { max, .. } = &command.args.iter().find(|arg| arg.id == "fileDropSet").unwrap().schema else { panic!("batch limit") };
    assert_eq!(*max, Some(fixture["maximumSetBytes"].as_u64().unwrap() as f64));
    for file in fixture["files"].as_array().unwrap() {
        let port = app.file_drop_port(file["name"].as_str().unwrap(), file["type"].as_str().unwrap());
        assert_eq!(port.is_some(), file["accepted"].as_bool().unwrap());
        if let Some(port) = port { assert_eq!(port.action, launcher); assert_eq!(port.payload_action.as_deref(), Some(payload)); assert_eq!(u64::from(port.maximum_bytes), fixture["maximumBytes"].as_u64().unwrap()); }
    }
    let mut missing = app.clone();
    missing.actions.retain(|entry| entry.id != payload);
    assert!(missing.file_drop_port("one.png", "image/png").is_none());
    let mut collision = app.clone();
    let mut twin = command.clone();
    twin.id = payload.into();
    collision.commands.push(twin);
    assert!(collision.file_drop_port("one.png", "image/png").is_none());
}
