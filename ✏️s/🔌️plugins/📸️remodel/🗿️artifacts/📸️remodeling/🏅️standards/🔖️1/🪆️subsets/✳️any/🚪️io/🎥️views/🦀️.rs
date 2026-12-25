//! 🎥️ What both Model windows draw beside the reconstruction: the display modes of the result mesh and the recovered
//! cameras as frustums with their view poses and pictures. Pure functions of the snapshot.
//!
//! Camera convention of a `CameraPosePreview`: `translation` is the camera centre in the world, `rotation_wxyz` turns
//! camera axes into world axes, and the camera looks along its `+z` with `+x` to the right and `+y` down the image
//! (the [OpenCV](https://docs.opencv.org/4.x/d9/d0c/group__calib3d.html) convention the engine projects with).

use super::preview::{downscaled, remodeling_mesh_data_json};
use semio_plugin::MeshData;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{remodeling_asset, CameraPosePreview, Placement, RemodelingSnapshot};
use std::sync::{Arc, Mutex};

/// 📷️ Frustums a receiver with window resources draws; a longer trajectory is shown evenly thinned.
pub const REMODELING_VIEW_CAMERAS_MAX: usize = 128;
/// 📷️ Frustums a receiver without window resources gets inline.
pub const REMODELING_VIEW_INLINE_CAMERAS_MAX: usize = 24;
/// 🔺️ Distinct lens shapes drawn; further lenses reuse the first.
const FRUSTUM_SHAPES_MAX: usize = 8;
/// 📐️ Half tangents of a camera whose lens is unknown.
const UNKNOWN_HALF_TANGENTS: [f64; 2] = [0.6, 0.45];
/// 📏️ Frustum depth as a share of the diagonal of the shown region.
const FRUSTUM_DEPTH_SHARE: f64 = 0.04;
/// 🖼️ Longest edge of the picture standing in the selected frustum.
const PICTURE_EDGE_MAX: u32 = 256;
const PICTURE_MESH_ID: &str = "remodeling-picture";
const PICTURE_SUFFIX: &str = "#picture";

/// 🎨️ How the result mesh is shown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RemodelingDisplay {
    Solid,
    Wireframe,
    #[default]
    Textured,
    Normals,
}

impl RemodelingDisplay {
    /// 📋️ Every mode in the order the chrome offers it.
    pub const ALL: [Self; 4] = [Self::Solid, Self::Wireframe, Self::Textured, Self::Normals];

    /// 📖️ The mode of a stored word; an unknown word is none.
    pub fn from_word(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|display| display.word() == word)
    }

    /// 🔤️ The stored word of the mode.
    pub fn word(self) -> &'static str {
        match self {
            Self::Solid => "solid",
            Self::Wireframe => "wireframe",
            Self::Textured => "textured",
            Self::Normals => "normals",
        }
    }

    /// 🗣️ The English and German name of the mode.
    pub fn names(self) -> (&'static str, &'static str) {
        match self {
            Self::Solid => ("Solid", "Massiv"),
            Self::Wireframe => ("Wireframe", "Drahtgitter"),
            Self::Textured => ("Textured", "Texturiert"),
            Self::Normals => ("Normals", "Normalen"),
        }
    }
}

/// 🖱️ The World3d `selection_json` of a Model window: the pick method and how surfaces are painted.
pub fn remodeling_selection_json(display: RemodelingDisplay) -> String {
    let wireframe = display == RemodelingDisplay::Wireframe;
    format!(r#"{{"method":"rectangle","ids":[],"hoveredId":null,"shading":"{}","showEdges":{wireframe}}}"#, if wireframe { "wireframe" } else { "solid" })
}

/// 🎨️ `mesh` as `display` shows it. Vertex colours leave as the RGBA the World3d host reads; a textured surface is
/// white per vertex, so the host paints the texture untinted by its neutral surface colour.
pub fn remodeling_display_mesh(mesh: &mut MeshData, display: RemodelingDisplay) {
    let vertices = mesh.positions.len() / 3;
    if display != RemodelingDisplay::Textured {
        mesh.colors.clear();
        mesh.uvs.clear();
        mesh.paint_texture_base64 = None;
    }
    if mesh.paint_texture_base64.is_some() && mesh.uvs.len() == vertices * 2 {
        mesh.colors = vec![1.0; vertices * 4];
    } else if display == RemodelingDisplay::Normals {
        if mesh.normals.len() != mesh.positions.len() {
            mesh.compute_normals();
        }
        mesh.colors = mesh.normals.as_chunks::<3>().0.iter().flat_map(|normal| [normal[0] * 0.5 + 0.5, normal[1] * 0.5 + 0.5, normal[2] * 0.5 + 0.5, 1.0]).collect();
    } else if vertices > 0 && mesh.colors.len() == vertices * 3 {
        mesh.colors = mesh.colors.as_chunks::<3>().0.iter().flat_map(|colour| [colour[0], colour[1], colour[2], 1.0]).collect();
    }
}

/// 🔗️ The `wxyz` rotation that applies `first` and then `second`.
pub fn remodeling_compose_wxyz([a, b, c, d]: [f64; 4], [e, f, g, h]: [f64; 4]) -> [f64; 4] {
    [a * e - b * f - c * g - d * h, a * f + b * e + c * h - d * g, a * g - b * h + c * e + d * f, a * h + b * g - c * f + d * e]
}

/// 📍️ A point of the reconstruction as the views show it: where `placement` puts it.
pub(super) fn placed_point(placement: &Placement, point: [f32; 3]) -> [f32; 3] {
    placement.world(point.map(f64::from)).map(|value| value as f32)
}

/// 🌍️ The World3d instance transform of `placement`: position, `xyzw` rotation and scale.
pub fn remodeling_placement_transform(placement: &Placement) -> ([f64; 3], [f64; 4], [f64; 3]) {
    let [w, x, y, z] = placement.rotation_wxyz;
    (placement.translation, [x, y, z, w], [placement.scale; 3])
}

/// 🔢️ Stream ordinal and frame index of a camera named `cam-{(ordinal << 32) | frame}`.
pub fn remodeling_camera_frame(camera_id: &str) -> Option<(usize, u32)> {
    let entity: u64 = camera_id.strip_prefix("cam-")?.parse().ok()?;
    Some(((entity >> 32) as usize, entity as u32))
}

/// 🗂️ The recovered cameras in capture order: by stream, then by frame.
pub fn remodeling_cameras(scene: &RemodelingSnapshot) -> Vec<&CameraPosePreview> {
    let mut poses: Vec<&CameraPosePreview> = scene.results.trajectory.iter().flat_map(|trajectory| &trajectory.poses).collect();
    poses.sort_by_key(|pose| remodeling_camera_frame(&pose.camera_id).unwrap_or((usize::MAX, u32::MAX)));
    poses
}

/// ⏭️ The camera after (`forward`) or before `selected` in capture order, wrapping; the first or last one while none
/// is selected.
pub fn remodeling_step_camera<'a>(scene: &'a RemodelingSnapshot, selected: &str, forward: bool) -> Option<&'a str> {
    let cameras = remodeling_cameras(scene);
    let count = cameras.len();
    let next = match cameras.iter().position(|pose| pose.camera_id == selected) {
        Some(at) if forward => (at + 1) % count,
        Some(at) => (at + count - 1) % count,
        None if forward => 0,
        None => count.checked_sub(1)?,
    };
    cameras.get(next).map(|pose| pose.camera_id.as_str())
}

/// 🕰️ The recovered camera of frame `frame_index` of the stream `stream_id`, `None` while the trajectory holds none.
pub fn remodeling_cursor_camera(scene: &RemodelingSnapshot, stream_id: Option<&str>, frame_index: u32) -> Option<String> {
    let ordinal = scene.streams.iter().position(|stream| Some(stream.id.as_str()) == stream_id)? as u64;
    let camera_id = format!("cam-{}", (ordinal << 32) | u64::from(frame_index));
    scene.results.trajectory.as_ref()?.poses.iter().any(|pose| pose.camera_id == camera_id).then_some(camera_id)
}

/// 🖱️ The camera a picked World3d instance stands for: a frustum or its picture.
pub fn remodeling_picked_camera(instance_id: &str) -> Option<&str> {
    let camera_id = instance_id.strip_suffix(PICTURE_SUFFIX).unwrap_or(instance_id);
    remodeling_camera_frame(camera_id).map(|_| camera_id)
}

/// 📐️ Tangents of the half angles of view of the camera that took stream `ordinal`, read from its calibration whose
/// principal point stands at the image centre.
pub fn remodeling_half_tangents(scene: &RemodelingSnapshot, ordinal: usize) -> [f64; 2] {
    let cameras = &scene.calibration.cameras;
    let named = scene.streams.get(ordinal).and_then(|stream| stream.camera_id.as_deref());
    let calibration = named.and_then(|id| cameras.iter().find(|camera| camera.id == id)).or_else(|| cameras.first().filter(|_| cameras.len() == 1));
    calibration.filter(|camera| camera.fx > 0.0 && camera.fy > 0.0 && camera.cx > 0.0 && camera.cy > 0.0).map_or(UNKNOWN_HALF_TANGENTS, |camera| [camera.cx / camera.fx, camera.cy / camera.fy])
}

/// 🧭️ The world directions right, down and forward of a camera rotated by `rotation_wxyz`.
pub fn remodeling_camera_axes(rotation_wxyz: [f64; 4]) -> [[f64; 3]; 3] {
    let length = rotation_wxyz.iter().map(|value| value * value).sum::<f64>().sqrt();
    let [w, x, y, z] = if length > 0.0 { rotation_wxyz.map(|value| value / length) } else { [1.0, 0.0, 0.0, 0.0] };
    [
        [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y + w * z), 2.0 * (x * z - w * y)],
        [2.0 * (x * y - w * z), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z + w * x)],
        [2.0 * (x * z + w * y), 2.0 * (y * z - w * x), 1.0 - 2.0 * (x * x + y * y)],
    ]
}

/// 👁️ A window camera standing where a recovered camera stood.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RemodelingCameraView {
    pub position: [f64; 3],
    pub target: [f64; 3],
    pub up: [f64; 3],
    pub fov_degrees: f64,
}

/// 👁️ The view of a camera at `center`: it looks along the camera's forward axis to the depth of `focus` (at least
/// `nearest`), keeps the image's up, and opens as wide as the lens does vertically.
pub fn remodeling_camera_view(center: [f64; 3], rotation_wxyz: [f64; 4], half_tangent_y: f64, focus: [f64; 3], nearest: f64) -> RemodelingCameraView {
    let [_, down, forward] = remodeling_camera_axes(rotation_wxyz);
    let depth = (0..3).map(|axis| (focus[axis] - center[axis]) * forward[axis]).sum::<f64>().max(nearest);
    RemodelingCameraView {
        position: center,
        target: std::array::from_fn(|axis| center[axis] + forward[axis] * depth),
        up: down.map(|value| -value),
        fov_degrees: 2.0 * half_tangent_y.atan().to_degrees(),
    }
}

/// 📍️ What the cameras look at: the centre of the sparse points, else of the camera centres.
fn focus(scene: &RemodelingSnapshot) -> [f64; 3] {
    let cloud = scene.results.sparse.as_ref().map(|cloud| cloud.points.to_f32_vec_from(&scene.durable_artifacts)).filter(|points| points.len() >= 3);
    let points = cloud.unwrap_or_else(|| remodeling_cameras(scene).iter().flat_map(|pose| pose.translation).collect());
    let count = (points.len() / 3).max(1) as f64;
    scene.placement.world(std::array::from_fn(|axis| points.iter().skip(axis).step_by(3).map(|value| f64::from(*value)).sum::<f64>() / count))
}

/// 👁️ The view from the recovered camera `camera_id`, `None` for a camera the trajectory does not hold.
pub fn remodeling_view_from(scene: &RemodelingSnapshot, camera_id: &str) -> Option<RemodelingCameraView> {
    let pose = scene.results.trajectory.as_ref()?.poses.iter().find(|pose| pose.camera_id == camera_id)?;
    let ordinal = remodeling_camera_frame(camera_id).map_or(0, |(ordinal, _)| ordinal);
    Some(remodeling_camera_view(scene.placement.world(pose.translation.map(f64::from)), remodeling_compose_wxyz(scene.placement.rotation_wxyz, pose.rotation_wxyz.map(f64::from)), remodeling_half_tangents(scene, ordinal)[1], focus(scene), 1.0e-3))
}

/// 🎥️ `camera_json` with the vertical angle of view of `view`.
pub fn remodeling_camera_json(camera_json: &str, fov_degrees: f64) -> String {
    camera_json.strip_suffix('}').map_or_else(|| camera_json.to_string(), |open| format!(r#"{open},"fov":{}}}"#, fov_degrees as f32))
}

/// 🕸️ The line segments of a frustum of depth one in camera axes: four rays, the image rectangle and a roof over its
/// upper edge.
pub fn remodeling_frustum_edges(half_tangents: [f64; 2]) -> Vec<f32> {
    let [x, y] = half_tangents.map(|value| value as f32);
    let apex = [0.0, 0.0, 0.0];
    let [top_left, top_right, bottom_right, bottom_left] = [[-x, -y, 1.0], [x, -y, 1.0], [x, y, 1.0], [-x, y, 1.0]];
    let roof = [0.0, -y * 1.5, 1.0];
    [(apex, top_left), (apex, top_right), (apex, bottom_right), (apex, bottom_left), (top_left, top_right), (top_right, bottom_right), (bottom_right, bottom_left), (bottom_left, top_left), (top_left, roof), (roof, top_right)]
        .into_iter()
        .flat_map(|(from, to)| from.into_iter().chain(to))
        .collect()
}

/// 📷️ The World3d mesh and instance records of the recovered cameras.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RemodelingFrustums {
    pub meshes: Vec<String>,
    pub instances: Vec<String>,
}

/// 📏️ The depth every frustum is drawn with.
fn frustum_depth(bounds: Option<([f64; 3], [f64; 3])>) -> f32 {
    let diagonal = bounds.map_or(0.0, |(low, high)| (0..3).map(|axis| (high[axis] - low[axis]).powi(2)).sum::<f64>().sqrt());
    if diagonal > 0.0 { (diagonal * FRUSTUM_DEPTH_SHARE) as f32 } else { 0.2 }
}

/// 🪧️ One World3d instance placed at a recovered camera.
fn instance_json(placement: &Placement, id: &str, mesh_id: &str, pose: &CameraPosePreview, depth: f32, selected: bool) -> String {
    let [x, y, z] = placed_point(placement, pose.translation);
    let turn = pose.rotation_wxyz.map(f64::from);
    let turn = if turn == [0.0; 4] { [1.0, 0.0, 0.0, 0.0] } else { turn };
    let [w, i, j, k] = remodeling_compose_wxyz(placement.rotation_wxyz, turn).map(|value| value as f32);
    let id = serde_json::Value::from(id);
    format!(r#"{{"id":{id},"meshId":"{mesh_id}","position":[{x},{y},{z}],"rotation":[{i},{j},{k},{w}],"scale":[{depth},{depth},{depth}],"selected":{selected},"hovered":false}}"#)
}

/// 🖼️ The photo the selected camera took, standing in the image plane of its frustum: a mesh readable from both
/// sides.
pub struct RemodelingCameraPicture {
    pub mesh_id: &'static str,
    /// 🧊️ The `data` object of the picture mesh.
    pub mesh_json: Arc<str>,
    pub instance_json: String,
}

/// 🖼️ The picture of the camera `camera_id`; `None` without a pose or a readable frame.
pub fn remodeling_camera_picture(scene: &RemodelingSnapshot, bounds: Option<([f64; 3], [f64; 3])>, camera_id: &str) -> Option<RemodelingCameraPicture> {
    static LATEST: Mutex<Option<(String, Arc<str>)>> = Mutex::new(None);
    let pose = scene.results.trajectory.as_ref()?.poses.iter().find(|pose| pose.camera_id == camera_id)?;
    let (ordinal, frame_index) = remodeling_camera_frame(camera_id)?;
    let asset_id = &scene.streams.get(ordinal)?.frames.iter().find(|frame| frame.index == frame_index)?.asset_id;
    let [x, y] = remodeling_half_tangents(scene, ordinal).map(|value| value as f32);
    let key = format!("{}|{x}|{y}", scene.assets.get(asset_id)?.child_id);
    let mut latest = LATEST.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let mesh_json = match latest.as_ref().filter(|(cached, _)| *cached == key) {
        Some((_, json)) => json.clone(),
        None => {
            let texture = downscaled(&remodeling_asset(scene, asset_id)?.data, PICTURE_EDGE_MAX)?;
            let corners = [-x, -y, 1.0, x, -y, 1.0, x, y, 1.0, -x, y, 1.0];
            let uvs = [0.0, 1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0];
            let mesh = MeshData {
                positions: corners.into_iter().chain(corners).collect(),
                normals: [-1.0, 1.0].into_iter().flat_map(|side| [0.0, 0.0, side].repeat(4)).collect(),
                uvs: uvs.into_iter().chain(uvs).collect(),
                indices: vec![0, 1, 2, 0, 2, 3, 4, 6, 5, 4, 7, 6],
                paint_texture_base64: Some(texture),
                ..Default::default()
            };
            let json: Arc<str> = remodeling_mesh_data_json(&mesh).into();
            *latest = Some((key, json.clone()));
            json
        }
    };
    Some(RemodelingCameraPicture { mesh_id: PICTURE_MESH_ID, mesh_json, instance_json: instance_json(&scene.placement, &format!("{camera_id}{PICTURE_SUFFIX}"), PICTURE_MESH_ID, pose, frustum_depth(bounds), false) })
}

/// 📷️ At most `maximum` cameras as pickable wireframe frustums sized from `bounds`; the `selected` one is always
/// among them and marked.
pub fn remodeling_frustums(scene: &RemodelingSnapshot, bounds: Option<([f64; 3], [f64; 3])>, selected: &str, maximum: usize) -> RemodelingFrustums {
    let cameras = remodeling_cameras(scene);
    let stride = cameras.len().div_ceil(maximum.max(1)).max(1);
    let picked = cameras.iter().position(|pose| pose.camera_id == selected);
    let depth = frustum_depth(bounds);
    let mut shapes: Vec<[f64; 2]> = Vec::new();
    let mut frustums = RemodelingFrustums::default();
    let shown = cameras.iter().enumerate().filter(|(at, _)| picked == Some(*at) || (at % stride == 0 && at / stride < maximum.saturating_sub(usize::from(picked.is_some_and(|picked| picked % stride != 0)))));
    for (_, pose) in shown {
        let lens = remodeling_half_tangents(scene, remodeling_camera_frame(&pose.camera_id).map_or(0, |(ordinal, _)| ordinal));
        let shape = shapes.iter().position(|known| (known[0] - lens[0]).abs() < 1.0e-3 && (known[1] - lens[1]).abs() < 1.0e-3).unwrap_or_else(|| {
            if shapes.len() == FRUSTUM_SHAPES_MAX {
                return 0;
            }
            shapes.push(lens);
            shapes.len() - 1
        });
        frustums.instances.push(instance_json(&scene.placement, &pose.camera_id, &format!("remodeling-frustum-{shape}"), pose, depth, pose.camera_id == selected));
    }
    frustums.meshes = shapes
        .iter()
        .enumerate()
        .map(|(shape, lens)| {
            let edges = serde_json::to_string(&remodeling_frustum_edges(*lens)).unwrap_or_else(|_| "[]".into());
            format!(r#"{{"id":"remodeling-frustum-{shape}","data":{{"positions":[],"normals":[],"indices":[],"edgePositions":{edges}}}}}"#)
        })
        .collect();
    frustums
}

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
