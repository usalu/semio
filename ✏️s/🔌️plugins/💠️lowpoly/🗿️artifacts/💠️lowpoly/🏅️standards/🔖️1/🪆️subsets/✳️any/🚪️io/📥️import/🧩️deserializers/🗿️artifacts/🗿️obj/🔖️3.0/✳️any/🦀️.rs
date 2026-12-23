//! 🔺️ lowpoly <- obj
//!
//! Wavefront OBJ through `decode_obj`: one object per `o` block (falling back to `g`, then one object named after the file), n-gons, `vt`, `vn`, smoothing groups,
//! and the colour or texture of each MTL material where the library travels with the file. An object using several materials becomes one object per material.
use crate::scene::{infer_smoothing, snapshot_from_scene, text_error, Corner, Face, Scene, SceneError, SceneObject, Texture};
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;
use semio_s_artifact_stdio_obj::engine::decode_obj;
use semio_s_artifact_stdio_obj::ObjSnapshot;
use std::collections::HashMap;

/// 📎️ Looks up a file that travels beside the OBJ.
pub type Companion<'a> = &'a dyn Fn(&str) -> Option<Vec<u8>>;

#[derive(Clone, Default)]
struct Material {
    color: Option<[u8; 4]>,
    texture: Option<String>,
}

fn materials(library: &str) -> HashMap<String, Material> {
    let mut out: HashMap<String, Material> = HashMap::new();
    let mut current = None;
    let byte = |value: &str| value.parse::<f32>().ok().map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8);
    for line in library.lines() {
        let mut words = line.split_whitespace();
        let key = words.next().unwrap_or("");
        let rest: Vec<&str> = words.collect();
        match key {
            "newmtl" => {
                let name = rest.join("_");
                out.insert(name.clone(), Material::default());
                current = Some(name);
            }
            "Kd" | "d" | "map_Kd" => {
                let Some(material) = current.as_ref().and_then(|name| out.get_mut(name)) else { continue };
                if key == "Kd" {
                    if let [Some(r), Some(g), Some(b)] = std::array::from_fn(|i| rest.get(i).copied().and_then(byte)) {
                        material.color = Some([r, g, b, material.color.map_or(255, |c| c[3])]);
                    }
                } else if key == "d" {
                    if let Some(a) = rest.first().copied().and_then(byte) {
                        let mut color = material.color.unwrap_or([255; 4]);
                        color[3] = a;
                        material.color = Some(color);
                    }
                } else {
                    material.texture = rest.last().map(|file| file.replace('\\', "/"));
                }
            }
            _ => {}
        }
    }
    out
}

/// 🖼️ A companion or embedded image as a texture.
pub fn decode_texture(bytes: Vec<u8>) -> Result<Texture, SceneError> {
    let image = semio_framework_pixels::image_decoding::decode_encoded_blocking(bytes, semio_framework_pixels::image_decoding::EncodedDecodeLimits::MAXIMUM, &|| false)
        .map_err(|error| SceneError::unreadable(format!("texture: {error:?}")))?
        .upright();
    Ok(Texture { width: image.width, height: image.height, pixels: image.pixels })
}

fn scene_of(from: &ObjSnapshot, stem: &str, companion: Companion<'_>) -> Result<Scene, SceneError> {
    let library = from.mtllib.as_deref().and_then(companion).map(|bytes| materials(&String::from_utf8_lossy(&bytes))).unwrap_or_default();
    let mut textures: HashMap<String, Option<Texture>> = HashMap::new();
    let mut texture_of = |material: &str| -> Result<Option<Texture>, SceneError> {
        if let Some(known) = textures.get(material) {
            return Ok(known.clone());
        }
        let texture = match library.get(material) {
            Some(Material { texture: Some(file), .. }) if companion(file).is_some() => Some(decode_texture(companion(file).unwrap_or_default())?),
            Some(Material { color: Some(color), .. }) => Some(crate::scene::solid_texture(*color)),
            _ => None,
        };
        textures.insert(material.to_string(), texture.clone());
        Ok(texture)
    };
    let named: Vec<(&str, &Vec<u64>)> = if !from.objects.is_empty() { from.objects.iter().map(|o| (o.name.as_str(), &o.faces)).collect() } else { from.groups.iter().map(|g| (g.name.as_str(), &g.faces)).collect() };
    let mut owner: Vec<Option<usize>> = vec![None; from.faces.len()];
    for (part, (_, faces)) in named.iter().enumerate() {
        for &face in faces.iter() {
            if let Some(slot) = usize::try_from(face).ok().and_then(|index| owner.get_mut(index)) {
                slot.get_or_insert(part);
            }
        }
    }
    let mut parts: Vec<(Option<usize>, String, SceneObject, HashMap<u32, u32>)> = Vec::new();
    let mut lookup: HashMap<(Option<usize>, String), usize> = HashMap::new();
    let mut materials_of: HashMap<Option<usize>, usize> = HashMap::new();
    let (mut range, mut smooth_range) = (0, 0);
    for (index, face) in from.faces.iter().enumerate() {
        while from.usemtl.get(range).is_some_and(|r| r.face_index_from <= index as u64) {
            range += 1;
        }
        while from.smoothing_groups.get(smooth_range).is_some_and(|r| r.face_index_from <= index as u64) {
            smooth_range += 1;
        }
        let material = range.checked_sub(1).map(|i| from.usemtl[i].material.clone()).unwrap_or_default();
        let smooth = smooth_range.checked_sub(1).is_some_and(|i| from.smoothing_groups[i].group.is_some_and(|group| group > 0));
        let part = owner[index];
        let slot = *lookup.entry((part, material.clone())).or_insert_with(|| {
            *materials_of.entry(part).or_default() += 1;
            let name = part.map_or_else(|| stem.to_string(), |p| named[p].0.to_string());
            parts.push((part, material.clone(), SceneObject { name, ..SceneObject::default() }, HashMap::new()));
            parts.len() - 1
        });
        let (_, _, object, remap) = &mut parts[slot];
        let mut corners = Vec::with_capacity(face.vertices.len());
        for corner in &face.vertices {
            let position = from.vertices.get(corner.vertex as usize).ok_or_else(|| SceneError::unreadable(format!("vertex index {} of {}", u64::from(corner.vertex) + 1, from.vertices.len())))?;
            let vertex = *remap.entry(corner.vertex).or_insert_with(|| {
                object.positions.push([position.x as f32, position.y as f32, position.z as f32]);
                (object.positions.len() - 1) as u32
            });
            let uv = corner.texcoord.and_then(|i| from.texcoords.get(i as usize)).map(|t| [t.u as f32, t.v as f32]);
            let normal = corner.normal.and_then(|i| from.normals.get(i as usize)).map(|n| [n.x as f32, n.y as f32, n.z as f32]);
            corners.push(Corner { vertex, uv, normal, color: None });
        }
        object.faces.push(Face { corners, smooth });
    }
    let mut objects = Vec::with_capacity(parts.len());
    for (part, material, mut object, _) in parts {
        object.texture = texture_of(&material)?;
        if materials_of.get(&part).is_some_and(|count| *count > 1) && !material.is_empty() {
            object.name = format!("{} {material}", object.name);
        }
        if from.smoothing_groups.is_empty() {
            infer_smoothing(&mut object);
        }
        objects.push(object);
    }
    Ok(Scene { objects })
}

/// 📥️ The scene of an OBJ file; `stem` names a file without `o` or `g` blocks.
pub fn scene(bytes: &[u8], stem: &str, companion: Companion<'_>) -> Result<Scene, SceneError> {
    let text = std::str::from_utf8(bytes).map_err(|error| SceneError::unreadable(format!("OBJ is not UTF-8 text: {error}")))?;
    scene_of(&decode_obj(text).map_err(SceneError::unreadable)?, stem, companion)
}

pub fn deserialize(from: &ObjSnapshot) -> Result<LowpolySnapshot, semio_framework_diagnostic::TextError> {
    snapshot_from_scene(scene_of(from, "Imported Mesh", &|_| None).map_err(text_error)?).map_err(text_error)
}

pub fn deserialize_bytes(bytes: &[u8]) -> Result<LowpolySnapshot, semio_framework_diagnostic::TextError> {
    snapshot_from_scene(scene(bytes, "Imported Mesh", &|_| None).map_err(text_error)?).map_err(text_error)
}
