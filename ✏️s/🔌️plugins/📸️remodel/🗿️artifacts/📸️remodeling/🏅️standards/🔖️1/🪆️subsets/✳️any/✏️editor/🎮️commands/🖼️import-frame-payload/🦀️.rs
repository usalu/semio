//! 📥️ Remodeling play app commands — `import-frame-payload`: one picked file of an import. A single picked file is ONE
//! plain commit. A multi-file pick is ONE streamed tool transaction (design §15) whose tool state lives in the picking
//! window's transient (`✏️editor/🫧️transient`): file `0` starts it, the first decodable file mints its stream, every file
//! but the last streams its frames into the open edit and the last (`index + 1 == total`) commits it as one edit and one
//! history row; `import-abort` (or the window closing) reverts it with zero trace, and a file arriving after that is
//! dropped. A still is one frame; a video file contributes its in-process sampled frames to the same stream.

use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::durable_remodeling_asset;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingContentDigest;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingContentKind;
use semio_s_artifact_remodel_remodeling_mut_media::standards::v1::subsets::any::schema::mutations::append_content::{append_content, AppendContent, REMODELING_CONTENT_LEAVES_PER_OP};
use semio_s_artifact_remodel_remodeling_mut_results::standards::v1::subsets::any::schema::mutations::commit_reconstruction::rebind_asset;
use crate::editor::remodeling::commands::import_model_file;
use crate::editor::remodeling::commands::import_video_bytes_payload;
use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::exchange::exchange_import_format;
use crate::editor::remodeling::commands::import_video_frame_payload::{import_transaction, import_window_required, refuse_while_streaming};
use semio_s_artifact_remodel_remodeling_modes::editor::remodeling::transient::RemodelingImport;
use semio_s_artifact_remodel_remodeling_modes::editor::remodeling::transient::RemodelingWindowTransient;
use semio_plugin::{NoConfig, NoConfigMutation};
use semio_s_artifact_remodel_remodeling_images::editor::remodeling::engine::images as remodeling_image;
use semio_s_artifact_remodel_remodeling_images::editor::remodeling::engine::images::prepare_photo;
use semio_s_artifact_remodel_remodeling_mut_calib::standards::v1::subsets::any::schema::mutations::create_camera_calibration::create_camera_calibration;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::CameraCalibration;
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::payload_from_data_url;
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::terminology::remodeling_labels;
use semio_s_artifact_remodel_remodeling_mut_media::standards::v1::subsets::any::schema::mutations::add_stream_frame::add_stream_frame;
use semio_s_artifact_remodel_remodeling_mut_media::standards::v1::subsets::any::schema::mutations::create_stream::create_stream;
use semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::RemodelingMutation;
use semio_s_artifact_remodel_remodeling_schema::standards::v1::subsets::any::schema::mint_remodeling_id;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::FrameRef;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::ImageAsset;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::MediaKind;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::MediaStream;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Effect, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};


#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "import-frame-payload")]
pub struct ImportFramePayload {
    pub payload: String,
    pub name: String,
    pub index: u32,
    pub total: u32,
}

/// 📣️ Human warnings use the actual UI axes; a headless batch has no presentation context.
fn invalid_file_notice(payload: &ImportFramePayload, view: Option<&semio_plugin::ViewModel>) -> Vec<Effect> {
    view.map(|view| Effect::Notify { message: remodeling_labels(view).invalid_import.fill(&[("name", &payload.name)]).into_string() }).into_iter().collect()
}

/// 📷️ The camera facts a still states about itself and the raster they describe.
struct PhotoCamera {
    name: Option<String>,
    focal_pixels: f64,
    width: u32,
    height: u32,
}

/// 📉️ A still stored smaller than picked.
struct Reduction {
    from: (u32, u32),
    to: (u32, u32),
}

/// 🧱️ The mutations that store `asset` under `key`: its bytes as content leaves a bounded number per op, then the binding,
/// so that no single history entry grows with the size of the picture. Empty for an asset that is not base64.
pub fn stored_asset_mutations(scene: &RemodelingSnapshot, key: &str, asset: &ImageAsset) -> Vec<RemodelingMutation> {
    let Some(artifact) = durable_remodeling_asset(asset) else { return Vec::new() };
    let mut digest = RemodelingContentDigest::default();
    artifact.chunks.iter().for_each(|chunk| digest.record(&chunk.0));
    let content_id = digest.content_id(RemodelingContentKind::Image);
    let appends = artifact.chunks.chunks(REMODELING_CONTENT_LEAVES_PER_OP).enumerate().map(|(group, leaves)| append_content(AppendContent { content_id: content_id.clone(), kind: RemodelingContentKind::Image, mime: artifact.mime.clone(), width: artifact.width, height: artifact.height, first: (group * REMODELING_CONTENT_LEAVES_PER_OP) as u64, chunks: leaves.to_vec() }));
    appends.chain(std::iter::once(rebind_asset(scene, key, Some(&content_id)))).collect()
}

/// 🔭️ A pinhole camera for `photo`: the stated focal length, the principal point at the raster centre, no distortion.
fn photo_calibration(id: String, photo: &PhotoCamera) -> CameraCalibration {
    CameraCalibration { label: photo.name.clone().unwrap_or_else(|| id.clone()), id, model: "pinhole".into(), fx: photo.focal_pixels, fy: photo.focal_pixels, cx: f64::from(photo.width) / 2.0, cy: f64::from(photo.height) / 2.0, skew: 0.0, distortion: [0.0; 5], rms_reprojection_px: None, locked: false }
}

/// 🔍️ Whether `photo` cannot have been taken by `camera`: another raster or a focal length more than 5 % apart.
fn differs_from(camera: &CameraCalibration, photo: &PhotoCamera) -> bool {
    (camera.cx * 2.0 - f64::from(photo.width)).abs() > 1.0 || (camera.cy * 2.0 - f64::from(photo.height)).abs() > 1.0 || (camera.fx - photo.focal_pixels).abs() > camera.fx * 0.05
}

/// 🖼️ Appends `assets` to the image-sequence stream `stream_id` in order, as frames `n, n + 1, …` after its `n` frames —
/// creating the stream (named `name`) with the first when `scene` has none, together with the `camera` its photo states.
fn append_frames(scene: &RemodelingSnapshot, stream_id: &str, name: &str, assets: Vec<ImageAsset>, camera: Option<CameraCalibration>) -> Vec<RemodelingMutation> {
    let existing = scene.streams.iter().find(|stream| stream.id == stream_id).map(|stream| stream.frames.len());
    let mut mutations = Vec::with_capacity(assets.len() * 2 + 1);
    let camera_id = camera.as_ref().filter(|_| existing.is_none()).map(|camera| camera.id.clone());
    if let Some(camera) = camera.filter(|_| existing.is_none() && !assets.is_empty()) {
        mutations.push(create_camera_calibration(camera));
    }
    for (offset, asset) in assets.into_iter().enumerate() {
        let index = (existing.unwrap_or(0) + offset) as u32;
        let asset_key = format!("{stream_id}-frame-{index}");
        let frame = FrameRef { index, timestamp_ms: f64::from(index) * 1000.0 / 30.0, asset_id: asset_key.clone() };
        mutations.extend(stored_asset_mutations(scene, &asset_key, &asset));
        mutations.push(match (existing, offset) {
            (None, 0) => create_stream(MediaStream { id: stream_id.to_string(), name: name.to_string(), kind: MediaKind::ImageSequence, camera_id: camera_id.clone(), sync_offset_ms: 0.0, fps_hint: 30.0, frames: vec![frame], source: None }),
            _ => add_stream_frame(stream_id.to_string(), frame, MediaKind::ImageSequence),
        });
    }
    mutations
}

/// 🖼️ The frames one picked file contributes — a still is one, a video its in-process sampled ones —, the camera a still
/// states and the notices of a video that could not be read or lost frames; an undecodable file contributes none.
fn file_frames(payload: &ImportFramePayload, scene: &RemodelingSnapshot, view: Option<&semio_plugin::ViewModel>) -> (Vec<ImageAsset>, Option<PhotoCamera>, Option<Reduction>, Vec<Effect>) {
    match payload_from_data_url(&payload.payload) {
        Some((mime, bytes)) if mime.starts_with("video/") => match import_video_bytes_payload::sample_video(&bytes, scene) {
            Ok(video) => (video.frames.into_iter().map(|frame| frame.asset).collect(), None, None, [import_video_bytes_payload::spread_notice(video.spread, &payload.name, view), import_video_bytes_payload::skipped_notice(video.undecodable, video.total, &payload.name, view)].concat()),
            Err(refusal) => (Vec::new(), None, None, import_video_bytes_payload::refusal_notice(&refusal, &payload.name, view)),
        },
        Some((mime, bytes)) => {
            let Ok(photo) = prepare_photo(bytes, &mime, scene.params.ingest.downscale_long_edge_px, remodeling_image::MAX_STILL_PIXELS as usize) else { return (Vec::new(), None, None, invalid_file_notice(payload, view)) };
            let camera = photo.focal_pixels.map(|focal_pixels| PhotoCamera { name: photo.camera_name, focal_pixels, width: photo.width, height: photo.height });
            let reduction = photo.reduced_from.map(|from| Reduction { from, to: (photo.width, photo.height) });
            (vec![ImageAsset { mime: photo.mime, data: base64_codec::base64_standard_encode(&photo.bytes), width: photo.width, height: photo.height }], camera, reduction, Vec::new())
        }
        None => (Vec::new(), None, None, invalid_file_notice(payload, view)),
    }
}

/// 📥️ One picked file through the picking window's tool state `window`: the emission and the window's next partition. A
/// single picked video is the in-process video import (its own video stream, provenance included).
pub fn handle_in_window(payload: &ImportFramePayload, doc: &ArtifactView<'_, RemodelingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, window: &RemodelingWindowTransient, view: Option<&semio_plugin::ViewModel>) -> Result<(Emit<RemodelingMutation, NoConfigMutation>, RemodelingWindowTransient), Fault> {
    let scene = doc.snapshot;
    let total = payload.total.max(1);
    if total == 1 && exchange_import_format(&payload.name).is_some() {
        let emit = import_model_file::handle_viewed(&import_model_file::ImportModelFile { payload: payload.payload.clone(), name: payload.name.clone() }, doc, view)?;
        return Ok((emit, window.clone()));
    }
    if total == 1 && payload_from_data_url(&payload.payload).is_some_and(|(mime, _)| mime.starts_with("video/")) {
        let emit = import_video_bytes_payload::handle_viewed(&import_video_bytes_payload::ImportVideoBytesPayload { payload: payload.payload.clone(), name: payload.name.clone() }, doc, view)?;
        return Ok((emit, window.clone()));
    }
    let started = match (payload.index, total) {
        (_, 1) => Some(RemodelingImport { total, ..RemodelingImport::default() }),
        (0, _) => {
            refuse_while_streaming(scene, window)?;
            Some(RemodelingImport { total, ..RemodelingImport::default() })
        }
        _ => window.import.clone(),
    };
    let Some(mut import) = started else { return Ok((Emit::default(), window.clone())) };
    if import.stream_id.as_ref().is_some_and(|stream_id| !scene.streams.iter().any(|stream| stream.id == *stream_id)) {
        return Ok((Emit::default(), RemodelingWindowTransient::default()));
    }
    import.done = import.done.saturating_add(1);
    let last = payload.index.saturating_add(1) >= total;
    let (assets, photo, reduction, mut effects) = file_frames(payload, scene, view);
    if let Some(reduction) = reduction.filter(|_| !import.reduction_reported) {
        let size = |(width, height): (u32, u32)| format!("{width} × {height}");
        effects.extend(view.map(|view| Effect::Notify { message: remodeling_labels(view).import_reduced.fill(&[("name", &payload.name), ("from", &size(reduction.from)), ("to", &size(reduction.to))]).into_string() }));
        import.reduction_reported = true;
    }
    if assets.is_empty() && total > 1 {
        import.skipped = import.skipped.saturating_add(1);
        import.first_skipped.get_or_insert_with(|| payload.name.clone());
    }
    if let Some((view, name)) = view.zip(import.first_skipped.as_deref()).filter(|_| last && import.skipped > 1) {
        effects.push(Effect::Notify { message: remodeling_labels(view).import_skipped.fill(&[("skipped", &import.skipped.to_string()), ("total", &total.to_string()), ("name", name)]).into_string() });
    }
    if !assets.is_empty() && import.stream_id.is_none() {
        import.stream_id = Some(mint_remodeling_id(doc.operation_optional(), "stream"));
    }
    let stream = import.stream_id.as_ref().and_then(|stream_id| scene.streams.iter().find(|stream| stream.id == *stream_id));
    let calibration = stream.and_then(|stream| stream.camera_id.as_ref()).and_then(|camera_id| scene.calibration.cameras.iter().find(|camera| camera.id == *camera_id));
    if calibration.zip(photo.as_ref()).is_some_and(|(camera, photo)| differs_from(camera, photo)) {
        effects.extend(view.map(|view| Effect::Notify { message: remodeling_labels(view).import_camera_differs.fill(&[("name", &payload.name)]).into_string() }));
    }
    let camera = photo.filter(|_| stream.is_none()).map(|photo| photo_calibration(mint_remodeling_id(doc.operation_optional(), "camera"), &photo));
    let mutations = match &import.stream_id {
        Some(stream_id) if !assets.is_empty() => append_frames(scene, stream_id, &payload.name, assets, camera),
        _ => Vec::new(),
    };
    let mut emit = match (&import.stream_id, last) {
        (Some(stream_id), true) => Emit::commit_transaction(import_transaction(stream_id), mutations),
        (Some(stream_id), false) if !mutations.is_empty() => Emit::stream_transaction(import_transaction(stream_id), mutations),
        _ => Emit::default(),
    };
    emit.effects.extend(effects);
    let next = match (total, last) {
        (1, _) => window.clone(),
        (_, true) => RemodelingWindowTransient::default(),
        (_, false) => RemodelingWindowTransient { import: Some(import) },
    };
    Ok((emit, next))
}

/// 📥️ One picked file dispatched without a window: a single file imports, a multi-file pick is refused at its first file
/// (its tool state needs the picking window) and a later file is dropped.
pub fn handle(payload: &ImportFramePayload, doc: &ArtifactView<'_, RemodelingSnapshot>, cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<RemodelingMutation, NoConfigMutation>, Fault> {
    let resting = RemodelingWindowTransient::default();
    let (emit, next) = handle_in_window(payload, doc, cfg, &resting, None)?;
    match next == resting {
        true => Ok(emit),
        false => Err(import_window_required()),
    }
}
