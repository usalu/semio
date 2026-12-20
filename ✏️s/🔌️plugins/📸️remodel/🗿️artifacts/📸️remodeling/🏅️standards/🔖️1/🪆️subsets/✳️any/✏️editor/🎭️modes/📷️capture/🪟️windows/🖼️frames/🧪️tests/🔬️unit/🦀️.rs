use semio_s_artifact_remodel_remodeling_modes::editor::remodeling::modes::capture::windows::frames::*;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::default_remodeling_scene;
use semio_s_artifact_remodel_remodeling_cmd_ingest::editor::remodeling::commands::set_active_example::SetActiveExample;
use crate::editor::remodeling::unit_tests::context::{app, dispatch, render as render_body};
use semio_s_artifact_remodel_remodeling_editor::editor::remodeling::RemodelingCommand;
use semio_s_artifact_remodel_remodeling_modes::editor::remodeling::modes::capture::windows::frames::config::RemodelingFrameCursor;

fn render_layers(scene: &semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot, cursor: &RemodelingFrameCursor) -> String {
    let config = semio_s_artifact_remodel_remodeling_modes::editor::remodeling::modes::capture::windows::frames::config::RemodelingFramesWindowConfig { frame_cursor: cursor.clone() };
    let node = render(scene, &config, semio_plugin::Locale::En).expect("frames surface");
    semio_plugin::artifact_app_laws::built_surface_scene::<semio_plugin::Canvas2dScene>(&node).expect("frames scene").layers_json
}

#[semio_framework_async_macros::async_test]
async fn an_unset_frame_cursor_renders_no_layers_for_a_document_without_streams() {
    assert_eq!(render_layers(&default_remodeling_scene(), &RemodelingFrameCursor::default()), "[]");
}

/// 🎞️ The committed Synthetic Orbit example carries one stream of ten frames: once it is the open
/// document, an unset frame cursor shows its first frame (the asset the first frame names is drawn),
/// and a cursor naming a frame the stream lacks falls back to that first frame too.
#[semio_framework_async_macros::async_test]
async fn an_unset_frame_cursor_falls_back_to_the_first_stream_and_frame() {
    let mut app = app().await;
    let loaded = dispatch(&mut app, RemodelingCommand::SetActiveExample(SetActiveExample { example_id: semio_s_artifact_remodel_remodeling_examples::examples::synthetic_orbit::ID.into() })).await;
    assert!(!loaded.edited_document(), "example replacement does not publish an edit");
    assert!(loaded.requested_effects.iter().any(|effect| matches!(effect, semio_plugin::kernel::Effect::LoadDocument { .. } | semio_plugin::kernel::Effect::LoadOperationDocument { .. })), "the example publishes a document load");
    let scene = app.snapshot().expect("snapshot");
    let stream = scene.streams.first().expect("the example carries a stream");
    let first = stream.frames.first().expect("the example carries frames");
    let layers = render_layers(&scene, &RemodelingFrameCursor::default());
    assert!(layers.contains(&format!("\"id\":\"{}\"", first.asset_id)), "the first frame is drawn: {}", &layers[..layers.len().min(200)]);
    let beyond = render_layers(&scene, &RemodelingFrameCursor { stream_id: Some(stream.id.clone()), frame_index: u32::MAX });
    assert!(beyond.contains(&format!("\"id\":\"{}\"", first.asset_id)), "a frame the stream lacks falls back to its first frame");
    assert_eq!(render_layers(&scene, &RemodelingFrameCursor { stream_id: Some("missing-stream".into()), frame_index: 0 }), "[]", "a cursor naming a stream the document lacks stays empty");
    assert!(render_body(&mut app, REMODELING_PLAY_BODY_FRAMES).await.contains("remodeling.play.frames"));
}

#[semio_framework_async_macros::async_test]
async fn renders_a_canvas_2d_surface() {
    let mut app = app().await;
    assert!(render_body(&mut app, REMODELING_PLAY_BODY_FRAMES).await.contains("remodeling.play.frames"));
}
