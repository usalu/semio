use super::*;

fn nodes(node: &BuiltNode) -> usize { 1 + node.children.iter().map(nodes).sum::<usize>() }
fn payload(node: &BuiltNode, out: &mut String) {
    if let Component::Text(text) = &node.component { out.push_str(&text.packed_payload()); }
    for child in node.children.iter() { payload(child, out); }
}

#[test]
fn scene_pages_are_bounded_segmented_and_requested_by_revision() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let source = format!("{}{}", "x".repeat(fixture["prefixBytes"].as_u64().unwrap() as usize), fixture["suffix"].as_str().unwrap());
    let scene = semio_ui_scene::World3dScene::base("{}".into(), source.clone(), "[]".into(), "{}".into());
    let requests = WindowResourceRequests { window_id: "window", body_key: "body", requests: &[] };
    let surface = scene_surface_with_resources("scene", SurfaceKind::World3d, &scene, "Scene", None, &requests).unwrap();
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
    assert!(lane.children[1].children.is_empty());
    assert_eq!(first.resource.bytes as usize + second.resource.bytes as usize, source.len());
    let requested = semio_framework::TreeWindowRequest { body_key: "body".into(), node_key: second.resource.request_key(), open: None, offset: 1, rows: 1 };
    let selected = scene_surface_with_resources("scene", SurfaceKind::World3d, &scene, "Scene", None, &WindowResourceRequests { window_id: "window", body_key: "body", requests: &[requested] }).unwrap();
    let lane = selected.children.iter().find(|node| node.key.as_str() == "framework.scene.world3d.meshes").unwrap();
    assert!(lane.children[0].children.is_empty());
    assert!(!lane.children[1].children.is_empty());
    assert!(nodes(&selected) <= TREE_WINDOW_BODY_NODE_BUDGET);
    let mut assembled = String::new();
    for resource in [first.resource, second.resource] {
        let mut reader = window_resource::WindowResourceReader::new(resource);
        while let Some(index) = reader.next() {
            let request = semio_framework::TreeWindowRequest { body_key: "body".into(), node_key: resource.request_key(), open: None, offset: index, rows: 1 };
            let page_surface = scene_surface_with_resources("scene", SurfaceKind::World3d, &scene, "Scene", None, &WindowResourceRequests { window_id: "window", body_key: "body", requests: &[request] }).unwrap();
            let lane = page_surface.children.iter().find(|node| node.key.as_str() == "framework.scene.world3d.meshes").unwrap();
            let page_node = lane.children.iter().find(|node| window_resource::WindowResourcePage::parse(node.key.as_str()).is_some_and(|page| page.resource == resource)).unwrap();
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
    let first = scene_surface_with_resources("scene", SurfaceKind::World3d, &scene, "Scene", None, &requests).unwrap();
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
            let page_surface = scene_surface_with_resources("scene", SurfaceKind::World3d, &scene, "Scene", None, &WindowResourceRequests { window_id: "window", body_key: "body", requests: &[request] }).unwrap();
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
    let surface = scene_surface_with_resources("scene", SurfaceKind::Canvas2d, &scene, "Page", None, &requests).unwrap();
    assert!(nodes(&surface) <= TREE_WINDOW_BODY_NODE_BUDGET);
    let lane = surface.children.iter().find(|node| node.key.as_str() == "framework.scene.canvas2d.layers").unwrap();
    let resource = window_resource::WindowResourcePage::parse(lane.children[0].key.as_str()).unwrap().resource;
    assert!(resource.matches_owner("window", "scene/framework.scene.canvas2d.layers/0"));
    let mut reader = window_resource::WindowResourceReader::new(resource);
    while let Some(index) = reader.next() {
        let request = semio_framework::TreeWindowRequest { body_key: "body".into(), node_key: resource.request_key(), open: None, offset: index, rows: 1 };
        let surface = scene_surface_with_resources("scene", SurfaceKind::Canvas2d, &scene, "Page", None, &WindowResourceRequests { window_id: "window", body_key: "body", requests: &[request] }).unwrap();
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
    let pages = prepare_scene_pages("scene", &scene, "window").unwrap();
    assert_eq!(pages.window_id(), "window");
    assert!(pages.payload_bytes() > window_resource::WINDOW_RESOURCE_PAGE_BYTES);
    let first = scene_surface_with_resources("scene", SurfaceKind::Canvas2d, &scene, "Page", None, &WindowResourceRequests { window_id: "window", body_key: "body", requests: &[] }).unwrap();
    let lane = first.children.iter().find(|node| node.key.as_str() == "framework.scene.canvas2d.layers").unwrap();
    let resource = window_resource::WindowResourcePage::parse(lane.children[0].key.as_str()).unwrap().resource;
    assert!(resource.pages() > 1);
    for index in 1..=resource.pages() {
        let request = semio_framework::TreeWindowRequest { body_key: "body".into(), node_key: resource.request_key(), open: None, offset: index, rows: 1 };
        let requests = WindowResourceRequests { window_id: "window", body_key: "body", requests: &[request] };
        let fresh = scene_surface_with_resources("scene", SurfaceKind::Canvas2d, &scene, "Page", Some("d"), &requests).unwrap();
        let reused = scene_surface_from_pages("scene", SurfaceKind::Canvas2d, &pages, "Page", Some("d"), &requests).unwrap();
        assert_eq!(shape(&fresh), shape(&reused), "page {index}");
    }
    let foreign_window = WindowResourceRequests { window_id: "other", body_key: "body", requests: &[] };
    assert!(scene_surface_from_pages("scene", SurfaceKind::Canvas2d, &pages, "Page", None, &foreign_window).is_err());
    assert!(scene_surface_from_pages("other", SurfaceKind::Canvas2d, &pages, "Page", None, &WindowResourceRequests { window_id: "window", body_key: "body", requests: &[] }).is_err());
}
