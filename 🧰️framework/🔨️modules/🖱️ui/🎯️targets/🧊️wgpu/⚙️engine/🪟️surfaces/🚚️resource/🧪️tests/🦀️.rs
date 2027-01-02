use super::*;
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress};

fn work(capacity: usize, copy: usize) -> RetainedWorkLedger {
    RetainedWorkLedger::new(RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: copy, maximum_capacity_bytes: capacity, maximum_release_bytes: usize::MAX, maximum_depth: 8 })
}

#[test]
fn image_resource_keys_are_not_world_lane_carriers() {
    assert!(!is_world3d_lane_key("framework.resource.v1.0000000000000001.0000000000000002.1.1"));
    assert!(!is_world3d_lane_key("framework.scene.world3d.not-a-lane"));
    assert!(is_world3d_lane_key(semio_ui_scene::World3dSceneLane::Meshes.body_key()));
}

#[test]
fn inline_discovery_resolves_declared_lanes_and_exact_readiness() {
    let fixture: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("🔣️inline-discovery.json")).unwrap();
    for case in fixture["lanes"].as_array().unwrap() {
        let kind = match case["kind"].as_str().unwrap() {
            "World3d" => ui_contract::SurfaceKind::World3d,
            "Canvas2d" => ui_contract::SurfaceKind::Canvas2d,
            "IconRender" => ui_contract::SurfaceKind::IconRender,
            "Table" => ui_contract::SurfaceKind::Table,
            other => panic!("unknown surface kind {other}"),
        };
        assert_eq!(declared_scene_lane_key(kind, case["name"].as_str().unwrap()), case["key"].as_str(), "{case}");
    }
    for case in fixture["readiness"].as_array().unwrap() {
        let number = |name: &str| case[name].as_u64().unwrap();
        let mut driver = SceneResourceDriver { phase: SceneResourcePhase::Handoff, record: 3, lane: 2, ..Default::default() };
        driver.complete_inline_discovery(number("completedGeneration"), ui_contract::UiRevision(number("completedRevision")));
        assert_eq!((driver.record, driver.lane), (0, 0));
        assert_eq!(driver.publication_ready(number("generation"), ui_contract::UiRevision(number("revision"))), case["ready"].as_bool().unwrap(), "{case}");
        driver.begin_discard();
        assert!(!driver.publication_ready(number("completedGeneration"), ui_contract::UiRevision(number("completedRevision"))));
    }
}

#[test]
fn publication_requires_done_and_the_owned_revision() {
    let fixture: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("🔣️publication-ready.json")).unwrap();
    for case in fixture.as_array().unwrap() {
        let phase = match case["phase"].as_str().unwrap() { "done" => SceneResourcePhase::Done, "handoff" => SceneResourcePhase::Handoff, "discard" => SceneResourcePhase::Discard, other => panic!("unknown phase {other}") };
        let driver = SceneResourceDriver { phase, ready_generation: case["ownedGeneration"].as_u64(), ready_revision: case["ownedRevision"].as_u64().map(ui_contract::UiRevision), ..Default::default() };
        assert_eq!(driver.publication_ready(case["generation"].as_u64().unwrap(), ui_contract::UiRevision(case["revision"].as_u64().unwrap())), case["ready"].as_bool().unwrap(), "{case}");
    }
}

#[test]
fn accumulated_page_requires_paid_storage_and_verified_content() {
    let resource = WindowResource::new("window", "surface/lane/0", "héllo").unwrap();
    let page = WindowResourcePage { resource, index: 1 };
    assert_eq!(WindowLaneQuote::new("héllo".len(), [resource], 1), Err(WindowResourceRefusal::Capacity));
    assert_eq!(WindowLaneQuote::new(1, [resource], 100), Err(WindowResourceRefusal::Extent));
    let quote = WindowLaneQuote::new("héllo".len(), [resource], 100).unwrap();
    assert_eq!(quote.turn_grant().maximum_capacity_bytes, "héllo".len());
    assert!(quote.turn_grant().maximum_copy_bytes >= WorldResourceTextCursor::birth_copy_bytes());
    let mut lane = WindowLaneResource::new(quote, resource.digest);
    assert_eq!(lane.begin_segment(0, resource, "other", "surface/lane/0"), Err(WindowResourceRefusal::Authority));
    lane.begin_segment(0, resource, "window", "surface/lane/0").unwrap();
    assert_eq!(lane.pending_request(), Some((resource, 1)));
    assert_eq!(lane.pending_action(), Some((0, resource, 1)));
    assert!(lane.acknowledge_action(0, resource, 1, quote.turn_grant()).is_some());
    lane.begin_page(page).unwrap();
    assert_eq!(lane.pending_action(), None);
    assert_eq!(lane.append_demand("hé").unwrap().capacity_bytes, "héllo".len());
    let mut denied = work(0, 100);
    assert!(!lane.append("hé", &mut denied, &mut None).unwrap());
    assert_eq!(denied.receipt(), RetainedCloneProgress::default());
    let mut reserve = RetainedWorkLedger::new(quote.turn_grant());
    assert!(!lane.append("hé", &mut reserve, &mut None).unwrap());
    assert!(reserve.receipt().retained_capacity_bytes >= "hé".len());
    assert_eq!(lane.append_demand("hé").unwrap().copy_bytes, "hé".len());
    assert!(lane.append("hé", &mut RetainedWorkLedger::new(quote.turn_grant()), &mut None).unwrap());
    assert!(lane.append("llo", &mut RetainedWorkLedger::new(quote.turn_grant()), &mut None).unwrap());
    lane.finish_page().unwrap();
    assert_eq!(lane.pending_request(), None);
    assert_eq!(lane.pending_action(), Some((0, resource, 0)));
    assert!(lane.acknowledge_action(0, resource, 0, quote.turn_grant()).is_some());
    assert!(lane.segment_complete());
    assert!(lane.take(RetainedCloneGrant::default()).is_none());
    let mut verified = VerifiedWorldLanes::default();
    let lane_kind = semio_ui_scene::World3dSceneLane::Meshes;
    let progress = verified.store(7, ui_contract::UiNodeId(1), "surface", lane_kind, &mut lane, quote.turn_grant()).unwrap();
    assert!(verified.matches_kind(semio_ui_scene::SceneResourceKind::World3d));
    assert!(!verified.matches_kind(semio_ui_scene::SceneResourceKind::Canvas2d));
    let source = verified.get_mut(lane_kind).unwrap().owner.take_original().unwrap();
    assert_eq!(source, "héllo");
    assert!(progress.copied_bytes >= std::mem::size_of::<String>());
}

#[test]
fn segments_require_order_and_clearing_before_handoff() {
    let first = WindowResource::new("window", "surface/lane/0", "a").unwrap();
    let second = WindowResource::new("window", "surface/lane/1", "b").unwrap();
    let hash = WindowResource::new("window", "whole", "ab").unwrap().digest;
    let quote = WindowLaneQuote::new(2, [first, second], 2).unwrap();
    let mut lane = WindowLaneResource::new(quote, hash);
    assert_eq!(lane.begin_segment(1, second, "window", "surface/lane/1"), Err(WindowResourceRefusal::Sequence));
    lane.begin_segment(0, first, "window", "surface/lane/0").unwrap();
    assert_eq!(lane.with_segment_owner(|window, owner| window == "window" && owner == "surface/lane/0"), Some(true));
    assert!(lane.acknowledge_action(0, first, 1, quote.turn_grant()).is_some());
    assert_eq!(lane.forced_clear_action(), Some((0, first, 0)));
    lane.begin_page(WindowResourcePage { resource: first, index: 1 }).unwrap();
    assert!(!lane.append("a", &mut RetainedWorkLedger::new(quote.turn_grant()), &mut None).unwrap());
    assert!(lane.append("a", &mut RetainedWorkLedger::new(quote.turn_grant()), &mut None).unwrap());
    lane.finish_page().unwrap();
    assert_eq!(lane.begin_segment(1, second, "window", "surface/lane/1"), Err(WindowResourceRefusal::Sequence));
    assert!(lane.acknowledge_action(0, first, 0, quote.turn_grant()).is_some());
    lane.begin_segment(1, second, "window", "surface/lane/1").unwrap();
    lane.begin_page(WindowResourcePage { resource: second, index: 1 }).unwrap();
    assert!(lane.append("b", &mut RetainedWorkLedger::new(quote.turn_grant()), &mut None).unwrap());
    lane.finish_page().unwrap();
    let (source, _) = lane.take(quote.turn_grant()).unwrap();
    assert_eq!(source, "ab");
}

#[test]
fn scene_carrier_keys_are_bound_to_their_surface_kind() {
    let canvas = semio_ui_scene::Canvas2dSceneLane::Layers.body_key();
    let world = semio_ui_scene::World3dSceneLane::Meshes.body_key();
    let board = semio_ui_scene::Board2dSceneLane::Snapshot.body_key();
    assert!(is_scene_resource_lane_key(canvas));
    assert!(is_scene_resource_lane_key(world));
    assert!(is_scene_resource_lane_key(board));
    assert!(scene_lane_matches_surface(board, ui_contract::SurfaceKind::Board2d));
    assert!(!scene_lane_matches_surface(board, ui_contract::SurfaceKind::Canvas2d));
    assert!(scene_lane_matches_surface(canvas, ui_contract::SurfaceKind::Canvas2d));
    assert!(scene_lane_matches_surface(world, ui_contract::SurfaceKind::World3d));
    assert!(!scene_lane_matches_surface(canvas, ui_contract::SurfaceKind::World3d));
    assert!(!scene_lane_matches_surface(world, ui_contract::SurfaceKind::Canvas2d));
    assert!(!is_scene_resource_lane_key("framework.resource.v1.0000000000000001.0000000000000002.1.1"));
}

#[test]
fn native_canvas_raster_pages_reach_verified_scene() {
    use semio_ui_declaration::ui::{SurfaceKind, UiComponentSceneNode, UiPresence};
    use semio_framework_value::{RetainedCloneGrant, SharedUtf8};
    use semio_ui_scene::{Canvas2dScene, Canvas2dSceneLane, SceneDoc, SceneLaneRef, SceneResourceKind};
    use semio_ui_retained_tree::reconcile::handoff_verified_canvas2d_raster_digest as handoff;

    let fields: Vec<_> = include_str!("🔣️canvas-raster-transport.tsv").trim_end().split('\t').collect();
    let &[window, surface, asset, layer, uri, _] = fields.as_slice() else {
        panic!("invalid Canvas2d raster transport fixture");
    };
    let wire = format!("[[\"{asset}\",\"{uri}\"]]");
    let midpoint = wire.len() / 2;
    let parts = [&wire[..midpoint], &wire[midpoint..]];
    let lane = Canvas2dSceneLane::RasterSources;
    let owners = [0, 1].map(|index| format!("{surface}/{}/{index}", lane.body_key()));
    let resources = [0, 1].map(|index| WindowResource::new(window, &owners[index], parts[index]).unwrap());
    let whole = WindowResource::new(window, "whole", &wire).unwrap();
    let quote = WindowLaneQuote::new(wire.len(), resources, wire.len()).unwrap();
    let grant = quote.turn_grant();
    let mut reader = WindowLaneResource::new(quote, whole.digest);

    for (index, (resource, part)) in resources.into_iter().zip(parts).enumerate() {
        reader.begin_segment(index, resource, window, &owners[index]).unwrap();
        assert!(reader.acknowledge_action(index, resource, 1, grant).is_some());
        reader.begin_page(WindowResourcePage { resource, index: 1 }).unwrap();
        let appended = (0..3).any(|_| reader.append(part, &mut RetainedWorkLedger::new(grant), &mut None).unwrap());
        assert!(appended);
        reader.finish_page().unwrap();
        assert!(reader.acknowledge_action(index, resource, 0, grant).is_some());
    }

    let mut verified = VerifiedWorldLanes::default();
    assert!(verified.store(7, ui_contract::UiNodeId(1), surface, lane, &mut reader, grant).is_some());
    assert!(verified.matches_kind(SceneResourceKind::Canvas2d));
    let mut source = Some(verified.get_mut(lane).unwrap().owner.take_original().unwrap());
    let pointer = source.as_ref().unwrap().as_ptr();
    let layers = format!("[{{\"id\":\"{layer}\",\"image\":{{\"assetId\":\"{asset}\",\"width\":1,\"height\":1}}}}]");
    let mut canvas = Canvas2dScene::base(0.0, 0.0, 1.0, layers.clone());
    canvas.raster_sources_json = Some("[]".into());
    canvas.lanes.push(SceneLaneRef {
        lane: lane.name().into(),
        bytes: wire.len() as u32,
        hash: format!("{:016x}", whole.digest),
    });
    let mut node = UiComponentSceneNode {
        host_id: String::new(),
        surface_id: window.into(),
        controller_id: String::new(),
        component_kind: SurfaceKind::Canvas2d,
        pane_id: None,
        binding_id: None,
        presence: UiPresence::default(),
        menu: None,
        canvas_2d: Some(canvas),
        world_3d: None,
        node_graph: None,
        text_editor: None,
        table: None,
        paint_2d: None,
        virtual_file_system: None,
        tiled_map: None,
        board2d: None,
        icon_render: None,
        ink_canvas: None,
        graph_timeline: None,
        block_list: None,
        diff_view: None,
        event_feed: None,
    };

    let mut displaced = None;
    let wrong = handoff(&mut node, wire.len(), 0, &mut source, &mut displaced, grant);
    assert!(wrong.result.unwrap().is_none());
    assert_eq!(wrong.work, 0);
    assert_eq!(source.as_ref().unwrap().as_ptr(), pointer);
    let denied = RetainedCloneGrant { maximum_capacity_bytes: 0, ..grant };
    assert!(handoff(&mut node, wire.len(), whole.digest, &mut source, &mut displaced, denied).result.is_err());
    assert_eq!(source.as_ref().unwrap().as_ptr(), pointer);
    assert!(displaced.is_none());
    let settled = handoff(&mut node, wire.len(), whole.digest, &mut source, &mut displaced, grant);
    let progress = settled.result.unwrap().unwrap();
    assert_eq!(progress.retained_capacity_bytes, SharedUtf8::admission_demand().capacity_bytes);
    assert!(progress.fits(grant));
    assert!(settled.work > 0);
    let canvas = node.canvas_2d.as_ref().unwrap();
    assert_eq!(canvas.layers_json, layers);
    assert_eq!(canvas.raster_sources_json.as_deref(), Some(wire.as_str()));
    assert_eq!(canvas.raster_sources_json.as_ref().unwrap().as_ptr(), pointer);
    assert_eq!(displaced.as_deref(), Some("[]"));
    assert!(source.is_none());
    let retained = canvas.raster_sources_json.as_ref().unwrap().clone();
    let restored = Canvas2dScene::decode_pack(&canvas.encode_pack().unwrap()).unwrap();
    assert_eq!(restored.raster_sources_json.as_deref(), Some(wire.as_str()));
    assert_eq!(node.canvas_2d.take().unwrap().raster_sources_json.unwrap().as_ptr(), pointer);
    assert_eq!(retained.as_ptr(), pointer);
    assert_eq!(retained.as_str(), wire);
}

#[test]
fn native_board_segments_reconstruct_the_verified_graph() {
    use semio_framework_value::serde_json::{self, Value};
    use semio_ui_declaration::ui::{SurfaceKind, UiComponentSceneNode, UiPresence};
    use semio_ui_scene::{Board2dScene, Board2dSceneLane, SceneLaneRef, SceneResourceKind};
    let fixture: Value = serde_json::from_str(include_str!("🔣️board-transport.json")).unwrap();
    let window = fixture["window"].as_str().unwrap();
    let surface = fixture["surface"].as_str().unwrap();
    let mut snapshot = fixture["snapshot"].clone();
    snapshot["meta"] = serde_json::json!({"preview": "x".repeat(fixture["previewBytes"].as_u64().unwrap() as usize)});
    let wire = snapshot.to_string();
    let split = wire.len() / 2;
    let parts = [&wire[..split], &wire[split..]];
    let lane = Board2dSceneLane::Snapshot;
    let owners = [0, 1].map(|index| format!("{surface}/{}/{index}", lane.body_key()));
    let resources = [0, 1].map(|index| WindowResource::new(window, &owners[index], parts[index]).unwrap());
    assert!(resources.iter().all(|resource| resource.pages() > 1));
    let whole = WindowResource::new(window, "whole", &wire).unwrap();
    let quote = WindowLaneQuote::new(wire.len(), resources, wire.len()).unwrap();
    let grant = quote.turn_grant();
    let mut reader = WindowLaneResource::new(quote, whole.digest);
    assert_eq!(reader.begin_segment(1, resources[1], window, &owners[1]), Err(WindowResourceRefusal::Sequence));
    assert_eq!(reader.begin_segment(0, resources[0], "wrong", &owners[0]), Err(WindowResourceRefusal::Authority));
    for (index, (resource, part)) in resources.into_iter().zip(parts).enumerate() {
        reader.begin_segment(index, resource, window, &owners[index]).unwrap();
        for page_index in 1..=resource.pages() {
            assert!(reader.acknowledge_action(index, resource, page_index, grant).is_some());
            let page = WindowResourcePage { resource, index: page_index };
            if page_index == 1 { assert_eq!(reader.begin_page(WindowResourcePage { resource, index: 2 }), Err(WindowResourceRefusal::Sequence)); }
            reader.begin_page(page).unwrap();
            let text = page.text(part).unwrap();
            for chunk in text.as_bytes().chunks(4096) {
                let chunk = std::str::from_utf8(chunk).unwrap();
                assert!((0..3).any(|_| reader.append(chunk, &mut RetainedWorkLedger::new(grant), &mut None).unwrap()));
            }
            reader.finish_page().unwrap();
            assert!(reader.acknowledge_action(index, resource, 0, grant).is_some());
        }
    }
    let mut verified = VerifiedWorldLanes::default();
    assert!(verified.store(7, ui_contract::UiNodeId(1), surface, lane, &mut reader, grant).is_some());
    assert!(verified.matches_kind(SceneResourceKind::Board2d));
    let mut source = Some(verified.get_mut(lane).unwrap().owner.take_original().unwrap());
    let mut board = Board2dScene::base("old".into(), "camera-new".into(), true);
    board.selection_json = "selection-new".into();
    board.lanes.push(SceneLaneRef { lane: lane.name().into(), bytes: wire.len() as u32, hash: format!("{:016x}", whole.digest) });
    let mut node = UiComponentSceneNode { host_id: String::new(), surface_id: window.into(), controller_id: String::new(), component_kind: SurfaceKind::Board2d, pane_id: None, binding_id: None, presence: UiPresence::default(), menu: None, canvas_2d: None, world_3d: None, node_graph: None, text_editor: None, table: None, paint_2d: None, virtual_file_system: None, tiled_map: None, board2d: Some(board), icon_render: None, ink_canvas: None, graph_timeline: None, block_list: None, diff_view: None, event_feed: None };
    assert!(semio_ui_retained_tree::reconcile::handoff_verified_board2d_lane_digest(&mut node, lane, wire.len(), whole.digest, &mut source, grant).is_some());
    let board = node.board2d.as_ref().unwrap();
    assert_eq!(board.snapshot_json, wire);
    assert_eq!(serde_json::from_str::<Value>(&board.snapshot_json).unwrap(), snapshot);
    assert_eq!(board.camera_json, "camera-new");
    assert_eq!(board.selection_json, "selection-new");
    assert_eq!(source.as_deref(), Some("old"));
}

#[test]
fn verified_board_selection_shared_read_preserves_exact_owner() {
    let law: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("🔣️board-selection-shared.json")).unwrap();
    let generation = law["windowGeneration"].as_u64().unwrap();
    let surface = ui_contract::UiNodeId(law["surfaceId"].as_u64().unwrap() as _);
    let key = law["surfaceKey"].as_str().unwrap();
    let node: ui_contract::UiNodeRecord = semio_framework_value::serde_json::from_str(r#"{"id":1,"key":"root","component":{"type":"container","role":"plain"},"layout":{"kind":"stack","axis":"horizontal","gap":"md","padding":{"all":"none"},"align":"stretch","justify":"start","grow":true,"wrap":false},"style":{},"activity":"idle","accessibility":{},"children":[]}"#).unwrap();
    let mut document_lease = ui_contract::UiDocumentLease::try_publish(ui_contract::SurfaceId::try_from("document").unwrap(), ui_contract::UiDocumentAssemblyIdentity {
        generation: law["documentGeneration"].as_u64().unwrap(),
        revision: ui_contract::UiRevision(law["documentRevision"].as_u64().unwrap()),
        root: Some(ui_contract::UiNodeId(1)), layout_epoch: 0,
    }, vec![node]).unwrap();
    let make_document = || {
        let mut document = UiDocumentTree::new(document_lease.header().unwrap()).unwrap();
        assert!(document.bind_source(&document_lease));
        document
    };
    let mut document = make_document();
    let replacement = make_document();
    let unstamped = UiDocumentTree::new(document_lease.header().unwrap()).unwrap();
    let text = law["selection"].as_str().unwrap();
    let resource = WindowResource::new("window", "surface/lane/0", text).unwrap();
    let quote = WindowLaneQuote::new(text.len(), [resource], 4096).unwrap();
    let mut reader = WindowLaneResource::new(quote, resource.digest);
    reader.begin_segment(0, resource, "window", "surface/lane/0").unwrap();
    assert!(reader.acknowledge_action(0, resource, 1, quote.turn_grant()).is_some());
    reader.begin_page(WindowResourcePage { resource, index: 1 }).unwrap();
    let mut ledger = RetainedWorkLedger::new(quote.turn_grant());
    assert!(!reader.append(text, &mut ledger, &mut None).unwrap());
    assert!(reader.append(text, &mut RetainedWorkLedger::new(quote.turn_grant()), &mut None).unwrap());
    reader.finish_page().unwrap();
    assert!(reader.acknowledge_action(0, resource, 0, quote.turn_grant()).is_some());
    let mut verified = VerifiedWorldLanes::default();
    let lane_kind = semio_ui_scene::Board2dSceneLane::Selection;
    assert!(verified.store(generation, surface, key, lane_kind, &mut reader, quote.turn_grant()).is_some());
    let lane = verified.get_mut(lane_kind).unwrap();
    let pointer = lane.owner.original().unwrap().as_ptr();
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 8 };
    assert!(lane.begin_board_selection_read(&document, generation, surface, key, grant, &mut None).result.unwrap().is_none());
    lane.bind_board_selection_document(&unstamped);
    assert!(lane.begin_board_selection_read(&unstamped, generation, surface, key, grant, &mut None).result.unwrap().is_none());
    lane.bind_board_selection_document(&document);

    assert!(lane.begin_board_selection_read(&replacement, generation, surface, key, grant, &mut None).result.unwrap().is_none());
    for (g, id, k) in [
        (law["wrongGeneration"].as_u64().unwrap(), surface, key),
        (generation, ui_contract::UiNodeId(law["wrongSurfaceId"].as_u64().unwrap() as _), key),
        (generation, surface, law["wrongSurfaceKey"].as_str().unwrap()),
    ] {
        assert!(lane.begin_board_selection_read(&document, g, id, k, grant, &mut None).result.unwrap().is_none());
        assert_eq!(lane.owner.original().unwrap().as_ptr(), pointer);
    }
    assert!(lane.begin_board_selection_read(&document, generation, surface, key, RetainedCloneGrant { maximum_capacity_bytes: 0, ..grant }, &mut None).result.is_err());
    assert_eq!(lane.owner.original().unwrap().as_ptr(), pointer);
    let mut occupied = Some(1);
    assert!(lane.begin_board_selection_read(&document, generation, surface, key, grant, &mut occupied).result.is_err());
    assert_eq!(occupied, Some(1));
    assert_eq!(lane.owner.original().unwrap().as_ptr(), pointer);
    let mut actual = None;
    let progress = lane.begin_board_selection_read(&document, generation, surface, key, grant, &mut actual).result.unwrap().unwrap();
    assert_eq!(actual, Some(progress.retained_capacity_bytes));
    let (shared, lease_id) = lane.board_selection_source(&document, generation, surface, key).unwrap();
    assert_eq!(shared.as_ptr(), pointer);
    assert!(lane.board_selection_source(&document, generation + 1, surface, key).is_none());
    let alias = lane.selection_shared.original().unwrap().clone();
    document.revision = ui_contract::UiRevision(law["supersedingRevision"].as_u64().unwrap());
    assert!(lane.board_selection_source(&document, generation, surface, key).is_none());
    assert!(lane.end_board_selection_read(&document, generation, surface, key, lease_id, grant).unwrap().is_none());
    document.revision = ui_contract::UiRevision(law["documentRevision"].as_u64().unwrap());
    document.generation = law["supersedingGeneration"].as_u64().unwrap();
    assert!(lane.board_selection_source(&document, generation, surface, key).is_none());
    document.generation = law["documentGeneration"].as_u64().unwrap();
    let stamp = document.source_stamp().unwrap();
    document.observe_page_source((stamp.0, stamp.1.wrapping_add(1)));
    assert!(lane.board_selection_source(&document, generation, surface, key).is_none());
    assert!(lane.end_board_selection_read(&document, generation, surface, key, lease_id, grant).unwrap().is_none());
    assert!(document.bind_source(&document_lease));
    assert!(lane.end_board_selection_read(&document, generation, surface, key, lease_id + 1, grant).unwrap().is_none());
    assert!(lane.end_board_selection_read(&document, generation, surface, key, lease_id, grant).is_err());
    assert_eq!(lane.board_selection_source(&document, generation, surface, key).unwrap().0.as_ptr(), pointer);
    drop(alias);
    assert!(lane.end_board_selection_read(&document, generation, surface, key, lease_id, grant).unwrap().is_some());
    assert_eq!(lane.owner.original().unwrap().as_ptr(), pointer);
    assert_eq!(lane.owner.original().unwrap(), text);
    let restored = lane.owner.take_original().unwrap();
    assert_eq!(restored, text);
    drop(document);
    drop(replacement);
    drop(unstamped);
    drop(make_document);
    while !document_lease.close_step() {}
}
