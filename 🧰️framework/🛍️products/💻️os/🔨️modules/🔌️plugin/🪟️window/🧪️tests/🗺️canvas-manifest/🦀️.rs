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

#[test]
fn manifest_and_shared_content_have_owned_retirement_and_borrow_the_same_text() {
    fn owned<T: semio_framework_value::retirement::RetireOwned>() {}
    owned::<CanvasManifest>();
    let mut manifest = CanvasManifest::default();
    manifest.rebuild(vec![group(0, 3, 1024)]).unwrap();
    let reference = entries(manifest.lane())[0]["content"].as_str().unwrap().to_owned();
    let chunk = &manifest.chunks[0].text;
    assert_eq!(semio_framework_value::retirement::RetireOwned::retirement_cold_bytes(chunk), None);
    assert_eq!(manifest.content().get(&reference).unwrap().as_ptr(), chunk.as_ptr());
    let shared = manifest.content().clone();
    assert_eq!(shared.get(&reference).unwrap().as_ptr(), chunk.as_ptr());
    owned::<SceneContent<CanvasChunkText>>();
}

#[test]
fn shared_chunk_alias_remains_readable_until_its_paid_last_owner_close() {
    use semio_framework_job::{Generation, OperationId, OriginalJobDecodeOwner, OriginalJobFixtureCaller};
    use semio_framework_value::{RetainedCloneGrant, retirement::{RetireOwned, controlled::ControlledRetirement}};
    fn grant() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32768, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 128 } }
    fn retire<T: RetireOwned>(caller: &mut OriginalJobFixtureCaller, decoder: &mut OriginalJobDecodeOwner, value: T) {
        let mut owner = ControlledRetirement::retain(value);
        for _ in 0..65536 {
            if owner.terminal_is_empty() { return; }
            caller.turn_with_decoder(grant(), decoder, |cx| cx.with_original_retirement(|cx| {
                let demand = owner.selected_demand(32768)?;
                semio_framework_job::close_original_effect_step(cx, demand, |effect| owner.step(32768, effect))?;
                Ok(())
            })).unwrap();
        }
        panic!("manifest retirement did not finish");
    }
    let mut manifest = CanvasManifest::default();
    manifest.rebuild(vec![group(0, 3, 1024)]).unwrap();
    let reference = entries(manifest.lane())[0]["content"].as_str().unwrap().to_owned();
    let alias = manifest.content().clone();
    let pointer = alias.get(&reference).unwrap().as_ptr();
    let stock = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 28, maximum_capacity_bytes: 1 << 28, maximum_release_bytes: 1 << 28, maximum_depth: 4096 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(157), Generation(23), stock, || Some(1), u64::MAX, 1 << 24);
    let mut decoder = caller.admitted_decoder();
    caller.cancel().cancel_now();
    retire(&mut caller, &mut decoder, manifest);
    assert_eq!(alias.get(&reference).unwrap().as_ptr(), pointer);
    retire(&mut caller, &mut decoder, alias);
    while !decoder.terminal_is_empty() {
        caller.turn(stock, |cx| cx.with_original_retirement(|cx| { decoder.close_on_source(cx)?; Ok(()) })).unwrap();
    }
    caller.retire(stock);
}

fn vector_fixture() -> [usize; 6] {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🗺️canvas-manifest/🔣️.json")).unwrap();
    ["layers", "target", "recordBytes", "position", "repeatPosition", "splitBytes"]
        .map(|name| fixture["vectorPublication"][name].as_u64().unwrap() as usize)
}

#[test]
fn rejects_a_bad_patch_without_altering_the_live_picture() {
    let [layers, target, bytes, position, repeat, split] = vector_fixture();
    let mut manifest = CanvasManifest::default();
    manifest.rebuild((0..layers).map(|index| group(index, 0, bytes)).collect()).unwrap();
    let (lane, inline, census, fresh) = (manifest.lane().to_owned(), manifest.inline(), manifest.census(), manifest.fresh.clone());
    assert!(manifest.patch(vec![(target, group(target, position, bytes)), (layers, group(layers, 0, bytes))]).is_err());
    assert_eq!(manifest.lane(), lane);
    assert_eq!(manifest.inline(), inline);
    assert_eq!(manifest.census(), census);
    assert_eq!(manifest.fresh, fresh);

    manifest.patch(vec![(target, group(target, position, split)), (layers - 1, group(layers - 1, 1, bytes))]).unwrap();
    manifest.patch(vec![(target, group(target, repeat, bytes))]).unwrap();
    assert_eq!(manifest.chunks.iter().map(|chunk| chunk.first_group).collect::<Vec<_>>(), vec![0, target, target + 1]);
    let records = entries(&manifest.inline());
    assert_eq!(manifest.groups(), layers);
    assert_eq!(records[target]["x"].as_u64(), Some(repeat as u64));
    assert_eq!(records[layers - 1]["x"].as_u64(), Some(1));
}

#[test]
fn a_vector_canvas_serves_fresh_and_explicit_content_without_rebuilding_its_picture() {
    fn text(node: &BuiltNode) -> String {
        let own = match &node.component { Component::Text(leaf) => leaf.packed_payload().to_string(), _ => String::new() };
        node.children.iter().fold(own, |mut out, child| { out.push_str(&text(child)); out })
    }
    let [layers, target, bytes, position, ..] = vector_fixture();
    let mut manifest = CanvasManifest::default();
    manifest.rebuild((0..layers).map(|index| group(index, 0, bytes)).collect()).unwrap();
    let old = entries(manifest.lane())[0]["content"].as_str().unwrap().to_owned();
    manifest.patch(vec![(target, group(target, position, bytes))]).unwrap();
    let current = entries(manifest.lane())[0]["content"].as_str().unwrap().to_owned();
    let asks = [semio_framework::TreeWindowRequest { body_key: "body".into(), node_key: window_resource::WINDOW_RESOURCE_SCENE_SUPPORT_KEY.into(), open: None, offset: window_resource::WINDOW_RESOURCE_CONTENT_SUPPORT_OFFSET, rows: 0 }];
    let support = WindowResourceRequests { window_id: "window", body_key: "body", requests: &asks };
    let scene = || semio_ui_scene::Canvas2dScene::base(0.0, 0.0, 1.0, String::new());
    let carrier = |surface: &BuiltNode, key: &str| surface.children.iter().find(|node| node.key.as_str() == key).map(text);
    let layers_key = semio_ui_scene::Canvas2dSceneLane::Layers.body_key();
    let content_key = window_resource::WINDOW_RESOURCE_CONTENT_BODY_KEY;
    let publish = |manifest: &CanvasManifest, requests: Option<&WindowResourceRequests<'_>>| {
        canvas_manifest_surface("scene", scene(), manifest, "Drawing", requests).unwrap()
    };

    let fresh = publish(&manifest, Some(&support));
    assert_eq!(carrier(&fresh, layers_key).as_deref(), Some(manifest.lane()));
    assert!(carrier(&fresh, content_key).unwrap().ends_with(manifest.inline().as_str()));

    manifest.patch(Vec::new()).unwrap();
    let before = manifest.census();
    let steady = publish(&manifest, Some(&support));
    assert_eq!(carrier(&steady, layers_key).as_deref(), Some(manifest.lane()));
    assert!(carrier(&steady, content_key).is_none());
    let asked = support.with_content_pushed("scene", [current.as_str(), old.as_str()]);
    let requests = WindowResourceRequests { requests: &asked, ..support };
    let explicit = publish(&manifest, Some(&requests));
    let frames = carrier(&explicit, content_key).unwrap();
    assert!(frames.contains(manifest.inline().as_str()));
    assert!(frames.contains(" gone\n"));
    assert_eq!(carrier(&explicit, layers_key).as_deref(), Some(manifest.lane()));
    let plain = publish(&manifest, None);
    assert_eq!(carrier(&plain, layers_key).as_deref(), Some(manifest.inline().as_str()));
    assert!(carrier(&plain, content_key).is_none());
    assert_eq!(manifest.census(), before);
}
