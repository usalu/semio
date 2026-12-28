//! 🪟️ The 3D viewport: the assembled scene as a world-3d surface whose geometry and images travel out of line, cached by content so edits resend none of them.

use super::config::GltfViewConfig;
use super::{cache, camera, entity_index, gizmo, text, view::hidden_of, DOMAIN, GRANULARITY};
use semio_plugin::{world3d_scene, world3d_selection_json, BuiltNode, PluginAssemblyError, SceneContent, UiAssemblyResult, ViewModel, WindowResourceRequests, WorldSunConfig};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::{self, GltfAssembly};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::{GltfDocument, GltfSnapshot};
use semio_ui_contract::SurfaceKind;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

const CACHE_BYTES: usize = 256 * 1024 * 1024;

#[derive(Default)]
struct Bodies {
    entries: BTreeMap<String, (String, Arc<str>)>,
    bytes: usize,
}

static BODIES: Mutex<Option<Bodies>> = Mutex::new(None);

type Bounds = ([f64; 3], [f64; 3]);

const FRAMES_KEPT: usize = 16;

/// 🖼️ The bounds each opened document was first framed with, per app instance and document stamp.
static FRAMES: Mutex<Vec<((u32, u32), Bounds)>> = Mutex::new(Vec::new());

/// 🪪️ A number that stays the same across edits of one document and differs between documents: the asset version, the first data bytes and the first accessor, none of which an edit of the editor changes.
pub fn document_stamp(snapshot: &GltfSnapshot) -> u32 {
    let head = snapshot.buffers.first().map_or(&[][..], |bytes| &bytes[..bytes.len().min(64)]);
    let first = snapshot.document.accessors.first().map_or_else(String::new, |accessor| format!("{}:{:?}:{:?}", accessor.count, accessor.min, accessor.max));
    snapshot.document.asset.version.bytes().chain(head.iter().copied()).chain(first.bytes()).fold(0x811c_9dc5_u32, |hash, byte| (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193))
}

/// 📌️ The first bounds seen for a document, so that editing it moves neither the camera nor the fit.
fn framed(instance: u32, stamp: u32, current: Option<Bounds>) -> Option<Bounds> {
    let mut kept = FRAMES.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some((_, bounds)) = kept.iter().find(|(key, _)| *key == (instance, stamp)) {
        return Some(*bounds);
    }
    let bounds = current?;
    if kept.len() == FRAMES_KEPT {
        kept.remove(0);
    }
    kept.push(((instance, stamp), bounds));
    Some(bounds)
}

/// 🔭️ The fit record: the host frames these bounds once per revision with its own aspect ratio.
pub fn fit_json(stamp: u32, bounds: Bounds) -> String {
    use semio_framework_value::{DslValue, ToValue};
    semio_framework_pack_json::to_json_string(&DslValue::object([
        ("enabled".to_string(), DslValue::Bool(true)),
        ("revision".to_string(), DslValue::float(f64::from(stamp))),
        ("padding".to_string(), DslValue::float(1.12)),
        ("boundsMin".to_string(), bounds.0.to_value()),
        ("boundsMax".to_string(), bounds.1.to_value()),
    ]))
}

/// 🎥️ The rig of the shown nodes: lights and cameras of hidden nodes leave it.
pub fn shown_rig(rig: &scene_assembly::GltfRig, hidden: &BTreeSet<usize>) -> scene_assembly::GltfRig {
    let mut rig = rig.clone();
    rig.lights.retain(|light| !hidden.contains(&light.node));
    rig.cameras.retain(|camera| !hidden.contains(&camera.node));
    rig
}

/// 🧲️ The selection lane, with the gizmo of the armed utility anchored at the movable selection.
pub fn selection_json(ids: &[String], hovered: Option<&str>, utility: Option<&str>, anchor: Option<[f64; 3]>) -> String {
    use semio_framework_value::{DslValue, ToValue};
    let base = world3d_selection_json("rectangle", ids, hovered);
    let (Some(mode @ ("move" | "rotate" | "scale")), Some(anchor)) = (utility, anchor) else { return base };
    let Ok(parsed) = semio_framework_pack_json::parse(&base, semio_framework_pack_json::JsonMemberPolicy::Reject) else { return base };
    let DslValue::Object(mut members) = semio_framework_pack_json::to_dsl_value(&parsed) else { return base };
    members.push(("transformMode".to_string(), DslValue::String(mode.to_string())));
    members.push(("gumballActive".to_string(), DslValue::Bool(true)));
    members.push(("gumballTarget".to_string(), anchor.to_value()));
    semio_framework_pack_json::to_json_string(&DslValue::Object(members))
}

/// 🗃️ Registers the body named `key` into `content`, building it only when no earlier render already did.
fn body(content: &mut SceneContent, key: &str, build: impl FnOnce() -> Option<String>) -> UiAssemblyResult<Option<String>> {
    let mut guard = BODIES.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let bodies = guard.get_or_insert_with(Bodies::default);
    if let Some((reference, value)) = bodies.entries.get(key) {
        content.insert_keyed(reference.clone(), value.clone())?;
        return Ok(Some(reference.clone()));
    }
    let Some(value) = build().filter(|value| !value.is_empty()) else { return Ok(None) };
    let value: Arc<str> = value.into();
    let reference = content.insert(value.clone())?;
    if bodies.bytes + value.len() > CACHE_BYTES {
        *bodies = Bodies::default();
    }
    bodies.bytes += value.len();
    bodies.entries.insert(key.to_string(), (reference.clone(), value));
    Ok(Some(reference))
}

/// 🙈️ Hidden nodes with all their descendants.
pub fn concealed(document: &GltfDocument, hidden: &[u32]) -> BTreeSet<usize> {
    let mut concealed = BTreeSet::new();
    let mut pending: Vec<usize> = hidden.iter().map(|index| *index as usize).collect();
    while let Some(index) = pending.pop() {
        if let Some(node) = document.nodes.get(index) {
            if concealed.insert(index) {
                pending.extend(node.children.iter().copied());
            }
        }
    }
    concealed
}

/// 🧊️ The meshes lane with content references and the instances lane of the shown nodes.
pub fn scene_lanes(snapshot: &GltfSnapshot, assembly: &GltfAssembly, hidden: &BTreeSet<usize>, content: &mut SceneContent) -> UiAssemblyResult<(String, String)> {
    use semio_framework_value::{DslValue, ToValue};
    let string = |value: &str| DslValue::String(value.to_string());
    let mut meshes = Vec::with_capacity(assembly.meshes.len() + assembly.images.len());
    for mesh in &assembly.meshes {
        let Some(reference) = body(content, &mesh.key, || scene_assembly::mesh_body_json(snapshot, mesh.mesh, mesh.primitive))? else { continue };
        meshes.push(DslValue::object([("id".to_string(), string(&mesh.id)), ("content".to_string(), DslValue::String(reference)), ("mode".to_string(), string(mesh.mode.as_str())), ("material".to_string(), mesh.material.to_value())]));
    }
    for image in &assembly.images {
        let Some(reference) = body(content, &image.key, || scene_assembly::image_body_json(snapshot, image.image))? else { continue };
        meshes.push(DslValue::object([("id".to_string(), string(&image.id)), ("content".to_string(), DslValue::String(reference))]));
    }
    let instances = assembly.instances.iter().filter(|instance| !hidden.contains(&instance.node)).map(|instance| {
        DslValue::object([
            ("id".to_string(), string(&instance.id)),
            ("meshId".to_string(), string(&instance.mesh_id)),
            ("interactionId".to_string(), string(&instance.interaction_id)),
            ("interactionGranularityId".to_string(), string(GRANULARITY)),
            ("matrix".to_string(), instance.matrix.to_value()),
            ("label".to_string(), string(&instance.name)),
        ])
    }).collect();
    Ok((semio_framework_pack_json::to_json_string(&DslValue::Array(meshes)), semio_framework_pack_json::to_json_string(&DslValue::Array(instances))))
}

fn or_default<'a>(value: &'a str, default: &'a str) -> &'a str {
    if value.is_empty() { default } else { value }
}

/// 🌤️ The view options lane.
pub fn environment_json(config: &GltfViewConfig) -> String {
    use semio_framework_value::DslValue;
    let mut members = vec![
        ("lighting".to_string(), DslValue::String(or_default(&config.lighting, "studio").to_string())),
        ("exposure".to_string(), DslValue::float(if config.exposure > 0.0 { config.exposure } else { 1.0 })),
        ("toneMapping".to_string(), DslValue::String(or_default(&config.tone_mapping, "neutral").to_string())),
        ("shading".to_string(), DslValue::String(or_default(&config.shading, "material").to_string())),
        ("grid".to_string(), DslValue::Bool(!config.grid_off)),
    ];
    if !config.variant.is_empty() {
        members.push(("variant".to_string(), DslValue::String(config.variant.clone())));
    }
    if let Ok(request) = semio_framework_pack_json::parse(&config.picture, semio_framework_pack_json::JsonMemberPolicy::Reject) {
        members.push(("pictureRequest".to_string(), semio_framework_pack_json::to_dsl_value(&request)));
    }
    semio_framework_pack_json::to_json_string(&DslValue::Object(members))
}

/// 📦️ The bounds the camera frames: the assembly's, else a unit box at the origin.
pub fn bounds(assembly: &GltfAssembly) -> ([f64; 3], [f64; 3]) {
    assembly.bounds.unwrap_or(([-1.0; 3], [1.0; 3]))
}

/// 🖼️ The window body: the scene, or a hint when nothing is open. `utility` arms the gizmo of the editor; the viewer passes none.
#[expect(clippy::too_many_arguments, reason = "one render: the document, its view and the window it is drawn in")]
pub fn render(snapshot: &GltfSnapshot, revision: Option<cache::Revision>, config: &GltfViewConfig, selected: &[String], hovered: Option<&str>, utility: Option<&str>, view: &ViewModel, surface_id: &str, body_key: &str) -> UiAssemblyResult<BuiltNode> {
    let locale = view.locale;
    if snapshot.document.nodes.is_empty() && snapshot.document.meshes.is_empty() {
        let hint = text(locale, "Nothing to show yet. Open a file or choose an example.", "Noch nichts zu sehen. Öffnen Sie eine Datei oder wählen Sie ein Beispiel.");
        return semio_plugin::built_text_node(semio_ui_locale::Label::data(hint.to_string())).map_err(|_| PluginAssemblyError::new("ui.fixed-capacity", "gltf empty viewport hint"));
    }
    let assembly = cache::assembly(snapshot, revision);
    let hidden = concealed(&snapshot.document, &hidden_of(config, snapshot.document.nodes.len()));
    let lanes = cache::lanes(revision, &hidden, || {
        let mut content = SceneContent::default();
        let (meshes, instances) = scene_lanes(snapshot, &assembly, &hidden, &mut content)?;
        Ok::<_, PluginAssemblyError>(cache::Lanes { meshes, instances, rig: scene_assembly::rig_json(&shown_rig(&assembly.rig, &hidden)), content })
    })?;
    let ids: Vec<String> = selected.iter().filter(|id| entity_index(id, "node").is_some()).cloned().collect();
    let stamp = document_stamp(snapshot);
    let frame = framed(revision.map_or(0, |revision| revision.0), stamp, assembly.bounds);
    let own = config.camera.len() == 7;
    let eye = if own { config.camera.clone() } else { camera::framing(frame.unwrap_or_else(|| bounds(&assembly)), camera::preset_direction("")) };
    let selection = selection_json(&ids, hovered, utility, gizmo::anchor(&snapshot.document, &ids, &hidden));
    let mut scene = world3d_scene(camera::camera_json(&eye), lanes.meshes.clone(), lanes.instances.clone(), selection, &WorldSunConfig::default());
    scene.fit_json = frame.filter(|_| !own).map(|bounds| fit_json(stamp, bounds));
    scene.environment_json = Some(environment_json(config));
    scene.rig_json = Some(lanes.rig.clone());
    scene.domain_id = Some(DOMAIN.into());
    scene.domain_granularity_id = Some(GRANULARITY.into());
    let name = text(locale, "3D view", "3D-Ansicht");
    match WindowResourceRequests::scene(view, body_key) {
        Some(requests) => {
            let pages = semio_plugin::prepare_scene_pages_with_content(surface_id, scene, lanes.content.clone(), requests.window_id)?;
            semio_plugin::scene_surface_from_pages(surface_id, SurfaceKind::World3d, &pages, name, None, &requests)
        }
        None => semio_plugin::scene_surface(surface_id, SurfaceKind::World3d, &scene, name, None),
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
