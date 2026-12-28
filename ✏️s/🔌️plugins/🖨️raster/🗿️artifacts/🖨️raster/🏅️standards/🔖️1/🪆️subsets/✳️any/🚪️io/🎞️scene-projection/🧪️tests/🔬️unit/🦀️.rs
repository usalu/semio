use super::*;
use semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_document;
use semio_plugin::{BuiltNode, TreeWindowRequest, WindowResourceRequests};
use semio_ui_contract::window_resource::{WindowResource, WindowResourcePage, WINDOW_RESOURCE_CONTENT_BODY_KEY, WINDOW_RESOURCE_SCENE_SUPPORT_KEY};

const ASSETS_LANE: &str = "framework.scene.paint2d.assets";

fn carried(node: &BuiltNode, out: &mut String) {
    if let semio_ui_contract::Component::Text(text) = &node.component { out.push_str(&text.packed_payload()); }
    for child in node.children.iter() { carried(child, out); }
}

fn carrier(surface: &BuiltNode, key: &str) -> Option<String> {
    surface.children.iter().find(|node| node.key.as_str() == key).map(|node| {
        let mut text = String::new();
        carried(node, &mut text);
        text
    })
}

fn support(body: &str) -> TreeWindowRequest {
    TreeWindowRequest { body_key: body.into(), node_key: WINDOW_RESOURCE_SCENE_SUPPORT_KEY.into(), open: None, offset: 1, rows: 0 }
}

fn content_request(window: &str, surface: &str, part: &str) -> TreeWindowRequest {
    let (digest, bytes) = part.split_once('.').unwrap();
    let resource = WindowResource { owner: WindowResource::owner_digest(window, &format!("{surface}/{WINDOW_RESOURCE_CONTENT_BODY_KEY}")), digest: u64::from_str_radix(digest, 16).unwrap(), bytes: bytes.parse().unwrap() };
    TreeWindowRequest { body_key: surface.into(), node_key: resource.request_key(), open: None, offset: 1, rows: 1 }
}

/// 🧾️ The content frames of a surface as `(reference part, page text)`; a `gone` frame has no text.
fn frames(surface: &BuiltNode) -> Vec<(String, Option<String>)> {
    let text = carrier(surface, WINDOW_RESOURCE_CONTENT_BODY_KEY).unwrap_or_default();
    let mut rest = text.as_str();
    let mut frames = Vec::new();
    while let Some((header, after)) = rest.split_once('\n') {
        let (key, length) = header.split_once(' ').unwrap();
        if length == "gone" {
            let resource = WindowResource::parse_request_key(key).unwrap();
            frames.push((format!("{:016x}.{}", resource.digest, resource.bytes), None));
            rest = after;
            continue;
        }
        let resource = WindowResourcePage::parse(key).unwrap().resource;
        let (page, next) = after.split_at(length.parse().unwrap());
        frames.push((format!("{:016x}.{}", resource.digest, resource.bytes), Some(page.to_owned())));
        rest = next;
    }
    frames
}

fn solid_images(fixture: &serde_json::Value) -> BTreeMap<&str, Arc<SemioImageSnapshot>> {
    fixture["images"].as_object().unwrap().iter().map(|(name, row)| {
        let (width, height) = (row["width"].as_u64().unwrap() as u32, row["height"].as_u64().unwrap() as u32);
        let pixel: Vec<u8> = row["rgba"].as_array().unwrap().iter().map(|channel| channel.as_u64().unwrap() as u8).collect();
        (name.as_str(), Arc::new(semio_s_artifact_raster_raster_model::semio_image_from_rgba8(width, height, pixel.repeat((width * height) as usize))))
    }).collect()
}

/// 🧱️ One pixel layer per asset of `case`, those it names `hidden` invisible and the one it names `moved` shifted.
fn layered_document(images: &BTreeMap<&str, Arc<SemioImageSnapshot>>, case: &serde_json::Value) -> RasterSnapshot {
    let mut document = empty_raster_document();
    for (asset_id, image) in case["assets"].as_object().unwrap() {
        let image = images[image.as_str().unwrap()].clone();
        let handle = semio_s_artifact_raster_raster_model::image_content_child_handle(asset_id, &image).with_local_owner(image);
        assert!(document.assets.insert(asset_id.clone(), handle).is_ok());
        let visible = !case["hidden"].as_array().is_some_and(|hidden| hidden.iter().any(|name| name == asset_id.as_str()));
        let x = if case["moved"].as_str() == Some(asset_id) { 7.0 } else { 0.0 };
        document.layers.push(semio_s_artifact_raster_raster_model::RasterLayerNode::Pixel { id: asset_id.clone(), name: asset_id.clone(), visible, locked: false, clipping: false, opacity: 1.0, blend_mode: semio_s_artifact_raster_raster_model::RasterBlendMode::Normal, transform: semio_s_artifact_raster_raster_model::RasterTransform { x, ..Default::default() }, mask: None, width: Some(2), height: Some(2), image_key: Some(asset_id.clone()), content: None, style: None });
    }
    document
}

/// 🗒️ The window remembers a bounded number of published images, so only a forgotten one is sent again.
#[test]
fn a_pending_image_keeps_its_entry_without_data() {
    let image = Arc::new(semio_s_artifact_raster_raster_model::semio_image_from_rgba8(1, 1, vec![255; 4]));
    let shown = semio_s_artifact_raster_raster_model::image_content_child_handle("present", &image).with_local_owner(image.clone());
    let absent = semio_s_artifact_raster_raster_model::image_content_child_handle("pending", &image);
    let digest = absent.child_id.clone();
    let mut document = empty_raster_document();
    assert!(document.assets.insert("present".into(), shown).is_ok());
    assert!(document.assets.insert("pending".into(), absent).is_ok());
    let lane: serde_json::Value = serde_json::from_str(&assets_json_from_document(&document)).expect("a lane");
    assert_eq!(lane["pending"], serde_json::json!({"digest": digest, "mime": "image/png", "pending": true}));
    assert!(lane["present"]["data"].is_string() && lane["present"].get("pending").is_none());
}

#[test]
fn the_published_memory_is_bounded() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📮️content-publication/🔣️.json")).unwrap();
    assert_eq!(fixture["remembered"].as_u64().unwrap() as usize, REMEMBERED_IMAGES);
    let memory = &fixture["memory"];
    let mut published = std::collections::VecDeque::new();
    for (shown, fresh) in memory["publications"].as_array().unwrap().iter().zip(memory["fresh"].as_array().unwrap()) {
        let shown = shown.as_array().unwrap().iter().map(|digest| digest.as_str().unwrap()).collect();
        let sent = remember(&mut published, &shown, memory["capacity"].as_u64().unwrap() as usize);
        assert_eq!(sent.into_iter().collect::<Vec<_>>(), fresh.as_array().unwrap().iter().map(|digest| digest.as_str().unwrap()).collect::<Vec<_>>());
    }
}

/// 👀️ Unasked images arrive visible layers first and hidden ones last.
#[test]
fn hidden_layers_are_pushed_last() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📮️content-publication/🔣️.json")).unwrap();
    let case = &fixture["hiddenLast"];
    let images = solid_images(&fixture);
    let document = layered_document(&images, case);
    let asked = [support("hidden-last")];
    let requests = WindowResourceRequests { window_id: "hidden-last", body_key: "hidden-last", requests: &asked };
    let surface = publish_raster_scene("hidden-last", raster_readonly_spine(&document, "viewer"), &document, "Canvas", "too large", Some(&requests)).unwrap();
    let lane: serde_json::Value = serde_json::from_str(&carrier(&surface, ASSETS_LANE).unwrap()).unwrap();
    let order: Vec<&str> = case["order"].as_array().unwrap().iter().map(|asset| lane[asset.as_str().unwrap()]["content"].as_str().unwrap()).collect();
    assert_eq!(frames(&surface).iter().map(|(part, _)| part.as_str()).collect::<Vec<_>>(), order);
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(document);
}

/// 📮️ Replays the shared edit sequence: an edit that keeps every image names the same content and sends no image byte,
/// a painted layer sends its own image only, every named image is answered on request and any other receiver gets it inline.
#[test]
fn images_travel_by_content_and_only_new_ones_unasked() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📮️content-publication/🔣️.json")).unwrap();
    let (window, surface_id) = (fixture["window"].as_str().unwrap(), fixture["surface"].as_str().unwrap());
    let images = solid_images(&fixture);
    let mut references = BTreeMap::<String, String>::new();
    for step in fixture["steps"].as_array().unwrap() {
        let name = step["name"].as_str().unwrap();
        let document = layered_document(&images, step);
        let publish = |requests: Option<&WindowResourceRequests<'_>>| publish_raster_scene(surface_id, raster_readonly_spine(&document, "viewer"), &document, "Canvas", "too large", requests).unwrap();
        let asked = [support(surface_id)];
        let published = publish(Some(&WindowResourceRequests { window_id: window, body_key: surface_id, requests: &asked }));
        let lane: serde_json::Value = serde_json::from_str(&carrier(&published, ASSETS_LANE).unwrap()).unwrap();
        let inline: serde_json::Value = serde_json::from_str(&assets_json_from_document(&document)).unwrap();
        let sent = frames(&published);
        let mut pushed = Vec::new();
        for (asset_id, image) in step["assets"].as_object().unwrap() {
            let entry = &lane[asset_id];
            assert!(entry.get("data").is_none(), "{name}");
            let content = entry["content"].as_str().unwrap().to_owned();
            assert_eq!(references.entry(image.as_str().unwrap().to_owned()).or_insert_with(|| content.clone()), &content, "{name}");
            if sent.iter().any(|(part, _)| *part == content) { pushed.push(asset_id.as_str()); }
        }
        assert_eq!(pushed, step["pushed"].as_array().unwrap().iter().map(|asset| asset.as_str().unwrap()).collect::<Vec<_>>(), "{name}");
        assert_eq!(sent.len(), pushed.len(), "{name}");
        let mut asked = vec![support(surface_id)];
        for asset_id in step["assets"].as_object().unwrap().keys() { asked.push(content_request(window, surface_id, lane[asset_id]["content"].as_str().unwrap())); }
        asked.push(content_request(window, surface_id, fixture["unknownReference"].as_str().unwrap()));
        let answered = frames(&publish(Some(&WindowResourceRequests { window_id: window, body_key: surface_id, requests: &asked })));
        for asset_id in step["assets"].as_object().unwrap().keys() {
            let content = lane[asset_id]["content"].as_str().unwrap();
            let page = answered.iter().find(|(part, _)| part == content).and_then(|(_, page)| page.as_deref()).unwrap();
            assert_eq!(serde_json::from_str::<serde_json::Value>(page).unwrap(), inline[asset_id]["data"], "{name}");
        }
        assert!(answered.iter().any(|(part, page)| part == fixture["unknownReference"].as_str().unwrap() && page.is_none()), "{name}");
        let plain = publish(None);
        assert_eq!(carrier(&plain, ASSETS_LANE).unwrap(), assets_json_from_document(&document), "{name}");
        assert!(carrier(&plain, WINDOW_RESOURCE_CONTENT_BODY_KEY).is_none(), "{name}");
        semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(document);
    }
}

/// 🚚️ Replays the shared edit sequence: every image is encoded once while the history owns it, and the manifest names it by one digest.
#[test]
fn an_unchanged_image_is_encoded_once_across_an_edit_sequence() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../../../🧰️framework/🔨️modules/🗺️surface/🎨️paint/🧪️tests/🧫️fixtures/🚚️asset-transport/🔣️.json")).unwrap();
    let images: BTreeMap<String, Arc<SemioImageSnapshot>> = fixture["images"].as_object().unwrap().iter().map(|(name, row)| {
        let (width, height) = (row["width"].as_u64().unwrap() as u32, row["height"].as_u64().unwrap() as u32);
        let pixel: Vec<u8> = row["rgba"].as_array().unwrap().iter().map(|channel| channel.as_u64().unwrap() as u8).collect();
        (name.clone(), Arc::new(semio_s_artifact_raster_raster_model::semio_image_from_rgba8(width, height, pixel.repeat((width * height) as usize))))
    }).collect();
    let mut history = Vec::new();
    let mut digests = BTreeMap::<String, String>::new();
    for step in fixture["steps"].as_array().unwrap() {
        let name = step["name"].as_str().unwrap();
        let mut document = empty_raster_document();
        for (asset_id, image) in step["assets"].as_object().unwrap() {
            let image = images[image.as_str().unwrap()].clone();
            let handle = semio_s_artifact_raster_raster_model::image_content_child_handle(asset_id, &image).with_local_owner(image);
            assert!(document.assets.insert(asset_id.clone(), handle).is_ok(), "{name}");
        }
        let encodes = scene_image_census().0;
        let manifest: serde_json::Value = serde_json::from_str(&assets_json_from_document(&document)).unwrap();
        history.push(document);
        assert_eq!(scene_image_census().0 - encodes, step["encodes"].as_u64().unwrap() as usize, "{name}");
        assert_eq!(manifest.as_object().unwrap().len(), step["assets"].as_object().unwrap().len(), "{name}");
        for (asset_id, image) in step["assets"].as_object().unwrap() {
            let entry = &manifest[asset_id];
            let digest = entry["digest"].as_str().unwrap();
            assert_eq!(digests.entry(image.as_str().unwrap().to_owned()).or_insert_with(|| digest.to_owned()), digest, "{name}");
            assert_eq!(entry["width"].as_u64().unwrap(), u64::from(images[image.as_str().unwrap()].width), "{name}");
            assert!(entry["mime"].as_str().unwrap().starts_with("image/"), "{name}");
            assert!(!entry["data"].as_str().unwrap().is_empty(), "{name}");
        }
    }
    for document in history {
        semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(document);
    }
}

/// ♻️ An image no snapshot owns any more leaves the encoding memo.
#[test]
fn a_dropped_image_releases_its_encoding() {
    let mut document = empty_raster_document();
    let image = Arc::new(semio_s_artifact_raster_raster_model::semio_image_from_rgba8(1, 1, vec![1, 2, 3, 255]));
    let handle = semio_s_artifact_raster_raster_model::image_content_child_handle("only", &image).with_local_owner(image);
    assert!(document.assets.insert("only".to_owned(), handle).is_ok());
    assets_json_from_document(&document);
    assert_eq!(scene_image_census().1, 1);
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(document);
    let empty = empty_raster_document();
    assert_eq!(assets_json_from_document(&empty), "{}");
    assert_eq!(scene_image_census().1, 0);
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(empty);
}

/// 🧺️ Encodings the latest projection does not name leave oldest first once they exceed the budget.
#[test]
fn idle_encodings_leave_oldest_first() {
    let image = Arc::new(semio_s_artifact_raster_raster_model::semio_image_from_rgba8(1, 1, vec![1, 2, 3, 255]));
    let mut memo = BTreeMap::new();
    for (digest, used) in [("oldest", 1u64), ("older", 2), ("shown", 3)] {
        memo.insert(digest.to_owned(), EncodedImage { owner: Arc::downgrade(&image), data: "12345678".into(), reference: String::new(), used });
    }
    evict(&mut memo, 3, 8);
    assert_eq!(memo.keys().map(String::as_str).collect::<Vec<_>>(), ["older", "shown"]);
    evict(&mut memo, 3, 0);
    assert_eq!(memo.keys().map(String::as_str).collect::<Vec<_>>(), ["shown"]);
}

/// ⏱️ What one render costs with twenty 1500×1500 layers. Run in release:
/// `cargo test --release -p semio-s-artifact-raster-raster-io -- --ignored --nocapture render_cost`
#[test]
#[ignore = "a measurement, not a law"]
fn render_cost_with_twenty_layers() {
    use semio_ui_scene::{scene_lane_hash, SceneDoc};
    const LAYERS: u32 = 20;
    const SIDE: u32 = 1500;
    let image = |seed: u32| {
        let pixels: Vec<u8> = (0..SIDE * SIDE).flat_map(|index| {
            let (x, y) = (index % SIDE, index / SIDE);
            let noise = index.wrapping_mul(2_654_435_761).wrapping_add(seed) >> 29;
            [((x + seed * 13) / 6 + noise) as u8, ((y + seed * 7) / 6 + noise) as u8, ((x + y) / 12) as u8, 255]
        }).collect();
        Arc::new(semio_s_artifact_raster_raster_model::semio_image_from_rgba8(SIDE, SIDE, pixels))
    };
    let document = |images: &[Arc<SemioImageSnapshot>]| {
        let mut document = empty_raster_document();
        for (index, image) in images.iter().enumerate() {
            let id = format!("layer-{index}");
            let handle = semio_s_artifact_raster_raster_model::image_content_child_handle(&id, image).with_local_owner(image.clone());
            assert!(document.assets.insert(id, handle).is_ok());
        }
        document
    };
    let mut images: Vec<_> = (0..LAYERS).map(image).collect();
    let timed = |name: &str, document: &RasterSnapshot| {
        let encodes = scene_image_census().0;
        let start = std::time::Instant::now();
        let scene = raster_readonly_scene(document, "viewer");
        let projected = start.elapsed();
        let bytes = scene.assets_json.len();
        let start = std::time::Instant::now();
        std::hint::black_box(scene_lane_hash(&scene.assets_json));
        let hashed = start.elapsed();
        let start = std::time::Instant::now();
        std::hint::black_box(scene.split_lanes());
        let split = start.elapsed();
        println!("{name} inline: {} images encoded, assets {bytes} bytes, projection {projected:?}, lane hash {hashed:?}, lane split {split:?}", scene_image_census().0 - encodes);
        let asked = [support("cost")];
        let requests = WindowResourceRequests { window_id: "cost", body_key: "cost", requests: &asked };
        let start = std::time::Instant::now();
        let surface = publish_raster_scene("cost", raster_readonly_spine(document, "viewer"), document, "Canvas", "too large", Some(&requests)).unwrap();
        let published = start.elapsed();
        let lane = carrier(&surface, ASSETS_LANE).unwrap().len();
        let images = carrier(&surface, WINDOW_RESOURCE_CONTENT_BODY_KEY).map_or(0, |text| text.len());
        println!("{name} by content: assets {lane} bytes, image bytes {images}, publication {published:?}");
    };
    let first = document(&images);
    timed("first render", &first);
    timed("camera move", &first);
    images[0] = image(LAYERS);
    let stroked = document(&images);
    timed("one stroke tick", &stroked);
    timed("camera move after it", &stroked);
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(first);
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(stroked);
}
