use super::*;

#[semio_framework_async_macros::async_test]
async fn definition_declares_a_world3d_shape_window() {
    let def = definition();
    assert_eq!(def.id, WINDOW_KIND_ID);
    assert_eq!(def.surface_kind, SurfaceKind::World3d);
}

#[semio_framework_async_macros::async_test]
async fn render_produces_a_scene_node_for_the_default_document() {
    let document = semio_s_artifact_cad_cad_inferences::forest_play_scene();
    let children = semio_plugin::ChildContentView::EMPTY;
    let view = world_scene(&document, &children);
    let expected = semio_s_artifact_cad_cad_play::CadComposedPanes::compose(&document, &children);
    let pane = expected.pane(PANE);
    let instances = semio_framework_pack_json::parse(&view.instances_json, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("instances");
    let meshes = semio_framework_pack_json::parse(&view.meshes_json, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("meshes");
    let rows = instances.as_array().expect("instance list");
    assert!(!rows.is_empty());
    assert_eq!(rows.len(), pane.objects.iter().filter(|object| object.visible).count());
    for row in rows {
        let id = row.get("id").and_then(|value| value.as_str()).expect("instance id");
        assert!(pane.objects.iter().any(|object| object.visible && object.id == id));
        let mesh = row.get("meshId").and_then(|value| value.as_str()).expect("mesh id");
        assert!(meshes.as_array().unwrap().iter().any(|entry| entry.get("id").and_then(|value| value.as_str()) == Some(mesh)));
        assert_eq!(row.get("selected").and_then(|value| value.as_bool()), Some(false));
    }
    for locale in [semio_plugin::Locale::En, semio_plugin::Locale::De] {
        render(&document, &children, locale).expect("scene");
    }
    let empty = world_scene(&semio_s_artifact_cad_cad_inferences::default_document(), &children);
    assert_eq!(empty.instances_json, "[]");
}

#[test]
fn shape_reference_lane_excludes_hidden_and_other_panes() {
    use semio_s_artifact_cad_cad_model::snapshot::CadReference;
    let mut document = semio_s_artifact_cad_cad_inferences::default_document();
    let reference = CadReference { id: "visible".into(), source_url: "https://example.test/plan.png".into(), media_kind: "image".into(), origin: [1.0, 2.0, 3.0], orientation: None, scale: None, width_world: 8.0, hidden: false, locked: true, opacity: Some(0.8) };
    let mut hidden = reference.clone(); hidden.id = "hidden".into(); hidden.hidden = true;
    document.references_by_model_definition_id.insert(CadPaneId::Building.model_definition_id().into(), vec![reference.clone()]);
    document.references_by_model_definition_id.insert(PANE.model_definition_id().into(), vec![reference, hidden]);
    let scene = world_scene(&document, &semio_plugin::ChildContentView::EMPTY);
    let rows = semio_framework_pack_json::parse(scene.references_json.as_deref().expect("references"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let rows = rows.as_array().unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].get("id").and_then(|value| value.as_str()), Some("visible"));
    assert_eq!(rows[0].get("locked").and_then(|value| value.as_bool()), Some(true));
}
