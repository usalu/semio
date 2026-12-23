use semio_plugin::{ArtifactView, Effect, HistoryView, ViewModel};
use semio_s_artifact_remodel_remodeling_cmd_ingest::editor::remodeling::commands::import_video_bytes_payload::{handle_viewed, ImportVideoBytesPayload};
use semio_s_artifact_remodel_remodeling_cmd_ingest::editor::remodeling::commands::import_video_done::{self, ImportVideoDone};
use semio_s_artifact_remodel_remodeling_cmd_ingest::editor::remodeling::commands::import_video_frame_payload::{self, ImportVideoFramePayload};
use semio_s_artifact_remodel_remodeling_images::editor::remodeling::engine::images as remodeling_image;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_s_artifact_remodel_remodeling_modes::editor::remodeling::transient::RemodelingWindowTransient;
use semio_s_artifact_remodel_remodeling_video::editor::remodeling::engine::video::container_providers::mp4::write_mjpeg;
use semio_ui_locale::{Locale, Terminology};

fn vectors() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("video import vectors")
}

/// 🎞️ The frames a vector names, each verified against an independent JPEG decoder.
fn frames(case: &serde_json::Value) -> Vec<Vec<u8>> {
    let jpeg = remodeling_image::encode_jpeg(&semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::checker_image(32, 32, 4), 90);
    case["frames"]
        .as_array()
        .expect("frames")
        .iter()
        .map(|kind| {
            let bytes = if kind == "jpeg" { jpeg.clone() } else { b"corrupt".to_vec() };
            assert_eq!(semio_s_artifact_stdio_jpg_test_oracle::standards::v_jfif_1_01::subsets::document::oracle_decode_luma(&bytes).is_ok(), kind == "jpeg", "{}", case["id"]);
            bytes
        })
        .collect()
}

fn notices(effects: &[Effect]) -> Vec<String> {
    effects.iter().filter_map(|effect| match effect { Effect::Notify { message } => Some(message.clone()), _ => None }).collect()
}

fn expected(case: &serde_json::Value, tag: &str) -> Vec<String> {
    case["notice"][tag].as_str().map(str::to_string).into_iter().collect()
}

const LOCALES: [(Locale, &str); 2] = [(Locale::En, "en"), (Locale::De, "de")];

#[test]
fn a_video_payload_notifies_what_it_could_not_import() {
    let scene = RemodelingSnapshot::default();
    let history = HistoryView::empty();
    let doc = ArtifactView::new(&scene, &history);
    let vectors = vectors();
    for (locale, tag) in LOCALES {
        let view = ViewModel::new(locale, Terminology::Native);
        let import = |payload: String| handle_viewed(&ImportVideoBytesPayload { payload, name: "clip.mp4".into() }, &doc, Some(&view)).expect("import answers");
        for case in vectors["malformed"].as_array().expect("malformed") {
            let emit = import(case["payload"].as_str().expect("payload").into());
            assert!(emit.artifact_mutations.is_empty(), "{}", case["id"]);
            assert_eq!(notices(&emit.effects), expected(case, tag), "{}", case["id"]);
        }
        for case in vectors["videos"].as_array().expect("videos") {
            let emit = import(format!("data:video/mp4;base64,{}", base64_codec::base64_standard_encode(write_mjpeg(&frames(case), 10.0))));
            let imported = case["imported"].as_u64().expect("imported") as usize;
            assert_eq!(emit.artifact_mutations.len(), if imported == 0 { 0 } else { 2 * imported + 1 }, "{}", case["id"]);
            assert_eq!(notices(&emit.effects), expected(case, tag), "{}", case["id"]);
        }
    }
}

#[test]
fn a_host_decoded_video_notifies_its_undecodable_frames_when_done() {
    let history = HistoryView::empty();
    for (locale, tag) in LOCALES {
        let view = ViewModel::new(locale, Terminology::Native);
        for case in vectors()["videos"].as_array().expect("videos") {
            let mut scene = RemodelingSnapshot::default();
            let mut window = RemodelingWindowTransient::default();
            for (index, bytes) in frames(case).into_iter().enumerate() {
                let index = index as u32;
                let payload = format!("data:image/jpeg;base64,{}", base64_codec::base64_standard_encode(bytes));
                let tick = ImportVideoFramePayload { payload, name: "clip.mp4".into(), index, frame_index: index, timestamp_ms: f64::from(index) * 100.0 };
                let (emit, next) = import_video_frame_payload::handle_in_window(&tick, &ArtifactView::new(&scene, &history), &window).expect("a tick streams");
                for mutation in &emit.artifact_mutations {
                    scene = semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::apply_remodeling_mutation(&scene, mutation).expect("a streamed tick applies");
                }
                window = next;
            }
            let done = ImportVideoDone { name: "clip.mp4".into(), duration_ms: 300.0, frame_count: 3, width: 32, height: 32, codec: "mjpeg".into() };
            let (emit, next) = import_video_done::handle_in_window(&done, &ArtifactView::new(&scene, &history), &window, Some(&view)).expect("done answers");
            assert_eq!(next, RemodelingWindowTransient::default());
            assert_eq!(scene.streams.iter().map(|stream| stream.frames.len() as u64).sum::<u64>(), case["imported"].as_u64().expect("imported"), "{}", case["id"]);
            assert_eq!(notices(&emit.effects), expected(case, tag), "{}", case["id"]);
        }
    }
}

#[test]
fn a_video_over_the_frame_limit_is_spread_and_says_so() {
    let history = HistoryView::empty();
    let vectors = vectors();
    for case in vectors["limited"].as_array().expect("limited") {
        let mut scene = RemodelingSnapshot::default();
        scene.params.ingest.frame_sample_stride = case["stride"].as_u64().expect("stride") as u32;
        scene.params.ingest.max_frames = case["maximum"].as_u64().expect("maximum") as u32;
        for (locale, tag) in LOCALES {
            let view = ViewModel::new(locale, Terminology::Native);
            let video = base64_codec::base64_standard_encode(write_mjpeg(&frames(case), 10.0));
            let emit = handle_viewed(&ImportVideoBytesPayload { payload: format!("data:video/mp4;base64,{video}"), name: "clip.mp4".into() }, &ArtifactView::new(&scene, &history), Some(&view)).expect("import answers");
            assert_eq!(emit.artifact_mutations.len() as u64, 2 * case["imported"].as_u64().expect("imported") + 1, "{}", case["id"]);
            assert_eq!(notices(&emit.effects), expected(case, tag), "{}", case["id"]);
        }
    }
}
