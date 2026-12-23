//! 🕸️ Wgpu node-graph attach — the production path that constructs a `NodeGraphEngine` behind a
//! `SurfaceKind::NodeGraph` window, feeds it the scene, paints it through the host's own vector
//! renderer, and routes pointer/wheel input into the `graph` interaction domain.
//!
//! The scene is generation3d's own Flow window payload for the bundled `hexagonal-mushroom-column`
//! example (7 widgets, 6 synapses) — committed as data in `🔣️.json` rather than reached through the
//! plugin crate, and re-validated field by field by `FlowHost::parse_host_snapshot_json` in every lane
//! below. The action payloads are pinned against React's `NodeGraphHost`, the other implementation of
//! this same host (`🧱️elements/🕸️NodeGraph/🟦️.tsx` — `nodeGraphSelectionActionArgs`,
//! `nodeGraphHoverActionArgs`, `nodeGraphViewportActionArgs`).

use semio_renderer_wgpu_engine_attach::drop_engine_surface;
use super::*;
use semio_os_kernel::Viewport2d;
use semio_framework_test_fixtures::fixture_text;
use semio_ui_declaration::ui::SurfaceKind;
use semio_ui_layout::layout::UiPresence;
use semio_ui_scene_node_graph::{NodeGraphInteractionDomain, NodeGraphScene};
use semio_ui_wgpu_input::InputState;

static NODE_GRAPH_SCENE_FIXTURE: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../../🧱️elements/⚙️EngineCanvas/🧪️tests/🧫️fixtures/🕸️wgpu-node-graph/🔣️.json"));

pub(super) fn hexagonal_mushroom_column_fixture_json() -> String {
    let value: Value = serde_json::from_str((*NODE_GRAPH_SCENE_FIXTURE)).expect("committed generation3d flow fixture parses");
    serde_json::to_string(value.get("hostSnapshot").expect("host document payload")).expect("host document re-encodes")
}

pub(super) fn flow_window_scene(surface_id: &str) -> UiComponentSceneNode {
    UiComponentSceneNode {
        host_id: surface_id.into(),
        surface_id: surface_id.into(),
        controller_id: "generation3d".into(),
        component_kind: SurfaceKind::NodeGraph,
        pane_id: None,
        binding_id: None,
        presence: UiPresence::default(),
        menu: None,
        canvas_2d: None,
        world_3d: None,
        node_graph: Some(NodeGraphScene {
            editable: Some(true),
            interaction_domain: Some(NodeGraphInteractionDomain {
                id: "graph".into(),
                node_target_prefix: "flow-play-document.widget.".into(),
                edge_target_prefix: "flow-play-document.synapse.".into(),
                handle_target_prefix: "flow-play-document.handle.".into(),
            }),
            operators: serde_json::from_value(serde_json::from_str::<Value>((*NODE_GRAPH_SCENE_FIXTURE)).expect("graph fixture")["operators"].clone()).expect("document operator records"),
            host_snapshot_json: Some(hexagonal_mushroom_column_fixture_json()),
            capabilities_json: Some(json!({ "engine": "flow", "spotlight": true }).to_string()),
            lod_json: Some(json!({ "automatic": true }).to_string()),
            ..NodeGraphScene::base(Vec::new(), Vec::new(), Viewport2d { x: 94.755_815_717_374_45, y: -97.508_331_346_796_68, zoom: 1.784_432_561_601_109_9 })
        }),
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
    }
}

fn paint_scene_into_draw_list(scene: &UiComponentSceneNode, bounds: Rect) -> semio_renderer_wgpu_ui_engine_tests::surface_fixtures::RetainedSurfacePaint {
    semio_renderer_wgpu_ui_engine_tests::surface_fixtures::paint_retained_surface_scene(scene, bounds)
}

/// 🔤️ One action's string fields, key-sorted — the emitted value contract is order-preserving, and a
/// key-order assertion would pin the writer's statement order rather than the payload React sends.
pub(super) fn action_fields(action: &ActionDescriptor) -> Vec<(String, String)> {
    let mut fields: Vec<(String, String)> = action.args.as_ref().and_then(semio_framework_value::DslValue::as_object).expect("action args are an object").iter().map(|(key, value)| (key.clone(), value.as_str().unwrap_or_default().to_owned())).collect();
    fields.sort_by(|left, right| left.0.cmp(&right.0));
    fields
}

pub(super) fn entity_screen_rect(surface_id: &str, domain: &str, id: &str) -> [f64; 4] {
    let geometry = ENGINE_SURFACES
        .with(|cell| {
            let map = cell.borrow();
            let Some(NodeGraphEngine::Flow(host)) = map.get(surface_id)?.node_graph.as_ref() else { return None };
            serde_json::from_str::<Value>(&host.entity_screen_json(domain, id)).ok()
        })
        .expect("live flow host answers the entity's screen geometry");
    assert_eq!(geometry.get("visible").and_then(Value::as_bool), Some(true), "{domain} {id} is on screen for the fixture camera");
    let rect = geometry.get("rect").and_then(Value::as_array).expect("entity screen rect").iter().filter_map(Value::as_f64).collect::<Vec<_>>();
    [rect[0], rect[1], rect[2], rect[3]]
}

pub(super) fn node_center_screen(surface_id: &str, node_id: &str, inner: Rect) -> (f32, f32) {
    let rect = entity_screen_rect(surface_id, "node", node_id);
    (inner.x + (rect[0] + rect[2] * 0.5) as f32, inner.y + (rect[1] + rect[3] * 0.5) as f32)
}

/// 🔌️ The screen point of one input channel's handle dot: the engine hit-tests a handle against the
/// dot on the node's own boundary (`hit_test_pick_targets`, radius + 6), not against the port row —
/// so the pick point is the node rect's left edge at the row's vertical centre.
pub(super) fn input_handle_screen(surface_id: &str, node_id: &str, channel_id: &str, inner: Rect) -> (f32, f32) {
    let node = entity_screen_rect(surface_id, "node", node_id);
    let row = entity_screen_rect(surface_id, "handle", channel_id);
    (inner.x + node[0] as f32, inner.y + (row[1] + row[3] * 0.5) as f32)
}

#[test]
fn node_graph_window_attaches_the_flow_engine_and_paints_a_non_empty_draw_list() {
    let _serialized = engine_surface_law_guard();
    let surface_id = "node-graph-attach-draw";
    drop_engine_surface(surface_id);
    let scene = flow_window_scene(surface_id);
    let bounds = Rect { x: 24.0, y: 36.0, w: 966.0, h: 836.0 };

    let painted = paint_scene_into_draw_list(&scene, bounds);
    let host_id = painted.owner.host_id.clone();
    let draw = painted.draw;

    let (nodes, edges, engine_is_flow) = ENGINE_SURFACES.with(|cell| {
        let map = cell.borrow();
        let entry = map.get(&host_id).expect("attach published the engine surface");
        match entry.node_graph.as_ref().expect("attach constructed the node-graph engine") {
            NodeGraphEngine::Flow(host) => (host.dag.graph.host_snapshot.nodes.len(), host.dag.graph.host_snapshot.edges.len(), true),
            NodeGraphEngine::Dag(host) => (host.dag.graph.host_snapshot.nodes.len(), host.dag.graph.host_snapshot.edges.len(), false),
        }
    });
    assert!(engine_is_flow, "a scene carrying hostSnapshotJson selects the flow engine, exactly as React's NodeGraphHost does");
    assert_eq!((nodes, edges), (7, 6), "the hexagonal-mushroom-column fixture reaches the engine whole");

    let key = engine_raster_key(&host_id).expect("bounded engine raster key");
    let raster = draw.layers.iter().flat_map(|layer| layer.raster_instances.iter()).find(|(instance_key, _)| instance_key == &key);
    assert!(raster.is_some(), "the painted graph is composited into the window's draw list under {key}");

    let mut resources = EngineCanvasBuildContext::default();
    semio_renderer_wgpu_engine_registry::fixtures::with_engine_close_caller(512, |caller, grant| {
        let prepared = (0..64).any(|_| caller.bare_turn(grant, |cx| resources.prepare_step(cx)).expect("original page birth"));
        assert!(prepared, "the frame's packet pages are born before staging");
    });
    let mut turns = 0;
    while !stage_engine_packet_step(&mut resources) {
        turns += 1;
        assert!(turns < 512, "the staged paint reaches the frame's packet ledger");
    }
    let mut packet = resources.take_packet_step().unwrap_or_else(|_| panic!("ready packet destination")).expect("the attach staged one engine packet");
    assert!(!packet.scene.retirement_is_empty(), "the flow host painted real vector commands, not an empty scene");
    assert_eq!((packet.width, packet.height), (966, 836), "the packet is sized to the window body");
    let mut retirement_turns = 0usize;
    while !close_engine_canvas_packet_step(&mut packet) {
        retirement_turns += 1;
        assert!(retirement_turns < 262_144, "the transferred engine packet reaches terminal release");
    }
    assert!(packet.terminal_is_empty());
    semio_renderer_wgpu_engine_registry::fixtures::with_engine_close_caller(512, |caller, grant| {
        for _ in 0..64 {
            if resources.terminal_is_empty() { break; }
            caller.bare_turn(grant, |cx| resources.close_step(cx)).expect("original page release");
        }
    });
    assert!(resources.terminal_is_empty());
    drop(packet);
    drop(resources);
    semio_renderer_wgpu_ui_engine_tests::surface_fixtures::close_retained_surface_fixture(surface_id);
}

#[test]
fn tutorial_semantic_points_resolve_through_live_graph_geometry() {
    let _serialized = engine_surface_law_guard();
    let surface_id = "graph-main";
    drop_engine_surface(surface_id);
    let scene = flow_window_scene(surface_id);
    let bounds = Rect { x: 24.0, y: 36.0, w: 966.0, h: 836.0 };
    let painted = paint_scene_into_draw_list(&scene, bounds);
    let host_id = painted.owner.host_id.clone();
    let points = [
        semio_framework::onboarding::IntroductionPoint::Canvas { id: surface_id.into(), x: 0.0, y: 0.0 },
        semio_framework::onboarding::IntroductionPoint::Entity { id: surface_id.into(), domain: "node".into(), entity: "radius".into(), offset: Some([0.5, 0.5]) },
        semio_framework::onboarding::IntroductionPoint::Curve { id: surface_id.into(), domain: "edge".into(), entity: "e2".into(), t: 0.5 },
        semio_framework::onboarding::IntroductionPoint::Domain { id: surface_id.into(), domain: "slider".into(), entity: "radius".into(), value: 1.5 },
    ];
    for point in points {
        let resolved = resolve_tutorial_surface_point(&host_id, &point).unwrap_or_else(|| panic!("known graph semantic point resolves: {point:?}"));
        assert!(resolved.0 >= 0.0 && resolved.0 <= bounds.w && resolved.1 >= 0.0 && resolved.1 <= bounds.h, "resolved point remains inside the live surface: {resolved:?}");
    }
    for point in [
        semio_framework::onboarding::IntroductionPoint::Canvas { id: "another-graph".into(), x: 0.0, y: 0.0 },
        semio_framework::onboarding::IntroductionPoint::Canvas { id: host_id.clone(), x: 0.0, y: 0.0 },
        semio_framework::onboarding::IntroductionPoint::Entity { id: surface_id.into(), domain: "node".into(), entity: "height".into(), offset: None },
        semio_framework::onboarding::IntroductionPoint::Domain { id: surface_id.into(), domain: "slider".into(), entity: "height".into(), value: 0.0 },
        semio_framework::onboarding::IntroductionPoint::Canvas { id: surface_id.into(), x: -1_000_000.0, y: 0.0 },
    ] {
        assert_eq!(resolve_tutorial_surface_point(&host_id, &point), None, "off-surface semantic point is not targetable: {point:?}");
    }
    let expected = ENGINE_SURFACES.with(|cell| {
        let surfaces = cell.borrow();
        let engine = surfaces.get(&host_id).unwrap().node_graph.as_ref().unwrap();
        let NodeGraphEngine::Flow(host) = engine else { panic!("flow host") };
        let state: Value = serde_json::from_str(&host.slider_overlay_state_json().unwrap()).unwrap();
        let slider = state["sliders"].as_array().unwrap().iter().find(|row| row["widgetId"] == "radius").unwrap();
        let ratio = (1.5 - slider["min"].as_f64().unwrap()) / (slider["max"].as_f64().unwrap() - slider["min"].as_f64().unwrap());
        tutorial_graph_world_to_screen(engine, slider["x"].as_f64().unwrap() + (ratio - 0.5) * slider["w"].as_f64().unwrap(), slider["y"].as_f64().unwrap())
    });
    let actual = resolve_tutorial_surface_point(&host_id, &semio_framework::onboarding::IntroductionPoint::Domain { id: surface_id.into(), domain: "slider".into(), entity: "radius".into(), value: 1.5 }).unwrap();
    assert!((actual.0 - expected[0]).abs() < 0.001 && (actual.1 - expected[1]).abs() < 0.001, "slider domain must use the same zoomed track as React: {actual:?} vs {expected:?}");
    assert_eq!(resolve_tutorial_surface_point(&host_id, &semio_framework::onboarding::IntroductionPoint::Scene { id: surface_id.into(), position: [0.0, 0.0, 0.0] }), None, "a 2D graph intentionally has no 3D scene projector");
    semio_renderer_wgpu_ui_engine_tests::surface_fixtures::close_retained_surface_fixture(surface_id);
}

#[test]
fn node_graph_domain_qualifies_every_target_kind_and_absence_suppresses_interaction_actions() {
    let domain = NodeGraphInteractionDomain { id: "graph".into(), node_target_prefix: "flow-play-document.widget.".into(), edge_target_prefix: "flow-play-document.synapse.".into(), handle_target_prefix: "flow-play-document.handle.".into() };
    assert_eq!(node_graph_domain_targets_json(&domain, "node", &["add".into()]).expect("node targets"), r#"[{"granularity":"node","id":"flow-play-document.widget.add"}]"#);
    assert_eq!(node_graph_domain_targets_json(&domain, "edge", &["wire-1".into()]).expect("edge targets"), r#"[{"granularity":"edge","id":"flow-play-document.synapse.wire-1"}]"#);
    assert_eq!(node_graph_domain_targets_json(&domain, "handle", &["add@result".into()]).expect("handle targets"), r#"[{"granularity":"handle","id":"flow-play-document.handle.add@result"}]"#);
    let snapshot = GraphInteractionSnapshot { node_ids: vec!["add".into()], edge_ids: Vec::new(), handle_ids: Vec::new(), hovered_id: Some("add".into()), hovered_handle: None, hovered_edge: None, viewport: Viewport2d { x: 0.0, y: 0.0, zoom: 1.0 } };
    let fixture: Value = serde_json::from_str(&NODE_GRAPH_SCENE_FIXTURE).unwrap();
    let edge_id = fixture["edgeHover"]["id"].as_str().unwrap();
    let edge = graph_projection_snapshot(Vec::new(), None, None, Some(edge_id.into()), [0.0, 0.0, 1.0]).expect("wire hit");
    let hovered = graph_interaction_dispatch(PublishedGraphInteraction::default(), edge, Some(&domain)).expect("wire hover");
    assert!(hovered.publish_hover);
    let dispatch = graph_interaction_dispatch(PublishedGraphInteraction::default(), snapshot, None).expect("domainless dispatch");
    assert!(!dispatch.publish_select && !dispatch.publish_hover);
    assert_eq!(dispatch.item_count(), 1, "the domain-independent viewport remains publishable");
}

#[test]
fn pointer_down_on_a_node_emits_the_graph_domain_selection_react_dispatches() {
    let _serialized = engine_surface_law_guard();
    let surface_id = "node-graph-attach-pick";
    drop_engine_surface(surface_id);
    let scene = flow_window_scene(surface_id);
    let bounds = Rect { x: 0.0, y: 0.0, w: 966.0, h: 836.0 };
    assert!(sync_node_graph_scene(&scene, "law-window", bounds, Theme::default().panel), "attach");

    let body = entity_screen_rect(surface_id, "node", "extrude");
    let (x, y) = (bounds.x + (body[0] + body[2] * 0.25) as f32, bounds.y + (body[1] + body[3] * 0.25) as f32);
    let actions = node_graph_pointer_down(surface_id, &scene.controller_id, bounds, x, y, 0, false, false, false, false);

    let select = actions.iter().find(|action| action.action == "interactionSelect").expect("pointer-down publishes interactionSelect");
    assert_eq!(select.controller_id, "generation3d");
    assert_eq!(
        action_fields(select),
        vec![
            ("domainId".to_owned(), "graph".to_owned()),
            ("merge".to_owned(), "replace".to_owned()),
            ("method".to_owned(), "pick".to_owned()),
            ("targets".to_owned(), r#"[{"granularity":"node","id":"flow-play-document.widget.extrude"}]"#.to_owned()),
        ],
        "byte-identical to React's nodeGraphSelectionActionArgs with nodeIds [extrude]"
    );
    let hover = actions.iter().find(|action| action.action == "interactionHover").expect("pointer-down publishes interactionHover");
    assert_eq!(
        action_fields(hover),
        vec![("channel".to_owned(), "pointer".to_owned()), ("domainId".to_owned(), "graph".to_owned()), ("targets".to_owned(), r#"[{"granularity":"handle","id":"flow-play-document.handle.extrude@wire"}]"#.to_owned()), ("windowId".to_owned(), "law-window".to_owned())],
        "a pick inside the node's input channel row (every point of this two-row node is a row) hovers that channel's handle while the pick still selects the node"
    );

    let output = entity_screen_rect(surface_id, "handle", "extrude@vector");
    let (px, py) = (bounds.x + (output[0] + output[2] * 0.5) as f32, bounds.y + (output[1] + output[3] * 0.5) as f32);
    let moved = node_graph_pointer_move(surface_id, &scene.controller_id, bounds, px, py, false, false, false);
    let channel_hover = moved.iter().find(|action| action.action == "interactionHover").expect("pointer-move publishes interactionHover");
    assert_eq!(
        action_fields(channel_hover),
        vec![("channel".to_owned(), "pointer".to_owned()), ("domainId".to_owned(), "graph".to_owned()), ("targets".to_owned(), r#"[{"granularity":"handle","id":"flow-play-document.handle.extrude@vector"}]"#.to_owned()), ("windowId".to_owned(), "law-window".to_owned())],
        "byte-identical to React's nodeGraphHoverActionArgs(\"extrude\", \"vector\") - moving onto another port qualifies the target by that channel"
    );

    let mut input = InputState::<ActionDescriptor>::default();
    let leave = semio_renderer_wgpu_engine_graph::node_graph::node_graph_pointer_leave_into;
    assert!(leave(surface_id, &scene.controller_id, &mut input).unwrap());
    let clear = input.take_action_step().unwrap().unwrap().into_descriptor().unwrap();
    assert_eq!(clear.action, "interactionHover");
    let args = clear.args.unwrap();
    assert_eq!(args["windowId"].as_str(), Some("law-window"));
    assert_eq!(args["targets"].as_str(), Some("[]"));
    assert!(!leave(surface_id, &scene.controller_id, &mut input).unwrap());
    assert!(input.take_action_step().unwrap().is_none());
    let reentered = node_graph_pointer_move(surface_id, &scene.controller_id, bounds, px, py, false, false, false);
    assert!(reentered.iter().any(|action| action.action == "interactionHover"));
    drop_engine_surface(surface_id);
}

#[test]
fn wheel_zoom_emits_the_node_graph_viewport_action_with_the_moved_camera() {
    let _serialized = engine_surface_law_guard();
    let surface_id = "node-graph-attach-viewport";
    drop_engine_surface(surface_id);
    let mut scene = flow_window_scene(surface_id);
    let bounds = Rect { x: 0.0, y: 0.0, w: 966.0, h: 836.0 };
    assert!(sync_node_graph_scene(&scene, "law-window", bounds, Theme::default().panel), "attach");

    let actions = node_graph_wheel(surface_id, &scene.controller_id, bounds, 480.0, 400.0, -120.0, false);
    let viewport = actions.iter().find(|action| action.action == "nodeGraphViewport").expect("wheel publishes nodeGraphViewport");

    let committed = ENGINE_SURFACES
        .with(|cell| {
            let map = cell.borrow();
            let Some(NodeGraphEngine::Flow(host)) = map.get(surface_id)?.node_graph.as_ref() else { return None };
            Some([host.host_snapshot.camera.x, host.host_snapshot.camera.y, host.host_snapshot.camera.zoom])
        })
        .expect("live flow host");
    assert!(committed[2] > 1.784_432_561_601_109_9, "a wheel-up zooms in from the fixture camera, got {}", committed[2]);
    assert_eq!(
        viewport.args,
        Some(semio_framework::dsl_value!({
            "surfaceId": surface_id,
            "viewport": { "x": committed[0], "y": committed[1], "zoom": committed[2] },
        })),
        "the published viewport is exactly the camera the host committed"
    );

    let updated = [committed[0] + 10.0, committed[1] - 8.0, committed[2]];
    scene.node_graph.as_mut().unwrap().viewport = Some(Viewport2d { x: updated[0], y: updated[1], zoom: updated[2] });
    assert!(sync_node_graph_scene(&scene, "law-window", bounds, Theme::default().panel));
    let (published, painted) = ENGINE_SURFACES.with(|cell| {
        let registry = cell.borrow();
        let Some(NodeGraphEngine::Flow(host)) = registry.get(surface_id)?.node_graph.as_ref() else { return None };
        let camera = &host.dag.graph.host_snapshot.camera;
        Some((host.camera(), [camera.x, camera.y, camera.zoom]))
    }).expect("live flow host");
    assert_eq!(published, updated);
    assert_eq!(painted, updated);

    drop_engine_surface(surface_id);
}

/// 🖼️ `Fit graph` publishes the camera it COMPUTED, not the one the scene shipped with. The control
/// (`🐚️Shell/🎯️targets/🧊️wgpu/🦀️.rs`, `shell.nodeGraph.fit::`) persists whatever
/// `node_graph_fit_camera` answers through `nodeGraphViewport`, so answering the pre-fit camera
/// re-publishes it forever — which is exactly what a Flow surface did while the fit landed on the
/// dag's derived paint copy. The shared rows live in
/// `🧰️framework/🔨️modules/🖼️canvas/🧫️fixtures/📷️camera-fit/🔣️.json` (`surfaceRows`); the host half of the law is
/// `🌊️flow/🖥️host/🧪️tests/🔬️unit/🦀️.rs`, `a_fitted_flow_surface_publishes_the_camera_it_computed`.
/// Ticket 26/09/09/PROCEDURAL-3D-END-TO-END.
#[test]
fn fit_graph_answers_the_fitted_camera_not_the_scene_camera() {
    let _serialized = engine_surface_law_guard();
    let surface_id = "node-graph-attach-fit";
    drop_engine_surface(surface_id);
    let scene = flow_window_scene(surface_id);
    let bounds = Rect { x: 0.0, y: 0.0, w: 483.0, h: 814.0 };
    assert!(sync_node_graph_scene(&scene, "law-window", bounds, Theme::default().panel), "attach");

    let scene_camera = [94.755_815_717_374_45, -97.508_331_346_796_68, 1.784_432_561_601_109_9];
    let fitted = semio_renderer_wgpu_engine_graph::node_graph::node_graph_fit_camera(surface_id).expect("a live graph can be framed");
    assert_ne!(fitted, scene_camera, "the fit must answer a camera it computed, not the scene's own");

    let (published, painted, coverage) = ENGINE_SURFACES
        .with(|cell| {
            let map = cell.borrow();
            let Some(NodeGraphEngine::Flow(host)) = map.get(surface_id)?.node_graph.as_ref() else { return None };
            Some((host.camera(), [host.dag.graph.host_snapshot.camera.x, host.dag.graph.host_snapshot.camera.y, host.dag.graph.host_snapshot.camera.zoom], flow::dag::camera_content_coverage(&host.dag.viewport, &host.dag.graph)))
        })
        .expect("live flow host");
    assert_eq!(fitted, published, "the answer the control persists is the surface's own published camera");
    assert_eq!(published, painted, "the published camera and the painted camera are one camera");
    assert!((coverage - 1.0).abs() <= 1e-6, "a fitted camera frames the whole graph, got {coverage}");
    drop_engine_surface(surface_id);
}

/// 🔲️ The framework `fitGraph` action persists the fitted camera the way a wheel zoom persists it: one `nodeGraphViewport` carrying exactly the camera the host installed, nothing when the camera did not move, and a fingerprint that keeps the NEXT gesture publishing. Ticket 26/09/09/PROCEDURAL-3D-END-TO-END.
#[test]
fn fit_graph_action_persists_the_fitted_camera_like_a_wheel_zoom() {
    let _serialized = engine_surface_law_guard();
    let surface_id = "node-graph-attach-fit-action";
    drop_engine_surface(surface_id);
    let scene = flow_window_scene(surface_id);
    let bounds = Rect { x: 0.0, y: 0.0, w: 483.0, h: 814.0 };
    assert!(sync_node_graph_scene(&scene, "law-window", bounds, Theme::default().panel), "attach");

    let fit = semio_renderer_wgpu_engine_graph::node_graph::node_graph_fit_action;
    let action = fit(surface_id, &scene.controller_id).expect("admitted").expect("the scene camera differs from the fit");
    let installed = ENGINE_SURFACES
        .with(|cell| {
            let map = cell.borrow();
            let Some(NodeGraphEngine::Flow(host)) = map.get(surface_id)?.node_graph.as_ref() else { return None };
            Some(host.camera())
        })
        .expect("live flow host");
    assert_eq!((action.controller_id.as_str(), action.action.as_str()), ("generation3d", "nodeGraphViewport"));
    assert_eq!(action.args, Some(semio_framework::dsl_value!({ "surfaceId": surface_id, "viewport": { "x": installed[0], "y": installed[1], "zoom": installed[2] } })), "the persisted viewport is exactly the installed camera");
    assert!(fit(surface_id, &scene.controller_id).expect("admitted").is_none(), "a camera that did not move publishes nothing");

    let wheel = node_graph_wheel(surface_id, &scene.controller_id, bounds, 240.0, 400.0, -120.0, false);
    assert!(wheel.iter().any(|action| action.action == "nodeGraphViewport"), "the fit recorded its fingerprint, so a later gesture still publishes");
    assert!(fit("node-graph-never-attached", &scene.controller_id).expect("admitted").is_none(), "a surface with no live graph answers nothing");
    drop_engine_surface(surface_id);
}

#[test]
fn projection_snapshot_rejects_invalid_node_graph_viewports() {
    let _serialized = engine_surface_law_guard();
    for camera in [[0.0, 0.0, 0.0], [f64::NAN, 0.0, 1.0], [0.0, f64::INFINITY, 1.0]] {
        assert!(matches!(graph_projection_snapshot(Vec::new(), None, None, None, camera), Err(semio_ui_action::BoundedActionFault::Structure)));
    }
}

/// 🏷️ The node and port CAPTIONS React prints inside every node body (`Polygon`, `ExtrudeCurve`,
/// `! wire`, `? x` …). They are OVERLAY glyphs the shell paints itself after the engine's own vector
/// raster, because the raster is a texture the flow host renders without text.
///
/// 🩸️ Two independent ways this lane can be dead, and the live generation3d flow window on 6118 was
/// the proof that it WAS: the label state can come back empty, or the glyphs can be painted into the
/// SAME draw layer as the engine raster — which the encoder walks `ui → overlay_ui → vector →
/// overlay_vector → raster`, so the opaque graph texture is composited ON TOP of every caption.
/// The window then shows node bodies, ports, wires and the minimap and not one word
/// (`📓️w13e-other-playgrounds-wgpu.md` §2.3.1).
#[test]
fn node_graph_paint_publishes_its_captions_over_the_engine_raster() {
    let _serialized = engine_surface_law_guard();
    let surface_id = "node-graph-attach-labels";
    drop_engine_surface(surface_id);
    let scene = flow_window_scene(surface_id);
    let bounds = Rect { x: 3.0, y: 54.0, w: 975.0, h: 814.0 };

    let painted = paint_scene_into_draw_list(&scene, bounds);
    let host_id = painted.owner.host_id.clone();
    let draw = painted.draw;

    let rows: Value = ENGINE_SURFACES
        .with(|cell| {
            let map = cell.borrow();
            let Some(NodeGraphEngine::Flow(host)) = map.get(&host_id)?.node_graph.as_ref() else { return None };
            serde_json::from_str(&host.label_overlay_paint_state_json().ok()?).ok()
        })
        .expect("the live flow host answers its label overlay state");
    let label_rows = rows.get("labels").and_then(Value::as_array).expect("label rows");
    let fixture: Value = serde_json::from_str((*NODE_GRAPH_SCENE_FIXTURE)).unwrap();
    let ports = label_rows.iter().filter(|row| row["kind"] == "port").count();
    let labels = label_rows.len();
    assert_eq!(ports, fixture["captionExpectation"]["ports"].as_u64().unwrap() as usize, "overlay state {rows:?}");
    assert_eq!(labels - ports, fixture["captionExpectation"]["nodes"].as_u64().unwrap() as usize);
    assert!(!label_rows.iter().any(|row| row["id"] == "column-preview"));
    for handle in fixture["captionExpectation"]["outputHandles"].as_array().unwrap() {
        let rect = entity_screen_rect(&host_id, "handle", handle.as_str().unwrap());
        assert!(rect.iter().all(|value| value.is_finite()));
    }

    let key = engine_raster_key(&host_id).expect("bounded engine raster key");
    let raster_layer = draw.layers.iter().position(|layer| layer.raster_instances.iter().any(|(instance_key, _)| instance_key == &key)).expect("the painted graph is composited into the window's draw list");
    let caption_layer = draw.layers.iter().position(|layer| !layer.overlay_ui_instances.is_empty()).expect("the caption overlay published glyph instances");
    assert!(caption_layer > raster_layer, "captions paint in a LATER layer than the engine raster ({caption_layer} vs {raster_layer}), or the opaque texture covers them");
    let glyphs: usize = draw.layers.iter().map(|layer| layer.overlay_ui_instances.len()).sum();
    assert!(glyphs >= labels, "every published caption reaches the draw list as glyphs, got {glyphs} for {labels} captions");
    semio_renderer_wgpu_ui_engine_tests::surface_fixtures::close_retained_surface_fixture(surface_id);
}

#[test]
fn graph_viewport_exit_preserves_newer_local_hover() {
    let _serialized = engine_surface_law_guard();
    let cases: Value = serde_json::from_str(include_str!("../../../🕸️NodeGraph/🧪️tests/🧫️fixtures/🔣️hover.json")).unwrap();
    let case = cases.as_array().unwrap().iter().find(|row| row["id"] == "retained graph preserves a local hover before the scene echo").unwrap();
    let surface_id = "node-graph-viewport-hover-ownership";
    drop_engine_surface(surface_id);
    let mut scene = flow_window_scene(surface_id);
    let bounds = Rect { x: 0.0, y: 0.0, w: 966.0, h: 836.0 };
    let mut input = InputState::default();
    let mut host_id = surface_id.to_owned();
    for (index, step) in case["steps"].as_array().unwrap().iter().enumerate() {
        if let Some(node) = step["localNode"].as_str() {
            let (x, y) = node_center_screen(&host_id, node, bounds);
            node_graph_pointer_move_into(&host_id, &scene.controller_id, bounds, x, y, false, false, false, &mut input).unwrap();
        }
        scene.node_graph.as_mut().unwrap().hover = serde_json::from_value(step["scene"].clone()).unwrap();
        if index == 0 {
            host_id = paint_scene_into_draw_list(&scene, bounds).owner.host_id.clone();
            scene.host_id = host_id.clone();
        } else {
            assert!(sync_node_graph_scene(&scene, "law-window", bounds, Theme::default().panel));
        }
        let live = ENGINE_SURFACES.with(|cell| {
            let registry = cell.borrow();
            let Some(NodeGraphEngine::Flow(host)) = registry.get(&host_id).unwrap().node_graph.as_ref() else { panic!("fixture uses Flow") };
            flow::dag::hovered_node_id(&host.dag.viewport, &host.dag.graph)
        });
        assert_eq!(live.as_deref(), step["live"].as_str(), "scene update {index}");
    }
    semio_renderer_wgpu_ui_engine_tests::surface_fixtures::close_retained_surface_fixture(surface_id);
}

#[test]
fn graph_scene_uses_the_interaction_window_for_hover_arbitration() {
    let _serialized = engine_surface_law_guard();
    let cases: Value = serde_json::from_str(include_str!("../../../🕸️NodeGraph/🧪️tests/🧫️fixtures/🔣️hover.json")).unwrap();
    let case = cases.as_array().unwrap().iter().find(|row| row["id"] == "a newer graph ray ignores its own delayed echo").unwrap();
    let surface_id = "hover-origin-host";
    let window_id = case["window"].as_str().unwrap();
    drop_engine_surface(surface_id);
    let mut scene = flow_window_scene(surface_id);
    let bounds = Rect { x: 0.0, y: 0.0, w: 966.0, h: 836.0 };
    assert!(sync_node_graph_scene(&scene, window_id, bounds, Theme::default().panel));
    let mut input = InputState::default();
    for (index, step) in case["steps"].as_array().unwrap().iter().enumerate() {
        if let Some(node) = step["localNode"].as_str() {
            let (x, y) = node_center_screen(surface_id, node, bounds);
            node_graph_pointer_move_into(surface_id, &scene.controller_id, bounds, x, y, false, false, false, &mut input).unwrap();
        }
        if let Some(hover) = step.get("scene") {
            scene.node_graph.as_mut().unwrap().hover = serde_json::from_value(hover.clone()).unwrap();
            assert!(sync_node_graph_scene(&scene, window_id, bounds, Theme::default().panel));
        }
        let live = ENGINE_SURFACES.with(|cell| {
            let registry = cell.borrow();
            let Some(NodeGraphEngine::Flow(host)) = registry.get(surface_id).unwrap().node_graph.as_ref() else { panic!("fixture uses Flow") };
            flow::dag::hovered_node_id(&host.dag.viewport, &host.dag.graph)
        });
        assert_eq!(live.as_deref(), step["live"].as_str(), "scene update {index}");
    }
    drop_engine_surface(surface_id);
}

#[test]
fn flow_canvas_restores_and_publishes_same_named_directional_channels() {
    use flow::infinite::board::schema::dag_input::DagChannelDirection;
    use semio_ui_scene_node_graph::NodeGraphHover;
    let _serialized = engine_surface_law_guard();
    let fixture: Value = serde_json::from_str(&NODE_GRAPH_SCENE_FIXTURE).unwrap();
    let directional = &fixture["directional"];
    let widget = directional["widget"]["id"].as_str().unwrap();
    let channel = directional["widget"]["name"].as_str().unwrap();
    let bounds = Rect { x: 0.0, y: 0.0, w: 966.0, h: 836.0 };

    for lod in ["detail", "normal"] {
        let surface_id = format!("flow-directional-{lod}");
        let mut scene = flow_window_scene(&surface_id);
        let graph = scene.node_graph.as_mut().unwrap();
        let mut snapshot: Value = serde_json::from_str(graph.host_snapshot_json.as_deref().unwrap()).unwrap();
        snapshot["widgets"].as_array_mut().unwrap().push(directional["widget"].clone());
        snapshot["layout"][widget] = json!({ "x": 80, "y": 280 });
        graph.host_snapshot_json = Some(snapshot.to_string());
        graph.nodes = vec![serde_json::from_value(directional["node"].clone()).unwrap()];
        graph.selection_granularity = Some("handle".into());
        graph.lod_json = Some(json!({ "automatic": false, "forcedLabel": lod }).to_string());

        for port in directional["ports"].as_array().unwrap() {
            let direction: DagChannelDirection = serde_json::from_value(port["direction"].clone()).unwrap();
            let semantic = port["id"].as_str().unwrap();
            let target = port["target"].as_str().unwrap();
            let graph = scene.node_graph.as_mut().unwrap();
            graph.selection = vec![target.into()];
            graph.hover = Some(NodeGraphHover { node_id: Some(widget.into()), port_id: Some(semantic.into()), edge_id: None, port_ids: Vec::new(), hover_source_window_id: Some(None) });
            assert!(sync_node_graph_scene(&scene, "law-window", bounds, Theme::default().panel));
            let (x, y) = ENGINE_SURFACES.with(|cell| {
                let map = cell.borrow();
                let entry = map.get(&surface_id).unwrap();
                let Some(NodeGraphEngine::Flow(host)) = entry.node_graph.as_ref() else { panic!("real Flow engine") };
                let hover = host.dag.graph.hovered_channel().expect("scene restores native typed hover");
                assert_eq!((hover.widget_id.as_str(), hover.port.as_str(), hover.direction), (widget, channel, direction));
                let selected = host.selected_channels();
                assert_eq!(selected.as_slice(), &[hover]);
                let id = host.dag.graph.handle_id_for_channel(widget, channel, Some(direction)).unwrap();
                let position = host.dag.graph.engine.render_snapshot().handles.iter().find(|(handle, _, _)| *handle == id).unwrap().1;
                let camera = &host.dag.graph.host_snapshot.camera;
                let x = bounds.x + bounds.w * 0.5 + ((position.x - camera.x) * camera.zoom) as f32;
                let y = bounds.y + bounds.h * 0.5 + ((position.y - camera.y) * camera.zoom) as f32;
                (x, y)
            });
            let actions = node_graph_pointer_move(&surface_id, &scene.controller_id, bounds, x, y, false, false, false);
            let expected = json!([{ "granularity": "handle", "id": format!("flow-play-document.handle.{target}") }]).to_string();
            for action in ["interactionSelect", "interactionHover"] {
                let payload = actions.iter().find(|item| item.action == action).expect(action);
                assert!(action_fields(payload).contains(&("targets".into(), expected.clone())));
            }
        }
        semio_renderer_wgpu_ui_engine_tests::surface_fixtures::close_retained_surface_fixture(&surface_id);
    }
}

fn live_flow<T>(surface_id: &str, read: impl FnOnce(&flow::FlowHost) -> T) -> T {
    ENGINE_SURFACES.with(|cell| {
        let map = cell.borrow();
        let Some(NodeGraphEngine::Flow(host)) = map.get(surface_id).and_then(|entry| entry.node_graph.as_ref()) else { panic!("live flow host") };
        read(host)
    })
}

fn chrome_over_node(surface_id: &str, node_id: &str) -> [f64; 4] {
    live_flow(surface_id, |host| {
        let node = host.dag.graph.host_snapshot.nodes.iter().find(|node| node.id == node_id).expect("fixture node");
        let camera = host.camera();
        let x = (node.x - camera[0]) * camera[2] + f64::from(host.dag.viewport.width) / 2.0;
        let y = (node.y - camera[1]) * camera[2] + f64::from(host.dag.viewport.height) / 2.0;
        [x - 5.0, y - 5.0, x + 5.0, y + 5.0]
    })
}

#[test]
fn a_new_selection_under_chrome_eases_clear_publishes_once_and_yields_to_the_user() {
    let _serialized = engine_surface_law_guard();
    let surface_id = "node-graph-attach-view-shift";
    drop_engine_surface(surface_id);
    let mut scene = flow_window_scene(surface_id);
    let bounds = Rect { x: 0.0, y: 0.0, w: 483.0, h: 814.0 };
    let step = semio_renderer_wgpu_engine_graph::node_graph::node_graph_step_view;
    let moving = semio_renderer_wgpu_engine_graph::node_graph::node_graph_view_moving;
    let actions = |input: &mut InputState<ActionDescriptor>| semio_renderer_wgpu_frame_actions::collect_fixture_actions(input);
    let mut input = InputState::default();
    assert!(sync_node_graph_scene(&scene, "law-window", bounds, Theme::default().panel), "attach");
    semio_renderer_wgpu_engine_graph::node_graph::node_graph_fit_camera(surface_id).expect("framed");

    scene.node_graph.as_mut().expect("graph").selection = vec!["height".to_string()];
    sync_node_graph_scene(&scene, "law-window", bounds, Theme::default().panel);
    let chrome = [chrome_over_node(surface_id, "height")];
    let from = live_flow(surface_id, |host| host.camera());
    step(surface_id, &scene.controller_id, &chrome, 0.0, &mut input).expect("admitted");
    assert!(moving(surface_id));
    assert_eq!(live_flow(surface_id, |host| host.camera()), from, "the move starts where the view is");
    step(surface_id, &scene.controller_id, &chrome, 90.0, &mut input).expect("admitted");
    let halfway = live_flow(surface_id, |host| host.camera());
    assert_ne!(halfway, from);
    step(surface_id, &scene.controller_id, &chrome, 1000.0, &mut input).expect("admitted");
    let arrived = live_flow(surface_id, |host| host.camera());
    assert_ne!(arrived, halfway);
    assert!(actions(&mut input).is_empty(), "nothing is published while the view moves");
    step(surface_id, &scene.controller_id, &chrome, 1016.0, &mut input).expect("admitted");
    assert_eq!(actions(&mut input).iter().map(|action| action.action.as_str()).collect::<Vec<_>>(), ["nodeGraphViewport"]);
    assert!(!moving(surface_id));

    scene.node_graph.as_mut().expect("graph").selection = vec!["radius".to_string()];
    sync_node_graph_scene(&scene, "law-window", bounds, Theme::default().panel);
    let chrome = [chrome_over_node(surface_id, "radius")];
    step(surface_id, &scene.controller_id, &chrome, 2000.0, &mut input).expect("admitted");
    node_graph_wheel(surface_id, &scene.controller_id, bounds, 240.0, 400.0, -120.0, false);
    let zoomed = live_flow(surface_id, |host| host.camera());
    step(surface_id, &scene.controller_id, &chrome, 2090.0, &mut input).expect("admitted");
    assert_eq!(live_flow(surface_id, |host| host.camera()), zoomed, "a zoom ends the move");
    assert!(!moving(surface_id));
    assert!(actions(&mut input).is_empty());

    semio_renderer_wgpu_engine_graph::node_graph::node_graph_set_presentation(surface_id, "en", true);
    scene.node_graph.as_mut().expect("graph").selection = vec!["sides".to_string()];
    sync_node_graph_scene(&scene, "law-window", bounds, Theme::default().panel);
    let chrome = [chrome_over_node(surface_id, "sides")];
    let before = live_flow(surface_id, |host| host.camera());
    step(surface_id, &scene.controller_id, &chrome, 3000.0, &mut input).expect("admitted");
    assert_ne!(live_flow(surface_id, |host| host.camera()), before, "reduced motion arrives at once");
    drop_engine_surface(surface_id);
}

#[test]
fn the_scene_states_its_evaluation_and_provisional_nodes_and_tidy_needs_two() {
    let _serialized = engine_surface_law_guard();
    let surface_id = "node-graph-attach-evaluation";
    drop_engine_surface(surface_id);
    let mut scene = flow_window_scene(surface_id);
    let bounds = Rect { x: 0.0, y: 0.0, w: 483.0, h: 814.0 };
    let tidy = semio_renderer_wgpu_engine_graph::node_graph::node_graph_tidy_action;
    let graph = scene.node_graph.as_mut().expect("graph");
    graph.capabilities_json = Some(r#"{"engine":"flow","evaluation":{"cancel":"flowEvalCancel","run":"evaluate","halted":false,"provisional":["height"]}}"#.to_string());
    graph.status_json = Some(r#"{"height":{"status":"computing"}}"#.to_string());
    graph.selection = vec!["height".to_string()];
    assert!(sync_node_graph_scene(&scene, "law-window", bounds, Theme::default().panel), "attach");
    let evaluation = semio_renderer_wgpu_engine_graph::node_graph::node_graph_evaluation(surface_id).expect("offered");
    assert_eq!((evaluation.done, evaluation.total, evaluation.action()), (0, 1, Some("flowEvalCancel")));
    let marked = semio_renderer_wgpu_engine_graph::node_graph::node_graph_provisional(surface_id);
    assert_eq!(marked.iter().map(|(id, _)| id.as_str()).collect::<Vec<_>>(), ["height"]);
    assert!(tidy(surface_id, &scene.controller_id).is_none(), "one selected node is left alone");

    scene.node_graph.as_mut().expect("graph").selection = ["height", "radius", "sides", "profile", "extrusion-axis", "extrude", "column-preview"].map(str::to_string).to_vec();
    sync_node_graph_scene(&scene, "law-window", bounds, Theme::default().panel);
    let edit = tidy(surface_id, &scene.controller_id).expect("the selection is laid out");
    assert_eq!((edit.controller_id.as_str(), edit.action.as_str()), (scene.controller_id.as_str(), "nodeGraphEdit"));
    drop_engine_surface(surface_id);
}
