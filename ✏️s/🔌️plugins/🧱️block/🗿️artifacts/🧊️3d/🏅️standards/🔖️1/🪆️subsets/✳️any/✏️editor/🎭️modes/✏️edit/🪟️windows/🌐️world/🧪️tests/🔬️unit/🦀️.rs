
use crate::edit::windows::world::*;

#[semio_framework_async_macros::async_test]
async fn definition_declares_the_world_surface_and_body_key() {
    let definition = definition();
    assert_eq!(definition.body_key, BLOCK3D_BODY_WORLD);
    assert!(matches!(definition.surface_kind, SurfaceKind::World3d));
    assert!(definition.options.measures.is_empty(), "measures are config-derived per frame, never frozen into the manifest");
}

/// 🎯️ ticket 26/09/19 (play grid, visual audit class 1): the `block3d` pane booted ready with the
/// curated `hexagonal-cut-concrete-forest-left` example selected and showed only the camera gizmo and
/// the rim-vortex markers — the representation GLB (an ~11 m × 4.7 m slab reaching away from the
/// origin) was loaded and served (200, `model/gltf-binary`) but sat outside the frustum of the
/// camera the example authored around the 0.36 m rim ring. A world window that publishes no `fit`
/// lane can be framed by nothing but that authored camera, so the law is: this window always stages
/// the one-shot fit, and it stages it for a document that really does carry the mesh.
#[semio_framework_async_macros::async_test]
async fn world_scene_stages_a_one_shot_fit_for_the_booted_example() {
    let _arena = semio_ui_contract::testkit::UiArenaFixture::new();
    let definition = semio_s_artifact_block_3d_io::text::snapshot::block3d_boot_snapshot();
    assert!(!definition.representations.is_empty(), "the booted example must carry the representation whose mesh this window frames");
    let view_state = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let labels = semio_s_artifact_block_3d_editor_terminology::block3d_labels(&view_state);
    let node = render(&definition, &Block3dConfig::default(), "block3d-window-1", "select", None, &Default::default(), labels).expect("the booted example assembles its world surface");
    let scene: World3dScene = semio_plugin::artifact_app_laws::built_surface_scene(&node).expect("the world surface decodes as a 3d scene");
    for representation in &definition.representations {
        if let Some(url) = representation.mesh_url.as_deref() {
            assert!(scene.meshes_json.contains(url), "every representation's mesh must reach the scene — {url}");
        }
    }
    let fit = scene.fit_json.as_deref().expect("the world window must publish a fit lane");
    assert!(fit.contains("\"enabled\":true"), "the fit lane must be enabled, else the authored camera is the only framing: {fit}");
    assert!(fit.contains(&format!("\"revision\":{}", semio_s_artifact_block_3d_model::block3d_world_fit_revision(&definition))), "the lane must carry this document's own identity revision: {fit}");
    assert!(!fit.contains("boundsMin"), "block3d knows mesh URLs, never mesh extents — the host measures what it loaded");
}

/// 🎯️ The fit revision is a document IDENTITY, not a geometry digest: switching example refits,
/// dragging a vortex must not yank the camera out from under the hand that is dragging it.
#[semio_framework_async_macros::async_test]
async fn fit_revision_tracks_document_identity_not_vortex_edits() {
    use semio_s_artifact_block_3d_io::text::snapshot::{parse_dsl, BLOCK3D_CONCRETE_FOREST_LEFT_EXAMPLE_TEXT, BLOCK3D_NAKAGIN_CAPSULE_EXAMPLE_TEXT};
    let forest = parse_dsl(BLOCK3D_CONCRETE_FOREST_LEFT_EXAMPLE_TEXT).expect("the concrete forest example parses");
    let capsule = parse_dsl(BLOCK3D_NAKAGIN_CAPSULE_EXAMPLE_TEXT).expect("the nakagin capsule example parses");
    assert_ne!(semio_s_artifact_block_3d_model::block3d_world_fit_revision(&forest), semio_s_artifact_block_3d_model::block3d_world_fit_revision(&capsule), "two examples with different kinds and meshes must each get their own framing");

    let mut moved = forest.clone();
    let vortex = moved.vortices.first_mut().expect("the example carries rim vortices");
    vortex.position = [vortex.position[0] + 5.0, vortex.position[1], vortex.position[2]];
    assert_eq!(semio_s_artifact_block_3d_model::block3d_world_fit_revision(&moved), semio_s_artifact_block_3d_model::block3d_world_fit_revision(&forest), "moving a vortex is an edit of this document, never a new document");

    let mut retargeted = forest.clone();
    retargeted.representations[0].mesh_url = Some("/mesh/🧊️capsule_J.glb".into());
    let revision = semio_s_artifact_block_3d_model::block3d_world_fit_revision;
    assert_eq!(revision(&retargeted), revision(&forest), "another mesh on a representation is an edit: the view that shows geometry stays");

    let mut added = forest.clone();
    let mut extra = added.representations[0].clone();
    extra.id = "extra".into();
    extra.mesh_url = Some("/mesh/extra.glb".into());
    added.representations.push(extra);
    assert_eq!(revision(&added), revision(&forest), "adding or importing a representation beside others never reframes");
    added.representations.remove(0);
    assert_eq!(revision(&added), revision(&forest), "removing one representation of several never reframes");

    let mut empty = forest.clone();
    empty.representations.clear();
    assert_ne!(revision(&empty), revision(&forest), "the first mesh of an empty block is framed");
    let mut bare = forest.clone();
    bare.representations.iter_mut().for_each(|representation| representation.mesh_url = None);
    assert_eq!(revision(&bare), revision(&empty), "a representation without a mesh shows nothing");
}

#[semio_framework_async_macros::async_test]
async fn hidden_representations_are_absent_from_world_scene() {
    let mut definition = semio_s_artifact_block_3d_io::text::snapshot::block3d_boot_snapshot();
    let mut second = definition.representations[0].clone();
    second.id = "second".into();
    definition.representations.push(second);
    let mut view = semio_s_artifact_block_3d_model::Block3dWindowView::for_window("world");
    assert_eq!(crate::world::visible_representations(&definition, &view).len(), 2);
    view.hidden_representation_ids.push(definition.representations[0].id.clone());
    assert_eq!(crate::world::visible_representations(&definition, &view)[0].id, "second");
    view.hidden_representation_ids.push("second".into());
    assert!(crate::world::visible_representations(&definition, &view).is_empty());
}

#[semio_framework_async_macros::async_test]
async fn visible_meshes_share_bounded_ids_with_instances() {
    let mut document = semio_s_artifact_block_3d_io::text::snapshot::block3d_boot_snapshot();
    document.representations.truncate(1);
    let mut second = document.representations[0].clone();
    second.id = "second".into();
    second.mesh_url = Some("/other/shared.glb".into());
    document.representations[0].mesh_url = Some("/first/shared.glb".into());
    document.representations.push(second.clone());
    second.id = "third".into();
    document.representations.push(second);
    let mut view = semio_s_artifact_block_3d_model::Block3dWindowView::for_window("world");
    let all = crate::world::visible_representations(&document, &view);
    let meshes: serde_json::Value = serde_json::from_str(&crate::world::world_meshes_json(&document, &all)).unwrap();
    let instances: serde_json::Value = serde_json::from_str(&crate::world::world_instances_json(&document, &all, &view)).unwrap();
    assert_eq!(meshes.as_array().unwrap().len(), 2);
    assert_ne!(instances[0]["meshId"], instances[1]["meshId"]);
    assert_eq!(instances[1]["meshId"], instances[2]["meshId"]);
    view.hidden_representation_ids.push(document.representations[0].id.clone());
    let visible = crate::world::visible_representations(&document, &view);
    let filtered: serde_json::Value = serde_json::from_str(&crate::world::world_instances_json(&document, &visible, &view)).unwrap();
    assert_eq!(filtered[0]["meshId"], instances[1]["meshId"]);
}

#[semio_framework_async_macros::async_test]
async fn only_the_surface_brush_renders_its_hover_preview() {
    let _arena = semio_ui_contract::testkit::UiArenaFixture::new();
    let scenarios: serde_json::Value = serde_json::from_str(include_str!("🔣️preview.json")).unwrap();
    let document = semio_s_artifact_block_3d_io::text::snapshot::block3d_boot_snapshot();
    let config = Block3dConfig::default();
    let view_state = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let labels = semio_s_artifact_block_3d_editor_terminology::block3d_labels(&view_state);
    let preview = Block3dBrushPreview { position: [1.0, 2.0, 3.0], direction: [0.0, 1.0, 0.0] };
    for row in scenarios.as_array().unwrap() {
        let hover = row["hover"].as_bool().unwrap().then_some(&preview);
        let node = render(&document, &config, "world", row["utility"].as_str().unwrap(), hover, &Default::default(), labels).unwrap();
        let scene: World3dScene = semio_plugin::artifact_app_laws::built_surface_scene(&node).unwrap();
        let vortices: serde_json::Value = serde_json::from_str(scene.vortices_json.as_deref().unwrap()).unwrap();
        assert_eq!(vortices.as_array().unwrap().iter().any(|v| v["fullId"] == "__brush_preview__"), row["visible"].as_bool().unwrap());
    }
}

#[semio_framework_async_macros::async_test]
async fn the_handles_sit_on_the_picked_connection_points_of_the_select_utility_only() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧪️tests/🧫️fixtures/🧭️manipulation.json")).unwrap();
    let mut document = semio_s_artifact_block_3d_io::text::snapshot::block3d_boot_snapshot();
    document.vortices = semio_framework_pack_json::from_json_str(&fixture["vortices"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let view = semio_s_artifact_block_3d_model::Block3dWindowView::for_window("world");
    let visible = crate::world::visible_representations(&document, &view);
    for case in fixture["gumball"].as_array().unwrap() {
        let marks = crate::world::Block3dMarks { selected: case["selected"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_string()).collect(), hovered: Vec::new() };
        let utility = case["utility"].as_str().unwrap();
        let selection: serde_json::Value = serde_json::from_str(&crate::world::world_selection_json(&document, &visible, &marks, utility)).unwrap();
        let name = case["name"].as_str().unwrap();
        assert_eq!(selection["gumballActive"].as_bool().unwrap_or(false), !case["target"].is_null(), "{name}");
        if let Some(target) = case["target"].as_array() {
            for (axis, value) in target.iter().enumerate() {
                assert!((selection["gumballTarget"][axis].as_f64().unwrap() - value.as_f64().unwrap()).abs() < 1e-9, "{name}");
            }
        }
        let vortices: serde_json::Value = serde_json::from_str(&crate::world::world_vortices_json(&document, &Block3dConfig::default(), &visible, &view, utility, None, &marks)).unwrap();
        for vortex in vortices.as_array().unwrap() {
            assert_eq!(vortex["surfaceDropAction"] == "dropVortex", utility == "select", "{name}");
            assert_eq!(vortex["selected"].as_bool().unwrap(), marks.selected.iter().any(|id| Some(id.as_str()) == vortex["interactionId"].as_str()), "{name}: highlighting");
        }
    }
}

/// 📏️ Counts the passes over the mesh URLs instead of timing them: pointer moves and vortex edits of one revision reuse them.
#[semio_framework_async_macros::async_test]
async fn a_large_block_builds_its_geometry_once_per_revision_and_visibility() {
    let mut document = semio_s_artifact_block_3d_io::text::snapshot::block3d_boot_snapshot();
    let template = document.representations[0].clone();
    document.representations = (0..64)
        .map(|index| {
            let mut representation = template.clone();
            representation.id = format!("representation-{index}");
            representation.mesh_url = Some(format!("data:model/gltf-binary;base64,{index:04}{}", "A".repeat(16_384)));
            representation
        })
        .collect();
    let mut view = semio_s_artifact_block_3d_model::Block3dWindowView::for_window("world");
    let mut cache = crate::world::Block3dGeometryCache::default();
    let key = |revision: u8, view: &semio_s_artifact_block_3d_model::Block3dWindowView| Some(crate::world::Block3dGeometryKey::new(1, [revision; 32], 0, view));
    let first = cache.geometry(key(1, &view), &document, &view);
    for _ in 0..500 {
        assert!(std::rc::Rc::ptr_eq(&first, &cache.geometry(key(1, &view), &document, &view)));
    }
    assert_eq!(cache.builds, 1);
    cache.geometry(key(2, &view), &document, &view);
    assert_eq!(cache.builds, 2);
    view.hidden_representation_ids.push("representation-0".into());
    let hidden = cache.geometry(key(2, &view), &document, &view);
    assert_eq!(cache.builds, 3);
    assert!(!hidden.meshes_json.contains("base64,0000"));
    cache.geometry(None, &document, &view);
    cache.geometry(None, &document, &view);
    assert_eq!(cache.builds, 5, "a render without a committed revision is never held");
}

#[semio_framework_async_macros::async_test]
async fn committed_revision_projects_with_world_surface() {
    let _arena = semio_ui_contract::testkit::UiArenaFixture::new();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🪪️revision.json")).unwrap();
    let definition = semio_s_artifact_block_3d_io::text::snapshot::block3d_boot_snapshot();
    let view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let labels = semio_s_artifact_block_3d_editor_terminology::block3d_labels(&view);
    for row in fixture["cases"].as_array().unwrap() {
        let revision = row["committed"].as_bool().unwrap().then(|| [row["byte"].as_u64().unwrap() as u8; 32]);
        let node = render_revision(&definition, &Block3dConfig::default(), "block3d-window-1", "select", None, &Default::default(), labels, None, revision).unwrap();
        let scene: World3dScene = semio_plugin::artifact_app_laws::built_surface_scene(&node).unwrap();
        assert_eq!(scene.committed_revision_text(), row["expected"].as_str());
    }
}
