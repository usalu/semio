use super::*;

#[test]
fn definition_declares_the_canvas_2d_surface_and_body_key() {
    let def = definition();
    assert_eq!(def.body_key, BODY_KEY);
    assert!(matches!(def.surface_kind, SurfaceKind::Canvas2d));
}

#[test]
fn preview_has_an_empty_canvas_until_evaluation_publishes() {
    assert!(evaluated_layers(None).is_empty());
    let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(render_evaluation(None, semio_ui_locale::Locale::En).expect("viewer fixture"))).expect("render json");
    assert!(json.contains("canvas-2d"));
}

#[test]
fn published_evaluation_projects_a_portable_rectangle() {
    let evaluation = r#"{"$schema":"draw.drawing","handle":"ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff","projection":"{\"fill\":[1.0,0.0,0.0,1.0],\"height\":17.0,\"width\":42.0,\"x\":0.0,\"y\":0.0}"}"#;
    let layers = evaluated_layers(Some(evaluation));
    assert_eq!(layers.len(), 1);
    let fill = layers[0].get("fill").expect("portable fill");
    assert_eq!(fill.get("kind").and_then(semio_framework_pack_json::Value::as_str), Some("solid"));
    assert_eq!(fill.get("color").and_then(semio_framework_pack_json::Value::as_array).unwrap().iter().map(semio_framework_pack_json::Value::as_f64).collect::<Vec<_>>(), vec![Some(1.0), Some(0.0), Some(0.0), Some(1.0)]);
    let node = render_evaluation(Some(evaluation), semio_ui_locale::Locale::En).expect("evaluated viewer scene");
    let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(node)).expect("render json");
    assert!(json.contains("generation2d-view-preview-ffffffff"));
    assert_eq!(layers[0].get("id").and_then(semio_framework_pack_json::Value::as_str), Some("generation2d-view-preview-ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff-0"));
}
