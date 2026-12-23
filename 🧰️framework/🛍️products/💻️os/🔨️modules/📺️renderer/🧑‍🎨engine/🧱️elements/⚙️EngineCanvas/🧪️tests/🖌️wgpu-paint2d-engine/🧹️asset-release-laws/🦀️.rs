/// 🧹️ Asset sync of the attached raster host: removed image keys are released and only changed rows are uploaded again.

#[test]
fn paint2d_attach_releases_removed_images_and_uploads_only_changed_rows() {
    let _serialized = engine_surface_law_guard();
    let surface_id = "paint2d-asset-release";
    drop_engine_surface(surface_id);
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let mut scene = paint2d_scene(surface_id, "brush", &[]);
    let bounds = Rect { x: 0.0, y: 0.0, w: 640.0, h: 480.0 };
    for step in fixture["steps"].as_array().unwrap() {
        let assets: serde_json::Map<String, Value> = step["assets"].as_object().unwrap().iter().map(|(key, image)| (key.clone(), json!({ "mime": "image/png", "data": fixture["images"][image.as_str().unwrap()]["data"] }))).collect();
        scene.paint_2d.as_mut().unwrap().assets_json = Value::Object(assets.clone()).to_string();
        let before = with_raster_host_mut(surface_id, |host| host.upload_generation()).unwrap_or(0);
        assert!(sync_engine_scene(&scene, "law-window", bounds, &Theme::default()));
        with_raster_host_mut(surface_id, |host| {
            assert_eq!(host.upload_generation() - before, step["uploads"].as_array().unwrap().len() as u64, "{}", step["name"]);
            for key in step["uploads"].as_array().unwrap() {
                assert!(!host.holds_image_key(key.as_str().unwrap()), "{}: {key} is queued", step["name"]);
            }
            while host.uploads_pending() {
                host.advance_uploads(65536).unwrap();
            }
            for key in assets.keys() {
                assert!(host.holds_image_key(key), "{}: {key} is held", step["name"]);
            }
            for key in step["releases"].as_array().unwrap() {
                assert!(!host.holds_image_key(key.as_str().unwrap()), "{}: {key} is released", step["name"]);
            }
        })
        .expect("the raster host is attached");
    }
    drop_engine_surface(surface_id);
}
