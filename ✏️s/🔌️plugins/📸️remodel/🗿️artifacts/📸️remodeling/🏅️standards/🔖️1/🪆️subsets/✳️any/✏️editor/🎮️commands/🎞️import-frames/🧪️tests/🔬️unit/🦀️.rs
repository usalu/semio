use semio_s_artifact_remodel_remodeling_cmd_ingest::editor::remodeling::commands::import_frames::*;
use semio_s_artifact_remodel_remodeling_cmd_ingest::editor::remodeling::commands::import_video;
use crate::editor::remodeling::unit_tests::context::{app, dispatch};
use semio_s_artifact_remodel_remodeling_editor::editor::remodeling::RemodelingCommand;
use semio_plugin::Effect;

#[semio_framework_async_macros::async_test]
async fn import_pickers_emit_a_host_effect_and_no_operations() {
    let mut app = app().await;
    for command in [RemodelingCommand::ImportFrames(ImportFrames {}), RemodelingCommand::ImportVideo(import_video::ImportVideo {})] {
        let result = dispatch(&mut app, command).await;
        assert!(!result.edited_document(), "a shell picker never mutates the document: {:?}", result.lanes);
        assert_eq!(result.requested_effects.len(), 1, "{:?}", result.requested_effects);
    }
}

#[semio_framework_async_macros::async_test]
async fn importing_frames_declares_the_video_import_of_import_video() {
    let mut app = app().await;
    let frames = dispatch(&mut app, RemodelingCommand::ImportFrames(ImportFrames {})).await;
    let video = dispatch(&mut app, RemodelingCommand::ImportVideo(import_video::ImportVideo {})).await;
    let (Some(Effect::RequestFileOpen { args: Some(args), .. }), Some(Effect::RequestMediaFrames { frame_action, done_action, fallback_action, sample_stride, max_frames, max_long_edge_px, fps_hint, .. })) = (frames.requested_effects.first(), video.requested_effects.first()) else {
        panic!("{:?} {:?}", frames.requested_effects, video.requested_effects);
    };
    let expected = semio_plugin::dsl_value!({
        "videoImport": {
            "frameAction": frame_action.clone(),
            "doneAction": done_action.clone(),
            "fallbackAction": fallback_action.clone(),
            "sampleStride": *sample_stride,
            "maxFrames": *max_frames,
            "maxLongEdgePx": *max_long_edge_px,
            "fpsHint": *fps_hint
        }
    });
    assert_eq!(args, &expected);
}
