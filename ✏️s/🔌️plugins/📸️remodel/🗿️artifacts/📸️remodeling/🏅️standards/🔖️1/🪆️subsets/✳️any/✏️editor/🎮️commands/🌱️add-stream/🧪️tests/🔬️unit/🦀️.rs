use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::MediaKind;
use semio_s_artifact_remodel_remodeling_cmd_ingest::editor::remodeling::commands::add_stream::*;
use semio_s_artifact_remodel_remodeling_panels::editor::remodeling::panels::media;
use crate::editor::remodeling::unit_tests::context::{app_with_registry, dispatch, render_json};
use semio_s_artifact_remodel_remodeling_editor::editor::remodeling::RemodelingCommand;
use semio_plugin::artifact_app_laws;

/// 🖥️ The mounted path the react host drives: a registry-backed app answers before its bounded retained
/// publication lands, so the settle is what makes the stream visible — to the snapshot AND to the Media
/// panel rendered afterwards.
#[semio_framework_async_macros::async_test]
async fn a_settled_add_stream_appends_one_uncalibrated_stream_the_media_panel_lists() {
    let mut app = app_with_registry().await;
    let before = render_json(&mut app, media::REMODELING_PLAY_BODY_MEDIA).await.to_string();
    assert!(before.contains("No photos or video imported yet") && !before.contains("remodeling-media.stream."), "the boot document carries no stream: {before}");
    let dispatched = dispatch(&mut app, RemodelingCommand::AddStream(AddStream { name: "Clip".into(), kind: "video".into(), camera_id: String::new() })).await;
    assert!(dispatched.edited_document(), "the document lane published: {:?}", dispatched.lanes);
    let after = app.snapshot().expect("snapshot after");
    let stream = after.streams.last().expect("the new stream");
    assert_eq!((after.streams.len(), stream.name.as_str(), stream.kind, stream.camera_id.as_deref(), stream.frames.len()), (1, "Clip", MediaKind::Video, None, 0));
    let panel = render_json(&mut app, media::REMODELING_PLAY_BODY_MEDIA).await.to_string();
    assert!(panel.contains(&format!("remodeling-media.stream.{}", stream.id)) && panel.contains("Clip · 0 frames"), "the Media panel lists the settled stream: {panel}");
}

/// 🚫️ The manifest's Actions form used to default `cameraId` to `cam-0`: on a document without that
/// calibration `CreateStream::diff` answered a refusal with an empty diff, and the bounded lane journaled a
/// `create-stream` edit whose head equalled its base (the Media panel kept "Streams: 0" while the
/// history ledger and undo both claimed a stream). The handler refuses an unknown camera up front.
#[semio_framework_async_macros::async_test]
async fn an_unknown_camera_is_refused_before_the_publication() {
    let mut app = app_with_registry().await;
    let instance = artifact_app_laws::meta("local").instance_id;
    semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &RemodelingCommand::AddStream(AddStream { name: "Stream".into(), kind: "image-sequence".into(), camera_id: "cam-0".into() }), &artifact_app_laws::meta("local"), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("the bounded route admits the command; the handler faults inside the publication");
    let fault = match artifact_app_laws::settle_registered_typed_operation(&mut app.0, instance, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await {
        Err(fault) => fault,
        Ok(receipt) => panic!("an unknown camera is a lane fault, never a phantom edit: {:?}", receipt.lanes),
    };
    assert!(format!("{fault:?}").contains("remodeling.stream.unknown-camera"), "{fault:?}");
    assert_eq!(app.snapshot().expect("snapshot after").streams.len(), 0);
}
