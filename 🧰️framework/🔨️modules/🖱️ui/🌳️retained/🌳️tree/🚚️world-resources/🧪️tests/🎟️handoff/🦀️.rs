use semio_ui_declaration::ui::{SurfaceKind, UiComponentSceneNode, UiPresence};
use semio_ui_retained_tree_tree::reconcile::{handoff_verified_world3d_lane, handoff_verified_world3d_lane_digest, handoff_verified_canvas2d_lane_digest, handoff_verified_board2d_lane_digest};

    fn node() -> UiComponentSceneNode {
        UiComponentSceneNode {
            host_id: String::new(), surface_id: "window".into(), controller_id: "bim".into(), component_kind: SurfaceKind::World3d,
            pane_id: Some("world".into()), binding_id: None, presence: UiPresence::default(), menu: None,
            canvas_2d: None, world_3d: Some(ui_scene::World3dScene::base("{}".into(), "[]".into(), "[]".into(), "{}".into())),
            node_graph: None, text_editor: None, table: None, paint_2d: None, virtual_file_system: None, tiled_map: None,
            board2d: None, icon_render: None, ink_canvas: None, graph_timeline: None, block_list: None, diff_view: None, event_feed: None,
        }
    }

    #[test]
    fn verified_lane_moves_without_copy_and_returns_displaced_owner() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️scene-handoff.json")).unwrap();
        let bytes = fixture["payload"].as_str().unwrap().repeat(fixture["repeat"].as_u64().unwrap() as usize);
        let expected = ui_scene::SceneLaneRef { lane: "meshes".into(), bytes: bytes.len() as u32, hash: ui_scene::scene_lane_hash(&bytes) };
        let mut node = node();
        node.world_3d.as_mut().unwrap().lanes.push(expected.clone());
        let mut source = Some(bytes);
        let original = source.as_ref().unwrap().as_ptr();
        let old = node.world_3d.as_ref().unwrap().meshes_json.as_ptr();
        let grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 2 * std::mem::size_of::<String>(), maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
        let mut foreign = expected.clone(); foreign.hash = "0000000000000000".into();
        assert!(handoff_verified_world3d_lane(&mut node, "framework.scene.world3d.meshes", &expected, &mut source, semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 0, ..grant }).is_none());
        assert!(handoff_verified_world3d_lane_digest(&mut node, ui_scene::World3dSceneLane::Meshes, expected.bytes as usize, 0, &mut source, grant).is_none());
        assert!(!handoff_verified_world3d_lane(&mut node, "framework.scene.world3d.meshes", &foreign, &mut source, grant).is_some());
        assert_eq!(source.as_ref().unwrap().as_ptr(), original);
        assert_eq!(node.world_3d.as_ref().unwrap().meshes_json.as_ptr(), old);
        assert!(handoff_verified_world3d_lane(&mut node, "framework.scene.world3d.meshes", &expected, &mut source, grant).is_some());
        assert_eq!(node.world_3d.as_ref().unwrap().meshes_json.as_ptr(), original);
        assert_eq!(source.as_ref().unwrap().as_ptr(), old);
        assert_eq!(source.as_deref(), Some("[]"));
        let mut duplicate = Some(String::from("next"));
        let mut optional = ui_scene::SceneLaneRef { lane: "instancesDelta".into(), bytes: 4, hash: ui_scene::scene_lane_hash("next") };
        node.world_3d.as_mut().unwrap().lanes.push(optional.clone());
        assert!(handoff_verified_world3d_lane(&mut node, "framework.scene.world3d.instancesDelta", &optional, &mut duplicate, grant).is_some());
        assert!(duplicate.is_none());
        let mut replacement = Some(String::from("more"));
        let pointer = replacement.as_ref().unwrap().as_ptr();
        node.world_3d.as_mut().unwrap().lanes.push(optional.clone());
        assert!(!handoff_verified_world3d_lane(&mut node, "framework.scene.world3d.instancesDelta", &optional, &mut replacement, grant).is_some());
        assert_eq!(replacement.as_ref().unwrap().as_ptr(), pointer);
        optional.lane = "annotations".into();
        assert!(!handoff_verified_world3d_lane(&mut node, "framework.scene.world3d.annotations", &optional, &mut replacement, grant).is_some());
    }


#[test]
fn verified_canvas_lane_requires_its_unique_reference_and_moves_owner() {
    let mut node = node();
    node.component_kind = SurfaceKind::Canvas2d;
    node.world_3d = None;
    node.canvas_2d = Some(ui_scene::Canvas2dScene::base(0.0, 0.0, 1.0, "[]".into()));
    let bytes = String::from("[{\"id\":\"section\"}]");
    let reference = ui_scene::SceneLaneRef { lane: "layers".into(), bytes: bytes.len() as u32, hash: ui_scene::scene_lane_hash(&bytes) };
    node.canvas_2d.as_mut().unwrap().lanes.push(reference.clone());
    let mut source = Some(bytes);
    let original = source.as_ref().unwrap().as_ptr();
    let old = node.canvas_2d.as_ref().unwrap().layers_json.as_ptr();
    let grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 2 * std::mem::size_of::<String>(), maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
    let hash = u64::from_str_radix(&reference.hash,16).unwrap();
    assert!(handoff_verified_canvas2d_lane_digest(&mut node, ui_scene::Canvas2dSceneLane::Layers, reference.bytes as usize, hash, &mut source, semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 0, ..grant }).is_none());
    assert!(handoff_verified_canvas2d_lane_digest(&mut node, ui_scene::Canvas2dSceneLane::Layers, reference.bytes as usize, 0, &mut source, grant).is_none());
    assert_eq!(source.as_ref().unwrap().as_ptr(), original);
    assert!(handoff_verified_canvas2d_lane_digest(&mut node, ui_scene::Canvas2dSceneLane::Layers, reference.bytes as usize, hash, &mut source, grant).is_some());
    assert_eq!(node.canvas_2d.as_ref().unwrap().layers_json.as_ptr(), original);
    assert_eq!(source.as_ref().unwrap().as_ptr(), old);
    node.canvas_2d.as_mut().unwrap().lanes.push(reference.clone());
    let mut duplicate=Some(String::from("[{\"id\":\"section\"}]"));
    assert!(handoff_verified_canvas2d_lane_digest(&mut node, ui_scene::Canvas2dSceneLane::Layers, reference.bytes as usize, hash, &mut duplicate, grant).is_none());
    let mut trace = Some(String::from("trace"));
    let trace_ptr = trace.as_ref().unwrap().as_ptr();
    let trace_reference = ui_scene::SceneLaneRef { lane: "toolRunTrace".into(), bytes: 5, hash: ui_scene::scene_lane_hash("trace") };
    node.canvas_2d.as_mut().unwrap().lanes.push(trace_reference.clone());
    assert!(handoff_verified_canvas2d_lane_digest(&mut node, ui_scene::Canvas2dSceneLane::ToolRunTrace, 5, u64::from_str_radix(&trace_reference.hash,16).unwrap(), &mut trace, grant).is_some());
    assert!(trace.is_none());
    assert_eq!(node.canvas_2d.as_ref().unwrap().tool_run_trace.as_ref().unwrap().as_ptr(), trace_ptr);
}

#[test]
fn verified_canvas_manifest_moves_raster_sources_and_refuses_overlays() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️scene-handoff.json")).unwrap();
    let grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 2 * std::mem::size_of::<String>(), maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
    for row in fixture["canvas"].as_array().unwrap() {
        let lane = ui_scene::Canvas2dSceneLane::from_name(row["lane"].as_str().unwrap()).unwrap();
        let prior = row["prior"].as_str().unwrap();
        let payload = row["payload"].as_str().unwrap();
        let mut node = node();
        node.component_kind = SurfaceKind::Canvas2d;
        node.world_3d = None;
        let mut scene = ui_scene::Canvas2dScene::base(0.0, 0.0, 1.0, "[]".into());
        lane.put(&mut scene, prior.into());
        let hash = ui_scene::scene_lane_hash(payload);
        scene.lanes.push(ui_scene::SceneLaneRef { lane: lane.name().into(), bytes: payload.len() as u32, hash: hash.clone() });
        node.canvas_2d = Some(scene);
        let mut source = Some(payload.to_owned());
        let accepted = handoff_verified_canvas2d_lane_digest(&mut node, lane, payload.len(), u64::from_str_radix(&hash, 16).unwrap(), &mut source, grant).is_some();
        assert_eq!(accepted, row["accepted"].as_bool().unwrap(), "{}", lane.name());
        assert_eq!(lane.take(node.canvas_2d.as_mut().unwrap()).as_deref(), Some(if accepted { payload } else { prior }));
        assert_eq!(source.as_deref(), Some(if accepted { prior } else { payload }));
    }
}

#[test]
fn verified_world3d_layers_return_their_displaced_json() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️scene-handoff.json")).unwrap();
    let grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 2 * std::mem::size_of::<String>(), maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
    for row in fixture["world3d"].as_array().unwrap() {
        let lane = ui_scene::World3dSceneLane::from_name(row["lane"].as_str().unwrap()).unwrap();
        let prior = row["prior"].as_str().unwrap();
        let payload = row["payload"].as_str().unwrap();
        let mut node = node();
        let scene = node.world_3d.as_mut().unwrap();
        assert!(lane.put(scene, prior.into()));
        let hash = ui_scene::scene_lane_hash(payload);
        scene.lanes.push(ui_scene::SceneLaneRef { lane: lane.name().into(), bytes: payload.len() as u32, hash: hash.clone() });
        let mut source = Some(payload.to_owned());
        let original = source.as_ref().unwrap().as_ptr();
        assert!(handoff_verified_world3d_lane_digest(&mut node, lane, payload.len(), u64::from_str_radix(&hash, 16).unwrap(), &mut source, grant).is_some());
        assert_eq!(source.as_deref(), Some(prior));
        let current = lane.take(node.world_3d.as_mut().unwrap()).unwrap();
        assert_eq!(current.as_ptr(), original);
        assert_eq!(current, payload);
    }
}

#[test]
fn verified_board_lane_preserves_spine_and_returns_displaced_owner() {
    let mut node = node();
    node.component_kind = SurfaceKind::Board2d;
    node.world_3d = None;
    let mut scene = ui_scene::Board2dScene::base("old".into(), "camera-new".into(), true);
    scene.selection_json = "selection-new".into();
    let payload = String::from("{\"nodes\":[\"a\",\"b\"],\"edges\":[[\"a\",\"b\"],[\"b\",\"a\"]]}");
    let reference = ui_scene::SceneLaneRef { lane: "snapshot".into(), bytes: payload.len() as u32, hash: ui_scene::scene_lane_hash(&payload) };
    let hash = u64::from_str_radix(&reference.hash, 16).unwrap();
    scene.lanes.push(reference.clone());
    node.board2d = Some(scene);
    let grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 2 * std::mem::size_of::<String>(), maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
    let mut source = Some(payload);
    let original = source.as_ref().unwrap().as_ptr();
    assert!(handoff_verified_board2d_lane_digest(&mut node, ui_scene::Board2dSceneLane::Snapshot, reference.bytes as usize, hash, &mut source, semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 0, ..grant }).is_none());
    assert!(handoff_verified_board2d_lane_digest(&mut node, ui_scene::Board2dSceneLane::Snapshot, reference.bytes as usize, 0, &mut source, grant).is_none());
    assert!(handoff_verified_board2d_lane_digest(&mut node, ui_scene::Board2dSceneLane::Snapshot, reference.bytes as usize + 1, hash, &mut source, grant).is_none());
    assert!(handoff_verified_board2d_lane_digest(&mut node, ui_scene::Board2dSceneLane::Snapshot, reference.bytes as usize, hash, &mut source, grant).is_some());
    let scene = node.board2d.as_mut().unwrap();
    assert_eq!(scene.snapshot_json.as_ptr(), original);
    assert_eq!(scene.camera_json, "camera-new");
    assert_eq!(scene.selection_json, "selection-new");
    assert_eq!(source.as_deref(), Some("old"));
    scene.lanes.push(reference.clone());
    let mut duplicate = Some(scene.snapshot_json.clone());
    assert!(handoff_verified_board2d_lane_digest(&mut node, ui_scene::Board2dSceneLane::Snapshot, reference.bytes as usize, hash, &mut duplicate, grant).is_none());
    let mut trace = Some(String::from("trace"));
    let trace_hash = ui_scene::scene_lane_hash("trace");
    node.board2d.as_mut().unwrap().lanes.push(ui_scene::SceneLaneRef { lane: "toolRunTrace".into(), bytes: 5, hash: trace_hash.clone() });
    assert!(handoff_verified_board2d_lane_digest(&mut node, ui_scene::Board2dSceneLane::ToolRunTrace, 5, u64::from_str_radix(&trace_hash, 16).unwrap(), &mut trace, grant).is_some());
    assert!(trace.is_none());
    assert_eq!(node.board2d.as_ref().unwrap().tool_run_trace.as_deref(), Some("trace"));
    let payload = String::from("[\"selected\"]");
    let hash = ui_scene::scene_lane_hash(&payload);
    node.board2d.as_mut().unwrap().lanes.push(ui_scene::SceneLaneRef { lane: "selection".into(), bytes: payload.len() as u32, hash: hash.clone() });
    let mut selection = Some(payload);
    let original = selection.as_ref().unwrap().as_ptr();
    let expected_hash = u64::from_str_radix(&hash, 16).unwrap();
    assert!(handoff_verified_board2d_lane_digest(&mut node, ui_scene::Board2dSceneLane::Selection, 12, 0, &mut selection, grant).is_none());
    assert!(handoff_verified_board2d_lane_digest(&mut node, ui_scene::Board2dSceneLane::Selection, 12, expected_hash, &mut selection, grant).is_some());
    assert_eq!(selection.as_deref(), Some("selection-new"));
    assert_eq!(node.board2d.as_ref().unwrap().selection_json.as_ptr(), original);
    assert_eq!(node.board2d.as_ref().unwrap().selection_json, "[\"selected\"]");
}
