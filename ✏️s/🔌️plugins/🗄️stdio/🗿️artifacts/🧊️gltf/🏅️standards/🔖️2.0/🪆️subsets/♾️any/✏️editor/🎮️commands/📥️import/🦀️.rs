//! 📥️ Opening files: the picker request and what arrives from it. `.glb`, `.gltf` with its `.bin` and images, or a `.zip` replace the document or join it; a picture fills a texture slot or replaces an image.

use crate::viewer::gltf::surface::faults::{refuse, refuse_with};
use super::{extensions, records, string, number, Fault, Plan};
use crate::viewer::gltf::surface::config::{GltfViewConfig, GltfViewConfigMutation};
use crate::viewer::gltf::surface::{entity_id, entity_index};
use semio_framework_io_base64::{decode_data_url_or_text_controlled, PayloadDecodeError, base64_standard_encode};
use semio_framework_value::DslValue;
use semio_plugin::{AppOperationContext, Effect, RequestId};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSnapshot;
use semio_s_artifact_stdio_gltf_mutations::standards::v2_0::subsets::any::schema::mutations::composite;
use semio_ui_locale::{Locale, LocalizedLabel, Terminology};
use std::sync::Mutex;

/// 📏️ The largest file a person can open, in bytes.
pub const MAXIMUM_FILE_BYTES: usize = 64 * 1024 * 1024;
const MAXIMUM_PICK_BYTES: usize = 4 * MAXIMUM_FILE_BYTES;
const REQUEST: u64 = 0x676c_7466;
const IMAGES: &str = "image/png,image/jpeg,image/webp,.png,.jpg,.jpeg,.webp";
/// 📎️ Primary document and companion extensions admitted by the chooser and the file-drop port.
pub(crate) const DOCUMENT_EXTENSIONS: &[&str] = &[".glb", ".gltf", ".zip", ".bin", ".png", ".jpg", ".jpeg", ".webp", ".ktx2"];
const DOCUMENT_MEDIA_TYPES: &str = "model/gltf-binary,model/gltf+json,application/zip,image/ktx2";

type Files = Vec<(String, Vec<u8>)>;

struct Pick { files: Files, bytes: usize, total: usize, target: [Option<String>; 3] }
#[derive(Default)]
struct PickState { lifecycle: semio_framework::kernel::PickLifecycle, scoped: bool, complete: bool, pick: Option<Pick> }

/// 🧺️ The files and lifecycle of each document instance’s open pick.
static RECEIVED: Mutex<std::collections::BTreeMap<u32, PickState>> = Mutex::new(std::collections::BTreeMap::new());

fn received() -> std::sync::MutexGuard<'static, std::collections::BTreeMap<u32, PickState>> {
    RECEIVED.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// 🟢️ Admits a new owner-ordered pick and retires its predecessor.
pub fn begin_pick(instance: u32, sequence: &str) -> bool {
    let mut states = received();
    let state = states.entry(instance).or_default();
    if !state.lifecycle.apply("begin", sequence) { return false; }
    state.scoped = true;
    state.complete = false;
    let replaced = state.pick.take();
    drop(states);
    drop(replaced);
    true
}

/// 🏁️ Retires only the matching active pick.
pub fn retire_pick(instance: u32, sequence: &str, kind: &str) -> bool {
    let mut states = received();
    let Some(state) = states.get_mut(&instance) else { return false };
    if !matches!(kind, "finish" | "abort") || (kind == "finish" && !state.complete) || !state.lifecycle.apply(kind, sequence) { return false; }
    state.complete = false;
    let retired = state.pick.take();
    drop(states);
    drop(retired);
    true
}

/// 🗑️ Forgets an unscoped pick when its host cancels it.
pub fn discard(instance: u32) {
    let mut states = received();
    let retired = if states.get(&instance).is_some_and(|state| !state.scoped) { states.remove(&instance) } else { None };
    drop(states);
    drop(retired);
}

/// 🗂️ Asks the host for files; `mode` is `open`, `add` or `image`.
pub fn request(args: &DslValue, operation: Option<&AppOperationContext>) -> Effect {
    let mode = string(args, "mode").unwrap_or("open");
    let mut kept = vec![("mode".to_string(), DslValue::String(mode.to_string()))];
    for key in ["id", "slot"] {
        kept.extend(string(args, key).map(|value| (key.to_string(), DslValue::String(value.to_string()))));
    }
    let image = mode == "image";
    if let Some(operation) = operation.filter(|_| image) {
        kept.push(("imageDocument".into(), DslValue::String(operation.parent_document_id.clone())));
        kept.push(("imageRevision".into(), DslValue::String(base64_standard_encode(&operation.canonical_base_revision))));
    }
    let accept = if image { IMAGES.into() } else { format!("{},{DOCUMENT_MEDIA_TYPES}", DOCUMENT_EXTENSIONS.join(",")) };
    Effect::RequestFileOpen { max_file_bytes: Some(MAXIMUM_FILE_BYTES as u32), req: RequestId(REQUEST), accept, read_as: Some("dataUrl".into()), import_action: "gltfImportFiles".into(), multiple: !image, args: Some(DslValue::object(kept)) }
}

/// 🔐️ Verifies the picture destination at the operation that will plan the edit, before decoding the file.
pub fn verify_picture_owner(args: &DslValue, operation: Option<&AppOperationContext>) -> Result<(), Fault> {
    if string(args, "mode") != Some("image") { return Ok(()); }
    let document = string(args, "imageDocument");
    let revision = string(args, "imageRevision");
    match (operation, document, revision) {
        (None, None, None) => Ok(()),
        (Some(operation), Some(document), Some(revision))
            if document == operation.parent_document_id && revision == base64_standard_encode(&operation.canonical_base_revision) => Ok(()),
        _ => Err(refuse("the picture target changed during import")),
    }
}

/// 🏷️ The refusal `key` naming the file it is about.
fn named(key: &str, file: &str) -> Fault {
    refuse_with(key, &[("file", file, file)])
}

/// 💬️ The refusal `key` naming the file it is about and the reason in both languages.
fn explained(key: &str, file: &str, reason: &LocalizedLabel) -> Fault {
    refuse_with(key, &[("file", file, file), ("reason", reason.resolve(Terminology::Native, Locale::En), reason.resolve(Terminology::Native, Locale::De))])
}

fn bytes_of_controlled(name: &str, payload: &str, remaining: usize, keep_going: &mut dyn FnMut() -> bool) -> Result<Vec<u8>, Fault> {
    decode_data_url_or_text_controlled(payload, MAXIMUM_FILE_BYTES, remaining, keep_going).map_err(|error| named(match error {
        PayloadDecodeError::Invalid => "the file is not valid base64",
        PayloadDecodeError::FileLimit => "the file is too large",
        PayloadDecodeError::AggregateLimit => "the files are too large",
        PayloadDecodeError::Allocation if payload.starts_with("data:") => "the file is not valid base64",
        PayloadDecodeError::Allocation => "the file is too large",
        PayloadDecodeError::Cancelled => "the file import was cancelled",
    }, name))
}

#[cfg(test)]
fn bytes_of(name: &str, payload: &str, remaining: usize) -> Result<Vec<u8>, Fault> {
    bytes_of_controlled(name, payload, remaining, &mut || true)
}

/// 📦️ Collects one complete, consistent pick for a document instance.
fn collect_controlled(args: &DslValue, instance: u32, keep_going: &mut dyn FnMut() -> bool) -> Result<Option<Files>, Fault> {
    let sequence = string(args, "pickSequence");
    let name = string(args, "name").unwrap_or("model.gltf").to_string();
    let count = |key, default| -> Result<usize, Fault> {
        let value = match args.get(key) { None => default, Some(_) => number(args, key).ok_or_else(|| named("the file count is invalid", &name))? };
        if !value.is_finite() || value < 0.0 || value.fract() != 0.0 || value > 4096.0 { return Err(named("the file count is invalid", &name)); }
        Ok(value as usize)
    };
    let index = count("index", 0.0)?;
    let total = count("total", 1.0)?;
    let target = ["mode", "id", "slot"].map(|key| string(args, key).map(str::to_string));
    if total == 0 || index >= total { return Err(named("the file count is invalid", &name)); }
    let previous_bytes = |state: &mut PickState| {
        if state.scoped && (state.complete || !sequence.is_some_and(|sequence| state.lifecycle.apply("file", sequence))) { return Err(named("the file belongs to an inactive pick", &name)); }
        if !state.scoped && sequence.is_some() { return Err(named("the file belongs to an inactive pick", &name)); }
        match (index, &state.pick) {
            (0, Some(_)) if state.scoped => Err(named("the file was already received", &name)),
            (0, _) => Ok(0),
            (_, Some(pick)) if pick.files.len() == index && pick.total == total && pick.target == target => Ok(pick.bytes),
            _ => Err(named("the files of this pick are incomplete", &name)),
        }
    };
    let staged = previous_bytes(received().get_mut(&instance).unwrap_or(&mut PickState::default()))?;
    let bytes = bytes_of_controlled(&name, string(args, "payload").ok_or_else(|| named("a file is required", &name))?, MAXIMUM_PICK_BYTES - staged, keep_going)?;
    if !keep_going() { return Err(named("the file import was cancelled", &name)); }
    let mut states = received();
    if !keep_going() { return Err(named("the file import was cancelled", &name)); }
    let state = states.entry(instance).or_default();
    let size = previous_bytes(state)?.checked_add(bytes.len()).filter(|size| *size <= MAXIMUM_PICK_BYTES).ok_or_else(|| named("the files are too large", &name))?;
    let prior = state.pick.take();
    let (mut pick, replaced) = if index == 0 {
        (Pick { files: Vec::new(), bytes: 0, total, target }, prior)
    } else {
        (prior.ok_or_else(|| named("the files of this pick are incomplete", &name))?, None)
    };
    pick.bytes = size;
    pick.files.push((name.clone(), bytes));
    let completed = if index + 1 == total {
        if state.scoped { state.complete = true; } else { states.remove(&instance); }
        Some(pick.files)
    } else {
        state.pick = Some(pick);
        None
    };
    drop(states);
    drop(replaced);
    Ok(completed)
}

#[cfg(test)]
fn collect(args: &DslValue, instance: u32) -> Result<Option<Files>, Fault> {
    collect_controlled(args, instance, &mut || true)
}

/// 🧼️ The view of a replaced document: nothing hidden, folded, searched or chosen, the camera framing anew.
pub fn fresh_view(config: Option<&GltfViewConfig>, document_id: &str, opened: Option<&GltfSnapshot>) -> Vec<GltfViewConfigMutation> {
    let forget = crate::viewer::gltf::surface::view::forget_document;
    let (hidden, collapsed, isolated, nodes) = config.map(|config| (forget(&config.hidden, document_id), forget(&config.collapsed, document_id), forget(&config.isolated, document_id), forget(&config.nodes, document_id))).unwrap_or_default();
    let mut changes = vec![GltfViewConfigMutation::Hidden(hidden), GltfViewConfigMutation::Collapsed(collapsed), GltfViewConfigMutation::Camera(Vec::new()), GltfViewConfigMutation::Query(String::new()), GltfViewConfigMutation::Variant(String::new()), GltfViewConfigMutation::VariantPage(0), GltfViewConfigMutation::Isolated(isolated), GltfViewConfigMutation::Nodes(nodes)];
    if let Some(config) = config {
        if crate::viewer::gltf::surface::lineage::entry(&config.animations, document_id).is_some() {
            changes.push(GltfViewConfigMutation::Animations(forget(&config.animations, document_id)));
        }
        if crate::viewer::gltf::surface::lineage::entry(&config.preview_scenes, document_id).is_some() {
            changes.push(GltfViewConfigMutation::PreviewScenes(forget(&config.preview_scenes, document_id)));
        }
        let epoch = config.frame_epoch + 1.0;
        let bounds = opened.and_then(|opened| scene_assembly::bounds(opened, None));
        let frame = bounds.map_or_else(Vec::new, |(min, max)| [epoch].into_iter().chain(min).chain(max).collect());
        changes.extend([GltfViewConfigMutation::FrameEpoch(epoch), GltfViewConfigMutation::Frame(frame), GltfViewConfigMutation::PlaybackEpoch(config.playback_epoch.wrapping_add(1))]);
    }
    changes
}

/// 🧩️ Refuses a package whose buffers did not all arrive, naming the data file that is missing.
fn complete(source: &GltfSnapshot, names: &str) -> Result<(), Fault> {
    use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::export::is_absent_required_meshopt_fallback;
    let missing = source.document.buffers.iter().enumerate().find(|(index, declared)| {
        source.buffers.get(*index).is_none_or(|bytes| bytes.len() < declared.byte_length)
            && !is_absent_required_meshopt_fallback(source, *index)
    });
    match missing.map(|(_, declared)| declared.uri.as_deref()) {
        None => Ok(()),
        Some(Some(uri)) => Err(refuse_with("a data file is missing", &[("file", names, names), ("resource", uri, uri)])),
        Some(None) => Err(named("the binary data is missing", names)),
    }
}

/// 📥️ Turns arrived files into mutations or a document load.
pub fn receive(args: &DslValue, snapshot: &GltfSnapshot, instance: u32, config: &GltfViewConfig, document_id: &str) -> Result<Plan, Fault> {
    receive_controlled(args, snapshot, instance, config, document_id, &mut || true)
}

/// 🛑️ Plans a file import while observing the original job's cancellation.
pub fn receive_controlled(args: &DslValue, snapshot: &GltfSnapshot, instance: u32, config: &GltfViewConfig, document_id: &str, keep_going: &mut dyn FnMut() -> bool) -> Result<Plan, Fault> {
    let Some(files) = collect_controlled(args, instance, keep_going)? else { return Ok(Plan::default()) };
    if !keep_going() { return Err(refuse("the file import was cancelled")); }
    if string(args, "mode") == Some("image") {
        let (name, bytes) = files.first().ok_or_else(|| refuse("a picture is required"))?;
        let id = string(args, "id").ok_or_else(|| refuse("a target is required"))?;
        if let Some(image) = entity_index(id, "image") {
            return Ok(Plan { mutations: composite::replace_image(snapshot, image, bytes).map_err(|error| explained("the picture cannot be used", name, &error.message))?, ..Plan::default() });
        }
        let material = entity_index(id, "material").ok_or_else(|| refuse("a material id is required"))?;
        let slot = string(args, "slot").unwrap_or("baseColor");
        let core = records::slot(slot).ok();
        let mut mutations = composite::add_image(snapshot, bytes, Some(name), core.map(|slot| (material, slot)), None).map_err(|error| explained("the picture cannot be used", name, &error.message))?;
        if core.is_none() {
            let current = snapshot.document.materials.get(material).ok_or_else(|| refuse("a material id is required"))?;
            let texture = snapshot.document.textures.len();
            let info = match extensions::slot_info(current, slot) {
                Some(info) => extensions::SlotInfo { index: texture, ..info },
                None => extensions::SlotInfo { index: texture, tex_coord: 0, extensions: None, scale: 1.0 },
            };
            mutations.extend(extensions::bind_slot(&snapshot.document, material, slot, Some(info))?);
        }
        return Ok(Plan { mutations, ..Plan::default() });
    }
    let names = files.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>().join(", ");
    let source = scene_assembly::import_package(files).map_err(|finding| explained(finding.code, if finding.pointer.is_empty() { &names } else { &finding.pointer }, &finding.message))?;
    complete(&source, &names)?;
    if string(args, "mode") == Some("add") {
        let mutations = composite::append_snapshot(snapshot, &source).map_err(|error| explained("the file cannot be added", &names, &error.message))?;
        let roots = composite::created_roots(snapshot, &mutations);
        return Ok(Plan { mutations, select: Some(roots.into_iter().map(|node| entity_id("node", node)).collect()), ..Plan::default() });
    }
    let config = fresh_view(Some(config), document_id, Some(&source));
    Ok(Plan { effects: vec![semio_s_artifact_stdio_contract::load_example_effect(&source, crate::editor::gltf::GLTF_ANY_DOCUMENT_SCHEMA)], config, select: Some(Vec::new()), ..Plan::default() })
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
