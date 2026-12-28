//! 🌐️ Lowpoly viewer — the Model windows: the document's real meshes with their composited paint, read-only and framed as a whole. The three display modes are three
//! tabs of one stack (textured, edges, clay), so switching them needs no stored state. Imports nothing from the sibling editor surface.

use semio_s_artifact_lowpoly_lowpoly_model::axes::{to_view, view_rotation};
use semio_s_artifact_lowpoly_lowpoly_inferences::apply_transform;
use semio_s_artifact_lowpoly_lowpoly_model::axes::euler_degrees_to_quaternion;
use semio_s_artifact_lowpoly_lowpoly_io::scene::{is_textured, object_texture, scene_geometry, triangles_of, SceneObject};
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::{LowpolyObject, LowpolySnapshot};
use semio_plugin::{world3d_camera_json, MeshData, WindowKindDefinition};
use semio_plugin::app::{MeshView, MeshWindowKit, WindowKit};
use semio_ui_locale::LocalizedLabel;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

//#region 🔖️Constants
pub const WINDOW_KIND_ID: &str = MeshWindowKit::KIND_ID;
pub const BODY_KEY: &str = MeshWindowKit::KIND_ID;
pub const EDGES_WINDOW_KIND_ID: &str = "lowpoly.view.edges";
pub const CLAY_WINDOW_KIND_ID: &str = "lowpoly.view.clay";
const CAMERA_DIRECTION: [f64; 3] = [1.0, -1.0, 0.66];
const CAMERA_FOV: f64 = 45.0;
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🎨️ What one tab of the model stack shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisplayMode {
    Textured,
    Edges,
    Clay,
}

impl DisplayMode {
    pub const ALL: [DisplayMode; 3] = [DisplayMode::Textured, DisplayMode::Edges, DisplayMode::Clay];

    pub fn window_kind_id(self) -> &'static str {
        match self {
            DisplayMode::Textured => WINDOW_KIND_ID,
            DisplayMode::Edges => EDGES_WINDOW_KIND_ID,
            DisplayMode::Clay => CLAY_WINDOW_KIND_ID,
        }
    }

    pub fn of_body_key(body_key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mode| mode.window_kind_id() == body_key)
    }
}

/// 🧱️ Stitched into the viewer manifest by `create_lowpoly_viewer`.
pub fn definition(mode: DisplayMode) -> WindowKindDefinition {
    let (en, de, icon) = match mode {
        DisplayMode::Textured => ("Textured", "Texturiert", "box"),
        DisplayMode::Edges => ("Edges", "Kanten", "shapes"),
        DisplayMode::Clay => ("Clay", "Ton", "circle"),
    };
    let id = mode.window_kind_id();
    WindowKindDefinition { id: id.into(), body_key: id.into(), label: LocalizedLabel::native(en, de), icon_id: icon.into(), ..MeshWindowKit::window_kind() }
}
//#endregion 🔖️Definition

//#region 🔖️PaintCache
/// 🗃️ The encoded paint of each object, kept until the revision of its layers changes.
static PAINT: LazyLock<Mutex<HashMap<String, (u64, Arc<str>)>>> = LazyLock::new(Mutex::default);

/// 🔖️ Everything the composited paint of an object depends on.
pub fn paint_revision(object: &LowpolyObject) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    object.texture_side().hash(&mut hasher);
    for layer in &object.paint_layers {
        (layer.visible, layer.opacity.to_bits(), &layer.blend_mode, &layer.pixels).hash(&mut hasher);
    }
    hasher.finish()
}

fn paint_png(object: &LowpolyObject, part: &SceneObject) -> Option<Arc<str>> {
    if !is_textured(object, part) {
        return None;
    }
    let revision = paint_revision(object);
    let mut cache = PAINT.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some((known, png)) = cache.get(&object.id) {
        if *known == revision {
            return Some(png.clone());
        }
    }
    let texture = object_texture(object, part).ok().flatten()?;
    let png: Arc<str> = base64_codec::base64_standard_encode(semio_framework_pixels::encode_png_rgba8(texture.width, texture.height, &texture.pixels).ok()?).into();
    cache.insert(object.id.clone(), (revision, png.clone()));
    Some(png)
}
//#endregion 🔖️PaintCache

//#region 🔖️Render
/// 🥽️ Triangles of one object with one vertex per corner, so flat faces and UV seams keep their own normals and coordinates.
fn mesh_data(object: &SceneObject, mode: DisplayMode) -> MeshData {
    let mut mesh = MeshData::default();
    for face in &object.faces {
        for triple in triangles_of(&object.positions, face) {
            for slot in triple {
                let corner = face.corners[slot];
                mesh.indices.push(mesh.indices.len() as u32);
                mesh.positions.extend(object.positions[corner.vertex as usize]);
                mesh.normals.extend(corner.normal.unwrap_or([0.0, 1.0, 0.0]));
                if mode == DisplayMode::Textured {
                    mesh.uvs.extend(corner.uv.unwrap_or([0.0; 2]));
                    if let Some(color) = corner.color {
                        mesh.colors.extend(color);
                    }
                }
            }
        }
    }
    if mesh.colors.len() != mesh.positions.len() / 3 * 4 {
        mesh.colors.clear();
    }
    mesh
}

/// 🎥️ Camera position and target that keep every object in view.
pub fn framing(points: &[[f64; 3]]) -> ([f64; 3], [f64; 3]) {
    let mut low = [f64::INFINITY; 3];
    let mut high = [f64::NEG_INFINITY; 3];
    for point in points {
        for axis in 0..3 {
            low[axis] = low[axis].min(point[axis]);
            high[axis] = high[axis].max(point[axis]);
        }
    }
    if points.is_empty() {
        (low, high) = ([-1.0; 3], [1.0; 3]);
    }
    let target: [f64; 3] = std::array::from_fn(|axis| (low[axis] + high[axis]) * 0.5);
    let radius = (0..3).map(|axis| (high[axis] - low[axis]).powi(2)).sum::<f64>().sqrt().max(0.01) * 0.5;
    let distance = radius / (CAMERA_FOV.to_radians() * 0.5).sin() * 1.1;
    let length = CAMERA_DIRECTION.iter().map(|v| v * v).sum::<f64>().sqrt();
    (std::array::from_fn(|axis| target[axis] + CAMERA_DIRECTION[axis] / length * distance), target)
}

/// 👁️ The scene of one display mode: meshes, instances with their own transforms, and the camera framing all of them. An object whose topology cannot be read is left out.
pub fn scene(document: &LowpolySnapshot, mode: DisplayMode) -> MeshView {
    let mut meshes = Vec::new();
    let mut instances = Vec::new();
    let mut points = Vec::new();
    for object in &document.objects {
        let Ok(Some(part)) = scene_geometry(object) else { continue };
        points.extend(part.positions.iter().map(|p| to_view(apply_transform(&object.transform, *p))));
        let mut data = mesh_data(&part, mode);
        if mode == DisplayMode::Textured {
            data.paint_texture_base64 = paint_png(object, &part).map(|png| png.to_string());
        }
        meshes.push(serde_json::json!({ "id": object.id, "data": serde_json::Value::from(semio_framework_value::ToValue::to_value(&data)) }));
        instances.push(serde_json::json!({
            "id": object.id,
            "meshId": object.id,
            "position": to_view(object.transform.position.map(f64::from)),
            "rotation": view_rotation(euler_degrees_to_quaternion(object.transform.rotation)),
            "scale": object.transform.scale.map(f64::from),
            "label": object.name,
            "smoothShading": object.smooth_shading,
        }));
    }
    let (position, target) = framing(&points);
    MeshView {
        camera_json: world3d_camera_json(position, target, CAMERA_FOV),
        meshes_json: serde_json::Value::Array(meshes).to_string(),
        instances_json: serde_json::Value::Array(instances).to_string(),
        selection_json: serde_json::json!({ "interactive": false, "showEdges": mode == DisplayMode::Edges }).to_string(),
    }
}

pub fn render(document: &LowpolySnapshot, mode: DisplayMode, locale: semio_plugin::Locale) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    MeshWindowKit::render(&scene(document, mode), locale)
}
//#endregion 🔖️Render

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
