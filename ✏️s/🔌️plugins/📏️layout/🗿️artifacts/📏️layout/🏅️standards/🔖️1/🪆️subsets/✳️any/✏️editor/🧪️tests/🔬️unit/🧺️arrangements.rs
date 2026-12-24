//! 🧺️ The arrangement commands through the shell's own action route: each is one undo step on the selected frame.

use semio_framework_value::DslValue;
use semio_plugin::artifact_app_laws::{dispatch_fixture_command, fixture_identity, settle_framework_reserved_admission, settle_registered_typed_operation};
use semio_s_artifact_layout_layout_editor::unit_tests::context::{layout_app_with_registry, window_meta, LayoutApp, INSTANCE, WINDOW};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;

async fn act(app: &mut LayoutApp, action: &str, args: Option<serde_json::Value>) {
    let args = args.map(|value| DslValue::from(&value));
    let plugin_id = if action == "undo" { "framework" } else { "" };
    let address = semio_framework::manifest::CommandAddress { owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: plugin_id.into(), app_id: semio_s_artifact_layout_layout_editor_commands::LAYOUT_PLAY_APP_ID.into() }, command_id: action.into() };
    let admitted = dispatch_fixture_command(&mut app.0, &address, args, Some("edit"), &window_meta(WINDOW), &mut fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.unwrap_or_else(|fault| panic!("{action} is admitted: {fault:?}"));
    settle_framework_reserved_admission(&mut app.0, admitted, app.1.cx()).await.expect("reserved work settles");
    settle_registered_typed_operation(&mut app.0, INSTANCE, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut fixture_identity(), app.1.cx()).await.expect("settles");
}

fn projection(app: &LayoutApp) -> LayoutSnapshot {
    app.0.snapshot().expect("projection")
}

/// ⚖️ LAW: every arrangement of the selected frame publishes and one undo restores the document.
#[semio_framework_async_macros::async_test]
async fn every_arrangement_is_one_undo_step() {
    let mut app = layout_app_with_registry().await;
    let start = projection(&app);
    let (page, frame) = (start.pages[0].id.clone(), start.pages[0].frames[0].id().to_owned());
    act(&mut app, "focusPreflightIssue", Some(serde_json::json!({ "objectId": frame, "pageId": page }))).await;
    for (action, args) in [
        ("nudgeSelection", serde_json::json!({ "direction": "right", "large": true })),
        ("duplicateSelection", serde_json::json!({})),
        ("alignSelection", serde_json::json!({ "edge": "right" })),
        ("orderSelection", serde_json::json!({ "to": "front" })),
        ("flagSelection", serde_json::json!({ "flag": "lock" })),
        ("arrangePage", serde_json::json!({ "operation": "duplicate", "pageId": page })),
    ] {
        act(&mut app, action, Some(args)).await;
        assert_ne!(projection(&app), start, "{action} changes the document");
        act(&mut app, "undo", None).await;
        assert_eq!(projection(&app), start, "one undo takes {action} back");
    }
    app.close_fixture();
}
