//! 🪟️ The 3D viewport: the assembled scene as a world-3d surface whose geometry and images travel out of line, cached by content so edits resend none of them.

use super::config::GltfViewConfig;
use super::{cache, camera, entity_id, entity_index, gizmo, lineage, text, view::{concealed_of, preview_scene, selected_variant}, DOMAIN, GRANULARITY};
use semio_plugin::{world3d_scene, world3d_selection_json, BuiltNode, PluginAssemblyError, SceneContent, UiAssemblyResult, ViewModel, WindowResourceRequests, WorldSunConfig};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::{self, GltfAssembly};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::{GltfDocument, GltfSnapshot};
use semio_ui_contract::SurfaceKind;
use semio_ui_locale::Locale;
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

/// 🖼️ The first bounds of each open document and app instance.
static FRAMES: Mutex<Vec<((u32, String, u64), Bounds)>> = Mutex::new(Vec::new());

/// 🪪️ A stable fit revision derived from the host document identity.
pub fn document_stamp(document_id: &str, epoch: u64) -> u64 {
    document_id.bytes().chain(epoch.to_le_bytes()).fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3)) & ((1_u64 << 53) - 1)
}

/// 📌️ The first bounds seen for an open document.
fn framed(instance: u32, document_id: &str, epoch: u64, current: Option<Bounds>) -> Option<Bounds> {
    let mut kept = FRAMES.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some((_, bounds)) = kept.iter().find(|(key, _)| key.0 == instance && key.1 == document_id && key.2 == epoch) {
        return Some(*bounds);
    }
    let bounds = current?;
    if kept.len() == FRAMES_KEPT {
        kept.remove(0);
    }
    kept.push(((instance, document_id.to_string(), epoch), bounds));
    Some(bounds)
}

/// 📂️ The bounds the current view was opened with.
fn opened_frame(config: &GltfViewConfig) -> Option<Bounds> {
    let [epoch, x0, y0, z0, x1, y1, z1] = *<&[f64; 7]>::try_from(config.frame.as_slice()).ok()?;
    (epoch == config.frame_epoch).then_some(([x0, y0, z0], [x1, y1, z1]))
}

/// 🔭️ The fit record: the host frames these bounds once per revision with its own aspect ratio.
pub fn fit_json(stamp: u64, bounds: Bounds) -> String {
    use semio_framework_value::{DslValue, ToValue};
    semio_framework_pack_json::to_json_string(&DslValue::object([
        ("enabled".to_string(), DslValue::Bool(true)),
        ("revision".to_string(), DslValue::float(stamp as f64)),
        ("padding".to_string(), DslValue::float(1.12)),
        ("boundsMin".to_string(), bounds.0.to_value()),
        ("boundsMax".to_string(), bounds.1.to_value()),
    ]))
}

/// 🎥️ Projects the draw records, lights and cameras of the shown nodes.
pub fn shown_rig(rig: &scene_assembly::GltfRig, hidden: &BTreeSet<usize>) -> scene_assembly::GltfRig {
    let mut rig = rig.clone();
    rig.lights.retain(|light| !hidden.contains(&light.node));
    rig.cameras.retain(|camera| !hidden.contains(&camera.node));
    rig.bindings.retain(|binding| !hidden.contains(&binding.node));
    rig.instance_offsets.retain(|offset| !hidden.contains(&offset.node));
    rig
}

/// 🎥️ Uses the document's node identities for camera mounts, while retaining positional node links for rendering.
fn identify_cameras(rig: &mut scene_assembly::GltfRig, body: &str) {
    let Some(ids) = lineage::published_ids(body, rig.nodes.len()) else { return };
    let mut keys = BTreeSet::new();
    if !rig.cameras.iter().all(|camera| ids.get(camera.node).is_some_and(|id| keys.insert(*id))) {
        return;
    }
    for camera in &mut rig.cameras {
        camera.id = format!("camera-lineage-{}", ids[camera.node]);
    }
}

/// 🎞️ Uses animation lineage for playback even when malformed or out-of-scene clips leave holes in the rig.
fn identify_clips(rig: &mut scene_assembly::GltfRig, count: usize, body: &str) {
    let Some(ids) = lineage::published_ids(body, count) else { return };
    let mut keys = BTreeSet::new();
    let identify = |clip: &scene_assembly::GltfRigClip| {
        let id = *ids.get(entity_index(&clip.id, "animation")?)?;
        keys.insert(id).then_some(id)
    };
    let Some(clips): Option<Vec<_>> = rig.clips.iter().map(identify).collect() else { return };
    for (clip, id) in rig.clips.iter_mut().zip(clips) {
        clip.id = format!("animation-lineage-{id}");
    }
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

/// 🈳️ The hint of a view that draws nothing: what is missing and, in an editor, how to start.
pub fn empty_state(assembly: &GltfAssembly, hidden: &BTreeSet<usize>, editable: bool, locale: Locale) -> Option<semio_framework_value::DslValue> {
    use semio_framework_value::DslValue;
    if assembly.instances.iter().any(|instance| !hidden.contains(&instance.node)) {
        return None;
    }
    let everything_hidden = !assembly.instances.is_empty();
    let message = if everything_hidden { text(locale, "Everything is hidden.", "Alles ist ausgeblendet.") } else { text(locale, "Nothing to show yet.", "Noch nichts zu sehen.") };
    let start = |action: &str, label: &str, args: Option<(&str, &str)>| {
        let string = |value: &str| DslValue::String(value.to_string());
        let mut members = vec![("action".to_string(), string(action)), ("label".to_string(), string(label))];
        if let Some((name, value)) = args {
            members.push(("args".to_string(), DslValue::object([(name.to_string(), string(value))])));
        }
        DslValue::Object(members)
    };
    let actions = match (editable, everything_hidden) {
        (false, _) => Vec::new(),
        (true, true) => vec![start("gltfShowAll", text(locale, "Show all", "Alles einblenden"), None)],
        (true, false) => vec![
            start("gltfAddShape", text(locale, "Add box", "Quader hinzufügen"), Some(("shape", "box"))),
            start("gltfOpenFiles", text(locale, "Open files", "Dateien öffnen"), Some(("mode", "open"))),
            start("loadExample", text(locale, "Load example", "Beispiel laden"), None),
        ],
    };
    Some(DslValue::object([("message".to_string(), DslValue::String(message.to_string())), ("actions".to_string(), DslValue::Array(actions))]))
}

/// 🫙️ The selection lane with `empty` as its `emptyState`.
pub fn with_empty_state(selection: String, empty: Option<semio_framework_value::DslValue>) -> String {
    let (Some(empty), Some(open)) = (empty, selection.strip_suffix('}')) else { return selection };
    format!("{open},\"emptyState\":{}}}", semio_framework_pack_json::to_json_string(&empty))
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
fn environment_json(config: &GltfViewConfig, document: &GltfDocument, document_id: Option<&str>) -> String {
    use semio_framework_value::DslValue;
    let mut members = vec![
        ("lighting".to_string(), DslValue::String(or_default(&config.lighting, "studio").to_string())),
        ("exposure".to_string(), DslValue::float(if config.exposure > 0.0 { config.exposure } else { 1.0 })),
        ("toneMapping".to_string(), DslValue::String(or_default(&config.tone_mapping, "neutral").to_string())),
        ("shading".to_string(), DslValue::String(or_default(&config.shading, "material").to_string())),
        ("grid".to_string(), DslValue::Bool(!config.grid_off)),
        ("playbackOwner".to_string(), DslValue::String(format!("{}:{}", document_id.unwrap_or_default(), config.playback_epoch))),
    ];
    if let Some(index) = selected_variant(document, &config.variant) {
        members.push(("variant".to_string(), DslValue::String(entity_id("variant", index))));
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

/// 🖼️ The window body: the scene, which shows its grid when nothing is open. `utility` arms the gizmo of the editor; the viewer passes none.
#[expect(clippy::too_many_arguments, reason = "one render: the document, its view and the window it is drawn in")]
pub fn render(snapshot: &GltfSnapshot, revision: Option<cache::Revision>, document_id: Option<&str>, config: &GltfViewConfig, selected: &[String], hovered: Option<&str>, utility: Option<&str>, editable: bool, view: &ViewModel, surface_id: &str, body_key: &str) -> UiAssemblyResult<BuiltNode> {
    let locale = view.locale;
    let scene_index = (!editable).then(|| preview_scene(&snapshot.document, config, document_id.unwrap_or_default())).flatten()
        .or_else(|| scene_assembly::shown_scene(&snapshot.document));
    let assembly = cache::assembly(snapshot, revision, scene_index);
    let hidden = concealed_of(config, &snapshot.document, document_id.unwrap_or_default());
    let camera_lineage = document_id.filter(|_| !assembly.rig.cameras.is_empty()).map(|id| lineage::entry(&config.nodes, id).unwrap_or_default());
    let clip_lineage = document_id.filter(|_| !assembly.rig.clips.is_empty()).map(|id| lineage::entry(&config.animations, id).unwrap_or_default());
    let lanes = cache::lanes(revision, scene_index, &hidden, (camera_lineage, clip_lineage), || {
        let mut content = SceneContent::default();
        let (meshes, instances) = scene_lanes(snapshot, &assembly, &hidden, &mut content)?;
        let mut rig = shown_rig(&assembly.rig, &hidden);
        if let Some(body) = camera_lineage { identify_cameras(&mut rig, body); }
        if let Some(body) = clip_lineage { identify_clips(&mut rig, snapshot.document.animations.len(), body); }
        Ok::<_, PluginAssemblyError>(cache::Lanes { meshes, instances, rig: scene_assembly::rig_json(&rig), content })
    })?;
    let ids: Vec<String> = selected.iter().filter(|id| entity_index(id, "node").is_some()).cloned().collect();
    let epoch = config.frame_epoch as u64;
    let frame = opened_frame(config).or_else(|| document_id.and_then(|id| framed(revision.map_or(0, |revision| revision.0), id, epoch, assembly.bounds))).or(assembly.bounds);
    let own = config.camera.len() >= 7;
    let eye = if own { config.camera.clone() } else { camera::framing(frame.unwrap_or_else(|| bounds(&assembly)), camera::preset_direction("")) };
    let selection = with_empty_state(selection_json(&ids, hovered, utility, gizmo::anchor(&snapshot.document, &ids, &hidden)), empty_state(&assembly, &hidden, editable, locale));
    let mut scene = world3d_scene(camera::camera_json(&eye, &config.projection), lanes.meshes.clone(), lanes.instances.clone(), selection, &WorldSunConfig::default());
    let unscaled = own && config.projection == "orthographic" && !config.camera.get(7).is_some_and(|zoom| *zoom > 0.0);
    let fitted = if unscaled { Some(camera::framed_bounds(&config.camera)) } else { frame.filter(|_| !own) };
    scene.fit_json = document_id.and_then(|id| fitted.map(|bounds| fit_json(document_stamp(id, epoch), bounds)));
    scene.environment_json = Some(environment_json(config, &snapshot.document, document_id));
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

/// ⚠️ Shows the affected document's warning and explicit copy-export actions beside the viewport.
pub fn opaque_glb_export_controls(surface: semio_plugin::BuiltNode, locale: semio_ui_locale::Locale, controller: &'static str) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    use super::panels::label;
    use semio_plugin::{ActionFactory, ui_assembly_error};
    use semio_ui_contract::{self as ui, Buildable, HasBase, HasChildren, HasStackLayout};
    use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::opaque_glb_chunks_finding;

    let fault = || ui_assembly_error("gltf-opaque-copy-controls");
    let finding = opaque_glb_chunks_finding();
    let message = finding.message.resolve(semio_ui_locale::Terminology::Native, locale);
    let warning = ui::text(label(message)?).tone(ui::Tone::Warning).emphasize(true).live(ui::Liveness::Polite)
        .try_id("gltf-opaque-copy-warning").map_err(|_| fault())?
        .try_build().map_err(|_| fault())?;
    let button = |format: &str, english: &'static str, german: &'static str| -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
        let mut map = ui::UiMapBuilder::try_new().ok_or_else(fault)?;
        let value = ui::UiText::try_from_str(format).ok_or_else(fault)?;
        map.push("format".into(), ui::UiValue::Text(value)).map_err(|_| fault())?;
        let (action, args) = ActionFactory::new(controller).action("gltfExportCopy", Some(ui::UiValue::Map(map.finish())))?;
        ui::button(label(semio_plugin::surface_name(locale, english, german))?)
            .try_id(format!("gltf-opaque-copy-{format}")).map_err(|_| fault())?
            .try_on_with(ui::Trigger::Activate, action, args.ok_or_else(fault)?).map_err(|_| fault())?
            .try_build().map_err(|_| fault())
    };
    let copies = ui::row().wrap(true).try_id("gltf-opaque-copy-actions").map_err(|_| fault())?
        .try_children([
            button("glb", "Export GLB copy", "GLB-Kopie exportieren")?,
            button("gltf", "Export glTF copy", "glTF-Kopie exportieren")?,
        ]).map_err(|_| fault())?.try_build().map_err(|_| fault())?;
    ui::column().grow(true).try_id("gltf-opaque-document").map_err(|_| fault())?
        .try_children([warning, copies, surface]).map_err(|_| fault())?
        .try_build().map_err(|_| fault())
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
