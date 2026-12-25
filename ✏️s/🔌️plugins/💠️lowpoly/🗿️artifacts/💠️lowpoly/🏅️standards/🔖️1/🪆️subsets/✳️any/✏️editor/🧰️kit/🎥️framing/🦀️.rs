//! 🎥️ Pure viewport camera math: the named standard views and the pose that frames a set of world points. Z is up.

use serde_json::{json, Value};

/// 🔑️ Utility-param key of the active standard view (`""` while the camera is free).
pub const CAMERA_VIEW_PARAM: &str = "cameraView";
/// 🗺️ The utility parameter holding this user's pan and zoom of the UV view as `[x, y, zoom]`.
pub const UV_CAMERA_PARAM: &str = "uvCamera";
/// 🔢️ How often this user asked to fit the UV view; each time is a new framing for the canvas.
pub const UV_FIT_PARAM: &str = "uvFit";
/// 🔑️ Utility-param key of the projection (`"perspective"` or `"orthographic"`).
pub const CAMERA_PROJECTION_PARAM: &str = "cameraProjection";

/// 🧭️ The six standard views.
pub const STANDARD_VIEWS: [&str; 6] = ["front", "back", "left", "right", "top", "bottom"];

/// 🧭️ The unit direction from the target to the camera and the screen-up axis of one standard view.
pub fn view_axes(view: &str) -> Option<([f64; 3], [f64; 3])> {
    const Z: [f64; 3] = [0.0, 0.0, 1.0];
    Some(match view {
        "front" => ([0.0, -1.0, 0.0], Z),
        "back" => ([0.0, 1.0, 0.0], Z),
        "right" => ([1.0, 0.0, 0.0], Z),
        "left" => ([-1.0, 0.0, 0.0], Z),
        "top" => (Z, [0.0, 1.0, 0.0]),
        "bottom" => ([0.0, 0.0, -1.0], [0.0, -1.0, 0.0]),
        _ => return None,
    })
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn unit(v: [f64; 3]) -> Option<[f64; 3]> {
    let length = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    (length > 1e-9).then(|| v.map(|value| value / length))
}

/// 🧭️ The screen's right and up directions of a camera at `position` looking at `target` in the standard view `view`
/// (`""` for a free camera).
pub fn screen_axes(position: [f64; 3], target: [f64; 3], view: &str) -> ([f64; 3], [f64; 3]) {
    let hint = view_axes(view).map_or([0.0, 0.0, 1.0], |(_, up)| up);
    let forward = unit(std::array::from_fn(|axis| target[axis] - position[axis])).unwrap_or([0.0, 1.0, 0.0]);
    let right = unit(cross(forward, hint)).unwrap_or([1.0, 0.0, 0.0]);
    (right, cross(right, forward))
}

fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// 🧭️ The camera position that shows `view` from the current distance to `target`.
pub fn view_position(view: &str, position: [f64; 3], target: [f64; 3]) -> Option<[f64; 3]> {
    let (direction, _) = view_axes(view)?;
    let radius = distance(position, target).max(0.1);
    Some([target[0] + direction[0] * radius, target[1] + direction[1] * radius, target[2] + direction[2] * radius])
}

/// 🖼️ The `(position, target)` that keeps the viewing direction and fits every point inside the vertical field of view
/// with a tenth of margin; `None` without points.
pub fn frame_points(points: &[[f64; 3]], position: [f64; 3], target: [f64; 3], fov_degrees: f64) -> Option<([f64; 3], [f64; 3])> {
    let first = *points.first()?;
    let (mut low, mut high) = (first, first);
    for point in points {
        for axis in 0..3 {
            low[axis] = low[axis].min(point[axis]);
            high[axis] = high[axis].max(point[axis]);
        }
    }
    let center = [(low[0] + high[0]) / 2.0, (low[1] + high[1]) / 2.0, (low[2] + high[2]) / 2.0];
    let radius = (distance(low, high) / 2.0).max(0.25);
    let half_angle = (fov_degrees.clamp(1.0, 170.0) / 2.0).to_radians();
    let reach = radius / half_angle.sin() * 1.1;
    let length = distance(position, target);
    let direction = if length > 1e-9 {
        [(position[0] - target[0]) / length, (position[1] - target[1]) / length, (position[2] - target[2]) / length]
    } else {
        [0.577_350_269_189_625_8, -0.577_350_269_189_625_8, 0.577_350_269_189_625_8]
    };
    Some(([center[0] + direction[0] * reach, center[1] + direction[1] * reach, center[2] + direction[2] * reach], center))
}

/// 📷️ The world camera record both renderers read. Without a chosen view or projection only the pose is stated, so the
/// host keeps its own projection.
pub fn camera_json(position: [f64; 3], target: [f64; 3], fov: f64, view: &str, projection: &str) -> String {
    let standard = view_axes(view);
    let up = standard.map_or([0.0, 0.0, 1.0], |(_, up)| up);
    let mut record = json!({ "position": position, "target": target, "up": up, "fov": fov });
    if standard.is_some() || !projection.is_empty() {
        let orthographic = projection == "orthographic";
        let mode: Value = if orthographic { json!({ "kind": "orthographic" }) } else { json!({ "kind": "threePoint", "fov": fov }) };
        let orientation = if orthographic && standard.is_some() { json!({ "type": "cardinal", "view": view }) } else { json!({ "type": "free" }) };
        record["projection"] = json!({ "mode": mode, "orientation": orientation });
        record["projectionFrame"] = json!(if orthographic && standard.is_some() { "content" } else { "preserveCamera" });
    }
    record.to_string()
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
