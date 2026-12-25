//! 🧺️ The arrangement commands through the shell's own dispatch route, effects included: each is one undo step on the selected frame.

use super::canvas_gestures::host;
use semio_s_artifact_layout_layout_editor::unit_tests::context::{layout_app_with_registry, LayoutApp};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;

fn projection(app: &LayoutApp) -> LayoutSnapshot {
    app.0.snapshot().expect("projection")
}

/// ⚖️ LAW: every arrangement of the selected frame publishes and one undo restores the document.
#[semio_framework_async_macros::async_test]
async fn every_arrangement_is_one_undo_step() {
    let mut app = layout_app_with_registry().await;
    let start = projection(&app);
    let (page, frame) = (start.pages[0].id.clone(), start.pages[0].frames[0].id().to_owned());
    for (action, args) in [
        ("nudgeSelection", serde_json::json!({ "direction": "right", "large": true })),
        ("duplicateSelection", serde_json::json!({})),
        ("alignSelection", serde_json::json!({ "edge": "right" })),
        ("orderSelection", serde_json::json!({ "to": "front" })),
        ("flagSelection", serde_json::json!({ "flag": "lock" })),
        ("arrangePage", serde_json::json!({ "operation": "duplicate", "pageId": page })),
    ] {
        host(&mut app, "", "focusPreflightIssue", Some(serde_json::json!({ "objectId": frame, "pageId": page }))).await;
        host(&mut app, "", action, Some(args)).await;
        assert_ne!(projection(&app), start, "{action} changes the document");
        host(&mut app, "", "undo", None).await;
        assert_eq!(projection(&app), start, "one undo takes {action} back");
    }
    app.close_fixture();
}
