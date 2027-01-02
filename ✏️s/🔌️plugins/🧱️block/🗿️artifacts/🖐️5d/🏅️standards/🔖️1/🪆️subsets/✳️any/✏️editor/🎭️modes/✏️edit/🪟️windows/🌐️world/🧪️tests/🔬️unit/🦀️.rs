
#[allow(unused_imports)] use semio_plugin::{Buildable, HasBase, HasChildren};
#[allow(unused_imports)] use semio_plugin::SurfaceKind;
use super::*;

/// 🔢️ JSON compared by value: every number as a float, whichever way it is written.
fn by_value(value: &serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::Number(number) => serde_json::json!(number.as_f64().unwrap()),
        serde_json::Value::Array(rows) => rows.iter().map(by_value).collect(),
        serde_json::Value::Object(fields) => fields.iter().map(|(key, value)| (key.clone(), by_value(value))).collect::<serde_json::Map<_, _>>().into(),
        other => other.clone(),
    }
}

#[semio_framework_async_macros::async_test]
async fn definition_declares_the_world_surface_and_body_key() {
    let definition = definition();
    assert_eq!(definition.body_key, BLOCK5D_BODY_WORLD);
    assert!(matches!(definition.surface_kind, SurfaceKind::World3d));
}

#[semio_framework_async_macros::async_test]
async fn scene_contains_the_representation_and_grip_from_the_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🌐️world.json")).unwrap();
    let mut snapshot = semio_s_artifact_block_5d_model::Block5dSnapshot::default();
    snapshot.part_kind.id = fixture["partId"].as_str().unwrap().into();
    snapshot.representations.push(semio_s_plugin_block::BlockRepresentation { id: "representation".into(), name: "part".into(), mesh_url: Some(fixture["meshUrl"].as_str().unwrap().into()), tags: Vec::new(), lod: None, description: String::new(), attributes: Vec::new() });
    let grip = &fixture["grip"];
    snapshot.grip_kinds.push(semio_s_artifact_block_5d_model::Block5dGripKind { id: grip["kind"].as_str().unwrap().into(), name: "socket".into(), label: "Socket".into(), color: grip["color"].as_str().unwrap().into(), default_rope_kind: String::new() });
    snapshot.grips.push(semio_s_artifact_block_5d_model::Block5dGripTemplate { id: grip["id"].as_str().unwrap().into(), grip_kind: grip["kind"].as_str().unwrap().into(), angle: 0.0, radius_2d: 0.0, position: [1.0, 2.0, 3.0], direction: [0.0, 1.0, 0.0], radius_3d: 0.25 });
    for case in fixture["selectionCases"].as_array().unwrap() {
        let ids = case["ids"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_owned()).collect::<Vec<_>>();
        let scene = world_scene_with_selection(&snapshot, &ids);
        let selection: serde_json::Value = serde_json::from_str(&scene.selection_json).unwrap();
        let markers: serde_json::Value = serde_json::from_str(scene.vortices_json.as_ref().unwrap()).unwrap();
        assert_eq!(by_value(&selection["ids"]), by_value(&case["ids"]));
        assert_eq!(by_value(&markers[0]["selected"]), by_value(&case["selected"]));
    }
    let scene = world_scene(&snapshot);
    let selection: serde_json::Value = serde_json::from_str(&scene.selection_json).unwrap();
    assert_eq!(selection["method"], "rectangle");
    assert_eq!(selection["mode"], "replace");
    let meshes: serde_json::Value = serde_json::from_str(&scene.meshes_json).unwrap();
    let instances: serde_json::Value = serde_json::from_str(&scene.instances_json).unwrap();
    let grips: serde_json::Value = serde_json::from_str(scene.vortices_json.as_ref().unwrap()).unwrap();
    assert_eq!(by_value(&meshes[0]["url"]), by_value(&fixture["meshUrl"]));
    assert_eq!(by_value(&instances[0]["objectKind"]), by_value(&fixture["partId"]));
    assert_eq!(by_value(&instances[0]["meshId"]), by_value(&meshes[0]["id"]));
    assert_eq!(by_value(&grips[0]["position"]), by_value(&grip["position"]));
    assert_eq!(by_value(&grips[0]["direction"]), by_value(&grip["direction"]));
    assert_eq!(by_value(&grips[0]["radius"]), by_value(&grip["radius"]));
    assert_eq!(by_value(&grips[0]["color"]), by_value(&grip["color"]));
}

#[semio_framework_async_macros::async_test]
async fn empty_scene_has_no_phantom_mesh() {
    let scene = world_scene(&semio_s_artifact_block_5d_model::Block5dSnapshot::default());
    assert_eq!(serde_json::from_str::<serde_json::Value>(&scene.meshes_json).unwrap(), serde_json::json!([]));
    assert_eq!(serde_json::from_str::<serde_json::Value>(&scene.instances_json).unwrap(), serde_json::json!([]));
}

#[semio_framework_async_macros::async_test]
async fn every_authored_representation_projects_with_stable_grip_ownership() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../../../🧪️tests/🧫️fixtures/🔣️world5d.json")).unwrap();
    let mut snapshot = semio_s_artifact_block_5d_model::Block5dSnapshot::default();
    snapshot.part_kind.id = fixture["partId"].as_str().unwrap().into();
    snapshot.part_3d.orientation = Some([0.0, 0.0, std::f64::consts::FRAC_1_SQRT_2, std::f64::consts::FRAC_1_SQRT_2]);
    snapshot.part_3d.scale = Some([2.0, 3.0, 4.0]);
    for row in fixture["representations"].as_array().unwrap() {
        snapshot.representations.push(semio_s_plugin_block::BlockRepresentation { id: row["id"].as_str().unwrap().into(), name: String::new(), mesh_url: Some(row["url"].as_str().unwrap().into()), tags: Vec::new(), lod: None, description: String::new(), attributes: Vec::new() });
    }
    snapshot.grips.push(semio_s_artifact_block_5d_model::Block5dGripTemplate { id: "north".into(), grip_kind: "socket".into(), angle: 0.0, radius_2d: 0.0, position: [1.0, 2.0, 3.0], direction: [0.0, 1.0, 0.0], radius_3d: 0.25 });
    let scene = world_scene(&snapshot);
    let meshes: serde_json::Value = serde_json::from_str(&scene.meshes_json).unwrap();
    let instances: serde_json::Value = serde_json::from_str(&scene.instances_json).unwrap();
    let grips: serde_json::Value = serde_json::from_str(scene.vortices_json.as_ref().unwrap()).unwrap();
    assert_eq!(meshes.as_array().unwrap().len(), fixture["expected"]["meshCount"].as_u64().unwrap() as usize);
    assert_ne!(meshes[0]["id"], meshes[1]["id"]);
    for mesh in meshes.as_array().unwrap() {
        let url = mesh["url"].as_str().unwrap();
        assert_eq!(by_value(&mesh["id"]), by_value(&fixture["expected"]["meshIds"][url]));
    }
    assert_eq!(instances.as_array().unwrap().iter().map(|row| row["id"].as_str().unwrap()).collect::<Vec<_>>(), vec!["one", "two", "three"]);
    assert_eq!(instances[0]["meshId"], instances[2]["meshId"]);
    for instance in instances.as_array().unwrap() {
        assert_eq!(by_value(&instance["rotation"]), by_value(&fixture["pose"]["orientation"]));
        assert_eq!(by_value(&instance["scale"]), by_value(&fixture["pose"]["scale"]));
    }
    assert_eq!(by_value(&grips[0]["position"]), by_value(&fixture["grip"]["position"]));
    assert_eq!(by_value(&grips[0]["direction"]), by_value(&fixture["grip"]["direction"]));
    assert_eq!(by_value(&grips[0]["objectId"]), by_value(&fixture["expected"]["gripOwner"]));
    assert_eq!(by_value(&grips[0]["fullId"]), by_value(&fixture["expected"]["gripFullId"]));
    assert_eq!(scene.domain_id.as_deref(), Some("grip"));
    assert_eq!(grips[0]["interactionGranularityId"], "grip");
    assert_eq!(grips[0]["interactionId"], "grip:north");
    let mut rescaled = snapshot.clone();
    rescaled.part_3d.scale = Some([3.0, 3.0, 4.0]);
    assert_eq!(world_scene(&rescaled).fit_json, scene.fit_json, "an edit of the part never reframes");
    let mut fewer = snapshot.clone();
    fewer.representations.truncate(1);
    assert_eq!(world_scene(&fewer).fit_json, scene.fit_json, "removing representations beside another never reframes");
    fewer.representations.clear();
    assert_ne!(world_scene(&fewer).fit_json, scene.fit_json, "the first mesh of an empty part is framed");
    let viewer = semio_s_artifact_block_5d_model::world_scene(&snapshot, false);
    let viewer_grips: serde_json::Value = serde_json::from_str(viewer.vortices_json.as_ref().unwrap()).unwrap();
    let viewer_selection: serde_json::Value = serde_json::from_str(&viewer.selection_json).unwrap();
    assert_eq!(by_value(&viewer_selection["interactive"]), by_value(&fixture["expected"]["viewerInteractive"]));
    assert!(viewer.domain_id.is_none());
    assert!(viewer_grips[0].get("interactionId").is_none());
    assert_eq!(viewer.meshes_json, scene.meshes_json);
    let viewer_instances: serde_json::Value = serde_json::from_str(&viewer.instances_json).unwrap();
    let mut shown = instances.clone();
    for instance in shown.as_array_mut().unwrap() {
        let fields = instance.as_object_mut().unwrap();
        let target = format!("representation:{}", fields["id"].as_str().unwrap());
        assert_eq!(fields.remove("interactionId"), Some(serde_json::json!(target)));
        assert_eq!(fields.remove("interactionGranularityId"), Some(serde_json::json!("representation")));
        assert_eq!(fields.remove("selected"), Some(serde_json::json!(false)));
    }
    assert_eq!(viewer_instances, shown);
    snapshot.representations.reverse();
    let reordered = world_scene(&snapshot);
    let reordered_grips: serde_json::Value = serde_json::from_str(reordered.vortices_json.as_ref().unwrap()).unwrap();
    assert_eq!(reordered_grips, grips);
    let reordered_instances: serde_json::Value = serde_json::from_str(&reordered.instances_json).unwrap();
    let original_mesh = instances[0]["meshId"].clone();
    assert_eq!(reordered_instances.as_array().unwrap().iter().find(|row| row["id"] == "one").unwrap()["meshId"], original_mesh);
    snapshot.representations.push(semio_s_plugin_block::BlockRepresentation { id: "large".into(), name: String::new(), mesh_url: Some(format!("data:model/gltf-binary;base64,{}", "A".repeat(4096))), tags: Vec::new(), lod: None, description: String::new(), attributes: Vec::new() });
    let expanded = world_scene(&snapshot);
    let expanded_instances: serde_json::Value = serde_json::from_str(&expanded.instances_json).unwrap();
    assert_eq!(expanded_instances.as_array().unwrap().iter().find(|row| row["id"] == "one").unwrap()["meshId"], original_mesh);
    let large_id = expanded_instances.as_array().unwrap().iter().find(|row| row["id"] == "large").unwrap()["meshId"].as_str().unwrap();
    assert!(large_id.len() <= 32);
}

#[semio_framework_async_macros::async_test]
async fn committed_revision_projects_with_world_surface() {
    let _arena = semio_ui_contract::testkit::UiArenaFixture::new();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🪪️revision.json")).unwrap();
    let definition = semio_s_artifact_block_5d_model::Block5dSnapshot::default();
    let view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let labels = crate::terminology::block5d_labels(&view);
    for row in fixture["cases"].as_array().unwrap() {
        let revision = row["committed"].as_bool().unwrap().then(|| [row["byte"].as_u64().unwrap() as u8; 32]);
        let node = render_with_camera(&definition, labels, &[], None, revision).unwrap();
        let scene: World3dScene = semio_plugin::artifact_app_laws::built_surface_scene(&node).unwrap();
        assert_eq!(scene.committed_revision_text(), row["expected"].as_str());
    }
}
