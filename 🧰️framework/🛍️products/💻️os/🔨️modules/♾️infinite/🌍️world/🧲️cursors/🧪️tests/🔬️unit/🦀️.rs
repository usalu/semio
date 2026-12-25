//! 🧪️ cursors tests (🔬️unit): compiled against the `testkit` surface of the world crates.

use semio_os_infinite_world_model::{WORLD_INTERACTION_MARQUEE_POINT_CAPACITY, WorldInteractionObjectToken};
use semio_os_infinite_world_components::WORLD_COMPONENT_TARGET_BYTE_CAPACITY;
use semio_os_infinite_world_cursors::{WORLD_COMPONENT_MARQUEE_CAPACITY, WORLD_MARQUEE_RESULT_PAGE_CAPACITY, WORLD_MARQUEE_RESULT_PAGE_COUNT, WorldComponentTarget, WorldMarqueeGesture, WorldMarqueeResult, WorldMarqueeResultPages};
use semio_framework_test_fixtures::fixture_text;

/// 📖️ Reads one test input at run time (relative to the package manifest) so it does not count as an embedded compile input.

/// 📖️ Reads several test inputs at run time and joins them into the one text the unsplit sources formed.
fn read_joined(paths: &[&str]) -> &'static str {
    let mut joined = String::new();
    for path in paths {
        joined.push_str(fixture_text!(path));
    }
    Box::leak(joined.into_boxed_str())
}

#[test]
fn world_marquee_gesture_has_fixed_points_generation_and_cursorized_close() {
    let mut gesture = WorldMarqueeGesture::new(7, 11, [0.0, 0.0]);
    for index in 1..WORLD_INTERACTION_MARQUEE_POINT_CAPACITY {
        assert!(gesture.push([index as f32, 0.0]));
    }
    assert!(!gesture.push([999.0, 0.0]));
    assert!(!gesture.is_click([10.0, 0.0]));
    let mut turns = 0;
    while !gesture.close_step() {
        turns += 1;
        assert!(turns <= WORLD_INTERACTION_MARQUEE_POINT_CAPACITY);
    }
    assert_eq!(turns, WORLD_INTERACTION_MARQUEE_POINT_CAPACITY);
    assert_eq!(gesture.len, 0);
    assert!(gesture.points.iter().all(Option::is_none));
}

#[test]
fn world_marquee_result_pages_admit_exact_capacity_and_retire_one_target_per_grant() {
    let token = WorldInteractionObjectToken { slot: 0, generation: 1, revision: 1 };
    let mut pages = WorldMarqueeResultPages::default();
    for _ in 0..WORLD_MARQUEE_RESULT_PAGE_CAPACITY * WORLD_MARQUEE_RESULT_PAGE_COUNT {
        assert!(pages.push(WorldMarqueeResult::Object(token), 1));
    }
    assert_eq!(pages.page_len as usize, WORLD_MARQUEE_RESULT_PAGE_COUNT);
    assert!(!pages.push(WorldMarqueeResult::Object(token), 1));
    let mut turns = 0;
    while !pages.close_step() {
        turns += 1;
        assert!(turns <= WORLD_MARQUEE_RESULT_PAGE_CAPACITY * WORLD_MARQUEE_RESULT_PAGE_COUNT + WORLD_MARQUEE_RESULT_PAGE_COUNT);
    }
    assert_eq!(turns, WORLD_MARQUEE_RESULT_PAGE_CAPACITY * WORLD_MARQUEE_RESULT_PAGE_COUNT + WORLD_MARQUEE_RESULT_PAGE_COUNT);
    assert_eq!(pages.page_len, 0);
}

#[test]
fn world_component_marquee_capacity_plus_one_fails_closed_and_retires() {
    let token = WorldInteractionObjectToken { slot: 0, generation: 1, revision: 1 };
    let mut results = WorldMarqueeResultPages::default();
    for id in 0..WORLD_COMPONENT_MARQUEE_CAPACITY as u32 {
        assert!(results.push(WorldMarqueeResult::Component { object: token, id }, 0));
    }
    assert!(!results.push(WorldMarqueeResult::Component { object: token, id: WORLD_COMPONENT_MARQUEE_CAPACITY as u32 }, 0));
    let mut turns = 0;
    while !results.close_step() {
        turns += 1;
        assert!(turns <= WORLD_COMPONENT_MARQUEE_CAPACITY + 1);
    }
    assert_eq!(results.page_len, 0);
}

/// 🎯️ Equal mesh groups on different original objects remain distinct selection targets.
#[test]
fn world_component_contract_preserves_original_marquee_objects() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../🧪️tests/🧫️fixtures/🎯️component-contract/🔣️.json")).unwrap();
    let mut results = WorldMarqueeResultPages::default();
    let mut oracle = std::collections::BTreeSet::new();
    for row in fixture["marquee"].as_array().unwrap() {
        let object = WorldInteractionObjectToken { slot: row["slot"].as_u64().unwrap() as u16, generation: 1, revision: 1 };
        let id = row["group"].as_u64().unwrap() as u32;
        oracle.insert(serde_json::to_string(row).unwrap());
        assert!(results.push(WorldMarqueeResult::Component { object, id }, 0));
        assert!(results.push(WorldMarqueeResult::Component { object, id }, 0));
    }
    assert_eq!(usize::from(results.lens[0]), oracle.len());
    for turn in 0..16 { if results.close_step() { break; } assert!(turn < 15); }
    assert_eq!(results.page_len, 0);
}

/// 📏️ The original target formatter owns every byte of the widest canonical analytic target.
#[test]
fn world_component_target_capacity_covers_exact_maximum_width() {
    use std::fmt::Write;
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../🧪️tests/🧫️fixtures/🎯️component-target-capacity/🔣️.json")).unwrap();
    let expected = format!("{}.{}.{}~{}~{}~{}",fixture["renderId"].as_str().unwrap(),fixture["kind"].as_str().unwrap(),fixture["group"].as_u64().unwrap(),fixture["handle"].as_str().unwrap(),fixture["label"].as_str().unwrap(),fixture["revision"].as_str().unwrap());
    assert_eq!(expected.len() as u64,fixture["expectedBytes"].as_u64().unwrap());
    let mut target = WorldComponentTarget { bytes: [0; WORLD_COMPONENT_TARGET_BYTE_CAPACITY], len: 0 };
    target.write_str(&expected).expect("original formatter owns maximum canonical target");
    assert_eq!(target.as_str(),expected);
    assert!(target.write_str("x").is_err(),"byte beyond declared maximum is refused");
}

/// 🎥️ Every pointer event carries the camera its point was picked with, also after it moved without a setCamera; the fixture is shared with the React law.
#[test]
fn engagement_pointer_commands_carry_the_live_camera() {
    use semio_framework::DslValue;
    use semio_os_infinite_world_components::{WorldCameraState, WorldSelectionState};
    use semio_os_infinite_world_cursors::{plan_world3d_engagement_pointer, publish_world3d_engagement_pointer};
    use semio_os_infinite_world_model::{WorldInteractionIntent, WorldSessionState};
    use semio_ui_viewport::{Viewport3dProjectionMode, Viewport3dProjectionOrientation, Viewport3dProjectionSpec};
    use semio_ui_wgpu_input::{InputState, PointerModifiers};
    use ui_scene::math::{OrbitController, Vec3};

    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🧫️fixtures/🎥️engagement-camera.json")).unwrap();
    let vector = |value: &serde_json::Value| [0, 1, 2].map(|index| value[index].as_f64().unwrap() as f32);
    let mut session = WorldSessionState::new("cad/top".into(), "controller".into());
    session.window_instance_id = Some("window".into());
    session.bounds = semio_ui_theme::geometry::Rect::new(0.0, 0.0, 400.0, 400.0);
    session.pick_bounds = session.bounds;
    session.declared_action_ids = ["worldPointerDown", "worldPointerMove", "worldPointerUp"].into_iter().map(String::from).collect();
    let mut selection = WorldSelectionState::new();
    selection.engagement_session_active = true;
    let modifiers = PointerModifiers::default();
    for row in fixture.as_array().unwrap() {
        let projection = row["camera"]["projection"].as_str().unwrap();
        let mode = if projection == "orthographic" { Viewport3dProjectionMode::Orthographic {} } else { Viewport3dProjectionMode::ThreePoint { fov: 50.0 } };
        let before = serde_json::json!({ "position": [0, 0, 9], "target": [0, 0, 0], "up": [0, 1, 0], "projection": projection });
        let aim = |camera: &mut WorldCameraState, pose: &serde_json::Value| {
            let [px, py, pz] = vector(&pose["position"]);
            let [tx, ty, tz] = vector(&pose["target"]);
            let [ux, uy, uz] = vector(&pose["up"]);
            let mut view = camera.orbit.to_camera();
            view.position = Vec3::new(px, py, pz);
            view.target = Vec3::new(tx, ty, tz);
            view.up = Vec3::new(ux, uy, uz);
            camera.orbit = OrbitController::from_camera(&view);
        };
        let mut camera = WorldCameraState::new();
        camera.projection_spec = Viewport3dProjectionSpec { mode, orientation: Viewport3dProjectionOrientation::Free {} };
        for (action_id, intent, pose) in [
            ("worldPointerDown", WorldInteractionIntent::pointer_button(200.0, 200.0, true, 0, &modifiers), &before),
            ("worldPointerMove", WorldInteractionIntent::pointer_move(200.0, 200.0, 0.0, 0.0, false, 0, &modifiers), &row["camera"]),
            ("worldPointerUp", WorldInteractionIntent::pointer_button(200.0, 200.0, false, 0, &modifiers), &row["camera"]),
        ] {
            aim(&mut camera, pose);
            let plan = plan_world3d_engagement_pointer(&session, &camera, &selection, &intent, None).expect("declared engagement command");
            aim(&mut camera, &before);
            let mut input = InputState::default();
            assert!(publish_world3d_engagement_pointer(&session, &selection, &plan, plan.actions[0].unwrap(), &mut input).unwrap());
            let descriptor = input.take_action_step().expect("bounded input authority").expect("published action").into_descriptor().unwrap();
            assert_eq!(descriptor.action, action_id);
            let args = descriptor.args.unwrap();
            let sent = args.get("camera").expect("the pointer command carries its camera");
            assert_eq!(sent.get("projection").and_then(DslValue::as_str), Some(projection), "{action_id}");
            for key in ["position", "target", "up"] {
                let values = sent.get(key).and_then(DslValue::as_array).unwrap();
                assert_eq!(values.len(), 3);
                for (value, expected) in values.iter().zip(vector(&pose[key])) {
                    assert!((value.as_f64().unwrap() - f64::from(expected)).abs() < 1e-5, "{action_id} {key} {values:?}");
                }
            }
            let [eye, target] = ["position", "target"].map(|key| vector(&pose[key]).map(f64::from));
            let reach = eye[2] / (eye[2] - target[2]);
            let budget = f64::from(camera.orbit.distance) * 2e-5;
            let point = args.get("position").and_then(DslValue::as_array).unwrap();
            assert_eq!(point.len(), 3);
            for (index, value) in point.iter().enumerate() {
                let expected = eye[index] + (target[index] - eye[index]) * reach;
                assert!((value.as_f64().unwrap() - expected).abs() < budget, "{action_id} centre pick {point:?}");
            }
        }
    }
}
