use crate::ShootingCamera;
#[allow(unused_imports)]
use crate::{editor::shooting::config::ShootingConfig, editor::shooting::config::ShootingConfigMutation};
#[allow(unused_imports)]
use crate::editor::shooting::ui_helpers_and_io::ShootingDispatchCtx;
#[allow(unused_imports)]
use crate::mutations::create_saved_camera::CreateSavedCamera;
#[allow(unused_imports)]
use crate::mutations::replace_shot_camera::ReplaceShotCamera;
#[allow(unused_imports)]
use crate::standards::v1::subsets::any::schema::mutations::ShootingMutation;
#[allow(unused_imports)]
use crate::{ShootingSavedCamera, ShootingSnapshot};
#[allow(unused_imports)]
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
#[allow(unused_imports)]
use semio_framework_value_derive::{FromValue, ToValue};
use crate::editor::shooting::commands::camera::*;
use crate::editor::shooting::unit_tests::context::{dispatch, shooting_app};
use crate::editor::shooting::ShootingCommand;

/// 💾️ LAW: the submitted label names the saved camera in ONE document edit; a blank submit falls back to `Camera N`.
#[semio_framework_async_macros::async_test]
async fn save_camera_stores_the_submitted_label() {
    let mut app = shooting_app().await;
    let result = dispatch(&mut app, ShootingCommand::SaveCamera(save_camera::SaveCamera { label: "  Hero ".into() })).await;
    assert!(result.edited_document(), "saving a camera is a real document edit");
    let saved = app.snapshot().expect("snapshot").saved_cameras;
    assert_eq!(saved.last().map(|camera| camera.label.as_str()), Some("Hero"));
    dispatch(&mut app, ShootingCommand::SaveCamera(save_camera::SaveCamera { label: String::new() })).await;
    let saved = app.snapshot().expect("snapshot").saved_cameras;
    assert_eq!(saved.last().map(|camera| camera.label.clone()), Some(format!("Camera {}", saved.len())));
}

#[semio_framework_async_macros::async_test]
async fn restored_camera_ids_are_not_reused_by_save() {
    let mut app = shooting_app().await;
    crate::editor::shooting::unit_tests::context::restore_occupied_ids(&mut app).await;
    let before = app.snapshot().expect("restored snapshot").saved_cameras;
    let result = dispatch(&mut app, ShootingCommand::SaveCamera(save_camera::SaveCamera { label: "Restored".into() })).await;
    assert!(result.edited_document());
    let after = app.snapshot().expect("saved snapshot").saved_cameras;
    assert_eq!(after.len(), before.len() + 1);
    let saved = after.last().unwrap();
    assert!(!before.iter().any(|camera| camera.id == saved.id));
    assert_eq!(saved.label, "Restored");
}

#[semio_framework_async_macros::async_test]
async fn set_camera_never_touches_the_document() {
    let mut app = shooting_app().await;
    let result = dispatch(&mut app, ShootingCommand::SetCamera(set_camera::SetCamera { camera: ShootingCamera { position: [1.0, 2.0, 3.0], ..ShootingCamera::default() }, viewport: Vec::new(), resized: false, synchronized: false })).await;
    assert!(!result.edited_document(), "the free/live camera is config-only");
}

#[test]
fn standard_views_follow_the_shared_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🧫️standard-views/🔣️.json")).unwrap();
    let vector = |value: &serde_json::Value| -> [f64; 3] { std::array::from_fn(|axis| value[axis].as_f64().unwrap()) };
    let views = fixture["views"].as_array().unwrap();
    assert_eq!(views.len(), STANDARD_VIEWS.len());
    let current = ShootingCamera { position: [5.0, 2.0, 3.0], target: [1.0, 2.0, 0.0], zoom: 7.0, ..ShootingCamera::default() };
    for (view, (name, direction, up)) in views.iter().zip(STANDARD_VIEWS) {
        assert_eq!(view["view"].as_str(), Some(name));
        assert_eq!((direction, up), (vector(&view["direction"]), vector(&view["up"])), "{name}");
        let right = vector(&view["screenRight"]);
        let cross = [up[1] * direction[2] - up[2] * direction[1], up[2] * direction[0] - up[0] * direction[2], up[0] * direction[1] - up[1] * direction[0]];
        let length = cross.iter().map(|value| value * value).sum::<f64>().sqrt();
        assert!(length > 0.5 && (0..3).all(|axis| (cross[axis] / length - right[axis]).abs() < 1.0e-12), "{name}: {cross:?}");
        let camera = standard_view_camera(name, &current).unwrap();
        assert!((0..3).all(|axis| (camera.position[axis] - current.target[axis] - direction[axis] * 5.0).abs() < 1.0e-12), "{name}");
        assert_eq!((camera.target, camera.up, camera.projection.as_deref(), camera.zoom), (current.target, Some(up), Some("orthographic"), 1.0));
    }
    assert_eq!(standard_view_camera("perspective", &current).unwrap().position, current.position);
    assert_eq!(standard_view_camera("sideways", &current), None);
}

#[semio_framework_async_macros::async_test]
async fn a_shot_view_turns_only_the_addressed_shot_and_fits_it() {
    let mut app = shooting_app().await;
    let before = app.snapshot().expect("snapshot");
    let shot = before.shots[0].id.clone();
    dispatch(&mut app, ShootingCommand::SetShotView(set_shot_view::SetShotView { shot_ids: vec![shot.clone()], view: "top".into() })).await;
    let after = app.snapshot().expect("snapshot");
    let turned = after.shots.iter().find(|entry| entry.id == shot).unwrap();
    let camera = &after.saved_cameras.iter().find(|entry| Some(&entry.id) == turned.camera_id.as_ref()).unwrap().camera;
    assert_eq!((camera.up, camera.projection.as_deref(), turned.auto_fit), (Some([0.0, 1.0, 0.0]), Some("orthographic"), Some(true)));
    assert_eq!(after.shots[1..], before.shots[1..]);
}

#[semio_framework_async_macros::async_test]
async fn a_viewport_gesture_keeps_the_chosen_projection() {
    let mut app = shooting_app().await;
    dispatch(&mut app, ShootingCommand::SetStandardView(set_standard_view::SetStandardView { view: "front".into() })).await;
    dispatch(&mut app, ShootingCommand::SetCamera(set_camera::SetCamera { camera: ShootingCamera { position: [1.0, 2.0, 3.0], ..ShootingCamera::default() }, viewport: Vec::new(), resized: false, synchronized: false })).await;
    dispatch(&mut app, ShootingCommand::UseCurrentView(use_current_view::UseCurrentView { shot_ids: Vec::new() })).await;
    let snapshot = app.snapshot().expect("snapshot");
    let shot = crate::active_shot(&snapshot).unwrap();
    let camera = &snapshot.saved_cameras.iter().find(|entry| Some(&entry.id) == shot.camera_id.as_ref()).unwrap().camera;
    assert_eq!((camera.position, camera.projection.as_deref()), ([1.0, 2.0, 3.0], Some("orthographic")));
}

/// 📸️ LAW: a view the scene frames itself is taken as a fitted shot, a view the user posed is taken as it is seen unless a parallel view's size is unknown.
#[semio_framework_async_macros::async_test]
async fn use_current_view_follows_the_shared_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🧫️current-view/🔣️.json")).unwrap();
    for case in fixture["rules"].as_array().unwrap() {
        let mut app = shooting_app().await;
        dispatch(&mut app, ShootingCommand::SetStandardView(set_standard_view::SetStandardView { view: case["view"].as_str().unwrap().into() })).await;
        if case["posed"].as_bool().unwrap() {
            let viewport = case["viewport"].as_array().into_iter().flatten().filter_map(serde_json::Value::as_f64).collect();
            dispatch(&mut app, ShootingCommand::SetCamera(set_camera::SetCamera { camera: ShootingCamera { position: [1.0, 2.0, 3.0], zoom: case["zoom"].as_f64().unwrap_or(1.0), ..ShootingCamera::default() }, viewport, resized: false, synchronized: false })).await;
        }
        dispatch(&mut app, ShootingCommand::UseCurrentView(use_current_view::UseCurrentView { shot_ids: Vec::new() })).await;
        let snapshot = app.snapshot().expect("snapshot");
        let shot = crate::active_shot(&snapshot).unwrap();
        assert_eq!(shot.auto_fit, case["autoFit"].as_bool(), "{case}");
        if case["posed"].as_bool() == Some(true) && case["autoFit"].as_bool() == Some(false) {
            if let Some(viewport) = case["viewport"].as_array() {
                let viewport: Vec<_> = viewport.iter().map(|value| value.as_f64().unwrap()).collect();
                let camera = &snapshot.saved_cameras.iter().find(|entry| Some(&entry.id) == shot.camera_id.as_ref()).unwrap().camera;
                let expected = case["zoom"].as_f64().unwrap_or(1.0) * shot_zoom_factor(camera, &viewport, shot).unwrap();
                assert!((camera.zoom - expected).abs() < 1.0e-9, "{case}");
            }
        }
    }
}

/// 🔲️ LAW: the zoom taken over draws the shot's frame of the reported viewport, on the cases three.js checks too.
#[semio_framework_async_macros::async_test]
async fn shot_zoom_follows_the_shared_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🧫️current-view/🔣️.json")).unwrap();
    let number = |value: &serde_json::Value| value.as_f64().unwrap();
    let mut shot = shooting_app().await.snapshot().expect("snapshot").shots[0].clone();
    for case in fixture["projections"].as_array().unwrap() {
        (shot.width, shot.height) = (number(&case["sheet"]["width"]) as u32, number(&case["sheet"]["height"]) as u32);
        let camera = ShootingCamera { projection: case["view"]["projection"].as_str().map(str::to_owned), ..ShootingCamera::default() };
        let factor = shot_zoom_factor(&camera, &[number(&case["canvas"]["width"]), number(&case["canvas"]["height"])], &shot).unwrap();
        assert!((number(&case["view"]["zoom"]) * factor - number(&case["shot"]["zoom"])).abs() < 1.0e-9, "{}", case["name"]);
    }
    assert_eq!(shot_zoom_factor(&ShootingCamera::default(), &[], &shot), None);
}

/// 🧭️ LAW: a standard view changes the camera and leaves the fit revision, so the host frames the new camera and never
/// the previous one.
#[semio_framework_async_macros::async_test]
async fn a_standard_view_reframes_through_the_camera_alone() {
    use crate::editor::shooting::unit_tests::context::world_scene;
    let mut app = shooting_app().await;
    let mut seen = Vec::new();
    for view in ["top", "bottom", "front", "back", "left", "right", "isometric", "perspective"] {
        dispatch(&mut app, ShootingCommand::SetStandardView(set_standard_view::SetStandardView { view: view.into() })).await;
        let scene = world_scene(&mut app).await;
        let fit: serde_json::Value = serde_json::from_str(scene.fit_json.as_deref().expect("fit")).expect("fit json");
        seen.push((scene.camera_json.clone(), fit["revision"].clone()));
    }
    assert!(seen.windows(2).all(|pair| pair[0].0 != pair[1].0 && pair[0].1 == pair[1].1), "{seen:?}");
}

/// 🧭️ A host synchronization keeps a fitted scene fitted until the user navigates.
#[semio_framework_async_macros::async_test]
async fn camera_sync_does_not_pose_a_fitted_scene() {
    let mut app = shooting_app().await;
    dispatch(&mut app, ShootingCommand::SetStandardView(set_standard_view::SetStandardView { view: "front".into() })).await;
    dispatch(&mut app, ShootingCommand::SetCamera(set_camera::SetCamera { camera: ShootingCamera::default(), viewport: vec![1600.0, 500.0], resized: false, synchronized: true })).await;
    dispatch(&mut app, ShootingCommand::UseCurrentView(use_current_view::UseCurrentView { shot_ids: Vec::new() })).await;
    assert_eq!(crate::active_shot(&app.snapshot().expect("snapshot")).unwrap().auto_fit, Some(true));
}

/// 💾️ Loading a saved pose restores its composition even after the scene has been fitted.
#[semio_framework_async_macros::async_test]
async fn loading_a_saved_camera_preserves_its_composition() {
    use crate::editor::shooting::unit_tests::context::world_scene;
    let mut app = shooting_app().await;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/📷️saved-composition/🔣️.json")).unwrap();
    let camera = ShootingCamera { position: serde_json::from_value(fixture["position"].clone()).unwrap(), target: serde_json::from_value(fixture["target"].clone()).unwrap(), zoom: fixture["zoom"].as_f64().unwrap(), ..ShootingCamera::default() };
    dispatch(&mut app, ShootingCommand::SetCamera(set_camera::SetCamera { camera: camera.clone(), viewport: vec![800.0, 600.0], resized: false, synchronized: false })).await;
    dispatch(&mut app, ShootingCommand::SaveCamera(save_camera::SaveCamera { label: "Composition".into() })).await;
    let id = app.snapshot().unwrap().saved_cameras.last().unwrap().id.clone();
    dispatch(&mut app, ShootingCommand::SetStandardView(set_standard_view::SetStandardView { view: "front".into() })).await;
    let result = dispatch(&mut app, ShootingCommand::LoadSavedCamera(load_saved_camera::LoadSavedCamera { id })).await;
    assert!(!result.edited_document());
    let scene = world_scene(&mut app).await;
    let actual: serde_json::Value = serde_json::from_str(&scene.camera_json).unwrap();
    let fit: serde_json::Value = serde_json::from_str(scene.fit_json.as_deref().unwrap()).unwrap();
    assert_eq!(actual["position"], fixture["position"]);
    assert_eq!(actual["target"], fixture["target"]);
    assert_eq!(actual["zoom"], fixture["zoom"]);
    assert_eq!(fit["enabled"], fixture["fitEnabled"]);
    dispatch(&mut app, ShootingCommand::UseCurrentView(use_current_view::UseCurrentView { shot_ids: Vec::new() })).await;
    assert_eq!(crate::active_shot(&app.snapshot().unwrap()).unwrap().auto_fit, Some(false));
}
