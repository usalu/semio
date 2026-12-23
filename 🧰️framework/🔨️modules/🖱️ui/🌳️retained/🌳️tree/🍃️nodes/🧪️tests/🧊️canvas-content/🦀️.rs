use super::*;
use ui_contract::window_resource::{window_content_key, WindowResourcePage, WINDOW_RESOURCE_CONTENT_BODY_KEY};

fn body(chunk: usize, value: usize) -> String {
    serde_json::json!((0..8).map(|record| serde_json::json!({"id": format!("layer-{chunk}-{record}"), "value": value, "transform": [1, 0, 0, 1, 0, 0]})).collect::<Vec<_>>()).to_string()
}

fn manifest(bodies: &[String]) -> String {
    let entries = bodies.iter().enumerate().map(|(chunk, body)| format!("{{\"id\":\"chunk:{chunk}\",\"content\":\"{}\",\"records\":8}}", window_content_key(body))).collect::<Vec<_>>();
    format!("[{}]", entries.join(","))
}

fn frames(bodies: &[String], asks: &[(String, u32)]) -> String {
    asks.iter().filter(|(_, page)| *page > 0).map(|(key, index)| {
        let resource = WindowResource::parse_request_key(key).unwrap();
        assert!(resource.matches_owner("window", &format!("surface/{WINDOW_RESOURCE_CONTENT_BODY_KEY}")));
        let source = bodies.iter().find(|body| key.ends_with(&window_content_key(body))).unwrap();
        let page = WindowResourcePage { resource, index: *index };
        let text = page.text(source).unwrap();
        format!("{} {}\n{text}", page.key(), text.len())
    }).collect()
}

fn scene(name: &str, overlay: Option<String>) -> ui_scene::Canvas2dScene {
    let mut scene = ui_scene::Canvas2dScene::base(0.0, 0.0, 1.0, name.to_owned());
    scene.overlay_layers_json = overlay;
    scene
}

#[test]
fn a_manifest_surface_asks_parses_each_chunk_once_and_paints_what_arrived() {
    let mut bodies = (0..40).map(|chunk| body(chunk, 0)).collect::<Vec<_>>();
    let mut name = receive_canvas_manifest("window", "surface", &manifest(&bodies), None);
    assert!(canvas_layers::<Value>(&scene(&name, None)).is_empty());
    let parsed = canvas_chunks_parsed();
    let mut shown = 0;
    loop {
        let asks = canvas_content_asks("window", "surface");
        if asks.is_empty() { break; }
        assert!(asks.iter().filter(|(_, page)| *page > 0).count() <= CANVAS_CONTENT_ASKS);
        for (key, page) in &asks { canvas_content_asked("window", "surface", WindowResource::parse_request_key(key).unwrap(), *page); }
        name = receive_canvas_manifest("window", "surface", &manifest(&bodies), Some(&frames(&bodies, &asks)));
        let count = canvas_layers::<Value>(&scene(&name, None)).len();
        assert!(count >= shown);
        shown = count;
    }
    assert_eq!((shown, canvas_chunks_parsed() - parsed), (320, 40));
    assert_eq!(receive_canvas_manifest("window", "surface", &manifest(&bodies), None), name, "nothing new keeps the name");

    bodies[1] = body(1, 7);
    let loading = receive_canvas_manifest("window", "surface", &manifest(&bodies), None);
    assert_ne!(loading, name);
    assert_eq!(canvas_chunks_missing(&scene(&loading, None)), 1);
    assert_eq!(canvas_layers::<Value>(&scene(&loading, None)).len(), 320, "the changed chunk shows its old records");
    let asks = canvas_content_asks("window", "surface");
    let done = receive_canvas_manifest("window", "surface", &manifest(&bodies), Some(&frames(&bodies, &asks)));
    assert_eq!(canvas_chunks_parsed() - parsed, 41);
    let overlay = serde_json::json!([{"id": "meta:utility", "role": "meta"}, {"id": "meta:moved", "role": "move", "ids": ["layer-0-0"], "matrix": [1, 0, 0, 1, 5, 7]}, {"id": "layer-0-1", "replaces": true, "value": 9}]).to_string();
    let layers = canvas_layers::<Value>(&scene(&done, Some(overlay.clone())));
    assert_eq!(layers.len(), 321);
    assert_eq!(layers[0]["transform"], serde_json::json!([1.0, 0.0, 0.0, 1.0, 5.0, 7.0]));
    assert_eq!(layers[1]["value"], 9);
    assert_eq!(layers[8]["value"], 7);
    assert_eq!(canvas_meta_layers(&scene(&done, Some(overlay))).len(), 1);
    retire_canvas_content("window");
    assert!(canvas_content_asks("window", "surface").is_empty());
}
