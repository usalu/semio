//! 🎥️ What both Model windows draw beside the reconstruction: the display modes of the result mesh and the recovered
//! cameras as frustums with their view poses and pictures. Pure functions of the snapshot.
//!
//! Camera convention of a `CameraPosePreview`: `translation` is the camera centre in the world, `rotation_wxyz` turns
//! camera axes into world axes, and the camera looks along its `+z` with `+x` to the right and `+y` down the image
//! (the [OpenCV](https://docs.opencv.org/4.x/d9/d0c/group__calib3d.html) convention the engine projects with).

use super::preview::{downscaled_bytes, remodeling_mesh_data_json};
use super::thumbnails::{png_size, verify_thumbnail_image};
#[path = "🖼️gallery-previews/🦀️.rs"]
mod gallery_previews;
pub use gallery_previews::remodeling_gallery_picture;
use semio_plugin::{MeshData, SceneContent, UiAssemblyResult};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{find_asset_thumbnail_binding, read_thumbnail_blob, remodeling_asset_chunk_source, remodeling_durable_chunk, CameraPosePreview, Placement, RemodelingSnapshot, ThumbnailBlob, THUMBNAIL_BYTES_MAX, THUMBNAIL_EDGE_MAX, THUMBNAIL_LEAVES_MAX, THUMBNAIL_RECIPE};
#[path = "🧩️assembly/🦀️.rs"]
mod assembly;
pub use assembly::{remodeling_assembly_scene, RemodelingAssemblyProjection};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

/// 📷️ Frustums a receiver with window resources draws; a longer trajectory is shown evenly thinned.
pub const REMODELING_VIEW_CAMERAS_MAX: usize = 128;
/// 📷️ Frustums a receiver without window resources gets inline.
pub const REMODELING_VIEW_INLINE_CAMERAS_MAX: usize = 24;
/// 📐️ Half tangents of a camera whose lens is unknown.
const UNKNOWN_HALF_TANGENTS: [f64; 2] = [0.6, 0.45];
/// 📏️ Frustum depth as a share of the diagonal of the shown region.
const FRUSTUM_DEPTH_SHARE: f64 = 0.04;
/// 🖼️ Longest edge of the picture standing in the selected frustum.
const PICTURE_EDGE_MAX: u32 = 256;
const PICTURE_MESH_ID: &str = "remodeling-picture";
const PICTURE_SUFFIX: &str = "#picture";
/// 🧮️ The most recovered photos prepared and drawn for one Model window.
pub const REMODELING_VIEW_PHOTO_PLANES_MAX: usize = 8;
const PHOTO_MESH_BYTES_MAX: usize = 96 * 1024;
const CACHED_PHOTO_MESHES_MAX: usize = 128;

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

/// 🔗️ The live capture of an opaque recovered camera, if the source frame still matches.
pub fn remodeling_camera_frame<'a>(scene: &'a RemodelingSnapshot, camera_id: &str) -> Option<(&'a semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::MediaStream, &'a semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::FrameRef)> {
    let pose = scene.results.trajectory.as_ref()?.poses.iter().find(|pose| pose.camera_id == camera_id)?;
    scene.reconstructed_capture(pose)
}

fn capture_order(pose: &CameraPosePreview) -> (bool, &str, u32, &str) {
    (pose.capture.is_none(), pose.capture.as_ref().map_or("", |capture| capture.stream_id.as_str()), pose.capture.as_ref().map_or(0, |capture| capture.frame_index), &pose.camera_id)
}

/// 🗂️ The recovered cameras in capture order: by stream, then by frame.
pub fn remodeling_cameras(scene: &RemodelingSnapshot) -> Vec<&CameraPosePreview> {
    let mut poses: Vec<&CameraPosePreview> = scene.results.trajectory.iter().flat_map(|trajectory| &trajectory.poses).collect();
    poses.sort_by(|left, right| capture_order(left).cmp(&capture_order(right)));
    poses
}

/// 📷️ An evenly spaced set of recovered cameras, keeping the selection and omitting the camera looked through.
fn photo_camera_poses<'a>(scene: &'a RemodelingSnapshot, selected: &str, through: bool, maximum: usize) -> impl Iterator<Item = &'a CameraPosePreview> {
    let poses = scene.results.trajectory.as_ref().map_or(&[][..], |trajectory| trajectory.poses.as_slice());
    let count = poses.len(); let slots = count.min(maximum);
    let sorted = slots == 0 || poses.is_sorted_by(|left, right| capture_order(left) <= capture_order(right));
    let compare = |left: usize, right: usize| capture_order(&poses[left]).cmp(&capture_order(&poses[right])).then_with(|| left.cmp(&right));
    let selected_index = if selected.is_empty() || slots == 0 { None } else if sorted { poses.iter().position(|pose| pose.camera_id == selected) } else { poses.iter().enumerate().filter(|(_, pose)| pose.camera_id == selected).map(|(index, _)| index).min_by(|left, right| compare(*left, *right)) };
    let selected_rank = selected_index.map(|selected| if sorted { selected } else { (0..count).filter(|index| compare(*index, selected).is_lt()).count() });
    let mut ranks: Vec<_> = (0..slots).map(|slot| (slot as u128 * count as u128 / slots as u128) as usize).collect();
    if let Some(selected) = selected_rank.filter(|selected| ranks.binary_search(selected).is_err()) { ranks.pop(); let at = ranks.partition_point(|index| *index < selected); ranks.insert(at, selected); }
    if through { ranks.retain(|rank| Some(*rank) != selected_rank); }
    let order = if sorted || ranks.is_empty() { None } else {
        let mut order: Vec<_> = (0..count).collect(); let mut start = 0;
        for &rank in &ranks { order[start..].select_nth_unstable_by(rank - start, |left, right| compare(*left, *right)); start = rank + 1; } Some(order)
    };
    ranks.into_iter().map(move |rank| &poses[order.as_ref().map_or(rank, |order| order[rank])])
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
    Some(scene.reconstructed_camera_for(stream_id?, frame_index)?.camera_id.clone())
}

/// 🖱️ The exact recovered camera named by a frustum or its picture.
pub fn remodeling_picked_camera<'a>(scene: &RemodelingSnapshot, instance_id: &'a str) -> Option<&'a str> {
    let poses = &scene.results.trajectory.as_ref()?.poses;
    if poses.iter().any(|pose| pose.camera_id == instance_id) { return Some(instance_id); }
    let camera_id = instance_id.strip_suffix(PICTURE_SUFFIX)?;
    poses.iter().any(|pose| pose.camera_id == camera_id).then_some(camera_id)
}

/// 📐️ Tangents of the half angles of view of the camera that took stream `ordinal`, read from its calibration whose
/// principal point stands at the image centre.
pub fn remodeling_half_tangents(scene: &RemodelingSnapshot, ordinal: usize) -> [f64; 2] {
    let cameras = &scene.calibration.cameras;
    let named = scene.streams.get(ordinal).and_then(|stream| stream.camera_id.as_deref());
    let calibration = named.and_then(|id| cameras.iter().find(|camera| camera.id == id)).or_else(|| cameras.first().filter(|_| cameras.len() == 1));
    calibration.filter(|camera| [camera.fx, camera.fy, camera.cx, camera.cy].iter().all(|value| value.is_finite() && *value > 0.0)).map_or(UNKNOWN_HALF_TANGENTS, |camera| [camera.cx / camera.fx, camera.cy / camera.fy])
}

type CameraPlane = [[f32; 3]; 4];

fn symmetric_plane([x, y]: [f64; 2]) -> CameraPlane {
    let [x, y] = [x as f32, y as f32];
    [[-x, -y, 1.0], [x, -y, 1.0], [x, y, 1.0], [-x, y, 1.0]]
}

fn camera_plane(scene: &RemodelingSnapshot, ordinal: usize, asset_id: &str) -> CameraPlane {
    let fallback = || symmetric_plane(remodeling_half_tangents(scene, ordinal));
    let Some(stream) = scene.streams.get(ordinal) else { return fallback(); };
    let cameras = &scene.calibration.cameras;
    let calibration = stream.camera_id.as_deref().and_then(|id| cameras.iter().find(|camera| camera.id == id)).or_else(|| cameras.first().filter(|_| cameras.len() == 1));
    let Some(camera) = calibration.filter(|camera| [camera.fx, camera.fy, camera.cx, camera.cy, camera.skew].iter().all(|value| value.is_finite()) && camera.fx > 0.0 && camera.fy > 0.0) else { return fallback(); };
    let size = scene.assets.get(asset_id).and_then(|asset| scene.durable_artifacts.get(&asset.child_id)).map(|asset| (asset.width, asset.height)).filter(|(width, height)| *width > 0 && *height > 0)
        .or_else(|| stream.source.as_ref().map(|source| (source.width, source.height)).filter(|(width, height)| *width > 0 && *height > 0));
    let Some((width, height)) = size else { return fallback(); };
    let plane = [(0.0, 0.0), (f64::from(width), 0.0), (f64::from(width), f64::from(height)), (0.0, f64::from(height))].map(|(u, v)| {
        let y = (v - camera.cy) / camera.fy;
        [((u - camera.cx - camera.skew * y) / camera.fx) as f32, y as f32, 1.0]
    });
    if plane.iter().flatten().all(|value| value.is_finite()) { plane } else { fallback() }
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
    let lens = scene.reconstructed_capture(pose).and_then(|(stream, _)| scene.streams.iter().position(|candidate| candidate.id == stream.id)).map_or(UNKNOWN_HALF_TANGENTS, |ordinal| remodeling_half_tangents(scene, ordinal));
    Some(remodeling_camera_view(scene.placement.world(pose.translation.map(f64::from)), remodeling_compose_wxyz(scene.placement.rotation_wxyz, pose.rotation_wxyz.map(f64::from)), lens[1], focus(scene), 1.0e-3))
}

/// 🎥️ `camera_json` with the vertical angle of view of `view`.
pub fn remodeling_camera_json(camera_json: &str, fov_degrees: f64) -> String {
    camera_json.strip_suffix('}').map_or_else(|| camera_json.to_string(), |open| format!(r#"{open},"fov":{}}}"#, fov_degrees as f32))
}

/// 🕸️ The line segments of a frustum of depth one in camera axes: four rays, the image rectangle and a roof over its
/// upper edge.
pub fn remodeling_frustum_edges(half_tangents: [f64; 2]) -> Vec<f32> {
    frustum_edges(symmetric_plane(half_tangents))
}

fn frustum_edges([top_left, top_right, bottom_right, bottom_left]: CameraPlane) -> Vec<f32> {
    let apex = [0.0, 0.0, 0.0];
    let roof = std::array::from_fn(|axis| (top_left[axis] + top_right[axis]) * 0.75 - (bottom_left[axis] + bottom_right[axis]) * 0.25);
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
    let turn = remodeling_compose_wxyz(placement.rotation_wxyz, turn);
    let length = turn.iter().map(|value| value * value).sum::<f64>().sqrt();
    let [w, i, j, k] = if length.is_finite() && length > 0.0 { turn.map(|value| (value / length) as f32) } else { [1.0, 0.0, 0.0, 0.0] };
    let id = serde_json::Value::from(id);
    let mesh_id = serde_json::Value::from(mesh_id);
    format!(r#"{{"id":{id},"meshId":{mesh_id},"position":[{x},{y},{z}],"rotation":[{i},{j},{k},{w}],"scale":[{depth},{depth},{depth}],"selected":{selected},"hovered":false}}"#)
}

/// 🖼️ The photo the selected camera took, standing in the image plane of its frustum: a mesh readable from both
/// sides.
pub struct RemodelingCameraPicture {
    pub mesh_id: &'static str,
    /// 🧊️ The `data` object of the picture mesh.
    pub mesh_json: Arc<str>,
    pub instance_json: String,
}

fn camera_picture_mesh(plane: CameraPlane, texture: String) -> Arc<str> {
    let corners = plane.into_iter().flatten();
    let uvs = [0.0, 1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0];
    let mesh = MeshData {
        positions: corners.clone().chain(corners).collect(),
        normals: [1.0, -1.0].into_iter().flat_map(|side| [0.0, 0.0, side].repeat(4)).collect(),
        uvs: uvs.into_iter().chain(uvs).collect(),
        indices: vec![0, 1, 2, 0, 2, 3, 4, 6, 5, 4, 7, 6],
        colors: vec![1.0; 32],
        paint_texture_base64: Some(texture),
        ..Default::default()
    };
    remodeling_mesh_data_json(&mesh).into()
}

#[derive(Clone)]
struct PhotoMesh {
    blob: ThumbnailBlob,
    lens: [[u32; 3]; 4],
    rendered: Option<(String, Arc<str>)>,
}

fn register_photo_mesh(scene: &RemodelingSnapshot, blob: &ThumbnailBlob, lens: CameraPlane, content: &mut SceneContent) -> UiAssemblyResult<Option<String>> {
    let matches = scene.durable_artifacts.get(&blob.content_id).is_some_and(|artifact| {
        artifact.kind == "image" && artifact.mime.as_deref() == Some(blob.mime.as_str())
            && artifact.width == blob.width && artifact.height == blob.height
            && artifact.chunks.len() == blob.leaf_count as usize
    });
    if !matches || !lens.iter().flatten().all(|value| value.is_finite()) { return Ok(None); }
    static MESHES: Mutex<VecDeque<PhotoMesh>> = Mutex::new(VecDeque::new());
    let lens_bits = lens.map(|point| point.map(f32::to_bits));
    let cached = {
        let mut meshes = MESHES.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let index = meshes.iter().position(|mesh| mesh.blob == *blob && mesh.lens == lens_bits);
        index.and_then(|index| meshes.remove(index)).inspect(|mesh| meshes.push_front(mesh.clone()))
    };
    if let Some(mesh) = cached {
        if let Some((key, json)) = mesh.rendered {
            content.insert_keyed(key.clone(), json)?;
            return Ok(Some(key));
        }
        return Ok(None);
    }
    let Some(bytes) = read_thumbnail_blob(&scene.durable_artifacts, blob) else { return Ok(None); };
    let rendered = if verify_thumbnail_image(blob, &bytes) {
        let json = camera_picture_mesh(lens, base64_codec::base64_standard_encode(bytes));
        if json.len() > PHOTO_MESH_BYTES_MAX { return Ok(None); }
        Some((content.insert(json.clone())?, json))
    } else {
        None
    };
    let key = rendered.as_ref().map(|(key, _)| key.clone());
    let mut meshes = MESHES.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    meshes.retain(|mesh| mesh.blob != *blob || mesh.lens != lens_bits);
    meshes.push_front(PhotoMesh { blob: blob.clone(), lens: lens_bits, rendered });
    meshes.truncate(CACHED_PHOTO_MESHES_MAX);
    Ok(key)
}

/// 📏️ Uses an original picture directly when it already fits the same thumbnail envelope.
fn source_photo_blob(scene: &RemodelingSnapshot, asset_id: &str) -> Option<ThumbnailBlob> {
    let source = &scene.assets.get(asset_id)?.child_id;
    let artifact = scene.durable_artifacts.get(source)?;
    if artifact.kind != "image" || !(1..=THUMBNAIL_EDGE_MAX).contains(&artifact.width)
        || !(1..=THUMBNAIL_EDGE_MAX).contains(&artifact.height)
        || !(1..=THUMBNAIL_LEAVES_MAX).contains(&artifact.chunks.len()) { return None; }
    let mime = artifact.mime.as_deref().filter(|mime| matches!(*mime, "image/png" | "image/jpeg"))?;
    let byte_length = artifact.chunks.iter().try_fold(0u32, |total, chunk| {
        total.checked_add(remodeling_durable_chunk(chunk)?.len() as u32)
    })?;
    let blob = ThumbnailBlob {
        content_id: source.clone(), mime: mime.into(), width: artifact.width, height: artifact.height,
        byte_length, leaf_count: artifact.chunks.len() as u32,
    };
    blob.within_limits().then_some(blob)
}

/// 🔗️ The original asset and recovered pose chosen for a Model photo plane.
pub struct RemodelingPhotoPlaneFrame<'a> {
    pub asset_id: &'a str,
    pub pose: &'a CameraPosePreview,
    stream: usize,
}

/// 🧭️ Resolves the same bounded camera sample for preview preparation and rendering.
pub fn remodeling_photo_plane_frames<'a>(
    scene: &'a RemodelingSnapshot,
    selected: &str,
    through: bool,
) -> impl Iterator<Item = RemodelingPhotoPlaneFrame<'a>> {
    photo_camera_poses(scene, selected, through, REMODELING_VIEW_PHOTO_PLANES_MAX).filter_map(move |pose| {
        let (source, frame) = scene.reconstructed_capture(pose)?;
        let stream = scene.streams.iter().position(|candidate| candidate.id == source.id)?;
        Some(RemodelingPhotoPlaneFrame { asset_id: frame.asset_id.as_str(), pose, stream })
    })
}

/// 🖼️ Adds ready camera thumbnails as bounded, pickable photo planes alongside the frustums.
pub fn remodeling_photo_planes(scene: &RemodelingSnapshot, bounds: Option<([f64; 3], [f64; 3])>, selected: &str, through: bool, frustums: &mut RemodelingFrustums, content: &mut SceneContent) -> UiAssemblyResult<()> {
    draw_photo_planes(scene, bounds, selected, through, frustums, content, None)
}

/// 📥️ Draws ready local PNG previews bound to the exact original content before reading any original photo.
pub fn remodeling_photo_planes_with_preview<'a>(
    scene: &RemodelingSnapshot, bounds: Option<([f64; 3], [f64; 3])>, selected: &str, through: bool,
    frustums: &mut RemodelingFrustums, content: &mut SceneContent, prepared: impl Fn(&str) -> Option<&'a [u8]>,
) -> UiAssemblyResult<()> {
    draw_photo_planes(scene, bounds, selected, through, frustums, content, Some(&prepared))
}

fn draw_photo_planes<'a>(
    scene: &RemodelingSnapshot, bounds: Option<([f64; 3], [f64; 3])>, selected: &str, through: bool,
    frustums: &mut RemodelingFrustums, content: &mut SceneContent, prepared: Option<&dyn Fn(&str) -> Option<&'a [u8]>>,
) -> UiAssemblyResult<()> {
    let depth = frustum_depth(bounds);
    let mut selected_rendered = false;
    for RemodelingPhotoPlaneFrame { asset_id, pose, stream } in remodeling_photo_plane_frames(scene, selected, through) {
        let camera_id = &pose.camera_id;
        let derived = find_asset_thumbnail_binding(scene, &scene.thumbnail_bindings, asset_id, THUMBNAIL_RECIPE)
            .and_then(|binding| binding.blob.as_ref()).filter(|blob| blob.mime == "image/png");
        let lens = camera_plane(scene, stream, asset_id);
        let mut key = match derived {
            Some(blob) => register_photo_mesh(scene, blob, lens, content)?,
            None => None,
        };
        if key.is_none() {
            if let Some(bytes) = prepared.and_then(|lookup| scene.assets.get(asset_id).and_then(|asset| lookup(&asset.child_id))) {
                if bytes.len() <= THUMBNAIL_BYTES_MAX && png_size(bytes).is_some_and(|(w,h)| (1..=THUMBNAIL_EDGE_MAX).contains(&w) && (1..=THUMBNAIL_EDGE_MAX).contains(&h))
                    && lens.iter().flatten().all(|value| value.is_finite())
                {
                    key = Some(content.insert(camera_picture_mesh(lens, base64_codec::base64_standard_encode(bytes)))?);
                }
            }
        }
        if key.is_none() {
            if let Some(blob) = source_photo_blob(scene, asset_id) {
                key = register_photo_mesh(scene, &blob, lens, content)?;
            }
        }
        if key.is_none() {
            key = gallery_previews::cached_gallery_mesh(scene, asset_id, lens, content)?;
        }
        let Some(key) = key else { continue; };
        let mesh_id = format!("{PICTURE_MESH_ID}-{camera_id}");
        frustums.meshes.push(format!(r#"{{"id":{},"content":{}}}"#, serde_json::Value::from(mesh_id.as_str()), serde_json::Value::from(key.as_str())));
        let picked = camera_id == selected;
        frustums.instances.push(instance_json(&scene.placement, &format!("{camera_id}{PICTURE_SUFFIX}"), &mesh_id, pose, depth, picked));
        selected_rendered |= picked;
    }
    if prepared.is_none() && !through && !selected_rendered && scene.thumbnail_bindings.is_empty() {
        if let Some(picture) = remodeling_camera_picture(scene, bounds, selected) {
            frustums.meshes.push(format!(r#"{{"id":"{}","content":"{}"}}"#, picture.mesh_id, content.insert(picture.mesh_json)?));
            frustums.instances.push(picture.instance_json);
        }
    }
    Ok(())
}

/// 🖼️ The picture of the camera `camera_id`; `None` without a pose or a readable frame.
pub fn remodeling_camera_picture(scene: &RemodelingSnapshot, bounds: Option<([f64; 3], [f64; 3])>, camera_id: &str) -> Option<RemodelingCameraPicture> {
    static LATEST: Mutex<Option<(String, Arc<str>)>> = Mutex::new(None);
    let pose = scene.results.trajectory.as_ref()?.poses.iter().find(|pose| pose.camera_id == camera_id)?;
    let (stream, frame) = scene.reconstructed_capture(pose)?;
    let ordinal = scene.streams.iter().position(|candidate| candidate.id == stream.id)?;
    let asset_id = &frame.asset_id;
    let plane = camera_plane(scene, ordinal, asset_id);
    let key = format!("{}|{plane:?}", scene.assets.get(asset_id)?.child_id);
    let cached = LATEST.lock().unwrap_or_else(std::sync::PoisonError::into_inner).as_ref().filter(|(cached, _)| *cached == key).map(|(_, json)| json.clone());
    let mesh_json = match cached {
        Some(json) => json,
        None => {
            let source = remodeling_asset_chunk_source(scene, asset_id)?;
            let bytes = if source.leaves.len() == 1 {
                std::borrow::Cow::Borrowed(source.leaves[0].as_slice())
            } else {
                let mut bytes = Vec::with_capacity(source.byte_len);
                for leaf in &source.leaves { bytes.extend_from_slice(leaf); }
                std::borrow::Cow::Owned(bytes)
            };
            let json = camera_picture_mesh(plane, downscaled_bytes(&bytes, PICTURE_EDGE_MAX, None)?);
            let mut latest = LATEST.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            if let Some((_, held)) = latest.as_ref().filter(|(cached, _)| *cached == key) { held.clone() }
            else { *latest = Some((key, json.clone())); json }
        }
    };
    Some(RemodelingCameraPicture { mesh_id: PICTURE_MESH_ID, mesh_json, instance_json: instance_json(&scene.placement, &format!("{camera_id}{PICTURE_SUFFIX}"), PICTURE_MESH_ID, pose, frustum_depth(bounds), true) })
}

/// 📷️ At most `maximum` cameras as pickable wireframe frustums sized from `bounds`; the `selected` one is always
/// among them and marked.
pub fn remodeling_frustums(scene: &RemodelingSnapshot, bounds: Option<([f64; 3], [f64; 3])>, selected: &str, maximum: usize) -> RemodelingFrustums {
    let cameras = remodeling_cameras(scene);
    let stride = cameras.len().div_ceil(maximum.max(1)).max(1);
    let picked = cameras.iter().position(|pose| pose.camera_id == selected);
    let depth = frustum_depth(bounds);
    let mut shapes: Vec<CameraPlane> = Vec::new();
    let mut frustums = RemodelingFrustums::default();
    let shown = cameras.iter().enumerate().filter(|(at, _)| picked == Some(*at) || (at % stride == 0 && at / stride < maximum.saturating_sub(usize::from(picked.is_some_and(|picked| picked % stride != 0)))));
    for (_, pose) in shown {
        let lens = scene.reconstructed_capture(pose).and_then(|(stream, frame)| scene.streams.iter().position(|candidate| candidate.id == stream.id).map(|ordinal| camera_plane(scene, ordinal, &frame.asset_id))).unwrap_or_else(|| symmetric_plane(UNKNOWN_HALF_TANGENTS));
        let shape = shapes.iter().position(|known| *known == lens).unwrap_or_else(|| {
            shapes.push(lens);
            shapes.len() - 1
        });
        frustums.instances.push(instance_json(&scene.placement, &pose.camera_id, &format!("remodeling-frustum-{shape}"), pose, depth, pose.camera_id == selected));
    }
    frustums.meshes = shapes
        .iter()
        .enumerate()
        .map(|(shape, lens)| {
            let edges = serde_json::to_string(&frustum_edges(*lens)).unwrap_or_else(|_| "[]".into());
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
