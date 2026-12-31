//! 🗂️ The recovered cameras of a document as the cameras and images of a
//! [COLMAP](https://colmap.github.io/format.html) text model. See [`super`].

use semio_s_artifact_remodel_remodeling_camera::editor::remodeling::engine::camera::captures::{write_colmap_text, CameraModel, ImportedCamera, ImportedPose, PoseFileError};
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::lens_estimates::{lens_estimates, stream_camera_id, StreamLensEstimate};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{remodeling_asset_dimensions, CameraPosePreview, MediaStream, RemodelingSnapshot};
use std::collections::BTreeSet;

/// 🚫️ Why a document has no COLMAP model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColmapViewsError {
    NoCameras,
    Unwritable(PoseFileError),
}

impl std::fmt::Display for ColmapViewsError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoCameras => write!(formatter, "there are no recovered cameras"),
            Self::Unwritable(error) => write!(formatter, "{error}"),
        }
    }
}

/// 📸️ The lens of one frame, pixel-corner convention: the one the reconstruction refined, else the document's
/// calibration, else what the engine assumes for an unknown lens.
fn frame_camera(scene: &RemodelingSnapshot, lenses: &[StreamLensEstimate], stream: &MediaStream, width: u32, height: u32) -> ImportedCamera {
    let id = stream_camera_id(stream);
    let held = scene.calibration.cameras.iter().find(|camera| camera.id == id);
    let refined = lenses.iter().find(|lens| lens.stream_id == stream.id).map(|lens| {
        let mut camera = lens.on_raster(width, height).calibration(id, held);
        camera.cx += 0.5;
        camera.cy += 0.5;
        camera
    });
    let Some(camera) = refined.or_else(|| held.filter(|camera| camera.fx > 0.0 && camera.fy > 0.0).cloned()) else {
        let focal = f64::from(width.max(height));
        return ImportedCamera { width, height, fx: focal, fy: focal, cx: f64::from(width) / 2.0, cy: f64::from(height) / 2.0, model: CameraModel::Pinhole, distortion: [0.0; 5] };
    };
    let model = match camera.model.as_str() {
        "brownConrady" => CameraModel::BrownConrady,
        "fisheye" => CameraModel::Fisheye,
        _ => CameraModel::Pinhole,
    };
    let distortion = if model == CameraModel::Pinhole { [0.0; 5] } else { camera.distortion.map(f64::from) };
    ImportedCamera { width, height, fx: camera.fx, fy: camera.fy, cx: camera.cx, cy: camera.cy, model, distortion }
}

/// 🏷️ The name a picture goes by: its imported file's, else the file or video it came from with its number, else
/// its asset's; blanks and separators become `_`.
pub fn picture_name(file_name: Option<&str>, source: &str, index: u32, asset_id: &str, png: bool) -> String {
    let plain = |name: &str| name.chars().map(|c| if c.is_whitespace() || c.is_control() || c == '/' || c == '\\' { '_' } else { c }).collect::<String>();
    if let Some(name) = file_name.filter(|name| !name.is_empty()) {
        return plain(name);
    }
    let extension = if png { "png" } else { "jpg" };
    match source.rsplit_once('.').map_or(source, |(stem, _)| stem) {
        "" => format!("{}.{extension}", plain(asset_id)),
        stem => format!("{}-{:04}.{extension}", plain(stem), u64::from(index) + 1),
    }
}

/// 📇️ The picture's name in the model, never twice.
fn image_name(scene: &RemodelingSnapshot, stream: &MediaStream, index: u32, asset_id: &str, taken: &mut BTreeSet<String>) -> String {
    let file_name = scene.frame_priors.iter().find(|prior| prior.asset_id == asset_id).map(|prior| prior.file_name.as_str());
    let png = scene.assets.get(asset_id).and_then(|handle| scene.durable_artifacts.get(&handle.child_id)).and_then(|artifact| artifact.mime.as_deref()) == Some("image/png");
    let mut name = picture_name(file_name, &stream.name, index, asset_id, png);
    if taken.contains(&name) {
        name = picture_name(None, "", index, asset_id, png);
    }
    taken.insert(name.clone());
    name
}

/// 🖨️ `cameras.txt` and `images.txt` of the recovered cameras in capture order; `place` turns each camera-to-world pose
/// (position, `wxyz`) into the coordinates of the file.
pub fn colmap_views(scene: &RemodelingSnapshot, place: impl Fn([f64; 3], [f64; 4]) -> ([f64; 3], [f64; 4])) -> Result<(String, String), ColmapViewsError> {
    let lenses = lens_estimates(scene);
    let mut cameras: Vec<(&MediaStream, &semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::FrameRef, &CameraPosePreview)> = scene.results.trajectory.iter().flat_map(|trajectory| &trajectory.poses).filter_map(|pose| scene.reconstructed_capture(pose).map(|(stream, frame)| (stream, frame, pose))).collect();
    cameras.sort_unstable_by(|(left_stream, left_frame, left_pose), (right_stream, right_frame, right_pose)| (&left_stream.id, left_frame.index, &left_pose.camera_id).cmp(&(&right_stream.id, right_frame.index, &right_pose.camera_id)));
    let mut names = BTreeSet::new();
    let mut poses = Vec::with_capacity(cameras.len());
    for (stream, frame, pose) in cameras {
        let Some((width, height)) = remodeling_asset_dimensions(scene, &frame.asset_id).filter(|(width, height)| *width > 0 && *height > 0) else { continue };
        let (position, rotation_wxyz) = place(pose.translation.map(f64::from), pose.rotation_wxyz.map(f64::from));
        let camera = Some(frame_camera(scene, &lenses, stream, width, height));
        poses.push(ImportedPose { name: image_name(scene, stream, frame.index, &frame.asset_id, &mut names), position, rotation_wxyz, camera, position_sigma_m: None, rotation_sigma_deg: None, depth_path: None, mask_path: None });
    }
    if poses.is_empty() {
        return Err(ColmapViewsError::NoCameras);
    }
    let text = write_colmap_text(&poses, &[]).map_err(ColmapViewsError::Unwritable)?;
    Ok((text.cameras, text.images))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
