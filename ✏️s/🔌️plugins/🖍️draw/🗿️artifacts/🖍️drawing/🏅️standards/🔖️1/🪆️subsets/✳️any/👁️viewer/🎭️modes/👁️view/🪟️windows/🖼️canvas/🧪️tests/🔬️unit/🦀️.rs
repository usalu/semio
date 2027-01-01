use super::*;

#[semio_framework_async_macros::async_test]
async fn definition_declares_a_canvas2d_window() {
    let def = definition();
    assert_eq!(def.id, WINDOW_KIND_ID);
    assert_eq!(def.surface_kind, SurfaceKind::Canvas2d);
}

#[semio_framework_async_macros::async_test]
async fn render_produces_a_scene_node_for_the_default_document() {
    let document = semio_s_artifact_draw_drawing_model::default_drawing_document("empty", None);
    let _node = render(None,&document,semio_plugin::Locale::En);
}

#[test]
fn drawing_viewer_framing_uses_the_artifact_world_bounds() {
    let document = semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot { artboard: Some(semio_s_artifact_draw_drawing_model::DrawingArtboard { width: 200.0,height: 300.0 }),..Default::default() };
    let tree = semio_plugin::built_to_component_tree(render(Some(&DocumentScenePlan::default()),&document,semio_plugin::Locale::En).unwrap());
    let scene: Canvas2dScene = match &tree.root.component {
        semio_plugin::Component::Surface(surface) => semio_ui_scene::decode(surface).unwrap(),
        _ => panic!("viewer must publish a canvas surface"),
    };
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(tree).unwrap();
    assert_eq!(scene.framing.unwrap().bounds,[0.0,0.0,200.0,300.0]);
}

#[test]
fn camera_only_renders_reuse_records_for_the_exact_mount_and_build() {
    let rules: Vec<serde_json::Value> = serde_json::from_str(include_str!("🔣️projection-authority.json")).unwrap();
    let plan = DocumentScenePlan::default();
    let before = layer_builds();
    for rule in rules {
        if let Some(closed) = rule["close"].as_u64() {
            forget_instance(closed as u32);
            continue;
        }
        let number = |name| rule[name].as_u64().unwrap();
        let base = number("revision");
        let source = SceneIdentity { instance: number("instance") as u32, base, generation: 1, revision: [base as u8;32] };
        let width = number("width") as f64;
        let document = DrawingSnapshot { artboard: Some(DrawingArtboard { width, height: 300.0 }), ..Default::default() };
        let moved = config::DrawingViewerCanvasWindowConfig {
            viewport: store::Viewport2d { x: number("pan") as f64, y: 0.0, zoom: 1.0 },
            framed: false,
        };
        let scene = camera_scene(Some(&plan), Some((source, number("build") as u32)), &document, &moved, None).unwrap();
        assert_eq!(scene.framing.unwrap().bounds, [0.0,0.0,width,300.0]);
        assert_eq!(u64::from(layer_builds() - before), number("builds"), "{rule}");
    }
    let before = layer_builds();
    let document = DrawingSnapshot::default();
    for _ in 0..2 {
        render(Some(&plan), &document, semio_plugin::Locale::En).unwrap();
    }
    assert_eq!(layer_builds() - before, 2);
}

#[test]
fn mounted_viewer_advertises_both_borrowed_lanes() {
    struct Segment { length: usize, digest: u64 }
    impl semio_plugin::ScenePageSegment for Segment {
        fn start(&self) -> usize { 0 }
        fn end(&self) -> usize { self.length }
        fn digest(&self) -> u64 { self.digest }
    }
    let document = semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot { artboard: Some(semio_s_artifact_draw_drawing_model::DrawingArtboard { width: 200.0,height: 300.0 }),..Default::default() };
    let payload = serde_json::json!([{ "assetId": "bitmap" }]).to_string();
    let digest = u64::from_str_radix(&semio_ui_scene::scene_lane_hash(&payload), 16).unwrap();
    let segment = Segment { length: payload.len(), digest: semio_ui_contract::window_resource::WindowResource::new("viewer", "fixture", &payload).unwrap().digest };
    let view = semio_framework::ViewModel {
        window_id: Some("viewer".into()),
        tree_windows: vec![semio_framework::TreeWindowRequest { body_key: BODY_KEY.into(), node_key: semio_ui_contract::window_resource::WINDOW_RESOURCE_SCENE_SUPPORT_KEY.into(), open: None, offset: 0, rows: 0 }],
        ..semio_framework::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    };
    let bounds = [-4.0, -3.0, 100.0, 200.0];
    let scene = camera_scene(Some(&DocumentScenePlan::default()), None, &document, &config::DrawingViewerCanvasWindowConfig::default(), Some(MountedFrame { dimensions: [100.0, 200.0], bounds })).unwrap();
    let inline = scene.layers_json.len();
    let tree = semio_plugin::built_to_component_tree(raster_surface(scene, &payload, digest, std::slice::from_ref(&segment), &view).unwrap());
    let scene: Canvas2dScene = match &tree.root.component { semio_plugin::Component::Surface(surface) => semio_ui_scene::decode(surface).unwrap(), _ => panic!("viewer must publish a canvas surface") };
    assert_eq!(scene.lanes.iter().map(|lane| lane.lane.as_str()).collect::<Vec<_>>(), vec!["layers", "rasterSources"]);
    assert_eq!(scene.lanes.iter().map(|lane| lane.bytes as usize).collect::<Vec<_>>(), vec![inline, payload.len()]);
    assert_eq!(scene.framing.unwrap().bounds, bounds);
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(tree).unwrap();
}
