use super::*;

fn group(index: usize, x: usize, bytes: usize) -> CanvasRecordGroup {
    let head = format!("{{\"id\":\"layer-{index}\",\"x\":{x},\"pad\":\"");
    let records = format!("{head}{}\"}}", "p".repeat(bytes.saturating_sub(head.len() + 2)));
    CanvasRecordGroup { name: format!("layer-{index}"), records, count: 1 }
}

fn entries(lane: &str) -> Vec<serde_json::Value> { serde_json::from_str(lane).unwrap() }

#[test]
fn one_moved_layer_costs_one_group_and_one_chunk_at_every_size() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🗺️canvas-manifest/🔣️.json")).unwrap();
    let bytes = fixture["recordBytes"].as_u64().unwrap() as usize;
    assert_eq!(fixture["chunkBytes"].as_u64().unwrap() as usize, CANVAS_CHUNK_BYTES);
    assert_eq!(fixture["chunkTarget"].as_u64().unwrap() as usize, CANVAS_CHUNK_TARGET);
    for layers in fixture["layers"].as_array().unwrap().iter().map(|layers| layers.as_u64().unwrap() as usize) {
        let mut manifest = CanvasManifest::default();
        manifest.rebuild((0..layers).map(|index| group(index, 0, bytes)).collect()).unwrap();
        for moved in 1..=fixture["moved"].as_u64().unwrap() as usize {
            let (before, census) = (entries(manifest.lane()), manifest.census());
            manifest.patch(vec![(layers / 2, group(layers / 2, moved, bytes))]).unwrap();
            let (after, spent) = (entries(manifest.lane()), manifest.census());
            assert_eq!(spent.groups - census.groups, 1);
            assert!((1..=2).contains(&(spent.chunks - census.chunks)), "{layers}");
            assert!(spent.bytes - census.bytes <= (CANVAS_CHUNK_BYTES + bytes) as u64);
            assert!(after.iter().filter(|entry| !before.contains(entry)).count() <= 2);
        }
        let records: Vec<serde_json::Value> = serde_json::from_str(&manifest.inline()).unwrap();
        assert_eq!(records.len(), layers);
        assert_eq!(entries(manifest.lane()).iter().map(|entry| entry["records"].as_u64().unwrap()).sum::<u64>(), layers as u64);
        let mut fresh = CanvasManifest::default();
        fresh.rebuild((0..layers).map(|index| group(index, if index == layers / 2 { fixture["moved"].as_u64().unwrap() as usize } else { 0 }, bytes)).collect()).unwrap();
        assert_eq!(fresh.inline(), manifest.inline(), "a patched picture is the rebuilt one");
        let census = manifest.census();
        manifest.patch(Vec::new()).unwrap();
        assert_eq!(manifest.census(), census, "a camera move costs nothing");
        for entry in entries(manifest.lane()) { assert!(manifest.content().get(entry["content"].as_str().unwrap()).is_some()); }
    }
}

#[test]
fn a_content_receiver_gets_the_manifest_and_the_changed_chunk_beside_paged_rasters() {
    struct Segment { bytes: usize, digest: u64 }
    impl ScenePageSegment for Segment {
        fn start(&self) -> usize { 0 }
        fn end(&self) -> usize { self.bytes }
        fn digest(&self) -> u64 { self.digest }
    }
    let mut manifest = CanvasManifest::default();
    manifest.rebuild((0..1024).map(|index| group(index, 0, 240)).collect()).unwrap();
    manifest.patch(vec![(512, group(512, 1, 240))]).unwrap();
    let source = r#"[["a","data:image/png;base64,AAAA"]]"#.to_owned();
    let resource = window_resource::WindowResource::new("window", "scene/framework.scene.canvas2d.rasterSources/0", &source).unwrap();
    let support = semio_framework::TreeWindowRequest { body_key: "body".into(), node_key: window_resource::WINDOW_RESOURCE_SCENE_SUPPORT_KEY.into(), open: None, offset: window_resource::WINDOW_RESOURCE_CONTENT_SUPPORT_OFFSET, rows: 0 };
    let asks = [support];
    let requests = WindowResourceRequests { window_id: "window", body_key: "body", requests: &asks };
    let segment = Segment { bytes: source.len(), digest: resource.digest };
    let scene = semio_ui_scene::Canvas2dScene::base(0.0, 0.0, 1.0, String::new());
    let surface = canvas_manifest_raster_surface("scene", scene, &manifest, semio_ui_scene::Canvas2dSceneLane::RasterSources, &source, resource.digest, std::slice::from_ref(&segment), "Drawing", &requests).unwrap();
    let child = |key: &str| surface.children.iter().find(|node| node.key.as_str() == key);
    fn text(node: &BuiltNode, out: &mut String) {
        if let Component::Text(leaf) = &node.component { out.push_str(&leaf.packed_payload()); }
        for child in node.children.iter() { text(child, out); }
    }
    let mut lane = String::new();
    text(child("framework.scene.canvas2d.layers").unwrap(), &mut lane);
    assert_eq!(lane, manifest.lane());
    let mut frames = String::new();
    text(child(window_resource::WINDOW_RESOURCE_CONTENT_BODY_KEY).expect("the changed chunk rides along"), &mut frames);
    assert!(frames.contains("\"x\":1,"));
    assert!(child("framework.scene.canvas2d.rasterSources").is_some());
}
