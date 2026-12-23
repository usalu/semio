/// 🚚️ Content laws of the attached raster host: only missing pictures are requested, a loading key keeps its previous one or
/// shows a flat one once it was awaited long enough, the first picture of a blank layer is not awaited, an unchanged digest is
/// never uploaded or asked again, a `gone` answer is asked again and only unnamed keys are released.

#[test]
fn paint2d_content_requests_only_missing_pictures_and_never_empties_a_layer() {
    use semio_renderer_wgpu_engine_attach::engine_surface_attach::{paint2d_missing_images, paint2d_placeholder_deadline_ms, PAINT2D_PLACEHOLDER_DELAY_MS};
    use semio_ui_retained_tree::paint_content::{paint_content_asked, paint_content_asks, receive_paint_publication, retire_paint_content, PaintAsk, PaintFields};
    use ui_contract::window_resource::{window_content_key, WindowResource, WindowResourcePage};
    let _serialized = engine_surface_law_guard();
    let (surface_id, pane) = ("paint2d-image-content", "composite");
    drop_engine_surface(surface_id);
    retire_paint_content(surface_id);
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let content = |image: &str| serde_json::to_string(fixture["images"][image]["data"].as_str().unwrap()).unwrap();
    let names = |value: &Value| value.as_array().unwrap().iter().map(|name| name.as_str().unwrap().to_owned()).collect::<Vec<_>>();
    let mut scene = paint2d_scene(surface_id, "brush", &[]);
    scene.pane_id = Some(pane.into());
    let publish = |scene: &mut UiComponentSceneNode, assets: &str, carrier: Option<&str>| {
        let paint = scene.paint_2d.as_mut().unwrap();
        paint.assets_json = assets.to_owned();
        receive_paint_publication(surface_id, pane, &[], PaintFields { document: &mut paint.document_sync_json, assets: &mut paint.assets_json, selection: &mut paint.pixel_selection_json }, carrier);
        assert!(sync_engine_scene(scene, "law-window", Rect { x: 0.0, y: 0.0, w: 640.0, h: 480.0 }, &Theme::default()));
    };
    let ask = || {
        let asks = paint_content_asks(surface_id, pane);
        for ask in &asks {
            paint_content_asked(surface_id, pane, ask);
        }
        asks.into_iter().filter(|ask| ask.page > 0).collect::<Vec<PaintAsk>>()
    };
    let requested = |asks: &[PaintAsk]| {
        let mut held = asks.iter().map(|ask| fixture["images"].as_object().unwrap().keys().find(|image| ask.key.ends_with(&window_content_key(&content(image)))).unwrap().clone()).collect::<Vec<_>>();
        held.sort();
        held
    };
    for step in fixture["steps"].as_array().unwrap() {
        let name = step["name"].as_str().unwrap();
        let layers = step["layers"].as_object().unwrap().iter().map(|(id, key)| json!({ "kind": "pixel", "id": id, "imageKey": key.as_str(), "visible": true, "opacity": 1.0, "blendMode": "normal", "transform": {"x":0.0,"y":0.0,"a":1.0,"b":0.0,"c":0.0,"d":1.0}, "mask": null, "width": 2, "height": 2 })).collect::<Vec<_>>();
        scene.paint_2d.as_mut().unwrap().document_sync_json = json!({ "schema": "raster.document", "layers": layers }).to_string();
        let assets = Value::Object(
            step["assets"]
                .as_object()
                .unwrap()
                .iter()
                .map(|(key, image)| {
                    let row = image.as_str().map_or_else(|| json!({ "mime": "image/png", "width": 2, "height": 2 }), |image| json!({ "digest": image, "mime": "image/png", "width": 2, "height": 2, "content": window_content_key(&content(image)) }));
                    (key.clone(), row)
                })
                .collect(),
        )
        .to_string();
        let before = with_raster_host_mut(surface_id, |host| host.upload_generation()).unwrap_or(0);
        publish(&mut scene, &assets, None);
        with_raster_host_mut(surface_id, |host| {
            for key in names(&step["kept"]) {
                assert!(host.image_key_identity(&key).is_some(), "{name}: {key} keeps a picture");
            }
        });
        let flat = names(&step["placeholders"]);
        assert_eq!(paint2d_missing_images(&scene.host_id), None, "{name}: nothing flat before the delay");
        if !flat.is_empty() {
            assert!(paint2d_placeholder_deadline_ms().is_some(), "{name}: an idle renderer wakes for the flat picture");
            std::thread::sleep(std::time::Duration::from_secs_f64((PAINT2D_PLACEHOLDER_DELAY_MS + 20.0) / 1000.0));
            publish(&mut scene, &assets, None);
        }
        assert_eq!(paint2d_missing_images(&scene.host_id).map_or(0, |(count, _)| count), flat.len(), "{name}: flat pictures");
        let asks = ask();
        assert_eq!(requested(&asks), names(&step["requests"]), "{name}: requests");
        if step["gone"].as_bool().unwrap() {
            let gone = asks.iter().map(|ask| format!("{} gone\n", ask.key)).collect::<String>();
            publish(&mut scene, &assets, Some(&gone));
            assert!(ask().is_empty(), "{name}: released");
            publish(&mut scene, &assets, None);
            assert_eq!(requested(&ask()), names(&step["requests"]), "{name}: asked again");
        }
        if !asks.is_empty() {
            let carrier = asks
                .iter()
                .map(|ask| {
                    let source = content(&requested(std::slice::from_ref(ask))[0]);
                    let page = WindowResourcePage { resource: WindowResource::parse_request_key(&ask.key).unwrap(), index: ask.page };
                    let text = page.text(&source).unwrap();
                    format!("{} {}\n{text}", page.key(), text.len())
                })
                .collect::<String>();
            publish(&mut scene, &assets, Some(&carrier));
            ask();
        }
        with_raster_host_mut(surface_id, |host| {
            assert_eq!(host.upload_generation() - before, names(&step["uploads"]).len() as u64, "{name}: uploads");
            for key in names(&step["uploads"]) {
                assert!(!host.holds_image_key(&key), "{name}: {key} is queued");
            }
            while host.uploads_pending() {
                host.advance_uploads(65536).unwrap();
            }
            let transparent = step.get("transparent").map_or_else(Vec::new, names);
            for key in step["layers"].as_object().unwrap().values().filter_map(Value::as_str) {
                assert_eq!(host.image_key_identity(key).is_none(), transparent.iter().any(|held| held == key), "{name}: {key} is empty only before its first picture");
            }
            for key in names(&step["releases"]) {
                assert!(host.image_key_identity(&key).is_none(), "{name}: {key} is released");
            }
        })
        .expect("the raster host is attached");
        let unavailable = flat.iter().filter(|key| step["assets"][key.as_str()].is_null()).count();
        assert_eq!(paint2d_missing_images(&scene.host_id), (unavailable > 0).then_some((unavailable, true)), "{name}: still missing");
    }
    retire_paint_content(surface_id);
    drop_engine_surface(surface_id);
}
