//! 🔺️ lowpoly -> ply
//!
//! PLY, ASCII or binary little-endian: world-space vertices and n-gons of every chosen object, per-vertex normals when every face is smooth, per-face `texcoord`
//! lists, one `TextureFile` when exactly one object is painted and vertex colours otherwise.
//!
//! 🔖 `IoFidelity::Lossy`: object boundaries, names, transforms (applied) and several textures do not survive.
use crate::scene::{export_objects, text_error, ExportOptions, SceneError, SceneObject, Texture};
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;
use semio_s_artifact_stdio_ply::engine::encode_ply_with_format;
use semio_s_artifact_stdio_ply::schema::snapshot::{PlyElement, PlyFormat, PlyProperty, PlyRow, PlyScalarType, PlyValue};
use semio_s_artifact_stdio_ply::PlySnapshot;

/// 📦️ The files of one PLY export.
pub struct PlyBundle {
    pub ply: PlySnapshot,
    pub textures: Vec<(String, Vec<u8>)>,
}

fn sample(texture: &Texture, uv: [f32; 2]) -> [f32; 4] {
    let x = (uv[0].clamp(0.0, 1.0) * (texture.width - 1) as f32).round() as usize;
    let y = ((1.0 - uv[1].clamp(0.0, 1.0)) * (texture.height - 1) as f32).round() as usize;
    let at = (y * texture.width as usize + x) * 4;
    std::array::from_fn(|i| f32::from(texture.pixels[at + i]) / 255.0)
}

fn scalar(name: &str, kind: PlyScalarType) -> PlyProperty {
    PlyProperty::Scalar { name: name.into(), kind }
}

pub fn bundle(objects: &[SceneObject], stem: &str) -> Result<PlyBundle, SceneError> {
    let corners = || objects.iter().flat_map(|object| object.faces.iter().flat_map(|face| face.corners.iter()));
    let normals = objects.iter().all(|object| object.faces.iter().all(|face| face.smooth));
    let uvs = corners().any(|corner| corner.uv.is_some());
    let one_texture = objects.iter().filter(|object| object.texture.is_some()).count() == 1;
    let colors = corners().any(|corner| corner.color.is_some()) || (!one_texture && objects.iter().any(|object| object.texture.is_some()));
    let mut ply = PlySnapshot::default();
    let mut textures = Vec::new();
    let mut vertices = Vec::new();
    let mut faces = Vec::new();
    let mut widest = 0;
    for object in objects {
        let offset = vertices.len();
        let mut normal = vec![[0.0f32; 3]; object.positions.len()];
        let mut color = vec![[1.0f32; 4]; object.positions.len()];
        for corner in object.faces.iter().flat_map(|face| face.corners.iter()) {
            let at = corner.vertex as usize;
            normal[at] = corner.normal.unwrap_or(normal[at]);
            if let Some(value) = corner.color.or_else(|| Some(sample(object.texture.as_ref()?, corner.uv?))) {
                color[at] = value;
            }
        }
        for (index, p) in object.positions.iter().enumerate() {
            let mut values: Vec<PlyValue> = p.iter().map(|v| PlyValue::Float(*v)).collect();
            if normals {
                values.extend(normal[index].map(PlyValue::Float));
            }
            if colors {
                values.extend(color[index].map(|v| PlyValue::UChar((v.clamp(0.0, 1.0) * 255.0).round() as u8)));
            }
            vertices.push(PlyRow { values });
        }
        for face in &object.faces {
            widest = widest.max(face.corners.len());
            let mut values = vec![PlyValue::List(face.corners.iter().map(|c| PlyValue::Int((c.vertex as usize + offset) as i32)).collect())];
            if uvs {
                values.push(PlyValue::List(face.corners.iter().flat_map(|c| c.uv.unwrap_or([0.0; 2])).map(PlyValue::Float).collect()));
            }
            faces.push(PlyRow { values });
        }
        if let (true, Some(texture)) = (one_texture, &object.texture) {
            let file = format!("{stem}.png");
            ply.comments.push(format!("TextureFile {file}"));
            textures.push((file, semio_framework_pixels::encode_png_rgba8(texture.width, texture.height, &texture.pixels).map_err(|error| SceneError::unreadable(format!("texture: {error:?}")))?));
        }
    }
    let mut properties: Vec<PlyProperty> = ["x", "y", "z"].into_iter().chain(if normals { vec!["nx", "ny", "nz"] } else { Vec::new() }).map(|name| scalar(name, PlyScalarType::Float)).collect();
    if colors {
        properties.extend(["red", "green", "blue", "alpha"].map(|name| scalar(name, PlyScalarType::UChar)));
    }
    let count_kind = if widest * 2 > 255 { PlyScalarType::UInt } else { PlyScalarType::UChar };
    let mut face_properties = vec![PlyProperty::List { name: "vertex_indices".into(), count_kind, value_kind: PlyScalarType::Int }];
    if uvs {
        face_properties.push(PlyProperty::List { name: "texcoord".into(), count_kind, value_kind: PlyScalarType::Float });
    }
    if !vertices.is_empty() {
        ply.elements.push(PlyElement { name: "vertex".into(), count: vertices.len() as u64, properties, rows: vertices });
        ply.elements.push(PlyElement { name: "face".into(), count: faces.len() as u64, properties: face_properties, rows: faces });
    }
    Ok(PlyBundle { ply, textures })
}

pub fn export(snapshot: &LowpolySnapshot, options: &ExportOptions, stem: &str) -> Result<PlyBundle, SceneError> {
    bundle(&export_objects(snapshot, &ExportOptions { apply_transforms: true, ..options.clone() })?, stem)
}

pub fn encode(ply: &PlySnapshot, binary: bool) -> Result<Vec<u8>, SceneError> {
    encode_ply_with_format(ply, if binary { PlyFormat::BinaryLittleEndian } else { PlyFormat::Ascii }).map_err(SceneError::unreadable)
}

pub fn serialize(snapshot: &LowpolySnapshot) -> Result<PlySnapshot, semio_framework_diagnostic::TextError> {
    Ok(export(snapshot, &ExportOptions::default(), "lowpoly").map_err(text_error)?.ply)
}

pub fn serialize_bytes(snapshot: &LowpolySnapshot) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    encode(&serialize(snapshot)?, false).map_err(text_error)
}
