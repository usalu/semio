//! 🧬️ Lowpoly snapshot schema — artifact-lane fields only.
//!
//! `ArtifactDsl` and `ArtifactPack` are the derived spec-driven text and pack of the one
//! `dsl::DslRecord` spec, which carries each object's composed `mesh` child handle.
use protocol::{Identified, Patchable};
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioMeshSnapshot;
use managed_mesh::LowpolyMeshState;

use framework_schema::ArtifactSchema;
use crate::managed_mesh;




//#region 🔖️Snapshot
/// 📸️ Persisted lowpoly document snapshot (persistent fields of the artifact).
#[derive(Clone, Debug, PartialEq, ArtifactSchema, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[value(rename_all = "camelCase")]
#[dsl(extension = "lowpoly")]
#[artifact_schema(id = "s.lowpoly.lowpoly")]
pub struct LowpolySnapshot {
    #[state(artifact)]
    pub schema: String,
    #[state(artifact)]
    pub objects: Vec<LowpolyObject>,
    #[state(artifact)]
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<LowpolyGroup>,
}

impl Default for LowpolySnapshot {
    fn default() -> Self {
        Self { schema: LOWPOLY_DOCUMENT_SCHEMA.into(), objects: Vec::new(), groups: Vec::new() }
    }
}
//#endregion 🔖️Snapshot

//#region 🔖️HandcraftedArtifactCodecs



//#endregion 🔖️HandcraftedArtifactCodecs

//#region 🔖️DocumentHelpers
//#endregion 🔖️DocumentHelpers

//#region 🔖️Pixels
pub const LOWPOLY_DOCUMENT_SCHEMA: &str = "lowpoly.document";
/// 🎨️ An opaque-white RGBA buffer of one `side`² paint layer.
pub fn empty_paint_pixels(side: usize) -> Vec<u8> {
    vec![255u8; side * side * 4]
}
//#endregion 🔖️Pixels
//#region 🔖️Snapshot
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct LowpolyTransform {
    #[dsl(coord)]
    pub position: [f32; 3],
    /// 🧭️ Authored intrinsic XYZ Euler degrees in document space.
    pub rotation: [f32; 3],
    pub scale: [f32; 3],
}
impl LowpolyTransform {
    /// 🧱️ The same authored transform in the mesh operations' placement convention.
    pub fn mesh_placement(&self) -> semio_framework_3d::mesh::operations::Placement {
        semio_framework_3d::mesh::operations::Placement {
            position: self.position,
            rotation: crate::axes::placement_euler_degrees(self.rotation),
            scale: self.scale,
        }
    }
}

impl Default for LowpolyTransform {
    fn default() -> Self {
        Self { position: [0.0, 0.0, 0.0], rotation: [0.0, 0.0, 0.0], scale: [1.0, 1.0, 1.0] }
    }
}
/// 🖌️ One paint layer of an object: compositing metadata plus its persisted RGBA pixel buffer.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase",validate = "crate::paint_texture::validate_layer",validate_controlled = "crate::paint_texture::validate_layer_controlled")]
pub struct LowpolyPaintLayer {
    /// 🪪️ The layer's identity, unique within its object, so another person's reordering never retargets an edit; empty on the
    /// one layer an object is born with, and never stored then.
    #[value(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    pub name: String,
    pub visible: bool,
    pub opacity: f32,
    pub blend_mode: String,
    #[value(default, with = "semio_framework_value::bytes")]
    #[dsl(base64)]
    pub pixels: Vec<u8>,
}
impl LowpolyPaintLayer {
    pub fn new(name: &str) -> Self {
        Self { id: String::new(), name: name.into(), visible: true, opacity: 1.0, blend_mode: "normal".into(), pixels: Vec::new() }
    }

    /// 🎨️ The layer's pixels with the sparse empty form materialised as the fully transparent default —
    /// what every in-place brush/fill/diff path must start from (a stamp into an empty `Vec` panics).
    pub fn validate_pixels(&self)->Result<(),crate::paint_texture::PaintTextureError>{crate::paint_texture::validate_paint_pixels(&self.pixels)}

    pub fn materialized_pixels(&self, side: usize) -> Result<Vec<u8>,crate::paint_texture::PaintTextureError> {
        if !self.pixels.is_empty() && self.pixels.len() != side * side * 4 {
            return Err(crate::paint_texture::PaintTextureError { actual_bytes: self.pixels.len() });
        }
        Ok(if self.pixels.is_empty() { vec![0u8; side * side * 4] } else { self.pixels.clone() })
    }

    /// 🎨️ Drops a never-painted buffer back to the sparse empty form (ticket 26/08/29/LOWPOLY-END-TO-END,
    /// 2026-09-17): a full 1024² layer is 4 MiB, four times the store's one-item cap, so every
    /// `addPrimitive` was refused. An empty `pixels` IS the fully transparent default everywhere it is read.
    pub fn compacted(mut self) -> Self {
        if crate::paint_texture::paint_side(self.pixels.len()).is_some() && self.pixels.iter().all(|byte| *byte == 0) {
            self.pixels = Vec::new();
        }
        self
    }
}
/// 🕸️ Deterministic content-addressed CHILD handle for an object's mesh — same `(child_id, target)`
/// for identical geometry, a different pair once the geometry actually changes. Content-addressing
/// (rather than a per-object-stable id) is what lets the parent's own diff/mutation machinery detect
/// "the mesh changed" from the HANDLE alone, without ever comparing embedded content — the handle
/// IS the change signal. Shared by `snapshot_from_mesh_json` and the app's kernel session
/// (`⚙️engine::LowpolyDocument::sync_meshes_to_snapshot`, `add_primitive`), which both need the
/// identical rule so the same geometry always resolves to the same handle.
pub fn mesh_child_handle(object_id: &str, mesh_json: &str) -> store::os_store::artifact_child::ArtifactChild<SemioMeshSnapshot> {
    let child_id = store::content_id("mesh", mesh_json.as_bytes());
    let dialect = semio_framework_artifact_reference::ArtifactDialect { artifact_kind: "s.stdio.semio".into(), standard: "v1".into(), subset: "mesh".into() };
    let target = semio_framework_artifact_reference::ArtifactRef { artifact_id: format!("{object_id}-mesh"), dialect };
    store::os_store::artifact_child::ArtifactChild::new(child_id, target)
}
/// 🕸️ Managed geometry identity hashes the complete typed word and occurrence owner.
pub fn managed_mesh_child_handle(object_id: &str, state: &LowpolyMeshState) -> store::os_store::artifact_child::ArtifactChild<SemioMeshSnapshot> {
    let value=managed_mesh::json::state_value(state);
    let bytes=store::pack_rt::encode_wire_value(&value);
    semio_framework_value::FromValue::retire_decoded(value);
    let child_id=store::content_id("mesh",&bytes);
    let dialect=semio_framework_artifact_reference::ArtifactDialect{artifact_kind:"s.stdio.semio".into(),standard:"v1".into(),subset:"mesh".into()};
    store::os_store::artifact_child::ArtifactChild::new(child_id,semio_framework_artifact_reference::ArtifactRef{artifact_id:format!("{object_id}-mesh"),dialect})
}
/// 🕸️ The identity of a mesh's topology: its vertex count, half-edge connectivity and face loops, positions excluded. Vertex,
/// edge and face indices a leaf names are meaningful while it holds.
pub fn mesh_topology_id(state: &LowpolyMeshState) -> String {
    let slot = |value: Option<u32>| value.map_or_else(|| "-".to_string(), |value| value.to_string());
    let mut text = format!("v{};", state.vertices.len());
    for edge in &state.halfedges {
        text.push_str(&format!("{},{},{},{};", edge.vertex, slot(edge.twin), edge.next, slot(edge.face)));
    }
    text.push('|');
    for face in &state.faces {
        text.push_str(&format!("{};", face.halfedge));
    }
    store::content_id("topology", text.as_bytes())
}

/// 🕸️ An incremental canonical topology digest bound to one content-addressed mesh revision.
pub struct LowpolyTopologySealCursor {
    revision: String,
    vertices: usize,
    edges: usize,
    faces: usize,
    cursor: usize,
    hash: Option<semio_framework_hash::Sha256>,
    seal: Option<LowpolyTopologySeal>,
    complete: bool,
    cancelled: bool,
}

/// 🔏️ A topology digest produced for an exact mesh revision.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LowpolyTopologySeal {
    pub mesh_revision: String,
    pub topology: String,
}

struct TopologyFragment { bytes: [u8; 80], len: usize }
struct TopologySlot(Option<u32>);

impl std::fmt::Display for TopologySlot {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.0 { Some(value) => write!(out, "{value}"), None => out.write_str("-") }
    }
}

impl std::fmt::Write for TopologyFragment {
    fn write_str(&mut self, value: &str) -> std::fmt::Result {
        let end = self.len.checked_add(value.len()).filter(|end| *end <= self.bytes.len()).ok_or(std::fmt::Error)?;
        self.bytes[self.len..end].copy_from_slice(value.as_bytes());
        self.len = end;
        Ok(())
    }
}

impl LowpolyTopologySealCursor {
    /// 🆕️ Starts a digest without retaining or copying the mesh.
    pub fn new(revision: &str, state: &LowpolyMeshState) -> Self {
        use std::fmt::Write;
        let mut fragment = TopologyFragment { bytes: [0; 80], len: 0 };
        write!(&mut fragment, "v{};", state.vertices.len()).expect("bounded topology header");
        let mut hash = semio_framework_hash::Sha256::new();
        hash.update(&fragment.bytes[..fragment.len]);
        Self { revision: revision.into(), vertices: state.vertices.len(), edges: state.halfedges.len(), faces: state.faces.len(), cursor: 0, hash: Some(hash), seal: None, complete: false, cancelled: false }
    }

    /// 📊️ Completed and total bounded rows, including the separator and finalization.
    pub fn progress(&self) -> (usize, usize) { (self.cursor, self.edges.saturating_add(self.faces).saturating_add(2)) }

    /// ✅️ Whether the sealed identity is available to take.
    pub fn ready(&self) -> bool { self.seal.is_some() }

    /// 🛑️ Cancels the retained stream before any result is published.
    pub fn cancel(&mut self) { self.cancelled = true; self.hash = None; self.seal = None; }

    /// 🔥️ Pays at most one unit per halfedge, face, separator or finalization.
    pub fn advance(&mut self, revision: &str, state: &LowpolyMeshState, fuel: usize) -> Result<usize, &'static str> {
        use std::fmt::Write;
        if self.cancelled { return Err("topology sealing cancelled"); }
        if revision != self.revision || state.vertices.len() != self.vertices || state.halfedges.len() != self.edges || state.faces.len() != self.faces {
            self.cancel();
            return Err("topology source changed");
        }
        let mut spent = 0;
        while spent < fuel && !self.complete {
            let mut fragment = TopologyFragment { bytes: [0; 80], len: 0 };
            if self.cursor < self.edges {
                let edge = &state.halfedges[self.cursor];
                write!(&mut fragment, "{},{},{},{};", edge.vertex, TopologySlot(edge.twin), edge.next, TopologySlot(edge.face)).expect("bounded halfedge row");
            } else if self.cursor == self.edges {
                fragment.write_str("|").expect("bounded separator");
            } else if self.cursor <= self.edges + self.faces {
                write!(&mut fragment, "{};", state.faces[self.cursor - self.edges - 1].halfedge).expect("bounded face row");
            } else {
                let digest = self.hash.take().expect("live topology stream").finalize();
                self.seal = Some(LowpolyTopologySeal { mesh_revision: self.revision.clone(), topology: format!("topology-{}", semio_framework_hash::hex_lower(&digest[..8])) });
                self.complete = true;
            }
            if !self.complete { self.hash.as_mut().expect("live topology stream").update(&fragment.bytes[..fragment.len]); }
            self.cursor += 1;
            spent += 1;
        }
        Ok(spent)
    }

    /// 📤️ Takes the finished identity once.
    pub fn take(&mut self) -> Option<LowpolyTopologySeal> { self.seal.take() }
}
/// 🪪️ The id of a new object. `seed` is the authoring seed of the operation that creates it, unique per author and
/// operation, so two users working at once never mint the same id; an empty seed (no admitted operation, as in a unit
/// compute session) counts `obj-<n>` up from the document. An id already taken gets an ordinal.
pub fn new_object_id(seed: &str, document: &LowpolySnapshot) -> String {
    let taken = |id: &str| document.objects.iter().any(|object| object.id == id);
    if seed.is_empty() {
        let serial = document.objects.iter().filter_map(|object| object.id.strip_prefix("obj-")?.parse::<u32>().ok()).max().unwrap_or(100);
        return (serial + 1..).map(|serial| format!("obj-{serial}")).find(|id| !taken(id)).unwrap_or_default();
    }
    let minted = store::content_id("obj", seed.as_bytes());
    std::iter::once(minted.clone()).chain((2_u32..).map(|ordinal| format!("{minted}-{ordinal}"))).find(|id| !taken(id)).unwrap_or(minted)
}

#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct LowpolyObject {
    pub id: String,
    pub name: String,
    pub transform: LowpolyTransform,
    pub smooth_shading: bool,
    /// 🕸️ Independently persisted identity of the optional mesh child.
    pub mesh: Option<store::os_store::artifact_child::ArtifactChild<SemioMeshSnapshot>>,
    #[value(default)]
    pub paint_layers: Vec<LowpolyPaintLayer>,
    /// 📏️ The side of the paint texture; absent is [`crate::paint_texture::LOWPOLY_PAINT_DEFAULT_SIDE`], which is never stored.
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub texture_size: Option<u32>,
    /// 🧱️ Persisted mesh source text, preserved independently of the child identity.
    #[value(default)]
    pub mesh_content: String,
    /// 🕸️ The complete managed kernel state is independent of literal source text.
    #[canonical_json(tree)]
    #[value(with="managed_mesh::json")]
    pub mesh_state: Option<LowpolyMeshState>,
}
impl LowpolyObject {
    /// 🔢️ Whether vertex ids named on `topology` no longer name the same vertices of this object.
    pub fn renumbered_since(&self, topology: Option<&str>) -> bool {
        topology.is_some_and(|made_on| self.mesh_state.as_ref().is_none_or(|state| made_on != mesh_topology_id(state)))
    }

    /// 🧱️ Whether this object's mesh is no longer the one a change stating `base` was made on.
    pub fn mesh_changed_since(&self, base: Option<&str>) -> bool {
        base.is_some_and(|made_on| made_on != self.mesh.as_ref().map_or("", |mesh| mesh.child_id.as_str()))
    }

    /// 🎯️ Where the layer a leaf names stands now: the one with `layer_id`, wherever others moved it, else `index` when the leaf
    /// names no id. `None` when that layer is gone.
    pub fn layer_position(&self, index: usize, layer_id: Option<&str>) -> Option<usize> {
        let Some(id) = layer_id else { return (index < self.paint_layers.len()).then_some(index) };
        let mut held = self.paint_layers.iter().enumerate().filter(|(_, layer)| layer.id == id).map(|(at, _)| at);
        match (held.next(), held.next()) {
            (Some(only), None) => Some(only),
            (Some(_), Some(_)) => self.paint_layers.get(index).filter(|layer| layer.id == id).map(|_| index),
            _ => None,
        }
    }

    /// 🏷️ A new layer id of this object: minted from the authoring `seed`, else `layer-<n>`.
    pub fn new_layer_id(&self, seed: &str) -> String {
        let taken = |id: &str| self.paint_layers.iter().any(|layer| layer.id == id);
        let minted = (!seed.is_empty()).then(|| store::content_id("layer", seed.as_bytes()));
        match minted {
            Some(minted) => std::iter::once(minted.clone()).chain((2_u32..).map(|ordinal| format!("{minted}-{ordinal}"))).find(|id| !taken(id)).unwrap_or(minted),
            None => (1_u32..).map(|serial| format!("layer-{serial}")).find(|id| !taken(id)).unwrap_or_default(),
        }
    }

    /// 📏️ The side of this object's paint texture in pixels.
    pub fn texture_side(&self) -> usize {
        self.texture_size.unwrap_or(crate::paint_texture::LOWPOLY_PAINT_DEFAULT_SIDE) as usize
    }
}
impl Identified<String> for LowpolyObject {
    fn id(&self) -> &String {
        &self.id
    }
}
/// 🗂️ A named group of objects and groups, listed by id in outline order. A group is organisation only: every object keeps its
/// own transform in document space, and moving a group moves its member objects. A member id that names nothing is ignored.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct LowpolyGroup {
    pub id: String,
    pub name: String,
    pub members: Vec<String>,
}
impl Identified<String> for LowpolyGroup {
    fn id(&self) -> &String {
        &self.id
    }
}

impl LowpolySnapshot {
    pub fn group(&self, id: &str) -> Option<&LowpolyGroup> {
        self.groups.iter().find(|group| group.id == id)
    }
    /// 🌳️ The group listing `id` as a member.
    pub fn group_of(&self, id: &str) -> Option<&LowpolyGroup> {
        self.groups.iter().find(|group| group.members.iter().any(|member| member == id))
    }
    /// 🌿️ The ids of the objects `id` stands for, in outline order: the object itself, or every object below the group.
    pub fn objects_under(&self, id: &str) -> Vec<String> {
        let mut found = Vec::new();
        let mut seen = Vec::new();
        let mut pending = vec![id.to_string()];
        while let Some(next) = pending.pop() {
            if seen.contains(&next) {
                continue;
            }
            match self.group(&next) {
                Some(group) => pending.extend(group.members.iter().rev().cloned()),
                None if self.objects.iter().any(|object| object.id == next) => found.push(next.clone()),
                None => {}
            }
            seen.push(next);
        }
        found
    }
}

/// 🚫️ Why `groups` cannot be the group list of a document holding `objects`: a repeated id, a member listed twice or a group containing itself.
pub fn group_violation(groups: &[LowpolyGroup], objects: &[LowpolyObject]) -> Option<String> {
    let mut ids: std::collections::BTreeSet<&str> = objects.iter().map(|object| object.id.as_str()).collect();
    let mut listed = std::collections::BTreeSet::new();
    for group in groups {
        if group.id.is_empty() || !ids.insert(group.id.as_str()) {
            return Some(format!("Group id \"{}\" is empty or already in use.", group.id));
        }
        if let Some(twice) = group.members.iter().find(|member| !listed.insert(member.as_str())) {
            return Some(format!("\"{twice}\" is a member more than once."));
        }
    }
    for group in groups {
        let mut held = group.id.as_str();
        for _ in 0..groups.len() {
            match groups.iter().find(|parent| parent.members.iter().any(|member| member == held)) {
                Some(parent) if parent.id == group.id => return Some(format!("Group \"{}\" would contain itself.", group.id)),
                Some(parent) => held = parent.id.as_str(),
                None => break,
            }
        }
    }
    None
}

/// 🎯️ Ephemeral component selection — never part of the document, threaded into the compute
/// session so mesh operations know their target vertices/edges/faces.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue)]
#[value(rename_all = "camelCase")]
pub struct LowpolySelectionTargets {
    pub mesh: bool,
    pub vertex: bool,
    pub edge: bool,
    pub face: bool,
}
impl Default for LowpolySelectionTargets {
    fn default() -> Self {
        Self { mesh: true, vertex: false, edge: false, face: false }
    }
}
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue)]
#[value(rename_all = "camelCase")]
pub struct LowpolySelection {
    #[value(default)]
    pub targets: LowpolySelectionTargets,
    #[value(default)]
    pub keys: Vec<String>,
    pub mode: String,
    pub ids: Vec<u32>,
}
impl Default for LowpolySelection {
    fn default() -> Self {
        Self { targets: LowpolySelectionTargets::default(), keys: Vec::new(), mode: "mesh".into(), ids: Vec::new() }
    }
}
//#endregion 🔖️Snapshot
//#region 🔖️Patches
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
pub struct LowpolyObjectPatch {
    pub name: Option<String>,
    pub smooth_shading: Option<bool>,
    pub position: Option<[f32; 3]>,
    pub rotation: Option<[f32; 3]>,
    pub scale: Option<[f32; 3]>,
    /// 🕸️ Double-`Option`: outer = "this patch touches the `mesh` slot", inner = the new handle,
    /// `None` to clear it — matches `✳️object`'s own `mesh: Option<Option<ArtifactChild<…>>>` diff
    /// convention (`w2c-object-kit-report.md`). Never carries content, only `child_id`/`target`.
    /// Replaces the old `mesh_json: Option<String>` scalar patch field; `dsl::DslRecord` dropped
    /// from this struct (unused in practice — nothing calls its derived DSL machinery, confirmed by
    /// grep — and `store::os_store::artifact_child::ArtifactChild<S>` has no `DslField` impl to derive against anyway).
    pub mesh: Option<Option<store::os_store::artifact_child::ArtifactChild<SemioMeshSnapshot>>>,
    /// 🕸️ New `LowpolyObject::mesh_content`, set together with `mesh`.
    #[value(default)]
    pub mesh_content: Option<String>,
    #[value(default,with="managed_mesh::json::patch")]
    pub mesh_state: Option<Option<LowpolyMeshState>>,
    /// 📏️ A new paint texture side.
    #[value(default)]
    pub texture_size: Option<u32>,
}
impl Patchable<LowpolyObjectPatch> for LowpolyObject {
    fn apply_patch(&mut self, patch: &LowpolyObjectPatch) {
        if let Some(value) = &patch.name {
            self.name = value.clone();
        }
        if let Some(value) = patch.smooth_shading {
            self.smooth_shading = value;
        }
        if let Some(value) = patch.position {
            self.transform.position = value;
        }
        if let Some(value) = patch.rotation {
            self.transform.rotation = value;
        }
        if let Some(value) = patch.scale {
            self.transform.scale = value;
        }
        if let Some(value) = &patch.mesh {
            self.mesh = value.clone();
        }
        if let Some(value) = &patch.mesh_content {
            self.mesh_content = value.clone();

        }
        if let Some(value)=&patch.mesh_state { self.mesh_state=value.clone(); }
        if let Some(value)=patch.texture_size { self.texture_size=(value!=crate::paint_texture::LOWPOLY_PAINT_DEFAULT_SIDE).then_some(value); }
    }
}
//#endregion 🔖️Patches
//#region 🔖️Dialect
/// 🎯️ Ticket 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET: the one `Dialect` coordinate every
/// surface (`✏️editor`/`👁️viewer`) under this artifact's `✳️any` subset shares — lives at the
/// ARTIFACT level (not under either surface) specifically so `👁️viewer/🦀️.rs` can read it
/// without ever importing through the sibling editor module.
pub const LOWPOLY_DIALECT: semio_plugin::app::Dialect = semio_plugin::app::Dialect { artifact_kind: "s.lowpoly.lowpoly", standard: semio_plugin::app::StandardId("1"), subset: semio_plugin::app::SubsetId::ANY };
//#endregion 🔖️Dialect
//#region 🔖️ArtifactKind
/// 📥️ Every stdio format a lowpoly document can be read from.
pub const LOWPOLY_IMPORT_STDIO_KINDS: &[&str] = &["stdio.dwg", "stdio.dxf", "stdio.gltf", "stdio.json", "stdio.obj", "stdio.ply", "stdio.stl", "stdio.txt"];
/// 📤️ Every stdio format a lowpoly document can be written as.
pub const LOWPOLY_EXPORT_STDIO_KINDS: &[&str] = &["stdio.dwg", "stdio.dxf", "stdio.gltf", "stdio.json", "stdio.las", "stdio.obj", "stdio.ply", "stdio.png", "stdio.stl", "stdio.txt"];

/// 🧱️ The two artifact kinds this plugin contributes — lifted out of the old ui crate's manifest
/// builder chain so the app's `🔖️Manifest` region can stitch it in as a single passthrough.
pub fn artifact_kind() -> semio_plugin::ArtifactKindSpec {
    semio_plugin::ArtifactKindSpec {
        id: LOWPOLY_DIALECT.artifact_kind.into(),
        label: semio_ui_locale::LocalizedLabel::native("3D Lowpoly", "3D-Lowpoly"),
        source_format: "lowpoly.fixture".into(),
        component_kind: "lowpoly".into(),
        dimension: "3d".into(),
        media_capability: semio_plugin::OsMediaCapability::MeshOnly,
        media_type: semio_plugin::MediaType { class: semio_plugin::MediaClass::ThreeD, form: semio_plugin::MediaForm::Mesh },
        schema: LOWPOLY_DOCUMENT_SCHEMA.into(),
        export_formats: vec![],
        import_formats: vec![],
        export_stdio_kinds: LOWPOLY_EXPORT_STDIO_KINDS.iter().map(|kind| (*kind).into()).collect(),
        import_stdio_kinds: LOWPOLY_IMPORT_STDIO_KINDS.iter().map(|kind| (*kind).into()).collect(),
    }
}
//#endregion 🔖️ArtifactKind

/// 📸️ The snapshot facet's schema leaves (rust, typescript, graphql, json schema, proto).
pub fn snapshot_leaves() -> semio_framework_schema_registry::FacetLeaves {
    ::semio_framework_schema_registry::register_schema_leaf_documents(&[
        ::semio_framework_schema_registry::SchemaLeafDocument { scope: "s.lowpoly.lowpoly", export: "snapshot", format: ::semio_framework_schema_registry::SchemaFormat::Rust, path: "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🦀️.rs" },
        ::semio_framework_schema_registry::SchemaLeafDocument { scope: "s.lowpoly.lowpoly", export: "snapshot", format: ::semio_framework_schema_registry::SchemaFormat::Typescript, path: "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🟦️.ts" },
        ::semio_framework_schema_registry::SchemaLeafDocument { scope: "s.lowpoly.lowpoly", export: "snapshot", format: ::semio_framework_schema_registry::SchemaFormat::Graphql, path: "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🔗️.graphql" },
        ::semio_framework_schema_registry::SchemaLeafDocument { scope: "s.lowpoly.lowpoly", export: "snapshot", format: ::semio_framework_schema_registry::SchemaFormat::Protobuf, path: "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🛰️.proto" },
    ]);
    semio_framework_schema_registry::install_default_schema_leaf_reader(semio_plugin::reactor::package_asset);
    semio_framework_schema_registry::FacetLeaves { rust: "", typescript: "", graphql: "", json_schema: include_str!("🔣️.json"), proto: "" }
}

impl LowpolySnapshot{
    pub fn validate_paint_pixels(&self)->Result<(),crate::paint_texture::PaintTextureError>{for object in &self.objects{let bytes=object.texture_side()*object.texture_side()*4;for layer in &object.paint_layers{if !layer.pixels.is_empty()&&layer.pixels.len()!=bytes{return Err(crate::paint_texture::PaintTextureError{actual_bytes:layer.pixels.len()});}}}Ok(())}
}
