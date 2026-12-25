//! 📎️ The files of an import that are not pictures: depth, confidence and mask rasters are stored as they arrive, pose files
//! are kept until the last file, and then everything is matched to the frames by name and reported in one notice. See [`super`].

use super::*;
use semio_s_artifact_remodel_remodeling_camera::editor::remodeling::engine::camera::captures::{self, CameraModel, ImportedCamera, ImportedPose, PoseFileFormat};
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::lens_estimates::stream_camera_id;
use semio_s_artifact_remodel_remodeling_images::editor::remodeling::engine::images::{classify_companion, CompanionKind, DepthError};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::FramePrior;
use semio_s_artifact_remodel_remodeling_modes::editor::remodeling::transient::{ImportRaster, ImportSidecar};
use semio_s_artifact_remodel_remodeling_mut_calib::standards::v1::subsets::any::schema::mutations::update_camera_calibration::update_camera_calibration;

/// 🚧️ Encoded size of the pose files one import keeps until it ends.
const MAXIMUM_SIDECAR_BYTES: usize = 8 << 20;
/// 🏷️ Names listed in the summary before the rest is only counted.
const LISTED_UNMATCHED: usize = 6;

/// 🧱️ One frame this tick stores, with what its picture already states.
pub struct FrameSlot {
    pub prior: FramePrior,
    pub stream_id: String,
    pub width: u32,
    pub height: u32,
}

/// 🧱️ The records of the stills `assets` will become on `stream_id`; `facts` is `None` for video frames, which have no name.
pub fn frame_slots(scene: &RemodelingSnapshot, stream_id: Option<&str>, assets: &[ImageAsset], name: &str, facts: Option<(Option<f64>, Option<GeoFix>)>) -> Vec<FrameSlot> {
    let Some((stream_id, (captured_at_ms, geo))) = stream_id.zip(facts) else { return Vec::new() };
    let existing = scene.streams.iter().find(|stream| stream.id == stream_id).map_or(0, |stream| stream.frames.len());
    assets
        .iter()
        .take(1)
        .map(|asset| FrameSlot {
            prior: FramePrior { asset_id: format!("{stream_id}-frame-{existing}"), file_name: file_name_of(name).to_string(), captured_at_ms, pose: None, geo: geo.clone(), depth: None, mask: None },
            stream_id: stream_id.to_string(),
            width: asset.width,
            height: asset.height,
        })
        .collect()
}

fn notify(view: Option<&semio_plugin::ViewModel>, message: impl FnOnce(&semio_plugin::ViewModel) -> String) -> Vec<Effect> {
    view.map(|view| Effect::Notify { message: message(view) }).into_iter().collect()
}

fn refused(view: Option<&semio_plugin::ViewModel>, name: &str, detail: &str) -> Vec<Effect> {
    notify(view, |view| remodeling_labels(view).import_file_refused.fill(&[("name", name), ("detail", detail)]).into_string())
}

fn detail(error: DepthError) -> String {
    match error {
        DepthError::Malformed(detail) | DepthError::Unsupported(detail) => detail,
        DepthError::TooLarge => "too large".into(),
        DepthError::Dimensions => "dimensions".into(),
    }
}

/// 🥽️ The stored PNG of a depth, confidence or mask file and its extent, unit and whether the unit is a default.
fn raster(kind: CompanionKind, name: &str, bytes: &[u8]) -> Result<(Vec<u8>, u32, u32, f64, bool), DepthError> {
    let lower = name.to_ascii_lowercase();
    Ok(match kind {
        CompanionKind::Depth => {
            let depth = if lower.ends_with(".pfm") {
                remodeling_image::read_depth_pfm(bytes)?
            } else if lower.ends_with(".exr") {
                remodeling_image::read_depth_exr(bytes)?
            } else {
                remodeling_image::read_depth_png(bytes, None)?
            };
            (remodeling_image::encode_depth_png(&depth)?, depth.width, depth.height, depth.metres_per_unit, lower.ends_with(".png"))
        }
        CompanionKind::Confidence => {
            let confidence = remodeling_image::read_confidence_png(bytes)?;
            (remodeling_image::encode_confidence_png(&confidence)?, confidence.width, confidence.height, 0.0, false)
        }
        CompanionKind::Mask => {
            let mask = remodeling_image::read_mask_png(bytes)?;
            (remodeling_image::encode_mask_png(&mask)?, mask.width, mask.height, 0.0, false)
        }
    })
}

/// 📎️ Takes a picked file that is no picture into the import; `None` for a picture or video.
pub fn attach(payload: &ImportFramePayload, doc: &ArtifactView<'_, RemodelingSnapshot>, import: &mut RemodelingImport, view: Option<&semio_plugin::ViewModel>) -> Option<(Vec<RemodelingMutation>, Vec<Effect>)> {
    let (_, bytes) = payload_from_data_url(&payload.payload)?;
    let name = file_name_of(&payload.name);
    if captures::identify_pose_file(name, &bytes[..bytes.len().min(4096)]).is_some() {
        let held: usize = import.sidecars.iter().map(|sidecar| sidecar.data.len()).sum();
        if held + payload.payload.len() > MAXIMUM_SIDECAR_BYTES {
            return Some((Vec::new(), refused(view, name, "too large")));
        }
        import.sidecars.push(ImportSidecar { file_name: name.to_string(), data: payload.payload.clone() });
        return Some((Vec::new(), Vec::new()));
    }
    let companion = classify_companion(&payload.name)?;
    Some(match raster(companion.kind, name, &bytes) {
        Ok((png, width, height, metres_per_unit, default_scale)) => {
            let asset_id = mint_remodeling_id(doc.operation_optional(), "capture");
            let asset = ImageAsset { mime: "image/png".into(), data: base64_codec::base64_standard_encode(&png), width, height };
            import.rasters.push(ImportRaster { file_name: payload.name.clone(), asset_id: asset_id.clone(), width, height, metres_per_unit, default_scale });
            (stored_asset_mutations(doc.snapshot, &asset_id, &asset), Vec::new())
        }
        Err(error) => (Vec::new(), refused(view, name, &detail(error))),
    })
}

/// 🗒️ The poses of the kept files, the depth unit a `transforms.json` states, and the files that could not be read.
fn poses(sidecars: &[ImportSidecar]) -> (Vec<ImportedPose>, Option<f64>, Vec<(String, String)>) {
    let files: Vec<(&str, PoseFileFormat, Vec<u8>)> = sidecars
        .iter()
        .filter_map(|sidecar| {
            let (_, bytes) = payload_from_data_url(&sidecar.data)?;
            let format = captures::identify_pose_file(&sidecar.file_name, &bytes[..bytes.len().min(4096)])?;
            Some((sidecar.file_name.as_str(), format, bytes))
        })
        .collect();
    let of = |wanted: PoseFileFormat| files.iter().find(|(_, format, _)| *format == wanted);
    let (mut poses, mut unit, mut failed) = (Vec::new(), None, Vec::new());
    let mut take = |name: &str, result: Result<Vec<ImportedPose>, captures::PoseFileError>| match result {
        Ok(found) => poses.extend(found),
        Err(error) => failed.push((name.to_string(), format!("{error:?}"))),
    };
    for (name, format, bytes) in &files {
        let text = std::str::from_utf8(bytes).unwrap_or_default();
        match format {
            PoseFileFormat::TransformsJson => {
                unit = text.split_once("\"depth_unit_scale_factor\"").and_then(|(_, rest)| rest.trim_start().strip_prefix(':')?.trim_start().split([',', '}', '\n', ' ']).next()?.parse().ok()).filter(|factor: &f64| factor.is_finite() && *factor > 0.0);
                take(name, captures::transforms_poses(text, &|| false));
            }
            PoseFileFormat::PoseCsv => take(name, captures::csv_poses(text)),
            PoseFileFormat::ColmapImagesText => take(name, of(PoseFileFormat::ColmapCamerasText).map_or(Err(captures::PoseFileError::MissingCameras), |(_, _, cameras)| captures::colmap_poses_text(std::str::from_utf8(cameras).unwrap_or_default(), text))),
            PoseFileFormat::ColmapImagesBinary => take(name, of(PoseFileFormat::ColmapCamerasBinary).map_or(Err(captures::PoseFileError::MissingCameras), |(_, _, cameras)| captures::colmap_poses_binary(cameras, bytes))),
            _ => {}
        }
    }
    (poses, unit, failed)
}

/// 🔭️ The camera a pose file states for a stream, on the stored raster.
fn calibration(id: &str, held: Option<&CameraCalibration>, camera: &ImportedCamera, width: u32, height: u32) -> CameraCalibration {
    let (sx, sy) = (f64::from(width) / f64::from(camera.width.max(1)), f64::from(height) / f64::from(camera.height.max(1)));
    let model = match camera.model {
        CameraModel::Pinhole => "pinhole",
        CameraModel::BrownConrady => "brownConrady",
        CameraModel::Fisheye => "fisheye",
    };
    CameraCalibration { id: id.to_string(), label: held.map_or_else(|| id.to_string(), |held| held.label.clone()), model: model.into(), fx: camera.fx * sx, fy: camera.fy * sy, cx: camera.cx * sx, cy: camera.cy * sy, skew: 0.0, distortion: camera.distortion.map(|value| value as f32), rms_reprojection_px: None, locked: false }
}

/// 🏁️ Matches the rasters and pose files of the whole import to every named frame and reports the result once.
pub fn finish(scene: &RemodelingSnapshot, import: &RemodelingImport, slots: &[FrameSlot], view: Option<&semio_plugin::ViewModel>) -> (Vec<RemodelingMutation>, Vec<Effect>) {
    let geo = slots.iter().filter(|slot| slot.prior.geo.is_some()).count() + scene.frame_priors.iter().filter(|prior| prior.geo.is_some() && import.stream_id.iter().chain(&import.other_streams).any(|stream| prior.asset_id.starts_with(&format!("{stream}-frame-")))).count();
    if import.rasters.is_empty() && import.sidecars.is_empty() && geo == 0 {
        return (Vec::new(), Vec::new());
    }
    let (poses, unit, failed) = poses(&import.sidecars);
    let mut effects: Vec<Effect> = failed.iter().flat_map(|(name, error)| refused(view, name, error)).collect();
    let companions: Vec<StoredCompanion> = import.rasters.iter().map(|raster| StoredCompanion { file_name: raster.file_name.clone(), asset_id: raster.asset_id.clone(), width: raster.width, height: raster.height, metres_per_unit: unit.filter(|_| raster.default_scale).unwrap_or(raster.metres_per_unit) }).collect();
    let mut frames: Vec<FramePrior> = scene.frame_priors.iter().filter(|prior| !slots.iter().any(|slot| slot.prior.asset_id == prior.asset_id)).cloned().collect();
    frames.extend(slots.iter().map(|slot| slot.prior.clone()));
    let plan = plan_captures(&frames, &companions, &poses);
    let mut mutations: Vec<RemodelingMutation> = plan.changed.iter().cloned().map(set_frame_prior).collect();
    let mut calibrated: Vec<String> = Vec::new();
    for (asset_id, index) in &plan.posed {
        let Some(camera) = poses[*index].camera.as_ref() else { continue };
        let stored = scene.streams.iter().find(|stream| stream.frames.iter().any(|frame| frame.asset_id == *asset_id));
        let slot = slots.iter().find(|slot| slot.prior.asset_id == *asset_id);
        let Some(camera_id) = stored.map(|stream| stream_camera_id(stream).to_string()).or_else(|| slot.map(|slot| slot.stream_id.clone())) else { continue };
        let Some((width, height)) = slot.map(|slot| (slot.width, slot.height)).or_else(|| remodeling_asset_dimensions(scene, asset_id)) else { continue };
        if calibrated.contains(&camera_id) {
            continue;
        }
        let held = scene.calibration.cameras.iter().find(|held| held.id == camera_id);
        let next = calibration(&camera_id, held, camera, width, height);
        mutations.push(if held.is_some() { update_camera_calibration(next) } else { create_camera_calibration(next) });
        calibrated.push(camera_id);
    }
    let summary = &plan.summary;
    effects.extend(notify(view, |view| remodeling_labels(view).import_matched.fill(&[("posed", &summary.posed.to_string()), ("depth", &summary.depth.to_string()), ("masks", &summary.masks.to_string()), ("geo", &geo.to_string())]).into_string()));
    if !summary.unmatched.is_empty() {
        let mut names = summary.unmatched.iter().take(LISTED_UNMATCHED).cloned().collect::<Vec<_>>().join(", ");
        if summary.unmatched.len() > LISTED_UNMATCHED {
            names = format!("{names} +{}", summary.unmatched.len() - LISTED_UNMATCHED);
        }
        effects.extend(notify(view, |view| remodeling_labels(view).import_unmatched.fill(&[("names", &names)]).into_string()));
    }
    (mutations, effects)
}
