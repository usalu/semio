use super::*;

fn nodes(node: &BuiltNode) -> usize { 1 + node.children.iter().map(nodes).sum::<usize>() }
fn payload(node: &BuiltNode, out: &mut String) {
    if let Component::Text(text) = &node.component { out.push_str(&text.packed_payload()); }
    for child in node.children.iter() { payload(child, out); }
}

fn leaf_keys<'a>(node: &'a BuiltNode, keys: &mut Vec<&'a str>) {
    if matches!(&node.component, Component::Text(_)) {
        keys.push(node.key.as_str());
    }
    for child in node.children.iter() { leaf_keys(child, keys); }
}

fn assert_sealed_page(page: &BuiltNode) {
    let mut keys = Vec::new();
    leaf_keys(page, &mut keys);
    let last = format!("{}{}", window_resource::WINDOW_RESOURCE_SCENE_PAGE_SEAL_PREFIX, keys.len());
    assert_eq!(keys.last().copied(), Some(last.as_str()));
    assert_eq!(keys.iter().filter(|key| key.starts_with(window_resource::WINDOW_RESOURCE_SCENE_PAGE_SEAL_PREFIX)).count(), 1);
}

#[test]
fn scene_pages_are_bounded_segmented_and_requested_by_revision() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let source = format!("{}{}", "x".repeat(fixture["prefixBytes"].as_u64().unwrap() as usize), fixture["suffix"].as_str().unwrap());
    let scene = semio_ui_scene::World3dScene::base("{}".into(), source.clone(), "[]".into(), "{}".into());
    let requests = WindowResourceRequests { window_id: "window", body_key: "body", requests: &[] };
    let surface = scene_surface_with_resources("scene", SurfaceKind::World3d, scene.clone(), "Scene", None, &requests).unwrap();
    assert!(nodes(&surface) <= TREE_WINDOW_BODY_NODE_BUDGET);
    for key in ["framework.scene.world3d.instances", "framework.scene.world3d.selection"] {
        let small = surface.children.iter().find(|node| node.key.as_str() == key).unwrap();
        let mut text = String::new();
        payload(small, &mut text);
        assert!(!text.is_empty());
        assert!(small.children.iter().all(|node| window_resource::WindowResourcePage::parse(node.key.as_str()).is_none()));
    }
    let lane = surface.children.iter().find(|node| node.key.as_str() == "framework.scene.world3d.meshes").unwrap();
    assert_eq!(lane.children.len(), fixture["segments"].as_u64().unwrap() as usize);
    let first = window_resource::WindowResourcePage::parse(lane.children[0].key.as_str()).unwrap();
    let second = window_resource::WindowResourcePage::parse(lane.children[1].key.as_str()).unwrap();
    assert!(first.resource.matches_owner("window", "scene/framework.scene.world3d.meshes/0"));
    assert!(second.resource.matches_owner("window", "scene/framework.scene.world3d.meshes/1"));
    assert!(!lane.children[0].children.is_empty());
    assert_sealed_page(&lane.children[0]);
    assert!(lane.children[1].children.is_empty());
    assert_eq!(first.resource.bytes as usize + second.resource.bytes as usize, source.len());
    let requested = semio_framework::TreeWindowRequest { body_key: "body".into(), node_key: second.resource.request_key(), open: None, offset: 1, rows: 1 };
    let selected = scene_surface_with_resources("scene", SurfaceKind::World3d, scene.clone(), "Scene", None, &WindowResourceRequests { window_id: "window", body_key: "body", requests: &[requested] }).unwrap();
    let lane = selected.children.iter().find(|node| node.key.as_str() == "framework.scene.world3d.meshes").unwrap();
    assert!(lane.children[0].children.is_empty());
    assert!(!lane.children[1].children.is_empty());
    assert_sealed_page(&lane.children[1]);
    assert!(nodes(&selected) <= TREE_WINDOW_BODY_NODE_BUDGET);
    let mut assembled = String::new();
    for resource in [first.resource, second.resource] {
        let mut reader = window_resource::WindowResourceReader::new(resource);
        while let Some(index) = reader.next() {
            let request = semio_framework::TreeWindowRequest { body_key: "body".into(), node_key: resource.request_key(), open: None, offset: index, rows: 1 };
            let page_surface = scene_surface_with_resources("scene", SurfaceKind::World3d, scene.clone(), "Scene", None, &WindowResourceRequests { window_id: "window", body_key: "body", requests: &[request] }).unwrap();
            let lane = page_surface.children.iter().find(|node| node.key.as_str() == "framework.scene.world3d.meshes").unwrap();
            let page_node = lane.children.iter().find(|node| window_resource::WindowResourcePage::parse(node.key.as_str()).is_some_and(|page| page.resource == resource)).unwrap();
            assert_sealed_page(page_node);
            let mut text = String::new();
            payload(page_node, &mut text);
            reader.accept(window_resource::WindowResourcePage::parse(page_node.key.as_str()).unwrap(), &text).unwrap();
        }
        assembled.push_str(reader.complete().unwrap());
    }
    assert_eq!(assembled, source);
}


#[test]
fn medium_scene_lanes_share_one_page_of_inline_credit() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let law = &fixture["mediumLanes"];
    let length = law["bytesEach"].as_u64().unwrap() as usize;
    let meshes = law["meshByte"].as_str().unwrap().repeat(length);
    let instances = law["instanceByte"].as_str().unwrap().repeat(length);
    let page_nodes = WindowResourceRequests::image_page_nodes();
    let mesh_nodes = paged_text_carrier_nodes(&meshes);
    let instance_nodes = paged_text_carrier_nodes(&instances);
    assert!(mesh_nodes + instance_nodes + page_nodes < TREE_WINDOW_BODY_NODE_BUDGET);
    assert!(mesh_nodes - 2 > page_nodes * law["maximumInlinePageCredits"].as_u64().unwrap() as usize);
    assert!(instance_nodes - 2 > page_nodes * law["maximumInlinePageCredits"].as_u64().unwrap() as usize);
    let scene = semio_ui_scene::World3dScene::base("{}".into(), meshes.clone(), instances.clone(), "{}".into());
    let requests = WindowResourceRequests { window_id: "window", body_key: "body", requests: &[] };
    let first = scene_surface_with_resources("scene", SurfaceKind::World3d, scene.clone(), "Scene", None, &requests).unwrap();
    assert!(nodes(&first) <= TREE_WINDOW_BODY_NODE_BUDGET);
    let keys = ["framework.scene.world3d.meshes", "framework.scene.world3d.instances"];
    let mut resources = Vec::new();
    for key in keys {
        let lane = first.children.iter().find(|node| node.key.as_str() == key).unwrap();
        assert_eq!(lane.children.len(), 1);
        resources.push(window_resource::WindowResourcePage::parse(lane.children[0].key.as_str()).expect("medium lane uses a page descriptor").resource);
    }
    let active = first.children.iter().filter(|lane| keys.contains(&lane.key.as_str())).flat_map(|lane| lane.children.iter()).filter(|marker| !marker.children.is_empty()).count();
    assert_eq!(active, 1);
    for (key, resource, expected) in [(keys[0], resources[0], &meshes), (keys[1], resources[1], &instances)] {
        let mut reader = window_resource::WindowResourceReader::new(resource);
        while let Some(index) = reader.next() {
            let request = semio_framework::TreeWindowRequest { body_key: "body".into(), node_key: resource.request_key(), open: None, offset: index, rows: 1 };
            let page_surface = scene_surface_with_resources("scene", SurfaceKind::World3d, scene.clone(), "Scene", None, &WindowResourceRequests { window_id: "window", body_key: "body", requests: &[request] }).unwrap();
            assert!(nodes(&page_surface) <= TREE_WINDOW_BODY_NODE_BUDGET);
            let active = page_surface.children.iter().filter(|lane| keys.contains(&lane.key.as_str())).flat_map(|lane| lane.children.iter()).filter(|marker| !marker.children.is_empty()).count();
            assert_eq!(active, 1);
            let lane = page_surface.children.iter().find(|node| node.key.as_str() == key).unwrap();
            let marker = &lane.children[0];
            let page = window_resource::WindowResourcePage::parse(marker.key.as_str()).unwrap();
            assert_eq!(page.index, index);
            let mut text = String::new(); payload(marker, &mut text);
            reader.accept(page, &text).unwrap();
        }
        assert_eq!(reader.complete(), Some(expected.as_str()));
    }
}

#[test]
fn canvas_layers_reassemble_from_bounded_resource_pages() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("canvas.json")).unwrap();
    let text = fixture["text"].as_str().unwrap().repeat(fixture["repetitions"].as_u64().unwrap() as usize);
    let source = serde_json::json!([{"type": "text", "text": text}]).to_string();
    let scene = semio_ui_scene::Canvas2dScene::base(12.0, -8.0, 1.5, source.clone());
    let requests = WindowResourceRequests { window_id: "window", body_key: "body", requests: &[] };
    let surface = scene_surface_with_resources("scene", SurfaceKind::Canvas2d, scene.clone(), "Page", None, &requests).unwrap();
    assert!(nodes(&surface) <= TREE_WINDOW_BODY_NODE_BUDGET);
    let lane = surface.children.iter().find(|node| node.key.as_str() == "framework.scene.canvas2d.layers").unwrap();
    let resource = window_resource::WindowResourcePage::parse(lane.children[0].key.as_str()).unwrap().resource;
    assert!(resource.matches_owner("window", "scene/framework.scene.canvas2d.layers/0"));
    let mut reader = window_resource::WindowResourceReader::new(resource);
    while let Some(index) = reader.next() {
        let request = semio_framework::TreeWindowRequest { body_key: "body".into(), node_key: resource.request_key(), open: None, offset: index, rows: 1 };
        let surface = scene_surface_with_resources("scene", SurfaceKind::Canvas2d, scene.clone(), "Page", None, &WindowResourceRequests { window_id: "window", body_key: "body", requests: &[request] }).unwrap();
        assert!(nodes(&surface) <= TREE_WINDOW_BODY_NODE_BUDGET);
        let lane = surface.children.iter().find(|node| node.key.as_str() == "framework.scene.canvas2d.layers").unwrap();
        let marker = &lane.children[0];
        let mut text = String::new();
        payload(marker, &mut text);
        reader.accept(window_resource::WindowResourcePage::parse(marker.key.as_str()).unwrap(), &text).unwrap();
    }
    let result: serde_json::Value = serde_json::from_str(reader.complete().unwrap()).unwrap();
    assert_eq!(result[0]["text"], text);
    assert_eq!(reader.complete(), Some(source.as_str()));
}

fn shape(node: &BuiltNode) -> String {
    let mut text = String::new();
    payload(node, &mut text);
    format!("{}:{}:{}[{}]", node.key.as_str(), text.len(), text.bytes().fold(0u64, |hash, byte| hash.wrapping_mul(131).wrapping_add(u64::from(byte))), node.children.iter().map(shape).collect::<Vec<_>>().join(","))
}

#[test]
fn prepared_pages_publish_every_requested_page_like_a_fresh_split_and_refuse_foreign_owners() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("canvas.json")).unwrap();
    let text = fixture["text"].as_str().unwrap().repeat(fixture["repetitions"].as_u64().unwrap() as usize);
    let source = serde_json::json!([{"type": "text", "text": text}]).to_string();
    let scene = semio_ui_scene::Canvas2dScene::base(12.0, -8.0, 1.5, source);
    let pages = prepare_scene_pages("scene", scene.clone(), "window").unwrap();
    assert_eq!(pages.window_id(), "window");
    assert!(pages.payload_bytes() > window_resource::WINDOW_RESOURCE_PAGE_BYTES);
    let first = scene_surface_with_resources("scene", SurfaceKind::Canvas2d, scene.clone(), "Page", None, &WindowResourceRequests { window_id: "window", body_key: "body", requests: &[] }).unwrap();
    let lane = first.children.iter().find(|node| node.key.as_str() == "framework.scene.canvas2d.layers").unwrap();
    let resource = window_resource::WindowResourcePage::parse(lane.children[0].key.as_str()).unwrap().resource;
    assert!(resource.pages() > 1);
    for index in 1..=resource.pages() {
        let request = semio_framework::TreeWindowRequest { body_key: "body".into(), node_key: resource.request_key(), open: None, offset: index, rows: 1 };
        let requests = WindowResourceRequests { window_id: "window", body_key: "body", requests: &[request] };
        let fresh = scene_surface_with_resources("scene", SurfaceKind::Canvas2d, scene.clone(), "Page", Some("d"), &requests).unwrap();
        let reused = scene_surface_from_pages("scene", SurfaceKind::Canvas2d, &pages, "Page", Some("d"), &requests).unwrap();
        assert_eq!(shape(&fresh), shape(&reused), "page {index}");
    }
    let foreign_window = WindowResourceRequests { window_id: "other", body_key: "body", requests: &[] };
    assert!(scene_surface_from_pages("scene", SurfaceKind::Canvas2d, &pages, "Page", None, &foreign_window).is_err());
    assert!(scene_surface_from_pages("other", SurfaceKind::Canvas2d, &pages, "Page", None, &WindowResourceRequests { window_id: "window", body_key: "body", requests: &[] }).is_err());
}

#[test]
fn borrowed_canvas_pages_match_the_owned_reference_and_reject_bad_intervals() {
    struct Segment { start:usize, end:usize, digest:u64 }
    impl ScenePageSegment for Segment {
        fn start(&self)->usize{self.start} fn end(&self)->usize{self.end} fn digest(&self)->u64{self.digest}
    }
    let fixture:serde_json::Value=serde_json::from_str(include_str!("canvas.json")).unwrap();
    let text=fixture["text"].as_str().unwrap().repeat(fixture["repetitions"].as_u64().unwrap() as usize);
    let source=serde_json::json!([{"type":"text","text":text}]).to_string();
    let reference=semio_ui_scene::Canvas2dScene::base(12.0,-8.0,1.5,source.clone());
    let blank=||semio_ui_scene::Canvas2dScene::base(12.0,-8.0,1.5,"[]".into());
    let segment=Segment{start:0,end:source.len(),digest:window_resource::WindowResource::new("window","scene/framework.scene.canvas2d.layers/0",&source).unwrap().digest};
    let digest=u64::from_str_radix(&semio_ui_scene::scene_lane_hash(&source),16).unwrap();
    let requests=WindowResourceRequests{window_id:"window",body_key:"body",requests:&[]};
    let first=canvas2d_surface_from_borrowed_pages("scene",blank(),semio_ui_scene::Canvas2dSceneLane::Layers,&source,digest,std::slice::from_ref(&segment),"Page",None,&requests).unwrap();
    let lane=&first.children[0];
    let resource=window_resource::WindowResourcePage::parse(lane.children[0].key.as_str()).unwrap().resource;
    assert!(resource.matches_owner("window","scene/framework.scene.canvas2d.layers/0"));
    let mut reader=window_resource::WindowResourceReader::new(resource);
    while let Some(index)=reader.next(){
        let request=semio_framework::TreeWindowRequest{body_key:"body".into(),node_key:resource.request_key(),open:None,offset:index,rows:1};
        let requests=WindowResourceRequests{window_id:"window",body_key:"body",requests:&[request]};
        let actual=canvas2d_surface_from_borrowed_pages("scene",blank(),semio_ui_scene::Canvas2dSceneLane::Layers,&source,digest,std::slice::from_ref(&segment),"Page",None,&requests).unwrap();
        let expected=scene_surface_with_resources("scene",SurfaceKind::Canvas2d,reference.clone(),"Page",None,&requests).unwrap();
        assert_eq!(shape(&actual),shape(&expected));
        let node=&actual.children[0].children[0];assert_sealed_page(node);let mut text=String::new();payload(node,&mut text);
        reader.accept(window_resource::WindowResourcePage::parse(node.key.as_str()).unwrap(),&text).unwrap();
    }
    assert_eq!(reader.complete(),Some(source.as_str()));
    let stale = window_resource::WindowResourceAttempt { resource, generation: 1 };
    let retry = window_resource::WindowResourceAttempt { resource, generation: u32::MAX };
    let request = |attempt: window_resource::WindowResourceAttempt, offset| semio_framework::TreeWindowRequest {
        body_key: "body".into(), node_key: attempt.request_key(), open: None, offset, rows: 1,
    };
    let retry_requests = [request(stale, 1), request(retry, 2)];
    let retried = WindowResourceRequests { window_id: "window", body_key: "body", requests: &retry_requests };
    let actual = canvas2d_surface_from_borrowed_pages("scene", blank(), semio_ui_scene::Canvas2dSceneLane::Layers, &source, digest, std::slice::from_ref(&segment), "Page", None, &retried).unwrap();
    let expected = scene_surface_with_resources("scene", SurfaceKind::Canvas2d, reference.clone(), "Page", None, &retried).unwrap();
    assert_eq!(shape(&actual), shape(&expected));
    let node = &actual.children[0].children[0];
    assert_sealed_page(node);
    let (attempt, page) = window_resource::WindowResourceAttempt::parse_page_key(node.key.as_str()).unwrap();
    assert_eq!((attempt, page.index), (retry, 2));
    assert!(window_resource::WindowResourcePage::parse(node.key.as_str()).is_none());
    let mut text = String::new();
    payload(node, &mut text);
    assert_eq!(page.text(&source), Some(text.as_str()));
    let largest = window_resource::WindowResource { bytes: window_resource::WINDOW_RESOURCE_MAX_BYTES as u32, ..resource };
    let largest_retry = window_resource::WindowResourceAttempt { resource: largest, generation: u32::MAX };
    assert!(column().try_id(largest_retry.page_key(largest.pages())).is_ok());
    let bad=Segment{start:1,end:source.len(),digest:segment.digest};
    assert!(canvas2d_surface_from_borrowed_pages("scene",blank(),semio_ui_scene::Canvas2dSceneLane::Layers,&source,digest,&[bad],"Page",None,&requests).is_err());
    let foreign=WindowResourceRequests{window_id:"other",body_key:"body",requests:&[]};
    let other=canvas2d_surface_from_borrowed_pages("scene",blank(),semio_ui_scene::Canvas2dSceneLane::Layers,&source,digest,&[segment],"Page",None,&foreign).unwrap();
    let other=window_resource::WindowResourcePage::parse(other.children[0].children[0].key.as_str()).unwrap().resource;
    assert_ne!(other,resource);
}

#[test]
fn addressed_raster_pages_keep_the_same_inline_layers_and_scene_manifest() {
    struct Segment { bytes: usize, digest: u64 }
    impl ScenePageSegment for Segment {
        fn start(&self) -> usize { 0 }
        fn end(&self) -> usize { self.bytes }
        fn digest(&self) -> u64 { self.digest }
    }
    let fixture: serde_json::Value = serde_json::from_str(include_str!("canvas.json")).unwrap();
    let id = fixture["rasterAssetId"].as_str().unwrap();
    let layers = serde_json::json!([{"id":"layer","image":{"assetId":id}}]).to_string();
    let text = fixture["text"].as_str().unwrap().repeat(fixture["repetitions"].as_u64().unwrap() as usize);
    let source = serde_json::json!([[id,text]]).to_string();
    let lane = semio_ui_scene::Canvas2dSceneLane::RasterSources;
    let resource = window_resource::WindowResource::new("window", "scene/framework.scene.canvas2d.rasterSources/0", &source).unwrap();
    let segment = Segment { bytes: source.len(), digest: resource.digest };
    let digest = u64::from_str_radix(&semio_ui_scene::scene_lane_hash(&source), 16).unwrap();
    let mut reader = window_resource::WindowResourceReader::new(resource);
    while let Some(index) = reader.next() {
        let request = semio_framework::TreeWindowRequest { body_key:"body".into(), node_key:resource.request_key(), open:None, offset:index, rows:1 };
        let requests = WindowResourceRequests { window_id:"window", body_key:"body", requests:&[request] };
        let scene = semio_ui_scene::Canvas2dScene::base(0.0, 0.0, 1.0, layers.clone());
        let sealed = canvas2d_surface_from_borrowed_pages("scene", scene, lane, &source, digest, std::slice::from_ref(&segment), "Drawing", None, &requests).unwrap();
        assert!(nodes(&sealed) <= TREE_WINDOW_BODY_NODE_BUDGET);
        let Component::Surface(props) = &sealed.component else { panic!("expected scene surface") };
        let spine: semio_ui_scene::Canvas2dScene = semio_ui_scene::decode(props).unwrap();
        assert_eq!(spine.layers_json, "[]");
        assert!(spine.raster_sources_json.is_none());
        assert_eq!(spine.lanes.iter().map(|lane| lane.lane.as_str()).collect::<Vec<_>>(), ["layers","rasterSources"]);
        assert_eq!(spine.lanes[1].bytes as usize, source.len());
        assert_eq!(spine.lanes[1].hash, format!("{digest:016x}"));
        let mut inline = String::new();
        payload(&sealed.children[0], &mut inline);
        assert_eq!(inline, layers);
        let active = &sealed.children[1].children[0];
        let mut page = String::new();
        payload(active, &mut page);
        reader.accept(window_resource::WindowResourcePage::parse(active.key.as_str()).unwrap(), &page).unwrap();
    }
    let assembled: Vec<(String, String)> = serde_json::from_str(reader.complete().unwrap()).unwrap();
    assert_eq!(assembled, [(id.to_string(), text)]);
}

#[test]
fn text_editor_resource_pages_reconstruct_the_complete_draft() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let law = &fixture["textDraft"];
    let unit = law["unit"].as_str().unwrap();
    let repeat = law["repeat"].as_u64().unwrap() as usize;
    let suffix = law["suffix"].as_str().unwrap();
    let source = format!("{}{suffix}", unit.repeat(repeat));
    let mut scene = semio_ui_scene::TextEditorScene::base(source.clone(), Some("json".into()), None);
    scene.settings_json = Some(r#"{"commit":"explicit"}"#.into());
    let pages = prepare_scene_pages("scene", scene.clone(), "window").unwrap();
    let render = |requests: &[semio_framework::TreeWindowRequest]| {
        let window = WindowResourceRequests { window_id: "window", body_key: "body", requests };
        let surface = scene_surface_from_pages("scene", SurfaceKind::TextEditor, &pages, "Source", None, &window).unwrap();
        assert!(nodes(&surface) <= TREE_WINDOW_BODY_NODE_BUDGET);
        surface
    };
    let initial = render(&[]);
    let Component::Surface(props) = &initial.component else { panic!("expected scene surface") };
    let spine: semio_ui_scene::TextEditorScene = semio_ui_scene::decode(props).unwrap();
    assert_eq!(spine.settings_json, scene.settings_json);
    assert_eq!(spine.lanes[0].bytes as usize, source.len());
    let lane = &initial.children[0];
    assert_eq!(lane.key.as_str(), "framework.scene.text.buffer");
    assert!(!lane.children.is_empty());
    let mut assembled = String::new();
    for segment in lane.children.iter() {
        let resource = window_resource::WindowResourcePage::parse(segment.key.as_str()).unwrap().resource;
        let mut reader = window_resource::WindowResourceReader::new(resource);
        while let Some(index) = reader.next() {
            let request = semio_framework::TreeWindowRequest { body_key: "body".into(), node_key: resource.request_key(), open: None, offset: index, rows: 1 };
            let surface = render(&[request]);
            let (page, carrier) = surface.children[0].children.iter()
                .filter_map(|node| window_resource::WindowResourcePage::parse(node.key.as_str()).map(|page| (page, node)))
                .find(|(page, _)| page.resource == resource).unwrap();
            let mut text = String::new();
            payload(carrier, &mut text);
            reader.accept(page, &text).unwrap();
        }
        assembled.push_str(reader.complete().unwrap());
    }
    assert_eq!(assembled, source);
}

#[test]
fn kept_pages_are_built_once_per_window_and_key_and_dropped_before_their_successor() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🗃️scene-slots.json")).unwrap();
    let source = fixture["unit"].as_str().unwrap().repeat(fixture["repetitions"].as_u64().unwrap() as usize);
    let slots = std::cell::RefCell::new(ScenePageSlots::<u64, semio_ui_scene::World3dScene>::default());
    let mut builds = 0;
    for (step, render) in fixture["renders"].as_array().unwrap().iter().enumerate() {
        let window = render["window"].as_str().unwrap();
        let key = render["key"].as_u64();
        let pages = scene_pages_once(|act| act(&mut slots.borrow_mut()), window, key, || {
            assert!(!slots.borrow().slots.contains_key(window), "step {step}: the old pages are gone before the new ones are built");
            builds += 1;
            prepare_scene_pages("scene", semio_ui_scene::World3dScene::base("{}".into(), source.clone(), "[]".into(), "{}".into()), window)
        }).unwrap();
        assert_eq!(pages.window_id(), window, "step {step}");
        let census = slots.borrow().census();
        assert_eq!((census.built, census.reused), (render["built"].as_u64().unwrap(), render["reused"].as_u64().unwrap()), "step {step}");
        assert_eq!(slots.borrow().slots.contains_key(window), key.is_some(), "step {step}");
        let uncached = prepare_scene_pages("scene", semio_ui_scene::World3dScene::base("{}".into(), source.clone(), "[]".into(), "{}".into()), window).unwrap();
        assert_eq!(pages.lanes, uncached.lanes, "step {step}");
    }
    let keyless = fixture["renders"].as_array().unwrap().iter().filter(|render| render["key"].is_null()).count();
    assert_eq!(builds, slots.borrow().census().built as usize + keyless);
}

/// 🧊️ Law: a content receiver gets the lane with its references and each asked text in one publication, `gone` for an unheld key; any other receiver gets the text inline.
#[test]
fn shared_resource_survives_removal_of_another_reference() {
    let rules: serde_json::Value = serde_json::from_str(include_str!("shared-content.json")).unwrap();
    let prefix = rules["pageCharacter"].as_str().unwrap().repeat(window_resource::WINDOW_RESOURCE_MAX_BYTES);
    let first = format!("{prefix}{}", rules["suffixes"][0].as_str().unwrap());
    let second = format!("{prefix}{}", rules["suffixes"][1].as_str().unwrap());
    let mut content = SceneContent::<std::sync::Arc<str>>::default();
    let first_ref = content.insert(first.into()).unwrap();
    let second_ref = content.insert(second.clone().into()).unwrap();
    assert_eq!(content.insert(second.into()).unwrap(), second_ref);
    let shared = first_ref.split_once('+').unwrap().0;
    assert_eq!(second_ref.split_once('+').unwrap().0, shared);
    content.remove(&first_ref);
    assert_eq!(content.get(shared), Some(prefix.as_str()));
    assert_eq!(content.references().count(), 1);
    content.remove(&second_ref);
    assert!(content.is_empty());
    assert!(content.get(shared).is_none());
}

#[test]
fn scene_content_is_served_on_request_and_inlined_for_other_receivers() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../🔨️modules/🖱️ui/🧬️contract/🚚️window-resource/🧫️fixtures/🧊️content.json")).unwrap();
    let text = |name: &str| fixture["contents"][name].as_str().unwrap();
    let mut content = SceneContent::default();
    let keys: Vec<String> = ["wallA", "wallB"].iter().map(|name| content.insert(std::sync::Arc::from(text(name))).unwrap()).collect();
    for (name, value) in fixture["contents"].as_object().unwrap() {
        assert_eq!(window_resource::window_content_key(value.as_str().unwrap()), fixture["keys"][name].as_str().unwrap());
    }
    assert_eq!(format!("{:016x}", window_resource::WindowResource::owner_digest(fixture["window"].as_str().unwrap(), &format!("{}/{}", fixture["surface"].as_str().unwrap(), window_resource::WINDOW_RESOURCE_CONTENT_BODY_KEY))), fixture["owner"].as_str().unwrap());
    assert_eq!(keys[0], fixture["keys"]["wallA"].as_str().unwrap());
    let lane = format!("[{{\"id\":\"wallA\",\"content\":\"{}\"}},{{\"id\":\"wallB\",\"content\":\"{}\"}}]", keys[0], keys[1]);
    let surface_id = fixture["surface"].as_str().unwrap();
    let window = fixture["window"].as_str().unwrap();
    let scene = semio_ui_scene::World3dScene::base("{}".into(), lane.clone(), "[]".into(), "{}".into());
    let pages = prepare_scene_pages_with_content(surface_id, scene, content, window).unwrap();
    let owner = fixture["owner"].as_str().unwrap();
    let request = |key: &str| semio_framework::TreeWindowRequest { body_key: "body".into(), node_key: format!("framework.resource.v1.{owner}.{key}"), open: None, offset: 1, rows: 1 };
    let support = semio_framework::TreeWindowRequest { body_key: "body".into(), node_key: window_resource::WINDOW_RESOURCE_SCENE_SUPPORT_KEY.into(), open: None, offset: window_resource::WINDOW_RESOURCE_CONTENT_SUPPORT_OFFSET, rows: 0 };
    let gone = fixture["keys"]["wallC"].as_str().unwrap();
    let requests = [support, request(&keys[1]), request(gone)];
    let surface = scene_surface_from_pages(surface_id, SurfaceKind::World3d, &pages, "Scene", None, &WindowResourceRequests { window_id: window, body_key: "body", requests: &requests }).unwrap();
    let carrier = surface.children.iter().find(|node| node.key.as_str() == window_resource::WINDOW_RESOURCE_CONTENT_BODY_KEY).unwrap();
    let mut frames = String::new();
    payload(carrier, &mut frames);
    assert_eq!(frames, format!("framework.resource.v1.{owner}.{}.1 {}\n{}framework.resource.v1.{owner}.{gone} gone\n", keys[1], text("wallB").len(), text("wallB")));
    let plain = scene_surface_from_pages(surface_id, SurfaceKind::World3d, &pages, "Scene", None, &WindowResourceRequests { window_id: window, body_key: "body", requests: &[] }).unwrap();
    assert!(plain.children.iter().all(|node| node.key.as_str() != window_resource::WINDOW_RESOURCE_CONTENT_BODY_KEY));
    let meshes = plain.children.iter().find(|node| node.key.as_str() == "framework.scene.world3d.meshes").unwrap();
    let mut inline = String::new();
    payload(meshes, &mut inline);
    let entries: serde_json::Value = serde_json::from_str(&inline).unwrap();
    assert_eq!(entries[0]["data"], serde_json::from_str::<serde_json::Value>(text("wallA")).unwrap());
    assert!(entries[1].get("content").is_none());
}

#[test]
fn canvas_layer_carriers_are_keyed_by_record_chunk_so_an_edit_patches_few_leaves() {
    fn leaves(lane: &BuiltNode) -> Vec<(String, String)> {
        lane.children.iter().map(|leaf| { let mut text = String::new(); payload(leaf, &mut text); (leaf.key.as_str().to_owned(), text) }).collect()
    }
    fn joined(leaves: &[(String, String)]) -> String { leaves.iter().map(|(_, text)| text.as_str()).collect() }
    let records = |edited: usize| serde_json::Value::Array((0..400).map(|index| serde_json::json!({"id":format!("layer-{index}"),"label":"x".repeat(if index == edited { 90 } else { 60 })})).collect()).to_string();
    let publish = |layers: &str, overlay: &str| {
        let mut scene = semio_ui_scene::Canvas2dScene::base(0.0, 0.0, 1.0, layers.into());
        scene.overlay_layers_json = Some(overlay.into());
        let surface = scene_surface("scene", SurfaceKind::Canvas2d, &scene, "Drawing", None).unwrap();
        let lane = |key: &str| leaves(surface.children.iter().find(|node| node.key.as_str() == key).unwrap());
        (lane("framework.scene.canvas2d.layers"), lane("framework.scene.canvas2d.overlayLayers"))
    };
    let changed = |before: &[(String, String)], after: &[(String, String)]| after.iter().filter(|leaf| !before.contains(leaf)).count();
    let overlay = records(usize::MAX);
    let (still, still_overlay) = publish(&records(usize::MAX), &overlay);
    let (edited, edited_overlay) = publish(&records(200), &records(7));
    assert!(still.len() > 1, "a large picture is several leaves");
    assert_eq!(joined(&still), records(usize::MAX));
    assert_eq!(joined(&edited), records(200));
    assert!(changed(&still, &edited) <= 2, "one record patches the leaves around it");
    assert_eq!(joined(&still_overlay), semio_ui_scene::scene_overlay_wire(&overlay));
    assert_eq!(still_overlay[0].0, "h");
    assert!(changed(&still_overlay, &edited_overlay) <= 3, "the header and the leaves around one record");
    let keys = still.iter().map(|(key, _)| key.as_str()).collect::<std::collections::BTreeSet<_>>();
    assert_eq!(keys.len(), still.len(), "leaf keys are unique");
}

#[test]
fn prepared_canvas_geometry_keeps_the_same_resource_when_its_outline_changes() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("canvas.json")).unwrap();
    let cases: serde_json::Value = serde_json::from_str(include_str!("canvas-outline.json")).unwrap();
    let count = fixture["repetitions"].as_u64().unwrap() as usize;
    let layers = serde_json::json!([{"type": "text", "text": fixture["text"].as_str().unwrap().repeat(count)}]).to_string();
    let make = || semio_ui_scene::Canvas2dScene::base(0.0, 0.0, 1.0, layers.clone());
    let requests = WindowResourceRequests { window_id: "window", body_key: "body", requests: &[] };
    let pages = prepare_scene_pages("scene", make(), "window").unwrap();
    let geometry = |node: &BuiltNode| shape(node.children.iter().find(|child| child.key.as_str() == semio_ui_scene::Canvas2dSceneLane::Layers.body_key()).unwrap());
    let key = semio_ui_scene::Canvas2dSceneLane::SelectionOutline.body_key();
    let initial = canvas2d_surface_from_pages_with_outline("scene", &pages, "Section", None, None, &requests).unwrap();
    for case in cases["pages"].as_array().unwrap() {
        let text = case.to_string();
        let output = canvas2d_surface_from_pages_with_outline("scene", &pages, "Section", None, Some(&text), &requests).unwrap();
        assert_eq!(geometry(&initial), geometry(&output));
        let mut actual = String::new();
        payload(output.children.iter().find(|child| child.key.as_str() == key).unwrap(), &mut actual);
        assert_eq!(actual, text);
        assert!(nodes(&output) <= TREE_WINDOW_BODY_NODE_BUDGET);
        let mut duplicate = make();
        duplicate.selection_outline_json = Some(text.clone());
        let duplicate = prepare_scene_pages("scene", duplicate, "window").unwrap();
        assert!(canvas2d_surface_from_pages_with_outline("scene", &duplicate, "Section", None, Some(&text), &requests).is_err());
    }
    let oversized = "x".repeat(window_resource::WINDOW_RESOURCE_PAGE_BYTES + 1);
    assert!(canvas2d_surface_from_pages_with_outline("scene", &pages, "Section", None, Some(&oversized), &requests).is_err());
    let cleared = canvas2d_surface_from_pages_with_outline("scene", &pages, "Section", None, None, &requests).unwrap();
    assert!(cleared.children.iter().all(|child| child.key.as_str() != key));
    assert_eq!(geometry(&initial), geometry(&cleared));
}

#[test]
fn paged_image_preserves_borrowed_utf8_and_rejects_bad_extents() {
    use semio_framework_value::paged::Utf8Text;
    struct Parts { parts: Vec<String>, declared: usize, missing: bool }
    impl Utf8Text for Parts {
        fn text_bytes(&self) -> usize { self.declared }
        fn text_chunk_count(&self) -> usize { self.parts.len() }
        fn text_chunk(&self, index: usize) -> Option<&str> { if self.missing && index == 1 { None } else { self.parts.get(index).map(String::as_str) } }
    }
    let fixture: serde_json::Value = serde_json::from_str(include_str!("image-paged.json")).unwrap();
    let mut parts = vec![fixture["prefix"].as_str().unwrap().to_owned()];
    for _ in 0..fixture["repeat"].as_u64().unwrap() { parts.push(fixture["chunk"].as_str().unwrap().to_owned()); }
    let expected = parts.concat();
    let source = Parts { parts, declared: expected.len(), missing: false };
    let key = fixture["key"].as_str().unwrap();
    let node = image_with_paged_source("preview", key, &source, Label::try_from("Preview".to_owned()).unwrap()).unwrap();
    let Component::Image(image) = &node.component else { panic!("image expected") };
    assert_eq!(image.src.as_str(), key);
    assert_eq!(image.source_body_bytes, Some(expected.len() as u32));
    assert!(image.alt.is_some());
    let mut actual = String::new(); payload(&node, &mut actual); assert_eq!(actual, expected);
    let empty = Parts { parts: Vec::new(), declared: 0, missing: false };
    assert!(image_with_paged_source("preview", key, &empty, Label::try_from("Preview".to_owned()).unwrap()).is_err());
    let oversized = Parts { parts: Vec::new(), declared: window_resource::WINDOW_RESOURCE_PAGE_BYTES + 1, missing: false };
    assert!(image_with_paged_source("preview", key, &oversized, Label::try_from("Preview".to_owned()).unwrap()).is_err());
    assert!(image_with_paged_source("preview", key, &Parts { declared: source.declared + 1, missing: false, parts: source.parts.clone() }, Label::try_from("Preview".to_owned()).unwrap()).is_err());
    assert!(image_with_paged_source("preview", key, &Parts { declared: source.declared, missing: true, parts: source.parts }, Label::try_from("Preview".to_owned()).unwrap()).is_err());
}

#[test]
fn retained_scene_lane_borrow_matches_actual_pages_and_original_source(){
 use semio_framework_job::{Generation,OperationId,OriginalJobFixtureCaller};use semio_framework_value::RetainedCloneGrant;
 let cases:serde_json::Value=serde_json::from_str(include_str!("native-lane.json")).unwrap();let instances=r#"[{"id":"ifc-5-2","meshId":"ifc-5-2"}]"#;
 let scene=semio_ui_scene::World3dScene::base("{}".into(),"[]".into(),instances.into(),"{}".into());let pages=prepare_scene_pages("framework.window.mesh",scene,"window").unwrap();
 let index=(0..pages.original_lane_count()).find(|&index|pages.original_lane_key(index)==Some("framework.scene.world3d.instances")).unwrap();
 let stock=RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:128};let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:32768,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128};
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(91),Generation(3),stock,||Some(1),u64::MAX,1<<20);caller.retain_dispatch().unwrap();
 for row in cases.as_array().unwrap(){let matches=row["matches"].as_bool().unwrap();if !matches{caller.turn(grant,|cx|{assert!(pages.borrow_lane_on_original(index,row["window"].as_str().unwrap(),row["pane"].as_str().unwrap(),row["lane"].as_str().unwrap(),cx).is_err());Ok(())}).unwrap();continue}
  let lane=caller.turn(grant,|cx|pages.borrow_lane_on_original(index,row["window"].as_str().unwrap(),row["pane"].as_str().unwrap(),row["lane"].as_str().unwrap(),cx)).unwrap().unwrap();assert_eq!(lane.len(),instances.len());
  let denied=RetainedCloneGrant{maximum_items:0,..grant};caller.turn(denied,|cx|{assert_eq!(lane.read_byte(0,cx)?,OriginalSceneLaneRead::Pending);Ok(())}).unwrap();
  let mut observed=Vec::new();for offset in 0..lane.len(){caller.turn(grant,|cx|{let OriginalSceneLaneRead::Byte(byte)=lane.read_byte(offset,cx)? else{panic!("funded byte missing")};observed.push(byte);Ok(())}).unwrap();}assert_eq!(observed,instances.as_bytes());caller.turn(grant,|cx|{assert_eq!(lane.read_byte(lane.len(),cx)?,OriginalSceneLaneRead::End);Ok(())}).unwrap();
  let mut foreign=OriginalJobFixtureCaller::admit(OperationId(91),Generation(3),stock,||Some(1),u64::MAX,1<<20);foreign.retain_dispatch().unwrap();foreign.turn(grant,|cx|{assert!(lane.read_byte(0,cx).is_err());Ok(())}).unwrap();foreign.retire(stock);
 }
 caller.retire(stock);
}

#[test]
fn actual_scene_lane_frames_original_instance_objects_before_grammar(){
 use semio_framework_job::{Generation,OperationId,OriginalJobFixtureCaller};use semio_framework_value::RetainedCloneGrant;
 let cases:serde_json::Value=serde_json::from_str(include_str!("native-frame.json")).unwrap();let stock=RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:128};let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:32768,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128};
 for row in cases.as_array().unwrap(){let source=row["source"].as_str().unwrap();let scene=semio_ui_scene::World3dScene::base("{}".into(),"[]".into(),source.into(),"{}".into());let pages=prepare_scene_pages("framework.window.mesh",scene,"window").unwrap();let index=(0..pages.original_lane_count()).find(|&index|pages.original_lane_key(index)==Some("framework.scene.world3d.instances")).unwrap();
  let mut caller=OriginalJobFixtureCaller::admit(OperationId(91),Generation(3),stock,||Some(1),u64::MAX,1<<20);caller.retain_dispatch().unwrap();let mut lane=caller.turn(grant,|cx|pages.borrow_lane_on_original(index,"window","framework.window.mesh","framework.scene.world3d.instances",cx)).unwrap();let mut frames=None;caller.turn(grant,|cx|{assert!(OriginalSceneRecordFrames::admit(&mut lane,&mut frames,cx)?);Ok(())}).unwrap();let mut frames=frames.unwrap();let mut span=None;let mut observed=0;let mut grammar=true;let mut framing=true;
  for _ in 0..10000{match caller.turn(grant,|cx|frames.advance(cx)){Ok(OriginalSceneRecordStep::Pending)=>{},Ok(OriginalSceneRecordStep::Complete)=>break,Ok(OriginalSceneRecordStep::Record)=>{let record=caller.turn(grant,|cx|frames.borrow_record(cx)).unwrap().unwrap();let mut bytes=Vec::new();for offset in 0..record.len(){caller.turn(grant,|cx|{let OriginalSceneLaneRead::Byte(byte)=record.read_byte(offset,cx)? else{panic!("paid scene byte missing")};bytes.push(byte);Ok(())}).unwrap();}drop(record);caller.turn(grant,|cx|{assert!(frames.take(&mut span,cx)?);Ok(())}).unwrap();let range=span.take().unwrap();assert_eq!(range.end-range.start,bytes.len());grammar &= serde_json::from_slice::<serde_json::Value>(&bytes).is_ok();observed+=1;},Err(_)=>{framing=false;break}}}
  assert_eq!(framing,row["framing"].as_bool().unwrap());assert_eq!(observed,row["frames"].as_u64().unwrap());if framing{assert_eq!(grammar,row["grammar"].as_bool().unwrap())}caller.retire(stock);
 }
}
