use semio_plugin::{BuiltNode, FRAMEWORK_PANEL_TAB_ARTIFACT_ID, FRAMEWORK_TOOL_RUN_BODY_KEY};
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::terminology::RemodelingLabels;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{default_remodeling_scene, CameraPosePreview, CameraTrajectory, GroundControlPoint, MediaStream, MotionTrackSummary, RemodelingSnapshot};
use semio_s_artifact_remodel_remodeling_panels::editor::remodeling::panels::document::*;
use semio_s_artifact_remodel_remodeling_panels::editor::remodeling::panels::run;

/// 🌳️ Every node of a built tree as one debug text, since `BuiltChildren` debug prints only its length.
fn described(node: &BuiltNode) -> String {
    node.children.iter().fold(format!("{node:?}"), |text, child| text + &described(child))
}

fn body(scene: &RemodelingSnapshot, labels: &RemodelingLabels) -> String {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    described(&render(scene, labels, &semio_plugin::TreeWindows::unhosted()).expect("the artifact tree builds"))
}

fn populated() -> RemodelingSnapshot {
    let mut scene = default_remodeling_scene();
    scene.streams = vec![MediaStream { id: "s1".into(), name: "Drone north".into(), ..Default::default() }];
    scene.gcps = vec![GroundControlPoint { id: "g1".into(), name: "Church tower".into(), ..Default::default() }];
    scene.results.trajectory = Some(CameraTrajectory { poses: vec![CameraPosePreview { camera_id: "cam-7".into(), ..Default::default() }] });
    scene.results.tracks = vec![MotionTrackSummary { id: "track-3".into(), length: 12, ..Default::default() }];
    scene
}

#[semio_framework_async_macros::async_test]
async fn the_artifact_tab_is_a_single_tree_tab_and_the_run_panel_has_its_own_workbench_tab() {
    let definition = definition();
    assert_eq!(definition.id(), FRAMEWORK_PANEL_TAB_ARTIFACT_ID);
    assert!(definition.children.is_empty(), "the artifact tab nests nothing");
    assert_eq!(definition.body_key.as_deref(), Some(REMODELING_PLAY_BODY_ARTIFACT));
    let run = run::definition();
    assert_ne!(run.id(), FRAMEWORK_PANEL_TAB_ARTIFACT_ID);
    assert_eq!(run.body_key.as_deref(), Some(FRAMEWORK_TOOL_RUN_BODY_KEY));
}

#[semio_framework_async_macros::async_test]
async fn a_fresh_document_shows_one_empty_hint_and_no_commands_or_run_state() {
    let english = body(&default_remodeling_scene(), &RemodelingLabels::NATIVE_EN);
    assert!(english.contains("No photos or video imported yet"), "the one empty hint: {english}");
    assert!(english.contains("remodeling-document.empty.hint"), "the hint row exists: {english}");
    for forbidden in ["remodeling-pipeline", "No reconstruction run", "Stored cameras"] {
        assert!(!english.contains(forbidden), "the artifact tree holds no {forbidden}: {english}");
    }
    let german = body(&default_remodeling_scene(), &RemodelingLabels::NATIVE_DE);
    assert!(german.contains("Noch keine Fotos und kein Video importiert"), "the hint is localized: {german}");
}

#[semio_framework_async_macros::async_test]
async fn a_populated_document_lists_its_media_cameras_control_points_and_tracks() {
    let english = body(&populated(), &RemodelingLabels::NATIVE_EN);
    for entity in ["Drone north", "0 photos", "cam-7", "Church tower", "track-3", "Cameras", "Ground control points"] {
        assert!(english.contains(entity), "{entity} is listed: {english}");
    }
    assert!(!english.contains("No photos or video imported yet"), "no empty hint beside entities: {english}");
    let german = body(&populated(), &RemodelingLabels::NATIVE_DE);
    assert!(german.contains("Kameras") && german.contains("Passpunkte"), "sections are localized: {german}");
}

#[test]
fn the_artifact_panel_source_holds_no_command_or_control_constructors() {
    let source = include_str!("../../🦀️.rs");
    for forbidden in ["tree_item_with_action", "activation_target(", "button(", "toggle(", "checkbox(", "ToolRunAction", "chord()", "remodeling-pipeline"] {
        assert!(!source.contains(forbidden), "the artifact panel must not use {forbidden}");
    }
}
