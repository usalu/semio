//! 📥️ Remodeling play app commands — `import-video-bytes-payload`: the in-process video decode (Tier-3 fallback, or a
//! single picked video), sampled and blur-gated by the import's one gate, committed as ONE import transaction.

use crate::editor::remodeling::commands::import_video_frame_payload::import_transaction;
use crate::editor::remodeling::commands::import_frame_payload::stored_asset_mutations;
use semio_s_artifact_remodel_remodeling_reconstruct::editor::remodeling::engine::reconstruction::blur_gate_admits;
use semio_s_artifact_remodel_remodeling_reconstruct::editor::remodeling::engine::reconstruction::sharpness_score;
use semio_s_artifact_remodel_remodeling_reconstruct::editor::remodeling::engine::reconstruction::BLUR_GATE_ROLLING_WINDOW;
use semio_plugin::{NoConfig, NoConfigMutation};
use semio_s_artifact_remodel_remodeling_engine::editor::remodeling::engine::describe_video_probe;
use semio_s_artifact_remodel_remodeling_images::editor::remodeling::engine::images as remodeling_image;
use semio_s_artifact_remodel_remodeling_engine::editor::remodeling::engine::video_codec_to_artifact;
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::payload_from_data_url;
use semio_s_artifact_remodel_remodeling_mut_media::standards::v1::subsets::any::schema::mutations::create_stream::create_stream;
use semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::RemodelingMutation;
use semio_s_artifact_remodel_remodeling_schema::standards::v1::subsets::any::schema::mint_remodeling_id;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::FrameRef;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::ImageAsset;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::MediaKind;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::MediaStream;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::VideoSource;
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::terminology::remodeling_labels;
use semio_plugin::{ArtifactView, ConfigView, Effect, Emit, Fault, ViewModel};
use semio_framework_value_derive::{FromValue, ToValue};

/// 🎞️ One in-process sampled video frame, JPEG-encoded, with its sample index and timestamp.
pub struct SampledFrame {
    pub asset: ImageAsset,
    pub index: u32,
    pub timestamp_ms: f64,
}

/// 🎞️ The sampled frames of one video, its probed provenance and how many of its decoded `total` samples were undecodable.
pub struct SampledVideo {
    pub frames: Vec<SampledFrame>,
    pub source: VideoSource,
    pub undecodable: u32,
    pub total: u32,
    pub spread: Option<FrameSpread>,
}

/// 🎯️ The frame limit replaced the sampling step: `kept` frames were spread over the video, the step would have kept `eligible`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrameSpread {
    pub kept: u32,
    pub eligible: u32,
}

/// 🚫️ Why a picked video contributes no frame.
#[derive(Debug, PartialEq)]
pub enum VideoRefusal {
    Payload,
    Unreadable(String),
    UnsupportedCodec(String),
    Undecodable,
}

/// 📣️ The localized notice of a refused video; a headless batch has no presentation context.
pub fn refusal_notice(refusal: &VideoRefusal, name: &str, view: Option<&ViewModel>) -> Vec<Effect> {
    let notice = view.map(|view| {
        let labels = remodeling_labels(view);
        let (label, detail) = match refusal {
            VideoRefusal::Payload => (labels.invalid_import, ""),
            VideoRefusal::Unreadable(detail) => (labels.video_unreadable, detail.as_str()),
            VideoRefusal::UnsupportedCodec(detail) => (labels.video_codec_unsupported, detail.as_str()),
            VideoRefusal::Undecodable => (labels.video_undecodable, ""),
        };
        Effect::Notify { message: label.fill(&[("name", name), ("detail", detail)]).into_string() }
    });
    notice.into_iter().collect()
}

/// 📣️ The localized count of the `skipped` undecodable frames among `total`, silent when every frame decoded.
pub fn skipped_notice(skipped: u32, total: u32, name: &str, view: Option<&ViewModel>) -> Vec<Effect> {
    let notice = view.filter(|_| skipped > 0).map(|view| Effect::Notify { message: remodeling_labels(view).video_frames_skipped.fill(&[("name", name), ("skipped", &skipped.to_string()), ("total", &total.to_string())]).into_string() });
    notice.into_iter().collect()
}

/// 📣️ The localized notice of a video whose frames were spread because of the frame limit.
pub fn spread_notice(spread: Option<FrameSpread>, name: &str, view: Option<&ViewModel>) -> Vec<Effect> {
    let notice = view.zip(spread).map(|(view, spread)| Effect::Notify { message: remodeling_labels(view).video_frames_spread.fill(&[("name", name), ("kept", &spread.kept.to_string()), ("eligible", &spread.eligible.to_string())]).into_string() });
    notice.into_iter().collect()
}

/// 🎞️ Probes, demuxes, decodes and blur-gates a video container fully in-process under the scene's ingest parameters.
pub fn sample_video(bytes: &[u8], scene: &RemodelingSnapshot) -> Result<SampledVideo, VideoRefusal> {
    let probe = semio_s_artifact_remodel_remodeling_video::editor::remodeling::engine::video::probe(bytes).map_err(|error| VideoRefusal::Unreadable(error.to_string()))?;
    let (codec, width, height, duration_ms, container) = describe_video_probe(&probe);
    let ingest = &scene.params.ingest;
    let opts = semio_s_artifact_remodel_remodeling_video::editor::remodeling::engine::video::VideoIngestOptions { stride: semio_s_artifact_remodel_remodeling_video::editor::remodeling::engine::video::floored_stride(probe.samples.len(), ingest.frame_sample_stride, ingest.max_frames), max_frames: ingest.max_frames, max_long_edge_px: ingest.downscale_long_edge_px };
    let eligible = probe.samples.len().div_ceil(opts.stride as usize) as u32;
    let spread = (opts.max_frames > 0 && eligible > opts.max_frames).then_some(FrameSpread { kept: opts.max_frames, eligible });
    let iter = semio_s_artifact_remodel_remodeling_video::editor::remodeling::engine::video::extract_frames(bytes, &opts).map_err(|error| VideoRefusal::UnsupportedCodec(format!("{codec:?} {container} {width}x{height}: {error}")))?;
    let mut rolling = Vec::with_capacity(BLUR_GATE_ROLLING_WINDOW);
    let mut frames = Vec::new();
    let (mut undecodable, mut total) = (0_u32, 0_u32);
    for extracted in iter {
        total += 1;
        let Ok(extracted) = extracted else {
            undecodable += 1;
            continue;
        };
        if !blur_gate_admits(&mut rolling, BLUR_GATE_ROLLING_WINDOW, sharpness_score(&extracted.image), ingest.min_sharpness) {
            continue;
        }
        let size = remodeling_image::fitted_size(extracted.image.width, extracted.image.height, u32::MAX, remodeling_image::MAX_STILL_PIXELS as usize);
        let image = if size == (extracted.image.width, extracted.image.height) { extracted.image } else { remodeling_image::resize_area(&extracted.image, size.0, size.1) };
        let (jpeg, width, height) = remodeling_image::encode_jpeg_within(image, remodeling_image::MAX_JPEG_COMPRESSED_BYTES);
        frames.push(SampledFrame { asset: ImageAsset { mime: "image/jpeg".into(), data: base64_codec::base64_standard_encode(&jpeg), width, height }, index: extracted.index, timestamp_ms: extracted.timestamp_ms });
    }
    if frames.is_empty() {
        return Err(VideoRefusal::Undecodable);
    }
    Ok(SampledVideo { frames, source: VideoSource { name: String::new(), container: container.into(), codec: video_codec_to_artifact(codec), duration_ms, frame_count: 0, width, height }, undecodable, total, spread })
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "import-video-bytes-payload")]
pub struct ImportVideoBytesPayload {
    pub payload: String,
    pub name: String,
}

/// 🎞️ Tier-3 fallback (or a single picked video in `ImportFramePayload`): the host couldn't decode the video, so it hands
/// over the raw container bytes and [`sample_video`] extracts the frames fully in-process. The whole video lands in this
/// ONE call as one new video stream and commits as ONE import transaction (one edit, one history row, one undo step). A
/// video contributing no frame creates no stream; `view` carries the notices naming why, or how many frames were skipped.
pub fn handle_viewed(payload: &ImportVideoBytesPayload, doc: &ArtifactView<'_, RemodelingSnapshot>, view: Option<&ViewModel>) -> Result<Emit<RemodelingMutation, NoConfigMutation>, Fault> {
    let sampled = payload_from_data_url(&payload.payload).ok_or(VideoRefusal::Payload).and_then(|(_mime, bytes)| sample_video(&bytes, doc.snapshot));
    let SampledVideo { frames: sampled, source, undecodable, total, spread } = match sampled {
        Ok(sampled) => sampled,
        Err(refusal) => return Ok(Emit { effects: refusal_notice(&refusal, &payload.name, view), ..Default::default() }),
    };
    let stream_id = mint_remodeling_id(doc.operation_optional(), "stream");
    let mut mutations = Vec::new();
    let mut frames = Vec::with_capacity(sampled.len());
    for frame in sampled {
        let asset_key = format!("{stream_id}-frame-{}", frame.index);
        mutations.extend(stored_asset_mutations(doc.snapshot, &asset_key, &frame.asset));
        frames.push(FrameRef { index: frame.index, timestamp_ms: frame.timestamp_ms, asset_id: asset_key });
    }
    let transaction = import_transaction(&stream_id);
    mutations.push(create_stream(MediaStream { id: stream_id, name: payload.name.clone(), kind: MediaKind::Video, camera_id: None, sync_offset_ms: 0.0, fps_hint: 0.0, frames, source: Some(source) }));
    let mut emit = Emit::commit_transaction(transaction, mutations);
    emit.effects.extend(spread_notice(spread, &payload.name, view));
    emit.effects.extend(skipped_notice(undecodable, total, &payload.name, view));
    Ok(emit)
}

/// 🎞️ The import dispatched without a presentation context.
pub fn handle(payload: &ImportVideoBytesPayload, doc: &ArtifactView<'_, RemodelingSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<RemodelingMutation, NoConfigMutation>, Fault> {
    handle_viewed(payload, doc, None)
}
