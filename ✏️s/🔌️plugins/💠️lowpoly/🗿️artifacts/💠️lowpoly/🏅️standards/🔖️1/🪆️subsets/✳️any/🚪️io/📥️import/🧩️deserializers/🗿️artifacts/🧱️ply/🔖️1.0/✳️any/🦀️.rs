//! 🔺️ lowpoly <- ply
//!
//! PLY in all three wire forms: `vertex` positions with optional normals, colours and UVs, and a `face` element of n-gon index lists with optional `texcoord` lists,
//! into one object named after the file.
use semio_s_artifact_lowpoly_lowpoly_model::faults::LowpolyFaultKind;
use crate::scene::{infer_smoothing, snapshot_from_scene, text_error, Corner, Face, Scene, SceneError, SceneObject};
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;
use semio_s_artifact_stdio_ply::engine::decode_ply;
use semio_s_artifact_stdio_ply::schema::snapshot::{PlyElement, PlyScalarType, PlyValue};
use semio_s_artifact_stdio_ply::PlySnapshot;

fn number(value: &PlyValue) -> Option<f64> {
    Some(match value {
        PlyValue::Char(v) => f64::from(*v),
        PlyValue::UChar(v) => f64::from(*v),
        PlyValue::Short(v) => f64::from(*v),
        PlyValue::UShort(v) => f64::from(*v),
        PlyValue::Int(v) => f64::from(*v),
        PlyValue::UInt(v) => f64::from(*v),
        PlyValue::Float(v) => f64::from(*v),
        PlyValue::Double(v) => *v,
        PlyValue::List(_) => return None,
    })
}

fn column(element: &PlyElement, names: &[&str]) -> Option<usize> {
    element.properties.iter().position(|property| names.contains(&property.name()))
}

fn columns<const N: usize>(element: &PlyElement, names: [&[&str]; N]) -> Option<[usize; N]> {
    let found = names.map(|names| column(element, names));
    found.iter().all(Option::is_some).then(|| found.map(Option::unwrap_or_default))
}

fn color_scale(element: &PlyElement, at: usize) -> f64 {
    match element.properties.get(at) {
        Some(semio_s_artifact_stdio_ply::schema::snapshot::PlyProperty::Scalar { kind: PlyScalarType::Float | PlyScalarType::Double, .. }) => 1.0,
        Some(semio_s_artifact_stdio_ply::schema::snapshot::PlyProperty::Scalar { kind: PlyScalarType::UShort, .. }) => 65_535.0,
        _ => 255.0,
    }
}

fn scene_of(from: &PlySnapshot, stem: &str) -> Result<Scene, SceneError> {
    let element = |name: &str| from.elements.iter().find(|element| element.name == name);
    let vertex = element("vertex").ok_or_else(|| SceneError::unreadable("no vertex element"))?;
    if element("tristrips").is_some() {
        return Err(SceneError::new(LowpolyFaultKind::MediaUnsupported, "PLY triangle strips"));
    }
    let face = element("face").ok_or_else(|| SceneError::new(LowpolyFaultKind::MediaEmpty, "no face element (a point cloud)"))?;
    let at = columns(vertex, [&["x"], &["y"], &["z"]]).ok_or_else(|| SceneError::unreadable("vertex element without x, y, z"))?;
    let normal = columns(vertex, [&["nx"], &["ny"], &["nz"]]);
    let color = columns(vertex, [&["red", "diffuse_red"], &["green", "diffuse_green"], &["blue", "diffuse_blue"]]);
    let alpha = column(vertex, &["alpha", "diffuse_alpha"]);
    let uv = columns(vertex, [&["s", "u", "texture_u"], &["t", "v", "texture_v"]]);
    let indices = column(face, &["vertex_indices", "vertex_index"]).ok_or_else(|| SceneError::unreadable("face element without vertex indices"))?;
    let texcoord = column(face, &["texcoord"]);
    let cell = |row: &semio_s_artifact_stdio_ply::schema::snapshot::PlyRow, i: usize| row.values.get(i).and_then(number).ok_or_else(|| SceneError::unreadable("a row is shorter than its element declares"));
    let mut object = SceneObject { name: stem.to_string(), ..SceneObject::default() };
    let mut points = Vec::with_capacity(vertex.rows.len());
    for row in &vertex.rows {
        object.positions.push([cell(row, at[0])? as f32, cell(row, at[1])? as f32, cell(row, at[2])? as f32]);
        let mut point = Corner::default();
        if let Some(at) = normal {
            point.normal = Some([cell(row, at[0])? as f32, cell(row, at[1])? as f32, cell(row, at[2])? as f32]);
        }
        if let Some(at) = color {
            let scale = color_scale(vertex, at[0]);
            let a = alpha.map_or(Ok(scale), |i| cell(row, i))?;
            point.color = Some([cell(row, at[0])? / scale, cell(row, at[1])? / scale, cell(row, at[2])? / scale, a / scale].map(|v| v as f32));
        }
        if let Some(at) = uv {
            point.uv = Some([cell(row, at[0])? as f32, cell(row, at[1])? as f32]);
        }
        points.push(point);
    }
    for row in &face.rows {
        let Some(PlyValue::List(list)) = row.values.get(indices) else { return Err(SceneError::unreadable("face indices are not a list")) };
        let coords: Vec<f64> = match texcoord.and_then(|i| row.values.get(i)) {
            Some(PlyValue::List(values)) => values.iter().filter_map(number).collect(),
            _ => Vec::new(),
        };
        let mut corners = Vec::with_capacity(list.len());
        for (i, value) in list.iter().enumerate() {
            let index = number(value).filter(|v| *v >= 0.0 && (*v as usize) < points.len()).ok_or_else(|| SceneError::unreadable("a face names a vertex that does not exist"))? as usize;
            let mut corner = Corner { vertex: index as u32, ..points[index] };
            if coords.len() == list.len() * 2 {
                corner.uv = Some([coords[i * 2] as f32, coords[i * 2 + 1] as f32]);
            }
            corners.push(corner);
        }
        object.faces.push(Face { corners, smooth: false });
    }
    infer_smoothing(&mut object);
    Ok(Scene { objects: vec![object] })
}

/// 📥️ The scene of a PLY file; a `TextureFile` comment names the texture travelling beside it.
pub fn scene(bytes: &[u8], stem: &str, companion: crate::import::deserializers::artifacts::obj::v3_0::any::Companion<'_>) -> Result<Scene, SceneError> {
    let ply = decode_ply(bytes).map_err(SceneError::unreadable)?;
    let mut scene = scene_of(&ply, stem)?;
    if let Some(file) = ply.comments.iter().find_map(|comment| comment.strip_prefix("TextureFile ")) {
        if let Some(bytes) = companion(file.trim()) {
            let texture = crate::import::deserializers::artifacts::obj::v3_0::any::decode_texture(bytes)?;
            scene.objects.iter_mut().for_each(|object| object.texture = Some(texture.clone()));
        }
    }
    Ok(scene)
}

pub fn deserialize(from: &PlySnapshot) -> Result<LowpolySnapshot, semio_framework_diagnostic::TextError> {
    snapshot_from_scene(scene_of(from, "PLY Mesh").map_err(text_error)?).map_err(text_error)
}

pub fn deserialize_bytes(bytes: &[u8]) -> Result<LowpolySnapshot, semio_framework_diagnostic::TextError> {
    snapshot_from_scene(scene(bytes, "PLY Mesh", &|_| None).map_err(text_error)?).map_err(text_error)
}
