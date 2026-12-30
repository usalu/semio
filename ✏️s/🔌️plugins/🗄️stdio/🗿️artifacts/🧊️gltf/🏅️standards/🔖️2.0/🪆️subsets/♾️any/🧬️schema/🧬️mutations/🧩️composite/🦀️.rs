//! 🧩️ Composite glTF actions: each is a pure function that answers the mutations of ONE undo step, to be applied in order.
//! New records are always appended at the end of their collection, so no existing index moves before a deletion; deletions
//! run from the highest index down.

use crate::standards::v2_0::subsets::any::schema::mutations as kinds;
use crate::standards::v2_0::subsets::any::schema::mutations::GltfMutation;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::b64_encode;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::shown_scene;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::*;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSnapshot;
use semio_ui_locale::LocalizedLabel;
use std::collections::BTreeSet;

#[cfg(any(test, feature = "testing"))]
#[path = "image-compatibility.rs"]
mod image_compatibility;
#[cfg(any(test, feature = "testing"))]
pub use image_compatibility::{ImageCompatibility,ImageCompatibilityStep};
#[path = "binary-destination.rs"]
mod binary_destination;
#[cfg(any(test, feature = "testing"))]
pub use binary_destination::{BinaryDestination,BinaryDestinationStep,BinaryPlacement,binary_placement};
#[cfg(not(any(test, feature = "testing")))]
use binary_destination::{BinaryDestination,BinaryDestinationStep,BinaryPlacement,binary_placement};
#[path = "🎞️animation/🦀️.rs"]
mod animation;
#[path = "🔀️append/🦀️.rs"]
mod append;
#[path = "📋️clipboard/🦀️.rs"]
mod clipboard;
#[path = "⏯️interpolation/🦀️.rs"]
mod interpolation;
#[path = "⌚️keyframes/🦀️.rs"]
mod keyframes;
#[path = "🎨️materials/🦀️.rs"]
mod materials;
#[path = "📐️matrix/🦀️.rs"]
mod matrix;
#[path = "🌳️nodes/🦀️.rs"]
mod nodes;
#[path = "🔷️shapes/🦀️.rs"]
mod shapes;
#[path = "🧹️unused/🦀️.rs"]
mod unused;

pub use crate::standards::v2_0::subsets::any::schema::mutations::change_material_texture::GltfMaterialTextureSlot;
pub use crate::standards::v2_0::subsets::any::schema::mutations::change_node_transform::GltfNodeTransform;
pub use animation::{add_transform_animation, append_transform_animation, GltfAnimationEndpoint};
pub use append::append_snapshot;
#[cfg(any(test, feature = "testing"))]
pub use append::{ReferenceTail,ReferenceStep};
pub use clipboard::{extract_nodes, paste_nodes};
pub use interpolation::set_animation_interpolation;
pub use keyframes::{animation_track_layout, change_animation_key_count, set_animation_keyframe, view_animation_keyframes, GltfAnimationKeyframeChange, GltfAnimationKeyframeField, GltfAnimationKeyframeView, GltfAnimationTrackLayout};
pub use materials::{add_image, assign_material, create_material, duplicate_material, replace_image};
pub use nodes::{created_roots, delete_nodes, duplicate_nodes, group_nodes, reparent_node, set_node_transform, ungroup_nodes};
pub use shapes::{add_camera, add_light, add_shape, GltfLight, GltfLightKind, GltfShape};
pub use unused::remove_unused;

const LIGHTS: &str = "KHR_lights_punctual";
const VARIANTS: &str = "KHR_materials_variants";
const MAXIMUM_EMBEDDED_BYTES: usize = 256 * 1024 * 1024;
const APPEND_CHUNK_BYTES: usize = 16 * 1024 * 1024;
#[cfg(any(test, feature = "testing"))]
pub fn append_chunk_bytes()->usize{APPEND_CHUNK_BYTES}

/// 🛑️ Why a composite action cannot be planned on this document.
#[derive(Clone, Debug)]
pub struct GltfCompositeError {
    pub code: &'static str,
    pub pointer: String,
    pub message: LocalizedLabel,
}

/// 🧾️ The mutations of one undo step, or the refusal.
pub type GltfCompositeResult = Result<Vec<GltfMutation>, GltfCompositeError>;

/// 👪️ Where a node hangs: under a node, or as a root of a scene.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GltfNodeParent {
    Node(usize),
    Scene(usize),
}

fn refuse(code: &'static str, pointer: impl Into<String>, en: &str, de: &str) -> GltfCompositeError {
    GltfCompositeError { code, pointer: pointer.into(), message: LocalizedLabel::native(en, de) }
}

fn missing(pointer: impl Into<String>) -> GltfCompositeError {
    refuse("gltf.composite.missing", pointer, "The addressed entry does not exist.", "Der angesprochene Eintrag existiert nicht.")
}

fn entry<'a, T>(items: &'a [T], index: usize, family: &str) -> Result<&'a T, GltfCompositeError> {
    items.get(index).ok_or_else(|| missing(format!("/{family}/{index}")))
}

/// 🌳️ The parent of every node of a document whose node graph is a forest with references in range.
fn hierarchy(document: &GltfDocument) -> Result<Vec<Option<usize>>, GltfCompositeError> {
    let count = document.nodes.len();
    let invalid = |pointer: String| refuse("gltf.composite.invalid-hierarchy", pointer, "The node hierarchy of the file is broken.", "Die Knotenhierarchie der Datei ist fehlerhaft.");
    let mut parents = vec![None; count];
    for (index, node) in document.nodes.iter().enumerate() {
        for child in &node.children {
            if *child >= count || parents[*child].replace(index).is_some() {
                return Err(invalid(format!("/nodes/{index}/children")));
            }
        }
    }
    let mut reached: Vec<usize> = (0..count).filter(|index| parents[*index].is_none()).collect();
    let mut at = 0;
    while at < reached.len() {
        reached.extend(document.nodes[reached[at]].children.iter().copied());
        at += 1;
    }
    if reached.len() != count {
        return Err(invalid("/nodes".into()));
    }
    let scenes = document.scenes.iter().flat_map(|scene| &scene.nodes);
    let skins = document.skins.iter().flat_map(|skin| skin.joints.iter().chain(skin.skeleton.iter()));
    let targets = document.animations.iter().flat_map(|animation| &animation.channels).filter_map(|channel| channel.target.node.as_ref());
    if scenes.chain(skins).chain(targets).any(|node| *node >= count) {
        return Err(invalid("/scenes".into()));
    }
    Ok(parents)
}

fn member<'a>(value: Option<&'a GltfJson>, key: &str) -> Option<&'a GltfJson> {
    match value? {
        GltfJson::Object(members) => members.iter().find(|(name, _)| name == key).map(|(_, value)| value),
        _ => None,
    }
}

fn items(value: Option<&GltfJson>) -> &[GltfJson] {
    match value {
        Some(GltfJson::Array(items)) => items,
        _ => &[],
    }
}

fn index_of(value: Option<&GltfJson>) -> Option<usize> {
    match value? {
        GltfJson::Number(number) if *number >= 0.0 && number.fract() == 0.0 && *number <= u32::MAX as f64 => Some(*number as usize),
        _ => None,
    }
}

/// ✍️ The object `value` with `key` set, replaced in place or removed; an object left empty is `None`.
fn with_member(value: Option<&GltfJson>, key: &str, next: Option<GltfJson>) -> Option<GltfJson> {
    let mut members = match value {
        Some(GltfJson::Object(members)) => members.clone(),
        _ => Vec::new(),
    };
    let at = members.iter().position(|(name, _)| name == key);
    match (at, next) {
        (Some(at), Some(next)) => members[at].1 = next,
        (Some(at), None) => {
            members.remove(at);
        }
        (None, Some(next)) => members.push((key.to_string(), next)),
        (None, None) => {}
    }
    (!members.is_empty()).then_some(GltfJson::Object(members))
}

fn number(value: usize) -> GltfJson {
    GltfJson::Number(value as f64)
}

/// ✍️ `value` with every number at `path` rewritten; a path step `*` visits every item or member.
fn map_indices(value: &GltfJson, path: &[&str], map: &dyn Fn(usize) -> Option<usize>) -> GltfJson {
    let Some((step, rest)) = path.split_first() else {
        return match value {
            GltfJson::Array(values) => GltfJson::Array(values.iter().filter_map(|item| match index_of(Some(item)) { Some(index) => map(index).map(number), None => Some(item.clone()) }).collect()),
            other => index_of(Some(other)).and_then(map).map_or_else(|| other.clone(), number),
        };
    };
    match value {
        GltfJson::Object(members) => GltfJson::Object(members.iter().map(|(key, member)| (key.clone(), if *step == "*" || *step == key.as_str() { map_indices(member, rest, map) } else { member.clone() })).collect()),
        GltfJson::Array(values) if *step == "*" => GltfJson::Array(values.iter().map(|item| map_indices(item, rest, map)).collect()),
        other => other.clone(),
    }
}

/// 🏷️ `name` or, when taken, `name 2`, `name 3`, …; a trailing number of `name` counts on. The result joins `taken`.
fn unique_name(taken: &mut BTreeSet<String>, name: &str) -> String {
    let (stem, mut next) = match name.rsplit_once(' ').and_then(|(stem, digits)| Some((stem, digits.parse::<u32>().ok()?))) {
        Some((stem, last)) => (stem, u64::from(last) + 1),
        None => (name, 2),
    };
    let mut candidate = name.to_string();
    while taken.contains(&candidate) {
        candidate = format!("{stem} {next}");
        next += 1;
    }
    taken.insert(candidate.clone());
    candidate
}

fn node_names(document: &GltfDocument) -> BTreeSet<String> {
    document.nodes.iter().filter_map(|node| node.name.clone()).collect()
}

/// 📣️ Extension declarations added by one step, each at most once.
struct Declarations {
    used: Vec<String>,
    required: Vec<String>,
}

impl Declarations {
    fn new(document: &GltfDocument) -> Self {
        Self { used: document.extensions_used.clone(), required: document.extensions_required.clone() }
    }

    fn declare(&mut self, mutations: &mut Vec<GltfMutation>, extension: &str, required: bool) {
        if extension.trim().is_empty() {
            return;
        }
        if !self.used.iter().any(|name| name == extension) {
            mutations.push(kinds::add_used_extension::mutation(kinds::add_used_extension::GltfDeclareUsedExtensionPayload { extension: extension.to_string(), position: self.used.len() }));
            self.used.push(extension.to_string());
        }
        if required && !self.required.iter().any(|name| name == extension) {
            mutations.push(kinds::add_required_extension::mutation(kinds::add_required_extension::GltfRequireExtensionPayload { extension: extension.to_string(), position: self.required.len() }));
            self.required.push(extension.to_string());
        }
    }
}

/// 🧺️ New embedded data: buffer views collected into one block that is appended to the first resident buffer.
struct Binary {
    buffer: usize,
    create: bool,
    start: usize,
    first_view: usize,
    bytes: Vec<u8>,
    views: Vec<GltfBufferView>,
}

impl Binary {
    fn new(snapshot: &GltfSnapshot) -> Result<Self, GltfCompositeError> {
        let mut election = BinaryDestination::default();
        let (buffer, create, start) = loop { match election.step(snapshot) {
            BinaryDestinationStep::Pending => {},
            BinaryDestinationStep::Existing { index, length } => break (index, false, length),
            BinaryDestinationStep::Create => break (0, true, 0),
            BinaryDestinationStep::Unavailable => return Err(refuse("gltf.composite.buffer-unavailable", "/buffers", "The data of the file is not loaded, so nothing can be added.", "Die Daten der Datei sind nicht geladen, daher kann nichts hinzugefügt werden.")),
        }};
        Ok(Self { buffer, create, start, first_view: snapshot.document.buffer_views.len(), bytes: Vec::new(), views: Vec::new() })
    }

    /// ➕️ Queues `data` as a four-byte aligned view and answers the index the view will have.
    fn view(&mut self, data: &[u8], target: Option<u64>, byte_stride: Option<usize>) -> Result<usize, GltfCompositeError> {
        let placement = binary_placement(self.start, self.bytes.len(), data.len(), MAXIMUM_EMBEDDED_BYTES).ok_or_else(|| refuse("gltf.composite.data-size", "/bufferViews", "The data is empty or too large to embed.", "Die Daten sind leer oder zu groß zum Einbetten."))?;
        for _ in 0..placement.padding { self.bytes.push(0); }
        let byte_offset = placement.offset;
        self.bytes.extend_from_slice(data);
        self.views.push(GltfBufferView { buffer: self.buffer, byte_offset, byte_length: data.len(), byte_stride, target, name: None, extensions: None, extras: None });
        Ok(self.first_view + self.views.len() - 1)
    }

    fn finish(self, mutations: &mut Vec<GltfMutation>) {
        if self.views.is_empty() {
            return;
        }
        if self.create {
            mutations.push(kinds::create_buffer::mutation(kinds::create_buffer::GltfCreateBufferPayload { position: 0, bytes: self.bytes, buffer: None }));
        } else {
            for chunk in self.bytes.chunks(APPEND_CHUNK_BYTES) {
                mutations.push(kinds::append_buffer_bytes::mutation(kinds::append_buffer_bytes::GltfAppendBufferBytesPayload { buffer: self.buffer, data: b64_encode(chunk), buffer_view: None }));
            }
        }
        for (offset, view) in self.views.into_iter().enumerate() {
            mutations.push(kinds::create_buffer_view::mutation(kinds::create_buffer_view::GltfCreateBufferViewPayload { restoring: false, position: self.first_view + offset, buffer: view.buffer, byte_offset: view.byte_offset, byte_length: view.byte_length, buffer_view: Some(Box::new(view)) }));
        }
    }
}

/// 🎬️ The scene a new root joins, with its current root count: the [`shown_scene`]. A document without scenes shows every root
/// node, so its new default scene holds all of them.
fn joined_scene(document: &GltfDocument, mutations: &mut Vec<GltfMutation>) -> (usize, usize) {
    if let Some(scene) = shown_scene(document) {
        return (scene, document.scenes[scene].nodes.len());
    }
    if document.scene.is_some() {
        mutations.push(kinds::unbind_default_scene::mutation(kinds::unbind_default_scene::GltfUnbindDefaultScenePayload {}));
    }
    let below: BTreeSet<usize> = document.nodes.iter().flat_map(|node| node.children.iter().copied()).collect();
    let nodes: Vec<usize> = (0..document.nodes.len()).filter(|node| !below.contains(node)).collect();
    let count = nodes.len();
    let scene = GltfScene { nodes, ..GltfScene::default() };
    mutations.push(kinds::create_scene::mutation(kinds::create_scene::GltfCreateScenePayload { restoring: false, position: 0, scene: Some(Box::new(scene)) }));
    mutations.push(kinds::bind_default_scene::mutation(kinds::bind_default_scene::GltfBindDefaultScenePayload { restoring: false, scene: 0 }));
    (0, count)
}

fn bind_child(mutations: &mut Vec<GltfMutation>, parent: usize, child: usize, position: usize) {
    mutations.push(kinds::bind_node_child::mutation(kinds::bind_node_child::GltfBindNodeChildPayload { restoring: false, parent, child, position }));
}

fn bind_root(mutations: &mut Vec<GltfMutation>, scene: usize, node: usize, position: usize) {
    mutations.push(kinds::bind_scene_root_node::mutation(kinds::bind_scene_root_node::GltfBindSceneRootNodePayload { restoring: false, scene, node, position }));
}

fn create_node(mutations: &mut Vec<GltfMutation>, position: usize, node: GltfNode) {
    mutations.push(kinds::create_node::mutation(kinds::create_node::GltfCreateNodePayload { restoring: false, position, node: Some(Box::new(node)) }));
}

/// 📌️ Appends `record` as a node under `parent`, by default the shown scene.
fn place(document: &GltfDocument, mutations: &mut Vec<GltfMutation>, record: GltfNode, parent: Option<GltfNodeParent>) -> Result<(), GltfCompositeError> {
    let node = document.nodes.len();
    match parent {
        Some(GltfNodeParent::Node(parent)) => {
            let children = entry(&document.nodes, parent, "nodes")?.children.len();
            create_node(mutations, node, record);
            bind_child(mutations, parent, node, children);
        }
        Some(GltfNodeParent::Scene(scene)) => {
            let roots = entry(&document.scenes, scene, "scenes")?.nodes.len();
            create_node(mutations, node, record);
            bind_root(mutations, scene, node, roots);
        }
        None => {
            create_node(mutations, node, record);
            let (scene, roots) = joined_scene(document, mutations);
            bind_root(mutations, scene, node, roots);
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
