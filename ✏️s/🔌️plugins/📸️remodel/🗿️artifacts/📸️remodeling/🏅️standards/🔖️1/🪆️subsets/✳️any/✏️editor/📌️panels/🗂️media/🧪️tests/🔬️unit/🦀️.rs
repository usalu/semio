use semio_s_artifact_remodel_remodeling_panels::editor::remodeling::panels::media::*;
use crate::editor::remodeling::unit_tests::context::verify_import_checker_stream;
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::terminology::RemodelingLabels;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{default_remodeling_scene, CameraCalibration, FramePrior, FrameRef, MediaKind, MediaStream, VideoSource};
use crate::editor::remodeling::unit_tests::context::{app, render as render_body};

#[semio_framework_async_macros::async_test]
async fn the_media_panel_lists_every_imported_stream() {
    let mut app = app().await;
    verify_import_checker_stream(&mut app, 2).await;
    let body = render_body(&mut app, REMODELING_PLAY_BODY_MEDIA).await;
    assert!(body.contains("frame-0.png"), "the stream's name is listed: {body}");
    assert!(body.contains("remodeling-media-drop"));
    assert!(body.contains("2 photos · "), "the stream row says how many photos arrived: {body}");
    assert!(!body.contains("Assets"), "no internal counts: {body}");
}

#[test]
fn a_stream_row_says_what_arrived_in_english_and_german() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📇️stream-titles.json")).expect("stream titles");
    for case in fixture["cases"].as_array().expect("cases") {
        let number = |value: &serde_json::Value| value.as_u64().expect("number") as u32;
        let frames = (0..number(&case["frames"])).map(|index| FrameRef { index, timestamp_ms: f64::from(index), asset_id: format!("frame-{index}") }).collect();
        let source = case.get("source").map(|source| VideoSource { width: number(&source["width"]), height: number(&source["height"]), duration_ms: source["durationMs"].as_f64().expect("duration"), ..Default::default() });
        let kind = if case["kind"] == "video" { MediaKind::Video } else { MediaKind::ImageSequence };
        let stream = MediaStream { id: "s".into(), name: case["name"].as_str().expect("name").into(), kind, frames, source, ..Default::default() };
        let size = case["size"].as_array().map(|size| (number(&size[0]), number(&size[1])));
        assert_eq!(stream_title(&stream, size, &RemodelingLabels::NATIVE_EN), case["en"].as_str().expect("en"));
        assert_eq!(stream_title(&stream, size, &RemodelingLabels::NATIVE_DE), case["de"].as_str().expect("de"));
    }
}

#[test]
fn imported_photo_rows_name_their_matching_frames_and_keep_stable_ids() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/📇️photo-labels.json")).expect("photo labels");
    let mut scene = default_remodeling_scene();
    scene.streams = vec![MediaStream { id: "s".into(), frames: fixture["frames"].as_array().unwrap().iter().enumerate().map(|(index, id)| FrameRef { index: index as u32, timestamp_ms: index as f64, asset_id: id.as_str().unwrap().into() }).collect(), ..Default::default() }];
    scene.frame_priors = fixture["priors"].as_array().unwrap().iter().map(|prior| FramePrior { asset_id: prior["asset"].as_str().unwrap().into(), file_name: prior["name"].as_str().unwrap().into(), ..Default::default() }).collect();
    for labels in [&RemodelingLabels::NATIVE_EN, &RemodelingLabels::NATIVE_DE] {
        let tree = render(&scene, labels, &semio_plugin::TreeWindows::unhosted()).expect("the media tree builds");
        let body = described(&tree);
        for (frame, label) in fixture["frames"].as_array().unwrap().iter().zip(fixture["labels"].as_array().unwrap()) {
            assert!(body.contains(label.as_str().unwrap()), "missing photo label: {body}");
            assert!(body.contains(&format!("remodeling-media.photo.s.{}", frame.as_str().unwrap())), "missing stable identity: {body}");
        }
        assert!(body.find("first.png").unwrap() < body.find("second.jpg").unwrap(), "frame order changed: {body}");
    }
}

#[test]
fn each_camera_row_names_its_own_focal_source() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut scene = default_remodeling_scene();
    scene.streams = vec![
        MediaStream { id: "s1".into(), name: "scan.png".into(), ..Default::default() },
        MediaStream { id: "s2".into(), name: "IMG_1.jpg".into(), camera_id: Some("c".into()), ..Default::default() },
    ];
    scene.calibration.cameras = vec![CameraCalibration { id: "c".into(), label: "Acme Phone 7".into(), fx: 2300.0, ..Default::default() }];
    let tree = render(&scene, &RemodelingLabels::NATIVE_EN, &semio_plugin::TreeWindows::unhosted()).expect("the media tree builds");
    let body = described(&tree);
    assert!(body.contains("Focal length estimated from the image size"), "the stream without a camera says so: {body}");
    assert!(body.contains("focal length 2300 px (from the camera)"), "the camera stream names its source: {body}");
}

/// 🌳️ Every node of a built tree as one debug text.
fn described(node: &semio_plugin::BuiltNode) -> String {
    node.children.iter().fold(format!("{node:?}"), |text, child| text + &described(child))
}
