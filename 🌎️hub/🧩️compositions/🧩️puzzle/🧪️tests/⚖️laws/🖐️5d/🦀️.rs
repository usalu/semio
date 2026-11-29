//! ⚖️ Puzzle 5D laws of the hub: viewer purity and shared dialect, linked against the 5D tree alone.
use semio_plugin::artifact_app_laws::{assert_editor_and_viewer_share_dialect, assert_viewer_never_mutates};

#[semio_framework_async_macros::async_test]
async fn puzzle5d_viewer_never_mutates() {
    assert_viewer_never_mutates::<semio_s_artifact_puzzle_5d::viewer::puzzle5d::Puzzle5dViewer>(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await;
}

#[semio_framework_async_macros::async_test]
async fn puzzle5d_editor_and_viewer_share_dialect() {
    assert_editor_and_viewer_share_dialect::<semio_s_artifact_puzzle_5d::editor::puzzle5d::Puzzle5dPlayApp, semio_s_artifact_puzzle_5d::viewer::puzzle5d::Puzzle5dViewer>().await;
}
