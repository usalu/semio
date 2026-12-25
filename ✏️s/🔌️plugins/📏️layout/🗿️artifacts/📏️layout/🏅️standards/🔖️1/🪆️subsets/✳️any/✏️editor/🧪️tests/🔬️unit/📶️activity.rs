//! 📶️ A running export shows its label, progress and Cancel in the window strips and the activity tab, in English and German, until it ends; Cancel ends it without a download.

use semio_plugin::app::TypedOperationResultLane;
use semio_plugin::{artifact_app_laws, ActionDescriptor, MountedOwnerPolicyV1, PluginApp, WindowEngagementOption};
use semio_s_artifact_layout_layout_editor::unit_tests::context::{layout_app_with_registry, render, render_localized, windowed_meta, windowed_view, LayoutApp};
use semio_s_artifact_layout_layout_editor::LayoutCommand;
use semio_s_artifact_layout_layout_editor_commands::export_pdf::ExportPdf;
use semio_s_artifact_layout_layout_editor_panels::activity::LAYOUT_PLAY_BODY_ACTIVITY;

const POLICY: MountedOwnerPolicyV1 = MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;

async fn start_pdf(app: &mut LayoutApp) {
    artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &LayoutCommand::ExportPdf(ExportPdf { page_id: None, pages: None }), &windowed_meta(), POLICY, &mut artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("export admitted");
}

async fn cancel_buttons(app: &mut LayoutApp) -> Vec<WindowEngagementOption> {
    app.0.window_engagements(&windowed_view()).await.into_values().flat_map(|engagement| engagement.options.unwrap_or_default()).filter(|option| option.id.starts_with("layout-operation-cancel-")).collect()
}

async fn turn(app: &mut LayoutApp) -> (bool, bool) {
    let instance = windowed_meta().instance_id;
    let (receipt, _, complete) = artifact_app_laws::advance_registered_typed_operation_within(&mut app.0, instance, POLICY, &mut artifact_app_laws::fixture_identity(), app.1.cx(), 1).await.expect("export turn");
    assert!(!receipt.lanes.contains(&TypedOperationResultLane::Fault), "export faulted");
    (complete, !receipt.downloads.is_empty())
}

async fn run_until_shown(app: &mut LayoutApp) -> ActionDescriptor {
    for _ in 0..100_000 {
        let (complete, _) = turn(app).await;
        if let Some(option) = cancel_buttons(app).await.into_iter().next() {
            return option.action.expect("cancel carries its action");
        }
        assert!(!complete, "the export ended without ever showing progress");
    }
    panic!("no progress within the turn bound")
}

#[semio_framework_async_macros::async_test]
async fn a_running_export_is_shown_in_both_languages_and_gone_after_completion() {
    let mut app = layout_app_with_registry().await;
    start_pdf(&mut app).await;
    run_until_shown(&mut app).await;
    let english = render(&mut app, LAYOUT_PLAY_BODY_ACTIVITY).await;
    assert!(english.contains("cancelTypedOperation") && english.contains("Cancel") && english.contains("Export PDF"), "{english}");
    let german = render_localized(&mut app, LAYOUT_PLAY_BODY_ACTIVITY, "de").await;
    assert!(german.contains("Abbrechen") && german.contains("PDF exportieren"), "{german}");
    let mut view = windowed_view();
    view.locale = semio_ui_locale::Locale::De;
    let strips = app.0.window_engagements(&view).await;
    let lines: Vec<_> = strips.values().flat_map(|engagement| engagement.status.iter().flatten()).map(|status| status.text.as_str()).collect();
    assert!(lines.iter().any(|line| line.starts_with("PDF exportieren · Wird ausgeführt")), "{lines:?}");
    let mut downloaded = false;
    while app.0.has_pending_typed_operations() {
        downloaded |= turn(&mut app).await.1;
    }
    assert!(downloaded);
    assert!(cancel_buttons(&mut app).await.is_empty());
    assert!(!render(&mut app, LAYOUT_PLAY_BODY_ACTIVITY).await.contains("cancelTypedOperation"));
}

#[semio_framework_async_macros::async_test]
async fn cancel_ends_a_running_export_without_a_download() {
    let mut app = layout_app_with_registry().await;
    start_pdf(&mut app).await;
    let cancel = run_until_shown(&mut app).await;
    artifact_app_laws::dispatch_fixture_action(&mut app.0, &cancel.action, cancel.args, &windowed_meta(), &mut artifact_app_laws::fixture_identity(), app.1.cx(), POLICY.close).await.expect("cancel admitted");
    let mut turns = 0;
    while app.0.has_pending_typed_operations() {
        turns += 1;
        assert!(turns < 100_000, "the cancelled export never ended");
        assert!(!turn(&mut app).await.1, "a cancelled export downloads nothing");
    }
    assert!(cancel_buttons(&mut app).await.is_empty());
}
