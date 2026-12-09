#[allow(unused_imports)] use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
#[allow(unused_imports)] use semio_framework_value_derive::{FromValue, ToValue};
#[allow(unused_imports)] use semio_s_artifact_layout_layout_editor_commands::delete_selection::*;
use semio_s_artifact_layout_layout_editor_panels::focus_preflight_issue::FocusPreflightIssue;
use semio_s_artifact_layout_layout_editor_commands::config::{LayoutConfigMutation, LayoutConfig};
use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::blueprint::config::LayoutBlueprintWindowConfigOwner;
use semio_s_artifact_layout_layout_editor::unit_tests::context::layout_app_with_registry;
use semio_s_artifact_layout_layout_editor::LayoutCommand;
use semio_s_artifact_layout_layout_editor_commands::LAYOUT_INTERACTION_ELEMENTS;
use semio_plugin::artifact_app_laws;
use semio_plugin::{ActionMeta, PluginApp, ViewModel, ViewWindowInstance, WindowConfigOwner};

async fn selected_frames(app: &semio_plugin::VcsArtifactApp<semio_plugin::EditorApp<semio_s_artifact_layout_layout_editor::LayoutPlayApp>>) -> Vec<String> {
    app.interaction_state().await.selection.get(LAYOUT_INTERACTION_ELEMENTS).map(|selection| selection.ids.clone()).unwrap_or_default()
}

/// ⚖️ LAW: `deleteSelection` removes every frame in the live `"elements"` selection.
#[semio_framework_async_macros::async_test]
async fn delete_selection_removes_the_live_selected_frame() {
    let mut app = layout_app_with_registry().await;
    let law: serde_json::Value = serde_json::from_str(include_str!("selection.json")).expect("selection law");
    let page_index = law["pageIndex"].as_u64().expect("page index") as usize;
    let frame_index = law["frameIndex"].as_u64().expect("frame index") as usize;
    let frame_id = app.snapshot().expect("projection").pages[page_index].frames.iter().nth(frame_index).expect("frame").id().to_owned();
    let view = ViewModel { window_instances: vec![ViewWindowInstance { id: "layout-blueprint".into(), window_kind_id: LayoutBlueprintWindowConfigOwner::WINDOW_KIND_ID.into() }], ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    let meta = ActionMeta { view_state: view.for_window_instance("layout-blueprint").map(std::sync::Arc::new), ..artifact_app_laws::meta("local") };
    app.bind_instance_id(meta.instance_id).await;
    semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &LayoutCommand::FocusPreflightIssue(FocusPreflightIssue { object_id: Some(frame_id.clone()), page_id: Some("page-1".into()) }), &meta, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("select frame via preflight focus");
    artifact_app_laws::settle_registered_typed_operation(&mut app.0, meta.instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("focus settles");
    assert_eq!(selected_frames(&app).await, vec![frame_id.clone()]);
    semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &LayoutCommand::DeleteSelection(DeleteSelection {}), &meta, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("deleteSelection");
    artifact_app_laws::settle_registered_typed_operation(&mut app.0, meta.instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("delete settles");
    let snapshot = app.snapshot().expect("projection");
    assert!(!snapshot.pages[page_index].frames.iter().any(|frame| frame.id() == frame_id), "deleteSelection must remove the selected frame");
    assert_eq!(serde_json::json!(selected_frames(&app).await), law["selectedAfter"], "a deleted frame must leave the live selection");
    app.close_fixture();
}
