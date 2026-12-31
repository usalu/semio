//! 🛤️ What moves in the Model window: every moving track's path up to the time cursor, drawn as a dotted line with
//! the current position enlarged, and the camera that took the current frame. World3d has no line primitive.

use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::motion_paths::{frame_camera, motion_paths, MotionPath};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;

/// 🟠️ Colour of the paths and the current positions.
const TRACK_RGB: [u8; 3] = [255, 140, 0];
/// 🔵️ Colour of the camera of the current frame.
const CAMERA_RGB: [u8; 3] = [0, 150, 255];
/// ⚬️ Dots along one path segment and over all paths of one view.
const DOTS_PER_SEGMENT: usize = 8;
const DOTS_MAX: usize = 4_000;

/// ⚬️ The dots of one path up to `frame_index`, and its position there; samples without a position break the line.
pub fn path_points(path: &MotionPath, frame_index: u32) -> (Vec<[f32; 3]>, Option<[f32; 3]>) {
    let seen: Vec<_> = path.samples.iter().filter(|sample| sample.frame_index <= frame_index).collect();
    let mut dots = Vec::new();
    for pair in seen.windows(2) {
        let (Some(from), Some(to)) = (pair[0].position, pair[1].position) else { continue };
        dots.extend((0..DOTS_PER_SEGMENT).map(|step| std::array::from_fn(|axis| from[axis] + (to[axis] - from[axis]) * step as f32 / DOTS_PER_SEGMENT as f32)));
    }
    (dots, path.sample(frame_index).and_then(|sample| sample.position))
}

fn layer(id: &str, points: &[[f32; 3]], rgb: [u8; 3], size: f64) -> Option<String> {
    let positions: Vec<u8> = points.iter().flatten().flat_map(|value| value.to_le_bytes()).collect();
    let colors: Vec<u8> = points.iter().flat_map(|_| rgb).collect();
    (!points.is_empty()).then(|| serde_json::json!({ "id": id, "positionsB64": base64_codec::base64_standard_encode(positions), "colorsB64": base64_codec::base64_standard_encode(colors), "size": size, "sizeAttenuation": false }).to_string())
}

/// 🎞️ The point layers of the time cursor: `stream_id` defaults to the first stream; the camera of the current frame
/// appears with the other cameras only.
pub fn point_layers(scene: &RemodelingSnapshot, stream_id: Option<&str>, frame_index: u32, cameras: bool) -> Vec<String> {
    let Some(stream_id) = stream_id.or_else(|| scene.streams.first().map(|stream| stream.id.as_str())) else { return Vec::new() };
    let (mut trails, mut current) = (Vec::new(), Vec::new());
    for path in motion_paths(scene).iter().filter(|path| path.stream_id == stream_id) {
        let (dots, position) = path_points(path, frame_index);
        trails.extend(dots);
        current.extend(position);
    }
    let stride = trails.len().div_ceil(DOTS_MAX).max(1);
    let trails: Vec<[f32; 3]> = trails.into_iter().step_by(stride).collect();
    let camera: Vec<[f32; 3]> = frame_camera(scene, stream_id, frame_index).filter(|_| cameras).map(|pose| pose.translation).into_iter().collect();
    let [trails, current, camera] = [trails, current, camera].map(|points| points.into_iter().map(|point| scene.placement.world(point.map(f64::from)).map(|value| value as f32)).collect::<Vec<[f32; 3]>>());
    [layer("remodeling-motion-paths", &trails, TRACK_RGB, 3.0), layer("remodeling-motion-positions", &current, TRACK_RGB, 9.0), layer("remodeling-current-camera", &camera, CAMERA_RGB, 14.0)].into_iter().flatten().collect()
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
