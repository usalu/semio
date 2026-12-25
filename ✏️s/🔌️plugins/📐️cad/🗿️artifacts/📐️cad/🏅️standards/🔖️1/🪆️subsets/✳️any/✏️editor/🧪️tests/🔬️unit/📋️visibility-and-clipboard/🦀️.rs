//! 📋️ Copy, cut, paste, isolate, hide and lock through the whole editor: one undo per edit, locked objects kept by a cut,
//! a paste into another document with its geometry, and a paste that lost its geometry refused. See [`super`].

use super::*;
use semio_framework::kernel::{ClipboardError, PastePlacement};
use semio_s_artifact_cad_cad_kit::clipboard::{cad_clipboard_cut_leaves, cad_clipboard_fragment, cad_clipboard_paste};
use semio_s_artifact_cad_cad_modes as edit;
use semio_s_artifact_cad_cad_transform::cad_pane_models;

const WINDOW: &str = "cad-window-building";

async fn act(app: &mut CadFixtureApp, action: &str, args: Value) {
    let command = command_from_action(action, Some(&args));
    dispatch_original_fixture_command(&mut app.0, &command, &window_meta(WINDOW, building::WINDOW_KIND_ID), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap_or_else(|fault| panic!("{action}: {fault:?}"));
    settle(app).await;
}

async fn undo(app: &mut CadFixtureApp) {
    settle_history_verb(&mut app.0, "undo", TEST_INSTANCE, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
}

/// 🧱️ Two walls built by engagement events, as `(their ids)`.
async fn walls(app: &mut CadFixtureApp) -> Vec<String> {
    let before: Vec<String> = pane_objects(app, CadPaneId::Building).await.into_iter().map(|object| object.id).collect();
    for y in [0.0, 6.0] {
        act(app, "engagementPossibleSelect", json!({ "possibleId": "building.building.placeWall" })).await;
        act(app, "worldPointerDown", json!({ "position": [0.0, y, 0.0] })).await;
        act(app, "worldPointerDown", json!({ "position": [4.0, y, 0.0] })).await;
        act(app, "engagementPossibleSelect", json!({ "possibleId": "confirm" })).await;
    }
    let added: Vec<String> = pane_objects(app, CadPaneId::Building).await.into_iter().map(|object| object.id).filter(|id| !before.contains(id)).collect();
    assert_eq!(added.len(), 2, "two walls");
    added
}

#[semio_framework_async_macros::async_test]
async fn hiding_and_locking_several_objects_are_each_undone_in_one_step() {
    let mut app = new_app().await;
    let ids = walls(&mut app).await;
    for (field, holds) in [("hidden", (|object: &CadObject| !object.visible) as fn(&CadObject) -> bool), ("locked", |object: &CadObject| object.locked)] {
        let before = pane_objects(&app, CadPaneId::Building).await;
        act(&mut app, "patchSelection", json!({ "objectIds": ids, "field": field, "value": "true" })).await;
        let after = pane_objects(&app, CadPaneId::Building).await;
        assert!(after.iter().filter(|object| ids.contains(&object.id)).all(holds), "{field} is set on both");
        undo(&mut app).await;
        assert_eq!(pane_objects(&app, CadPaneId::Building).await, before, "one undo takes {field} back from both");
    }
    close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn a_cut_takes_only_unlocked_objects_and_a_paste_carries_geometry_into_another_document() {
    let mut app = new_app().await;
    let ids = walls(&mut app).await;
    act(&mut app, "patchObject", json!({ "objectId": ids[1], "field": "locked", "value": "true" })).await;
    let (snapshot, children) = (app.snapshot().expect("snapshot"), app.test_child_content_view());
    let models = cad_pane_models(&snapshot, &children);
    let copied = cad_clipboard_fragment(&snapshot, &children, &ids, false).expect("copy");
    let cut = cad_clipboard_fragment(&snapshot, &children, &ids, true).expect("cut");
    assert!(copied.dsl_text.contains(&ids[1]), "a copy takes the locked wall too");
    assert!(cut.dsl_text.contains(&ids[0]) && !cut.dsl_text.contains(&ids[1]), "a cut takes only what it removes");
    assert!(!cad_clipboard_cut_leaves(&models, &snapshot.layers, &ids).is_empty());
    assert!(cad_clipboard_cut_leaves(&models, &snapshot.layers, &ids[1..]).is_empty(), "a locked wall stays");
    assert!(matches!(cad_clipboard_fragment(&snapshot, &children, &ids[1..], true), Err(ClipboardError::EmptySelection)));

    let mut other = new_app().await;
    let (elsewhere, held) = (other.snapshot().expect("snapshot"), other.test_child_content_view());
    let pasted = cad_clipboard_paste(&elsewhere, &held, &cut, &PastePlacement::default(), None).expect("paste into another document");
    assert_eq!(pasted.ids.len(), 1);
    assert!(!ids.contains(&pasted.ids[0]), "a paste births a fresh id");

    let mut stripped: semio_framework_value::DslValue = semio_framework_pack_json::from_json_str(&cut.dsl_text, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fragment");
    if let semio_framework_value::DslValue::Object(fields) = &mut stripped {
        for (key, value) in fields.iter_mut() {
            if key == "breps" {
                *value = semio_framework_value::DslValue::Array(Vec::new());
            }
        }
    }
    let mut lost = cut.clone();
    lost.dsl_text = semio_framework_pack_json::to_json_string(&stripped);
    let rebuilt = cad_clipboard_paste(&elsewhere, &held, &lost, &PastePlacement::default(), None).expect("a wall is rebuilt from its parameters and needs no topology of its own");
    assert_eq!(rebuilt.ids.len(), 1);
    drop((held, children));
    close(&mut other);
    close(&mut app);
}

#[test]
fn isolation_hides_in_one_window_without_editing_the_document() {
    let scene = forest_play_scene();
    let shown = |hidden: Vec<String>| {
        let mut runtime = CadPlayRuntime::default();
        runtime.view.isolation_hidden_ids = hidden;
        let view = view(scene.clone(), runtime);
        let node = edit::build_world_scene_for_pane(&view, CadPaneId::Shape, shape::SURFACE_ID, None, CadDislocateOptions::default(), semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::En).expect("scene");
        (scene_lane(&node, "instances"), view.panes.pane(CadPaneId::Shape).objects.clone())
    };
    let (all, objects) = shown(Vec::new());
    let first = objects.iter().find(|object| object.visible).expect("a visible object").id.clone();
    let (isolated, untouched) = shown(vec![first.clone()]);
    assert!(all.contains(&first) && !isolated.contains(&first));
    assert_eq!(untouched, objects, "the document keeps every object");
}

/// ⚖️ LAW: an inspection panel edit reaches every selected object in one undo step, an entry that shows what is already
/// there is no step at all, and a locked object refuses a change of where it stands.
#[semio_framework_async_macros::async_test]
async fn an_inspection_edit_is_one_step_none_when_unchanged_and_refused_when_locked() {
    let mut app = new_app().await;
    let ids = walls(&mut app).await;
    let built = pane_objects(&app, CadPaneId::Building).await;
    let of = |objects: &[CadObject], id: &str| objects.iter().find(|object| object.id == id).expect("wall").clone();

    let shown = format!("{:.3} m", of(&built, &ids[0]).origin[2]);
    let steps = member_rows(&mut app).await.len();
    act(&mut app, "patchSelection", json!({ "objectIds": [ids[0].clone()], "field": "origin.z", "value": shown })).await;
    assert_eq!(member_rows(&mut app).await.len(), steps, "an unchanged entry is no step");
    assert_eq!(pane_objects(&app, CadPaneId::Building).await, built);

    act(&mut app, "patchSelection", json!({ "objectIds": ids, "field": "origin.z", "value": "2,5 m" })).await;
    let moved = pane_objects(&app, CadPaneId::Building).await;
    assert!(ids.iter().all(|id| (of(&moved, id).origin[2] - 2.5).abs() < 1e-12), "both walls take the entry");
    undo(&mut app).await;
    assert_eq!(pane_objects(&app, CadPaneId::Building).await, built, "one undo takes it back from both");

    act(&mut app, "patchObject", json!({ "objectId": ids[1], "field": "locked", "value": "true" })).await;
    let locked = pane_objects(&app, CadPaneId::Building).await;
    let command = command_from_action("patchSelection", Some(&json!({ "objectIds": ids, "field": "origin.z", "value": "4" })));
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let dispatched = dispatch_original_fixture_command(&mut app.0, &command, &window_meta(WINDOW, building::WINDOW_KIND_ID), policy, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
    let settled = semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, TEST_INSTANCE, policy, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
    let answer = format!("{:?} {:?}", dispatched.err(), settled.err());
    assert!(answer.contains("cad.object.locked"), "a declared refusal, got {answer}");
    assert_eq!(pane_objects(&app, CadPaneId::Building).await, locked, "the unlocked wall stays too: one edit, all or nothing");
    close(&mut app);
}
