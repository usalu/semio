//! 🧰️ The glTF records the editor writes beside the mutation crate's composite actions: the light extension, a blank material and texture slots.

use crate::viewer::gltf::surface::faults::refuse;
use super::{Fault, GltfMutation};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::*;
use semio_s_artifact_stdio_gltf_mutations::standards::v2_0::subsets::any::schema::mutations as kinds;

pub const LIGHTS: &str = "KHR_lights_punctual";

/// 🔎️ The value of `key` in a JSON object.
pub fn member<'a>(value: &'a GltfJson, key: &str) -> Option<&'a GltfJson> {
    match value {
        GltfJson::Object(members) => members.iter().find(|(name, _)| name == key).map(|(_, value)| value),
        _ => None,
    }
}

/// ✍️ `value` with `key` set to `next`; a non-object becomes an object.
pub fn with_member(value: Option<&GltfJson>, key: &str, next: GltfJson) -> GltfJson {
    let mut members = match value {
        Some(GltfJson::Object(members)) => members.clone(),
        _ => Vec::new(),
    };
    match members.iter_mut().find(|(name, _)| name == key) {
        Some(slot) => slot.1 = next,
        None => members.push((key.to_string(), next)),
    }
    GltfJson::Object(members)
}

/// 💡️ The light records of the document.
pub fn lights(document: &GltfDocument) -> Vec<GltfJson> {
    match document.extensions.as_ref().and_then(|extensions| member(extensions, LIGHTS)).and_then(|extension| member(extension, "lights")) {
        Some(GltfJson::Array(lights)) => lights.clone(),
        _ => Vec::new(),
    }
}

/// 💾️ Replaces the light records of the document.
pub fn set_lights(document: &GltfDocument, lights: Vec<GltfJson>) -> GltfMutation {
    let current = document.extensions.as_ref();
    let extension = with_member(current.and_then(|extensions| member(extensions, LIGHTS)), "lights", GltfJson::Array(lights));
    kinds::change_document_extension_data::mutation(kinds::change_document_extension_data::GltfChangeDocumentExtensionDataPayload { data: Some(with_member(current, LIGHTS, extension)) })
}

/// 🎨️ A new white, rough, non-metallic material named `name`.
pub fn material(name: &str) -> GltfMaterial {
    GltfMaterial {
        name: Some(name.to_string()),
        pbr_metallic_roughness: Some(GltfPbrMetallicRoughness { base_color_factor: [1.0; 4], base_color_texture: None, metallic_factor: 0.0, roughness_factor: 0.8, metallic_roughness_texture: None, extensions: None, extras: None }),
        normal_texture: None,
        occlusion_texture: None,
        emissive_texture: None,
        emissive_factor: [0.0; 3],
        alpha_mode: GltfAlphaMode::Opaque,
        alpha_cutoff: 0.5,
        double_sided: false,
        extensions: None,
        extras: None,
    }
}

/// 🧵️ The material slot a command names.
pub fn slot(name: &str) -> Result<kinds::composite::GltfMaterialTextureSlot, Fault> {
    use kinds::composite::GltfMaterialTextureSlot as Slot;
    Ok(match name {
        "baseColor" => Slot::BaseColor,
        "metallicRoughness" => Slot::MetallicRoughness,
        "normal" => Slot::Normal,
        "occlusion" => Slot::Occlusion,
        "emissive" => Slot::Emissive,
        _ => return Err(refuse("unknown texture slot")),
    })
}
