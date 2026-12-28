//! 📥️ Opening files: the picker request and what arrives from it. `.glb`, `.gltf` with its `.bin` and images, or a `.zip` replace the document or join it; a picture fills a texture slot or replaces an image.

use crate::viewer::gltf::surface::faults::refuse;
use super::{composed, records, string, number, Fault, Plan};
use crate::viewer::gltf::surface::config::GltfViewConfigMutation;
use crate::viewer::gltf::surface::{entity_id, entity_index};
use semio_framework_value::DslValue;
use semio_plugin::{Effect, RequestId};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSnapshot;
use semio_s_artifact_stdio_gltf_mutations::standards::v2_0::subsets::any::schema::mutations::composite;
use std::sync::Mutex;

/// 📏️ The largest file a person can open, in bytes.
pub const MAXIMUM_FILE_BYTES: usize = 64 * 1024 * 1024;
const REQUEST: u64 = 0x676c_7466;
const IMAGES: &str = "image/png,image/jpeg,image/webp,.png,.jpg,.jpeg,.webp";
const DOCUMENTS: &str = ".glb,.gltf,.zip,.bin,.png,.jpg,.jpeg,.webp,model/gltf-binary,model/gltf+json,application/zip";

type Files = Vec<(String, Vec<u8>)>;

/// 🧺️ The files of each document instance's open pick.
static RECEIVED: Mutex<std::collections::BTreeMap<u32, Files>> = Mutex::new(std::collections::BTreeMap::new());

fn received() -> std::sync::MutexGuard<'static, std::collections::BTreeMap<u32, Files>> {
    RECEIVED.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// 🗑️ Forgets the pick of `instance`: it was cancelled, failed or replaced.
pub fn discard(instance: u32) {
    received().remove(&instance);
}

/// 🗂️ Asks the host for files; `mode` is `open`, `add` or `image`.
pub fn request(args: &DslValue) -> Effect {
    let mode = string(args, "mode").unwrap_or("open");
    let mut kept = vec![("mode".to_string(), DslValue::String(mode.to_string()))];
    for key in ["id", "slot"] {
        kept.extend(string(args, key).map(|value| (key.to_string(), DslValue::String(value.to_string()))));
    }
    let image = mode == "image";
    Effect::RequestFileOpen { max_file_bytes: Some(MAXIMUM_FILE_BYTES as u32), req: RequestId(REQUEST), accept: if image { IMAGES } else { DOCUMENTS }.into(), read_as: Some("dataUrl".into()), import_action: "gltfImportFiles".into(), multiple: !image, args: Some(DslValue::object(kept)) }
}

fn bytes_of(payload: &str) -> Result<Vec<u8>, Fault> {
    match payload.strip_prefix("data:").and_then(|rest| rest.split_once(";base64,")) {
        Some((_, data)) => semio_framework_io_base64::base64_standard_decode(data).map_err(|_| refuse("the file is not valid base64")),
        None => Ok(payload.as_bytes().to_vec()),
    }
}

/// 📦️ Collects the files of one pick of `instance`; answers them all with the last one. A first file replaces the pick, a gap or an oversize ends it.
fn collect(args: &DslValue, instance: u32) -> Result<Option<Files>, Fault> {
    let index = number(args, "index").map_or(0, |index| index as usize);
    let total = number(args, "total").map_or(1, |total| total as usize);
    let mut pick = if index == 0 { Files::new() } else { received().remove(&instance).unwrap_or_default() };
    if index == 0 {
        discard(instance);
    }
    if pick.len() != index {
        return Err(refuse("the files of this pick are incomplete"));
    }
    let name = string(args, "name").unwrap_or("model.gltf").to_string();
    pick.push((name, bytes_of(string(args, "payload").ok_or_else(|| refuse("a file is required"))?)?));
    if pick.iter().map(|(_, bytes)| bytes.len()).sum::<usize>() > 4 * MAXIMUM_FILE_BYTES {
        return Err(refuse("the files are too large"));
    }
    if index + 1 >= total {
        return Ok(Some(pick));
    }
    received().insert(instance, pick);
    Ok(None)
}

/// 🧼️ The view of a replaced document: nothing hidden, folded, searched or chosen, the camera framing anew.
pub fn fresh_view() -> Vec<GltfViewConfigMutation> {
    vec![GltfViewConfigMutation::Hidden(Vec::new()), GltfViewConfigMutation::Collapsed(Vec::new()), GltfViewConfigMutation::Camera(Vec::new()), GltfViewConfigMutation::Query(String::new()), GltfViewConfigMutation::Variant(String::new())]
}

/// 📥️ Turns arrived files into mutations or a document load.
pub fn receive(args: &DslValue, snapshot: &GltfSnapshot, instance: u32) -> Result<Plan, Fault> {
    let Some(files) = collect(args, instance)? else { return Ok(Plan::default()) };
    if string(args, "mode") == Some("image") {
        let (name, bytes) = files.first().ok_or_else(|| refuse("a picture is required"))?;
        let id = string(args, "id").ok_or_else(|| refuse("a target is required"))?;
        if let Some(image) = entity_index(id, "image") {
            return Ok(Plan { mutations: composed(composite::replace_image(snapshot, image, bytes))?, ..Plan::default() });
        }
        let material = entity_index(id, "material").ok_or_else(|| refuse("a material id is required"))?;
        let slot = records::slot(string(args, "slot").unwrap_or("baseColor"))?;
        return Ok(Plan { mutations: composed(composite::add_image(snapshot, bytes, Some(name), Some((material, slot)), None))?, ..Plan::default() });
    }
    let source = scene_assembly::import_package(&files).map_err(|finding| refuse(finding.code))?;
    if string(args, "mode") == Some("add") {
        let mutations = composed(composite::append_snapshot(snapshot, &source))?;
        let roots = composite::created_roots(snapshot, &mutations);
        return Ok(Plan { mutations, select: Some(roots.into_iter().map(|node| entity_id("node", node)).collect()), ..Plan::default() });
    }
    let config = fresh_view();
    Ok(Plan { effects: vec![semio_s_artifact_stdio_contract::load_example_effect(&source, crate::editor::gltf::GLTF_ANY_DOCUMENT_SCHEMA)], config, select: Some(Vec::new()), ..Plan::default() })
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
