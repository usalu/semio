use super::*;

#[semio_framework_async_macros::async_test]
async fn definition_declares_a_world3d_model_window() {
    let def = definition();
    assert_eq!(def.id, WINDOW_KIND_ID);
    assert_eq!(def.surface_kind, SurfaceKind::World3d);
}

#[semio_framework_async_macros::async_test]
async fn render_produces_a_scene_node_for_the_default_document() {
    let scene = semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::default_remodeling_scene();
    let _node = render(&scene, &Default::default(), semio_plugin::Locale::En);
}

#[semio_framework_async_macros::async_test]
async fn the_placeholder_mesh_is_never_shown_as_a_result() {
    let scene = semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::default_remodeling_scene();
    let view = remodeling_view_data(&scene, Default::default());
    assert!(view.mesh_json.is_none());
    assert_eq!(world_meshes_json(None, Vec::new()), "[]");
    assert_eq!(world_instances_json(&scene, &view, &Default::default(), Vec::new()), "[]");
}

#[semio_framework_async_macros::async_test]
async fn the_viewer_offers_the_layers_the_display_mode_and_the_cameras_in_both_languages() {
    let measures = window_measures(&Default::default(), semio_plugin::Locale::De, false);
    assert_eq!(measures.len(), 3);
    assert!(format!("{measures:?}").contains("Darstellung"));
    assert!(format!("{:?}", window_measures(&Default::default(), semio_plugin::Locale::En, false)).contains("Display"));
}

#[test]
fn camera_and_photo_options_change_independently() {
    let mut show = RemodelingViewerShow::default();
    assert!(show.cameras && show.photos);
    *show.layer("cameras").unwrap() = false;
    assert!(!show.cameras && show.photos);
    *show.layer("photos").unwrap() = false;
    assert!(!show.cameras && !show.photos);
    *show.layer("cameras").unwrap() = true;
    assert!(show.cameras && !show.photos);

    let measures = window_measures(&show, semio_plugin::Locale::En, false);
    let WindowMeasure::Group { children, .. } = &measures[0] else { panic!("layers group"); };
    assert!(children.iter().any(|measure| matches!(measure, WindowMeasure::Toggle { id, pressed: true, .. } if id == "remodeling-view-layer-cameras")));
    assert!(children.iter().any(|measure| matches!(measure, WindowMeasure::Toggle { id, pressed: false, .. } if id == "remodeling-view-layer-photos")));
}
