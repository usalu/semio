//! 🔺️ lowpoly -> obj
//!
//! Wavefront OBJ through `encode_obj`: one `o` block per object with world-space positions, its n-gons, `vt`, `vn` and smoothing groups; painted objects add an
//! MTL library and one PNG per object.
//!
//! 🔖 `IoFidelity::Lossy`: geometry, names, UVs, normals, smoothing and paint survive; OBJ has no transforms (they are applied) and no vertex colours.
use crate::scene::{export_objects, text_error, ExportOptions, SceneError, SceneObject, Texture};
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;
use semio_s_artifact_stdio_obj::engine::encode_obj;
use semio_s_artifact_stdio_obj::schema::snapshot::{ObjFace, ObjFaceVertex, ObjNormal, ObjObject, ObjSmoothingRange, ObjTexCoord, ObjUsemtlRange, ObjVertex};
use semio_s_artifact_stdio_obj::ObjSnapshot;

/// 📦️ The files of one OBJ export: the geometry, and the material library with its textures when anything is painted.
pub struct ObjBundle {
    pub obj: ObjSnapshot,
    pub mtl: Option<String>,
    pub textures: Vec<(String, Vec<u8>)>,
}

/// 🏷️ One token, unique among `used`: OBJ readers keep only the first word of a name and merge equal ones.
fn token(name: &str, used: &mut std::collections::HashSet<String>) -> String {
    let base = name.split_whitespace().collect::<Vec<_>>().join("_");
    let base = if base.is_empty() { "Object".to_string() } else { base };
    let mut name = base.clone();
    let mut suffix = 2;
    while !used.insert(name.clone()) {
        name = format!("{base}.{suffix}");
        suffix += 1;
    }
    name
}

fn png(texture: &Texture) -> Result<Vec<u8>, SceneError> {
    semio_framework_pixels::encode_png_rgba8(texture.width, texture.height, &texture.pixels).map_err(|error| SceneError::unreadable(format!("texture: {error:?}")))
}

pub fn bundle(objects: &[SceneObject], stem: &str) -> Result<ObjBundle, SceneError> {
    let mut obj = ObjSnapshot::default();
    let painted = objects.iter().any(|object| object.texture.is_some());
    let mut mtl = String::from("newmtl default\nKd 0.8 0.8 0.8\n");
    let mut textures = Vec::new();
    let mut used = std::collections::HashSet::new();
    let mut coords = std::collections::HashMap::new();
    let mut normals = std::collections::HashMap::new();
    let mut smoothing = None;
    for object in objects {
        let name = token(&object.name, &mut used);
        let offset = obj.vertices.len() as u32;
        obj.vertices.extend(object.positions.iter().map(|p| ObjVertex { x: f64::from(p[0]), y: f64::from(p[1]), z: f64::from(p[2]), w: None , color: None }));
        if painted {
            let material = match &object.texture {
                Some(texture) => {
                    let file = format!("{stem}-{name}.png");
                    mtl.push_str(&format!("newmtl {name}\nKd 1 1 1\nmap_Kd {file}\n"));
                    textures.push((file, png(texture)?));
                    name.clone()
                }
                None => "default".into(),
            };
            obj.usemtl.push(ObjUsemtlRange { face_index_from: obj.faces.len() as u64, material });
        }
        let mut members = Vec::with_capacity(object.faces.len());
        for face in &object.faces {
            if smoothing != Some(face.smooth) {
                obj.smoothing_groups.push(ObjSmoothingRange { face_index_from: obj.faces.len() as u64, group: face.smooth.then_some(1) });
                smoothing = Some(face.smooth);
            }
            let vertices = face
                .corners
                .iter()
                .map(|corner| {
                    let texcoord = corner.uv.map(|uv| {
                        *coords.entry(uv.map(f32::to_bits)).or_insert_with(|| {
                            obj.texcoords.push(ObjTexCoord { u: f64::from(uv[0]), v: f64::from(uv[1]), w: None });
                            (obj.texcoords.len() - 1) as u32
                        })
                    });
                    let normal = corner.normal.map(|n| {
                        *normals.entry(n.map(f32::to_bits)).or_insert_with(|| {
                            obj.normals.push(ObjNormal { x: f64::from(n[0]), y: f64::from(n[1]), z: f64::from(n[2]) });
                            (obj.normals.len() - 1) as u32
                        })
                    });
                    ObjFaceVertex { vertex: corner.vertex + offset, texcoord, normal }
                })
                .collect();
            members.push(obj.faces.len() as u64);
            obj.faces.push(ObjFace { vertices });
        }
        obj.objects.push(ObjObject { name, faces: members });
    }
    if painted {
        obj.mtllib = Some(format!("{stem}.mtl"));
    }
    Ok(ObjBundle { obj, mtl: painted.then_some(mtl), textures })
}

/// 📤️ The bundle of a document; OBJ carries no transforms, so they are always applied.
pub fn export(snapshot: &LowpolySnapshot, options: &ExportOptions, stem: &str) -> Result<ObjBundle, SceneError> {
    bundle(&export_objects(snapshot, &ExportOptions { apply_transforms: true, ..options.clone() })?, stem)
}

pub fn serialize(snapshot: &LowpolySnapshot) -> Result<ObjSnapshot, semio_framework_diagnostic::TextError> {
    Ok(export(snapshot, &ExportOptions::default(), "lowpoly").map_err(text_error)?.obj)
}

pub fn serialize_bytes(snapshot: &LowpolySnapshot) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    Ok(encode_obj(&serialize(snapshot)?).map_err(text_error)?.into_bytes())
}
