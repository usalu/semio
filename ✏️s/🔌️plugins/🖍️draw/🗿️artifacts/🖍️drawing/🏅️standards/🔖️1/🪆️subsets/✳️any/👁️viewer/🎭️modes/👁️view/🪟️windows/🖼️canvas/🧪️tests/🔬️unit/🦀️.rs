use super::*;

#[test]
fn viewer_frames_the_retained_raster_scene_from_its_publication() {
    let row: serde_json::Value = serde_json::from_str(include_str!("raster-framing.json")).unwrap();
    let dimensions: [f64; 2] = serde_json::from_value(row["publishedArtboard"].clone()).unwrap();
    let bounds: [f64; 4] = serde_json::from_value(row["publishedBounds"].clone()).unwrap();
    let next: [f64; 2] = serde_json::from_value(row["incomingArtboard"].clone()).unwrap();
    let snapshot = |[width, height]| DrawingSnapshot { artboard: Some(DrawingArtboard { width, height }), ..Default::default() };
    let config = config::DrawingViewerCanvasWindowConfig::default();
    let plan = DocumentScenePlan::default();
    let original = camera_scene(Some(&plan), Some(41), &snapshot(dimensions), &config, None).unwrap();
    let retained = camera_scene(Some(&plan), Some(41), &snapshot(next), &config, Some(MountedFrame { dimensions, bounds })).unwrap();
    let vector = camera_scene(Some(&plan), Some(41), &snapshot(next), &config, None).unwrap();
    assert_eq!(retained.layers_json, original.layers_json);
    assert_ne!(retained.layers_json, vector.layers_json);
    assert_eq!(retained.framing.unwrap().bounds, bounds);
    assert_eq!(vector.framing.unwrap().bounds, [0.0, 0.0, next[0], next[1]]);
}

#[test]
fn viewer_rejects_unavailable_or_incomplete_raster_transport() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("raster-admission.json")).unwrap();
    let document = DrawingSnapshot::default();
    let empty = semio_framework_value::paged::PagedBytes::<{ usize::MAX }>::default();
    for row in rows {
        let mut view = semio_plugin::ViewModel::new(semio_plugin::Locale::En, semio_ui_locale::Terminology::Native);
        view.window_id = Some("viewer".into());
        if row["receiver"].as_bool().unwrap() {
            view.tree_windows.push(semio_framework::TreeWindowRequest {
                body_key: BODY_KEY.into(),
                node_key: semio_ui_contract::window_resource::WINDOW_RESOURCE_SCENE_SUPPORT_KEY.into(),
                open: None,
                offset: 0,
                rows: 0,
            });
        }
        let lane = row["raster"].as_bool().unwrap().then_some(LaneView { lane: &empty, digest: 0, segments: &[] });
        let frame = row["frame"].as_bool().unwrap().then_some(MountedFrame { dimensions: [1.0, 1.0], bounds: [0.0, 0.0, 1.0, 1.0] });
        let result = render_mounted(None, 0, &document, &config::DrawingViewerCanvasWindowConfig::default(), &view, lane, frame);
        assert_eq!(result.is_ok(), row["rendered"].as_bool().unwrap(), "{row}");
    }
}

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
fn camera_only_renders_reuse_the_projected_records_of_one_plan_build() {
    let document = semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot { artboard: Some(DrawingArtboard { width: 200.0,height: 300.0 }),..Default::default() };
    let plan = DocumentScenePlan::default();
    let before = layer_builds();
    let moved = |x: f64| config::DrawingViewerCanvasWindowConfig { viewport: store::Viewport2d { x,y: 0.0,zoom: 1.0 },framed: false };
    for step in 0..5 {
        render_with_camera(Some(&plan),Some(41),&document,&moved(f64::from(step)),semio_plugin::Locale::En).unwrap();
    }
    assert_eq!(layer_builds() - before, 1);
    render_with_camera(Some(&plan),Some(42),&document,&config::DrawingViewerCanvasWindowConfig::default(),semio_plugin::Locale::En).unwrap();
    assert_eq!(layer_builds() - before, 2);
    let resized = semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot { artboard: Some(DrawingArtboard { width: 201.0,height: 300.0 }),..Default::default() };
    render_with_camera(Some(&plan),Some(42),&resized,&config::DrawingViewerCanvasWindowConfig::default(),semio_plugin::Locale::En).unwrap();
    assert_eq!(layer_builds() - before, 3);
    render_with_camera(Some(&plan),None,&document,&config::DrawingViewerCanvasWindowConfig::default(),semio_plugin::Locale::En).unwrap();
    render_with_camera(Some(&plan),None,&document,&config::DrawingViewerCanvasWindowConfig::default(),semio_plugin::Locale::En).unwrap();
    assert_eq!(layer_builds() - before, 5);
}
