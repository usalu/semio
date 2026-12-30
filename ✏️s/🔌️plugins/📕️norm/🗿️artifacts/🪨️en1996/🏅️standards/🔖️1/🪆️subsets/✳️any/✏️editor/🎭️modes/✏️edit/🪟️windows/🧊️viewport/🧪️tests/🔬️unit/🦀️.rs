use crate::modes::edit::windows::viewport::*;
use crate::unit_tests::context;
use semio_s_artifact_norm_en1996_scene::chosen_load_case;

#[semio_framework_async_macros::async_test]
async fn definition_declares_this_windows_body_key() {
    assert_eq!(definition().body_key, BODY_VIEWPORT);
    assert_eq!(definition().id, WINDOW_VIEWPORT);
    assert_eq!(definition().surface_kind, semio_plugin::SurfaceKind::World3d);
}

#[semio_framework_async_macros::async_test]
async fn renders_a_world_surface_without_json_text() {
    let mut app = context::app_with_registry().await;
    let rendered = context::render(&mut app, BODY_VIEWPORT).await;
    assert!(rendered.contains("world-3d") || rendered.contains("World3d") || rendered.contains("world3d"), "the viewport body must render the world surface: {rendered}");
    assert!(!rendered.contains("\"members\""), "no document JSON in the viewport");
    context::close(&mut app);
}

/// 🏋️ A selected load case, or a concentrated load of it picked in the scene, puts the span grip of that load case on the floor of its wall, although the floor itself is not selected; its release writes the row of that load case. The interaction addresses are resolved as in the app.
#[test]
fn a_selected_load_case_offers_its_own_floor_span_grip() {
    let document = semio_s_artifact_norm_en1996_model::En1996Snapshot::full_showcase();
    let report = semio_s_plugin_norm_compliance::CheckReport::default();
    let wall = document.walls.iter().find(|wall| wall.load_cases.len() > 1 && wall.load_cases[1].concentrated.len() == 1).expect("a wall with a second load case");
    let (case, load) = (&wall.load_cases[1], &wall.load_cases[1].concentrated[0]);
    let concentrated = format!("{}:{}{}-{}", wall.id, semio_s_artifact_norm_en1996_scene_kit::CONCENTRATED_TAG, case.id, load.id);
    let address = semio_s_plugin_norm_app_surface::viewport3d::picking::entity_address(semio_s_plugin_norm_structural_scene::EntityKind::Load, &concentrated).expect("address");
    let wall_address = semio_s_plugin_norm_app_surface::viewport3d::picking::entity_address(semio_s_plugin_norm_structural_scene::EntityKind::Group, &wall.id).expect("address");
    for picked in [vec![wall_address, case.id.clone()], vec![address]] {
        let selection = semio_s_plugin_norm_app_surface::NormSelection::resolve(&report, None, &picked);
        assert_eq!(chosen_load_case(&document, &selection.entities), Some((wall.id.as_str(), case.id.as_str())), "{picked:?}");
        let scene = semio_s_artifact_norm_en1996_scene::live_scene_showing(&document, &report, Some(&case.id));
        let grips = grips_of(&document, &scene, &selection);
        let spans: Vec<_> = grips.iter().filter(|grip| grip.id.ends_with("-span")).collect();
        assert_eq!(spans.len(), 1, "{spans:?}");
        assert_eq!(spans[0].writes[0].path, format!("walls[id={}].loadCases[id={}].slabSpanM", wall.id, case.id));
    }
    assert_eq!(chosen_load_case(&document, &[wall.id.clone()]), None);
}
