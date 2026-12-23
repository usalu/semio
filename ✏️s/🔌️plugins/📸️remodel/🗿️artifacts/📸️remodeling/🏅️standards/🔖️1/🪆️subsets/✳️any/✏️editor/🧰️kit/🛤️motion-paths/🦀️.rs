//! 🛤️ What a moving-camera reconstruction says about time: the paths of the moving tracks (the `motion-paths`
//! asset, schema beside this file), the camera of a frame, the length unit and the playback step.

use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{remodeling_asset, CameraPosePreview, FrameRef, RemodelingSnapshot, TrackClass};

pub const MOTION_PATHS_ASSET_ID: &str = "motion-paths";
pub const MOTION_PATHS_MIME: &str = "application/json";

/// ⏱️ Shortest and longest wait of one playback step, in milliseconds.
const PLAYBACK_DELAY_MS: (f64, f64) = (33.0, 1_000.0);

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct MotionPaths {
    pub tracks: Vec<MotionPath>,
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct MotionPath {
    pub id: String,
    pub stream_id: String,
    pub extent: [u32; 2],
    pub samples: Vec<MotionPathSample>,
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct MotionPathSample {
    pub frame_index: u32,
    pub pixel: [f32; 2],
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub position: Option<[f32; 3]>,
}

impl MotionPath {
    /// 📍️ The sample of one frame.
    pub fn sample(&self, frame_index: u32) -> Option<&MotionPathSample> {
        self.samples.iter().find(|sample| sample.frame_index == frame_index)
    }

    /// 🧵️ The path up to `frame_index` as segment end-point pairs in an image of `width` by `height`.
    pub fn trail(&self, frame_index: u32, width: u32, height: u32) -> Vec<[f64; 2]> {
        let seen: Vec<[f64; 2]> = self.samples.iter().filter(|sample| sample.frame_index <= frame_index).map(|sample| self.scaled(sample, width, height)).collect();
        seen.windows(2).flat_map(|segment| [segment[0], segment[1]]).collect()
    }

    /// 📐️ A sample's pixel in an image of `width` by `height`.
    pub fn scaled(&self, sample: &MotionPathSample, width: u32, height: u32) -> [f64; 2] {
        let scale = |value: f32, to: u32, from: u32| f64::from(value) * f64::from(to) / f64::from(from.max(1));
        [scale(sample.pixel[0], width, self.extent[0]), scale(sample.pixel[1], height, self.extent[1])]
    }
}

/// 🏃️ The paths of the tracks the document lists as moving; a stored path whose track is gone is ignored.
pub fn motion_paths(scene: &RemodelingSnapshot) -> Vec<MotionPath> {
    let decoded = remodeling_asset(scene, MOTION_PATHS_ASSET_ID)
        .and_then(|asset| base64_codec::base64_standard_decode(asset.data.as_bytes()).ok())
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .and_then(|text| semio_framework_pack_json::from_json_str::<MotionPaths>(&text, semio_framework_pack_json::JsonMemberPolicy::Reject).ok())
        .unwrap_or_default();
    decoded.tracks.into_iter().filter(|path| scene.results.tracks.iter().any(|track| track.id == path.id && track.class == TrackClass::Moving)).collect()
}

/// 📏️ Whether lengths are metres: only a run that checked itself against ground control points is.
pub fn is_metric(scene: &RemodelingSnapshot) -> bool {
    scene.results.qc.as_ref().is_some_and(|qc| qc.gcp_checkpoint_rmse.is_some())
}

/// 🎥️ The registered camera of one frame, `None` where the frame was not registered.
pub fn frame_camera<'a>(scene: &'a RemodelingSnapshot, stream_id: &str, frame_index: u32) -> Option<&'a CameraPosePreview> {
    let ordinal = scene.streams.iter().position(|stream| stream.id == stream_id)? as u64;
    let id = format!("cam-{}", (ordinal << 32) | u64::from(frame_index));
    scene.results.trajectory.as_ref()?.poses.iter().find(|pose| pose.camera_id == id)
}

/// ⏭️ The frame after `current` and how long to show `current`; `None` at the end of the stream.
pub fn playback_step(frames: &[FrameRef], current: u32) -> Option<(u32, u64)> {
    let next = frames.iter().filter(|frame| frame.index > current).min_by_key(|frame| frame.index)?;
    let shown = frames.iter().find(|frame| frame.index == current).map_or(next.timestamp_ms, |frame| frame.timestamp_ms);
    Some((next.index, (next.timestamp_ms - shown).clamp(PLAYBACK_DELAY_MS.0, PLAYBACK_DELAY_MS.1).round() as u64))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
