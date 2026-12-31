use super::*;

#[semio_framework_async_macros::async_test]
async fn definition_declares_the_world3d_surface_and_body_key() {
    let definition = definition();
    assert_eq!(definition.body_key, PROCESS3D_VIEW_BODY_MAIN);
    assert!(matches!(definition.surface_kind, SurfaceKind::World3d));
    assert!(definition.actions.is_empty());
}

#[semio_framework_async_macros::async_test]
async fn render_world_scene_contains_processed_mesh() {
    let fixture = semio_s_artifact_process_process3d_model::snapshot::empty_process3d_snapshot();
    let node = render(&fixture, semio_plugin::Locale::En).expect("bounded workpiece");
    let scene: semio_plugin::World3dScene = semio_plugin::artifact_app_laws::built_surface_scene(&node).expect("assemble world3d scene");
    assert!(scene.meshes_json.contains("processed") || scene.instances_json.contains("processed"), "expected the processed mesh id in the scene: {}", scene.meshes_json);
    let selection: serde_json::Value = serde_json::from_str(&scene.selection_json).expect("valid selection policy");
    assert_eq!(selection["interactive"], false);
}

#[test]
fn imported_mesh_is_visible_with_its_stock_pose() {
    use semio_s_artifact_process_process3d_model::snapshot::WorkingSolid;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("imported-mesh.json")).unwrap();
    let mut snapshot = semio_s_artifact_process_process3d_model::snapshot::empty_process3d_snapshot();
    snapshot.stock_payload.solid = WorkingSolid::ImportedMesh { mesh_url: fixture["dataUrl"].as_str().unwrap().into() };
    let vector = |key: &str| { let values = fixture[key].as_array().unwrap(); [values[0].as_f64().unwrap(), values[1].as_f64().unwrap(), values[2].as_f64().unwrap()] };
    snapshot.stock_pose.position = vector("position");
    snapshot.stock_pose.axis = vector("axis");
    snapshot.stock_pose.angle = fixture["angle"].as_f64().unwrap();
    let (meshes, instances, bounds) = view_preview_payload(&snapshot).unwrap();
    assert!(bounds.is_some());
    let node = render(&snapshot, semio_plugin::Locale::En).unwrap();
    let scene: semio_plugin::World3dScene = semio_plugin::artifact_app_laws::built_surface_scene(&node).unwrap();
    let fit: serde_json::Value = serde_json::from_str(scene.fit_json.as_deref().unwrap()).unwrap();
    assert_eq!(fit["enabled"], true);
    for (actual, expected) in fit["boundsMin"].as_array().unwrap().iter().zip(fixture["frameCases"][0]["minimum"].as_array().unwrap()).chain(fit["boundsMax"].as_array().unwrap().iter().zip(fixture["frameCases"][0]["maximum"].as_array().unwrap())) {
        assert!((actual.as_f64().unwrap() - expected.as_f64().unwrap()).abs() < 1e-9);
    }
    let meshes: serde_json::Value = serde_json::from_str(&meshes).unwrap();
    let instances: serde_json::Value = serde_json::from_str(&instances).unwrap();
    let positions = meshes[0]["data"]["positions"].as_array().unwrap();
    let expected = fixture["expectedPositions"].as_array().unwrap();
    assert_eq!(positions.len(), expected.len());
    assert!(positions.iter().zip(expected).all(|(a, b)| a.as_f64() == b.as_f64()));
    assert_eq!(instances[0]["position"], fixture["position"]);
    for (actual, expected) in instances[0]["rotation"].as_array().unwrap().iter().zip(fixture["expectedRotation"].as_array().unwrap()) {
        assert!((actual.as_f64().unwrap() - expected.as_f64().unwrap()).abs() < 1e-12);
    }
}

#[test]
fn imported_mesh_frame_bounds_include_the_transformed_vertices() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("imported-mesh.json")).unwrap();
    for case in fixture["frameCases"].as_array().unwrap() {
        let values = |key: &str| case[key].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect::<Vec<_>>();
        let positions = values("positions").into_iter().map(|v| v as f32).collect::<Vec<_>>();
        let position: [f64; 3] = values("position").try_into().unwrap();
        let rotation: [f64; 4] = values("rotation").try_into().unwrap();
        let (minimum, maximum) = mesh_bounds(&positions, position, rotation).unwrap();
        for (actual, expected) in minimum.into_iter().zip(values("minimum")).chain(maximum.into_iter().zip(values("maximum"))) {
            assert!((actual - expected).abs() < 1e-9);
        }
    }
}

#[test]
fn translated_solid_is_framed_in_viewer() {
    use semio_s_artifact_process_process3d_model::snapshot::WorkingSolid;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("solid-frame.json")).unwrap();
    let vector = |key: &str| std::array::from_fn(|i| fixture[key][i].as_f64().unwrap());
    let [width, depth, height] = vector("size");
    let mut snapshot = semio_s_artifact_process_process3d_model::snapshot::empty_process3d_snapshot();
    snapshot.stock_payload.solid = WorkingSolid::Box { width, depth, height };
    snapshot.stock_pose.position = vector("position");
    let node = render(&snapshot, semio_plugin::Locale::En).unwrap();
    let scene: semio_plugin::World3dScene = semio_plugin::artifact_app_laws::built_surface_scene(&node).unwrap();
    let fit: serde_json::Value = serde_json::from_str(scene.fit_json.as_deref().expect("solid fit")).unwrap();
    assert_eq!(fit["enabled"], true);
    for (actual, expected) in fit["boundsMin"].as_array().unwrap().iter().zip(fixture["minimum"].as_array().unwrap()).chain(fit["boundsMax"].as_array().unwrap().iter().zip(fixture["maximum"].as_array().unwrap())) {
        assert!((actual.as_f64().unwrap() - expected.as_f64().unwrap()).abs() < 1e-5);
    }
}
