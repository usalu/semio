use super::*;

#[semio_framework_async_macros::async_test]
async fn create_raster_viewer_builds_a_definition_for_the_viewer_role() {
    let def = create_raster_viewer();
    assert_eq!(def.role, semio_framework::AppRole::Viewer);
    assert_eq!(def.dialect, RASTER_DIALECT.into());
    let image = def.window_kinds.iter().find(|window| window.id == composite::RASTER_VIEW_WINDOW_COMPOSITE).unwrap();
    let navigator = def.window_kinds.iter().find(|window| window.id == navigator::RASTER_VIEW_WINDOW_NAVIGATOR).unwrap();
    assert!(image.initial_utility_id.is_some());
    assert!(navigator.initial_utility_id.is_none());
}

#[semio_framework_async_macros::async_test]
async fn viewer_dialect_matches_the_artifact_coordinate() {
    assert_eq!(<RasterViewer as ArtifactViewer>::DIALECT, RASTER_DIALECT);
}

#[test]
fn navigator_captures_the_live_image_and_rejects_closed_target() {
    let mut view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    view.window_instances = [("image-a", composite::RASTER_VIEW_WINDOW_COMPOSITE), ("image-b", composite::RASTER_VIEW_WINDOW_COMPOSITE), ("navigator", navigator::RASTER_VIEW_WINDOW_NAVIGATOR)].into_iter().map(|(id, kind)| semio_plugin::ViewWindowInstance { id: id.into(), window_kind_id: kind.into() }).collect();
    view.window_id = Some("navigator".into());
    view.focused_window_id = Some("image-b".into());
    let command = RasterViewCommand::Recenter(ViewerRecenter { target_window_id: "image-b".into(), x: 2.0, y: 3.0 });
    assert_eq!(RasterViewer::retained_typed_window_config_target("recenterComposite", &command, Some(&view)).unwrap(), Some(("image-b", composite::RASTER_VIEW_WINDOW_COMPOSITE)));
    view.window_instances.retain(|window| window.id != "image-b");
    assert!(RasterViewer::retained_typed_window_config_target("recenterComposite", &command, Some(&view)).is_err());
}

#[test]
fn navigation_command_round_trips() {
    use protocol::OpBinary;
    let command = RasterViewCommand::Recenter(ViewerRecenter { target_window_id: "image".into(), x: 2.0, y: -3.0 });
    assert_eq!(RasterViewCommand::decode_op(&command.encode_op().unwrap()).unwrap(), command);
}

#[test]
fn action_bridge_accepts_routing_metadata_and_rejects_other_fields() {
    use semio_framework_value::{DslValue, ToValue};
    let camera = DslValue::Object(vec![("x".into(), 1.0f64.to_value()), ("y".into(), 2.0f64.to_value()), ("zoom".into(), 3.0f64.to_value())]);
    let mut args = Some(DslValue::Object(vec![("windowId".into(), DslValue::String("image".into())), ("surfaceId".into(), DslValue::String("surface".into())), ("camera".into(), camera)]));
    assert!(matches!(RasterViewer::command_from_action("setCamera", &mut args, &mut None), Ok(RasterViewCommand::Camera(_))));
    let mut args = Some(DslValue::Object(vec![("windowId".into(), DslValue::String("navigator".into())), ("targetWindowId".into(), DslValue::String("image".into())), ("x".into(), 2.0f64.to_value()), ("y".into(), 3.0f64.to_value())]));
    assert!(matches!(RasterViewer::command_from_action("recenterComposite", &mut args, &mut None), Ok(RasterViewCommand::Recenter(_))));
    let mut args = Some(DslValue::Object(vec![("windowId".into(), DslValue::String("image".into())), ("value".into(), DslValue::String("2.5".into()))]));
    assert!(matches!(RasterViewer::command_from_action("setCameraZoom", &mut args, &mut None), Ok(RasterViewCommand::Zoom(ViewerZoom { zoom })) if zoom == 2.5));
    let mut args = Some(DslValue::Object(vec![("zoom".into(), 2.0f64.to_value()), ("unexpected".into(), DslValue::Bool(true))]));
    assert!(RasterViewer::command_from_action("setCameraZoom", &mut args, &mut None).is_err());
}

#[test]
fn viewer_registration_accepts_every_navigation_cancellation_proof() {
    let _ = semio_plugin::app::viewer_registration::<RasterViewer>(create_raster_viewer());
}

/// 🚧️ No declared action of this viewer leads nowhere.
#[semio_framework_async_macros::async_test]
async fn every_declared_action_has_a_handler() {
    semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::ViewerApp<RasterViewer>>(create_raster_viewer).await;
}
