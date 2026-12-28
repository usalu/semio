//! 🧬️ Lowpoly diff schema — sparse edits over the artifact: a positional object row delta whose patches carry the object's own
//! field patch, an ordered list of paint-layer edits and an ordered list of selection motions applied to its mesh.

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🧩️Modules
#[path = "."]
pub mod standards {
    #[path = "."]
    pub mod v1 {
        #[path = "."]
        pub mod subsets {
            #[path = "."]
            pub mod any {
                #[path = "."]
                pub mod io {
                    #[path = "."]
                    pub mod component {
                        #[path = "."]
                        pub mod binary {
                            #[path = "../../🚪️io/💾️binary/🔺️diff/🦀️.rs"]
                            pub mod diff;
                        }
                        #[path = "."]
                        pub mod text {
                            #[path = "../../🚪️io/📝️text/🔺️diff/🦀️.rs"]
                            pub mod diff;
                        }
                    }
                    pub use component::*;
                }
            }
        }
    }
}
//#endregion 🧩️Modules

use semio_s_artifact_lowpoly_lowpoly_model::snapshot::{LowpolyGroup, LowpolyObject, LowpolyObjectPatch, LowpolyPaintLayer, LowpolySnapshot, LowpolyTransform};
use framework_schema::ArtifactSchema;
use protocol::{MutationDiff, Patchable};

//#region 🔖️Diff
/// 🔺️ Sparse field delta for the lowpoly artifact; persistent entries apply via [`MutationDiff`](protocol::MutationDiff). There is no
/// whole-document slot: objects are a positional row delta and every object patch is field-sparse.
#[derive(Clone, Debug, Default, PartialEq, ArtifactSchema, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
#[artifact_schema(id = "s.lowpoly.lowpoly")]
pub struct LowpolyDiff {
    #[state(artifact)]
    pub schema: Option<String>,
    #[state(artifact)]
    pub objects: Option<LowpolyObjectsDelta>,
    #[state(artifact)]
    #[value(skip_serializing_if = "Option::is_none")]
    pub groups: Option<LowpolyGroupsDelta>,
}
//#endregion 🔖️Diff

//#region 🔖️DeltaHelpers
protocol::list_delta! {
    /// 🧩 Positional row delta for `objects`.
    pub LowpolyObjectsDelta { removal: LowpolyObjectRemoval, insertion: LowpolyObjectInsertion, relocation: LowpolyObjectRelocation, modification: LowpolyObjectsModification, row: LowpolyObject, patch: LowpolyObjectPatchEntry, list: Vec<LowpolyObject>, key: String = by LowpolyObjectKeys, values_only }
}

/// 🔑️ Keys the foreign `LowpolyObject` rows of their list delta by `id`.
pub(crate) struct LowpolyObjectKeys;

impl protocol::list_delta::KeyOf<LowpolyObject> for LowpolyObjectKeys {
    type Key = String;
    fn key_of(row: &LowpolyObject) -> String { row.id.clone() }
}

protocol::list_delta! {
    /// 🗂️ Positional row delta for `groups`.
    pub LowpolyGroupsDelta { removal: LowpolyGroupRemoval, insertion: LowpolyGroupInsertion, relocation: LowpolyGroupRelocation, modification: LowpolyGroupsModification, row: LowpolyGroup, patch: LowpolyGroupPatch, list: Vec<LowpolyGroup>, key: String = by LowpolyGroupKeys, values_only }
}

/// 🔑️ Keys the foreign `LowpolyGroup` rows of their list delta by `id`.
pub(crate) struct LowpolyGroupKeys;

impl protocol::list_delta::KeyOf<LowpolyGroup> for LowpolyGroupKeys {
    type Key = String;
    fn key_of(row: &LowpolyGroup) -> String { row.id.clone() }
}

/// 🩹 A group's field patch: its name and its whole member list.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
pub struct LowpolyGroupPatch {
    pub name: Option<String>,
    pub members: Option<Vec<String>>,
}

impl protocol::list_delta::RowPatch<LowpolyGroup> for LowpolyGroupPatch {
    fn commit_into(&self, row: &mut LowpolyGroup, _capability: protocol::ApplyCapability) -> Result<(), protocol::MutationApplyError> {
        if let Some(name) = &self.name {
            row.name = name.clone();
        }
        if let Some(members) = &self.members {
            row.members = members.clone();
        }
        Ok(())
    }
    fn absorb(&mut self, later: Self) {
        if later.name.is_some() {
            self.name = later.name;
        }
        if later.members.is_some() {
            self.members = later.members;
        }
    }
    fn inverse(&self, row: &LowpolyGroup) -> Self {
        Self { name: self.name.as_ref().map(|_| row.name.clone()), members: self.members.as_ref().map(|_| row.members.clone()) }
    }
    fn is_empty(&self) -> bool {
        self.name.is_none() && self.members.is_none()
    }
}

/// 🩹 One patched object entry: the object's own field patch, then its paint-layer edits, then its sparse mesh deltas, then
/// its mesh vertex positions and the Normal channels they rewrote, in that order.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
pub struct LowpolyObjectPatchEntry {
    pub patch: LowpolyObjectPatch,
    pub paint_layers: Option<LowpolyPaintLayersDelta>,
    pub mesh_vertices: Vec<LowpolyVertexPosition>,
    pub mesh_attributes: Vec<semio_s_artifact_lowpoly_lowpoly_model::managed_mesh::LowpolyMeshAttribute>,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub mesh_deltas: Vec<semio_s_artifact_lowpoly_lowpoly_model::managed_mesh::LowpolyMeshDelta>,
}

/// 🖌️ Ordered paint-layer edits under an object patch (layers are addressed by index and carry no identity).
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
pub struct LowpolyPaintLayersDelta {
    pub edits: Vec<LowpolyPaintEdit>,
}

/// ✏️ One edit of an object's paint-layer list; edits apply in order.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
#[value(tag = "op", rename_all = "camelCase")]
pub enum LowpolyPaintEdit {
    Insert { index: u32, layer: LowpolyPaintLayer },
    Remove { index: u32 },
    Replace { index: u32, layer: LowpolyPaintLayer },
    Patch { index: u32, patch: LowpolyPaintLayerPatch },
    Stroke { index: u32, runs: Vec<PixelRun> },
    Move { index: u32, to: u32 },
}

/// 📍️ One vertex of an object's managed mesh at an absolute position; the central applier writes it, recomputes the normals and
/// re-derives the mesh handle.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct LowpolyVertexPosition {
    pub vertex: u32,
    pub position: [f32; 3],
}

/// 🩹 Paint-layer metadata patch.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
pub struct LowpolyPaintLayerPatch {
    pub name: Option<String>,
    pub visible: Option<bool>,
    pub opacity: Option<f32>,
    pub blend_mode: Option<String>,
}
//#endregion 🔖️DeltaHelpers

//#region 🔁️Re-exports
/// 🔁️ Entities this module's schema exports and its crate declares elsewhere.
//#endregion 🔁️Re-exports


impl protocol::list_delta::RowPatch<LowpolyObject> for LowpolyObjectPatchEntry {
    fn commit_into(&self, row: &mut LowpolyObject, _capability: protocol::ApplyCapability) -> Result<(), protocol::MutationApplyError> {
        row.apply_patch(&self.patch);
        if let Some(paint) = &self.paint_layers {
            row.paint_layers = paint_edits_after(&row.paint_layers, &paint.edits, row.texture_side()).map_err(|error| error.under(["paintLayers"]))?;
        }
        if !self.mesh_deltas.is_empty() {
            let mut state = row.mesh_state.take().ok_or_else(|| protocol::MutationApplyError::new("mutation.apply.missing-target", "a mesh delta needs the object's managed mesh").at(["meshDeltas"]))?;
            for (index, delta) in self.mesh_deltas.iter().enumerate() {
                delta.apply(&mut state).map_err(|_| protocol::MutationApplyError::new("mutation.apply.invalid-index", "the mesh delta does not fit the mesh").at(["meshDeltas".to_string(), index.to_string()]))?;
            }
            if self.patch.mesh.is_none() {
                row.mesh = Some(semio_s_artifact_lowpoly_lowpoly_model::snapshot::managed_mesh_child_handle(&row.id, &state));
            }
            row.mesh_state = Some(state);
        }
        if !self.mesh_vertices.is_empty() || !self.mesh_attributes.is_empty() {
            let state = row.mesh_state.clone().ok_or_else(|| protocol::MutationApplyError::new("mutation.apply.missing-target", "mesh vertex positions need the object's managed mesh").at(["meshVertices"]))?;
            let mut mesh = state.into_mesh().map_err(|_| protocol::MutationApplyError::new("mutation.apply.invalid-base", "the object's managed mesh does not decode").at(["meshVertices"]))?;
            for (index, vertex) in self.mesh_vertices.iter().enumerate() {
                mesh.set_vertex_position(semio_framework_3d::mesh::VertexId(vertex.vertex), semio_framework_3d::mesh::Vec3(vertex.position)).map_err(|_| protocol::MutationApplyError::new("mutation.apply.invalid-index", "the mesh vertex does not exist").at(["meshVertices".to_string(), index.to_string()]))?;
            }
            for (index, channel) in self.mesh_attributes.iter().enumerate() {
                let attribute = semio_framework_3d::mesh::MeshAttribute { domain: channel.domain, semantic: channel.semantic, interpolation: channel.interpolation, values: channel.values.clone(), indices: channel.indices.clone() };
                mesh.set_attribute(channel.name.clone(), attribute).map_err(|_| protocol::MutationApplyError::new("mutation.apply.invalid-target", "the mesh attribute channel does not fit the mesh").at(["meshAttributes".to_string(), index.to_string()]))?;
            }
            mesh.recompute_normals().map_err(|_| protocol::MutationApplyError::new("mutation.apply.invalid-motion", "the vertex positions degenerate the mesh").at(["meshVertices"]))?;
            let state = semio_s_artifact_lowpoly_lowpoly_model::managed_mesh::LowpolyMeshState::from_mesh(mesh);
            if self.patch.mesh.is_none() {
                row.mesh = Some(semio_s_artifact_lowpoly_lowpoly_model::snapshot::managed_mesh_child_handle(&row.id, &state));
            }
            row.mesh_state = Some(state);
        }
        Ok(())
    }
    fn absorb(&mut self, later: Self) {
        let patch = compose_object_patch(&self.patch, &later.patch);
        let replaced = later.patch.mesh_state.is_some();
        let mut mesh_vertices: Vec<LowpolyVertexPosition> = if replaced { Vec::new() } else { self.mesh_vertices.iter().filter(|row| later.mesh_vertices.iter().all(|overwritten| overwritten.vertex != row.vertex)).cloned().collect() };
        mesh_vertices.extend(later.mesh_vertices.iter().cloned());
        mesh_vertices.sort_by_key(|row| row.vertex);
        let mut mesh_attributes: Vec<semio_s_artifact_lowpoly_lowpoly_model::managed_mesh::LowpolyMeshAttribute> = if replaced { Vec::new() } else { self.mesh_attributes.iter().filter(|row| later.mesh_attributes.iter().all(|overwritten| overwritten.name != row.name)).cloned().collect() };
        mesh_attributes.extend(later.mesh_attributes.iter().cloned());
        mesh_attributes.sort_by(|left, right| left.name.cmp(&right.name));
        let paint_layers = match (self.paint_layers.take(), later.paint_layers) {
            (None, None) => None,
            (first, later) => Some(LowpolyPaintLayersDelta { edits: canonical_paint_edits(first.iter().chain(later.iter()).flat_map(|delta| delta.edits.iter().cloned()).collect()) }),
        };
        let mut mesh_deltas = if replaced { Vec::new() } else { std::mem::take(&mut self.mesh_deltas) };
        mesh_deltas.extend(later.mesh_deltas);
        *self = Self { patch, paint_layers, mesh_vertices, mesh_attributes, mesh_deltas };
    }
    fn inverse(&self, row: &LowpolyObject) -> Self {
        let restores_mesh = (!self.mesh_vertices.is_empty() || !self.mesh_attributes.is_empty()) && self.patch.mesh_state.is_none();
        let base_state = row.mesh_state.as_ref();
        let base_vertices = base_state.map(|state| state.vertices.as_slice()).unwrap_or_default();
        let mut mesh_deltas = Vec::new();
        if let Some(base) = base_state.filter(|_| !self.mesh_deltas.is_empty()) {
            let mut state = base.clone();
            for delta in &self.mesh_deltas {
                let held = state.clone();
                if delta.apply(&mut state).is_err() {
                    break;
                }
                mesh_deltas.push(semio_s_artifact_lowpoly_lowpoly_model::managed_mesh::LowpolyMeshDelta::between(&state, &held));
            }
            mesh_deltas.reverse();
        }
        let restores_mesh = restores_mesh || !mesh_deltas.is_empty();
        Self {
                        patch: LowpolyObjectPatch {
                name: self.patch.name.as_ref().map(|_| row.name.clone()),
                smooth_shading: self.patch.smooth_shading.map(|_| row.smooth_shading),
                position: self.patch.position.map(|_| row.transform.position),
                rotation: self.patch.rotation.map(|_| row.transform.rotation),
                scale: self.patch.scale.map(|_| row.transform.scale),
                mesh: (restores_mesh || self.patch.mesh.is_some()).then(|| row.mesh.clone()),
                mesh_content: self.patch.mesh_content.as_ref().map(|_| row.mesh_content.clone()),
                mesh_state: self.patch.mesh_state.as_ref().map(|_| row.mesh_state.clone()),
                texture_size: self.patch.texture_size.map(|_| row.texture_side() as u32),
            },
            paint_layers: self.paint_layers.as_ref().map(|paint| LowpolyPaintLayersDelta { edits: paint_edits_inverse(&row.paint_layers, &paint.edits) }),
            mesh_vertices: if restores_mesh { self.mesh_vertices.iter().filter_map(|vertex| base_vertices.get(vertex.vertex as usize).map(|held| LowpolyVertexPosition { vertex: vertex.vertex, position: held.position })).collect() } else { Vec::new() },
            mesh_attributes: if restores_mesh { self.mesh_attributes.iter().filter_map(|channel| base_state.and_then(|state| state.attributes.iter().find(|held| held.name == channel.name)).cloned()).collect() } else { Vec::new() },
            mesh_deltas,
        }
    }
    fn is_empty(&self) -> bool {
        self.patch == LowpolyObjectPatch::default() && self.paint_layers.as_ref().is_none_or(|paint| paint.edits.is_empty()) && self.mesh_vertices.is_empty() && self.mesh_attributes.is_empty() && self.mesh_deltas.is_empty()
    }
}

/// ➕️ The patch `first` then `later` amount to: every later slot wins.
fn compose_object_patch(first: &LowpolyObjectPatch, later: &LowpolyObjectPatch) -> LowpolyObjectPatch {
    LowpolyObjectPatch {
        name: later.name.clone().or_else(|| first.name.clone()),
        smooth_shading: later.smooth_shading.or(first.smooth_shading),
        position: later.position.or(first.position),
        rotation: later.rotation.or(first.rotation),
        scale: later.scale.or(first.scale),
        mesh: later.mesh.clone().or_else(|| first.mesh.clone()),
        mesh_content: later.mesh_content.clone().or_else(|| first.mesh_content.clone()),
        mesh_state: later.mesh_state.clone().or_else(|| first.mesh_state.clone()),
        texture_size: later.texture_size.or(first.texture_size),
    }
}

//#region 🔖️PaintEdits
fn paint_edit_error(code: &str, message: &str, index: usize) -> protocol::MutationApplyError {
    protocol::MutationApplyError::new(code, message).at(["edits".to_string(), index.to_string()])
}

fn patch_layer(layer: &mut LowpolyPaintLayer, patch: &LowpolyPaintLayerPatch) {
    if let Some(value) = &patch.name {
        layer.name = value.clone();
    }
    if let Some(value) = patch.visible {
        layer.visible = value;
    }
    if let Some(value) = patch.opacity {
        layer.opacity = value;
    }
    if let Some(value) = &patch.blend_mode {
        layer.blend_mode = value.clone();
    }
}

fn stroke_layer(layer: &mut LowpolyPaintLayer, runs: &[PixelRun], side: usize) -> Option<()> {
    let mut pixels = layer.materialized_pixels(side).ok()?;
    for run in runs {
        let start = run.offset as usize;
        let end = start.checked_add(run.bytes.len()).filter(|end| *end <= pixels.len())?;
        pixels[start..end].copy_from_slice(&run.bytes);
    }
    layer.pixels = pixels;
    if layer.pixels.iter().all(|byte| *byte == 0) {
        layer.pixels = Vec::new();
    }
    Some(())
}

/// ▶️ Applies the paint-layer edits in order onto `layers`.
pub fn paint_edits_after(layers: &[LowpolyPaintLayer], edits: &[LowpolyPaintEdit], side: usize) -> Result<Vec<LowpolyPaintLayer>, protocol::MutationApplyError> {
    for layer in layers { layer.validate_pixels().map_err(|error|paint_edit_error("lowpoly.paint.invalid-texture",&error.to_string(),0))?; }
    for (position,edit) in edits.iter().enumerate(){if let LowpolyPaintEdit::Insert{layer,..}|LowpolyPaintEdit::Replace{layer,..}=edit{layer.validate_pixels().map_err(|error|paint_edit_error("lowpoly.paint.invalid-texture",&error.to_string(),position))?;}}
    let mut next: Vec<LowpolyPaintLayer> = Vec::new();
    next.extend_from_slice(layers);
    for (position, edit) in edits.iter().enumerate() {
        match edit {
            LowpolyPaintEdit::Insert { index, layer } if *index as usize <= next.len() => next.insert(*index as usize, layer.clone()),
            LowpolyPaintEdit::Insert { .. } => return Err(paint_edit_error("mutation.apply.invalid-index", "added paint layer index is out of range", position)),
            LowpolyPaintEdit::Remove { index } if (*index as usize) < next.len() => {
                next.remove(*index as usize);
            }
            LowpolyPaintEdit::Replace { index, layer } if (*index as usize) < next.len() => next[*index as usize] = layer.clone(),
            LowpolyPaintEdit::Patch { index, patch } if (*index as usize) < next.len() => patch_layer(&mut next[*index as usize], patch),
            LowpolyPaintEdit::Move { index, to } if (*index as usize) < next.len() && (*to as usize) < next.len() => {
                let layer = next.remove(*index as usize);
                next.insert(*to as usize, layer);
            }
            LowpolyPaintEdit::Stroke { index, runs } if (*index as usize) < next.len() => {
                stroke_layer(&mut next[*index as usize], runs, side).ok_or_else(|| paint_edit_error("mutation.apply.invalid-index", "paint stroke byte range is out of bounds", position))?;
            }
            _ => return Err(paint_edit_error("mutation.apply.invalid-index", "paint layer index is out of range", position)),
        }
    }
    Ok(next)
}

fn compose_layer_patches(first: &LowpolyPaintLayerPatch, later: &LowpolyPaintLayerPatch) -> LowpolyPaintLayerPatch {
    LowpolyPaintLayerPatch { name: later.name.clone().or_else(|| first.name.clone()), visible: later.visible.or(first.visible), opacity: later.opacity.or(first.opacity), blend_mode: later.blend_mode.clone().or_else(|| first.blend_mode.clone()) }
}

fn merge_paint_edits(top: &LowpolyPaintEdit, next: &LowpolyPaintEdit) -> Option<Option<LowpolyPaintEdit>> {
    use LowpolyPaintEdit::{Insert, Move, Patch, Remove, Replace, Stroke};
    let applied = |layer: &LowpolyPaintLayer, edit: &LowpolyPaintEdit| -> Option<LowpolyPaintLayer> {
        let at_zero = match edit {
            Patch { patch, .. } => Patch { index: 0, patch: patch.clone() },
            Stroke { runs, .. } => Stroke { index: 0, runs: runs.clone() },
            _ => return None,
        };
        paint_edits_after(std::slice::from_ref(layer), &[at_zero], semio_s_artifact_lowpoly_lowpoly_model::paint_texture::paint_side(layer.pixels.len()).or_else(|| matches!(edit, Patch { .. }).then_some(0))?).ok()?.into_iter().next()
    };
    match (top, next) {
        (Insert { index, .. }, Remove { index: removed }) if index == removed => Some(None),
        (Insert { index, layer }, Patch { index: at, .. } | Stroke { index: at, .. }) if index == at => applied(layer, next).map(|layer| Some(Insert { index: *index, layer })),
        (Insert { index, .. }, Replace { index: at, layer }) if index == at => Some(Some(Insert { index: *index, layer: layer.clone() })),
        (Replace { index, layer }, Patch { index: at, .. } | Stroke { index: at, .. }) if index == at => applied(layer, next).map(|layer| Some(Replace { index: *index, layer })),
        (Replace { index, .. }, Replace { index: at, layer }) if index == at => Some(Some(Replace { index: *index, layer: layer.clone() })),
        (Replace { index, .. } | Patch { index, .. } | Stroke { index, .. }, Remove { index: removed }) if index == removed => Some(Some(Remove { index: *index })),
        (Patch { index, .. } | Stroke { index, .. }, Replace { index: at, layer }) if index == at => Some(Some(Replace { index: *index, layer: layer.clone() })),
        (Patch { index, patch: first }, Patch { index: at, patch: later }) if index == at => Some(Some(Patch { index: *index, patch: compose_layer_patches(first, later) })),
        (Stroke { index, runs: first }, Stroke { index: at, runs: later }) if index == at => Some(Some(Stroke { index: *index, runs: first.iter().chain(later).cloned().collect() })),
        (Remove { index }, Insert { index: at, layer }) if index == at => Some(Some(Replace { index: *index, layer: layer.clone() })),
        (Move { index, to }, Move { index: from, to: end }) if to == from => Some((index != end).then(|| paint_move(*index, *end))),
        (Move { index, to }, Move { index: from, to: end }) if index == from && to == end && index.abs_diff(*to) == 1 => Some(None),
        _ => None,
    }
}

/// ↕️ The canonical `move` edit: the two spellings of a swap of neighbours are one, written upwards.
fn paint_move(index: u32, to: u32) -> LowpolyPaintEdit {
    if index.abs_diff(to) == 1 { LowpolyPaintEdit::Move { index: index.min(to), to: index.max(to) } } else { LowpolyPaintEdit::Move { index, to } }
}

/// ↕️ The `move` edits that sort the surviving base layers back into base order, the farthest displaced first, so one
/// recorded move is undone by one move.
fn paint_moves_restoring(slots: &[Option<usize>]) -> Vec<LowpolyPaintEdit> {
    let mut order: Vec<usize> = slots.iter().flatten().copied().collect();
    let mut sorted = order.clone();
    sorted.sort_unstable();
    let mut moves = Vec::new();
    while let Some((at, rank, _)) = order.iter().enumerate().map(|(at, origin)| (at, sorted.partition_point(|held| held < origin))).map(|(at, rank)| (at, rank, at.abs_diff(rank))).filter(|(_, _, distance)| *distance > 0).max_by_key(|(at, _, distance)| (*distance, usize::MAX - at)) {
        let origin = order.remove(at);
        order.insert(rank, origin);
        moves.push(paint_move(at as u32, rank as u32));
    }
    moves
}

/// ➕️ Canonical form of an edit sequence: adjacent edits of one layer fold (insert∘remove cancels, patches compose, strokes
/// concatenate, remove∘insert replaces).
pub fn canonical_paint_edits(edits: Vec<LowpolyPaintEdit>) -> Vec<LowpolyPaintEdit> {
    let mut stack: Vec<LowpolyPaintEdit> = Vec::new();
    for edit in edits {
        let mut pending = Some(edit);
        while let Some(current) = pending.take() {
            match stack.last().and_then(|top| merge_paint_edits(top, &current)) {
                Some(merged) => {
                    stack.pop();
                    pending = merged;
                }
                None => stack.push(current),
            }
        }
    }
    stack
}

/// ↩️ The edits that turn the layer list `edits` leaves behind back into `base`, read row by row off `base`: layers the edits
/// inserted are removed (highest index first), the survivors are moved back into base order, layers they removed are
/// reinserted at their base index (lowest first), and every surviving base layer they touched is written back — replaced whole, or only the metadata fields and pixel runs they touched.
fn paint_edits_inverse(base: &[LowpolyPaintLayer], edits: &[LowpolyPaintEdit]) -> Vec<LowpolyPaintEdit> {
    #[derive(Default)]
    struct Touch {
        replaced: bool,
        name: bool,
        visible: bool,
        opacity: bool,
        blend_mode: bool,
        runs: Vec<(u32, usize)>,
    }
    let mut slots: Vec<Option<usize>> = (0..base.len()).map(Some).collect();
    let mut touched: std::collections::BTreeMap<usize, Touch> = std::collections::BTreeMap::new();
    for edit in edits {
        match edit {
            LowpolyPaintEdit::Insert { index, .. } if *index as usize <= slots.len() => slots.insert(*index as usize, None),
            LowpolyPaintEdit::Remove { index } if (*index as usize) < slots.len() => {
                slots.remove(*index as usize);
            }
            LowpolyPaintEdit::Move { index, to } if (*index as usize) < slots.len() && (*to as usize) < slots.len() => {
                let slot = slots.remove(*index as usize);
                slots.insert(*to as usize, slot);
            }
            LowpolyPaintEdit::Replace { index, .. } => {
                if let Some(Some(origin)) = slots.get(*index as usize) {
                    touched.entry(*origin).or_default().replaced = true;
                }
            }
            LowpolyPaintEdit::Patch { index, patch } => {
                if let Some(Some(origin)) = slots.get(*index as usize) {
                    let touch = touched.entry(*origin).or_default();
                    touch.name |= patch.name.is_some();
                    touch.visible |= patch.visible.is_some();
                    touch.opacity |= patch.opacity.is_some();
                    touch.blend_mode |= patch.blend_mode.is_some();
                }
            }
            LowpolyPaintEdit::Stroke { index, runs } => {
                if let Some(Some(origin)) = slots.get(*index as usize) {
                    touched.entry(*origin).or_default().runs.extend(runs.iter().map(|run| (run.offset, run.bytes.len())));
                }
            }
            _ => {}
        }
    }
    let survivors: Vec<usize> = slots.iter().flatten().copied().collect();
    let removals = slots.iter().enumerate().rev().filter(|(_, origin)| origin.is_none()).map(|(index, _)| LowpolyPaintEdit::Remove { index: index as u32 });
    let reinserts = base.iter().enumerate().filter(|(index, _)| !survivors.contains(index)).map(|(index, layer)| LowpolyPaintEdit::Insert { index: index as u32, layer: layer.clone() });
    let restores = touched.iter().filter(|(origin, _)| survivors.contains(origin)).flat_map(|(origin, touch)| {
        let layer = &base[*origin];
        let index = *origin as u32;
        let rows: Vec<LowpolyPaintEdit> = if touch.replaced {
            vec![LowpolyPaintEdit::Replace { index, layer: layer.clone() }]
        } else {
            let patch = LowpolyPaintLayerPatch { name: touch.name.then(|| layer.name.clone()), visible: touch.visible.then_some(layer.visible), opacity: touch.opacity.then_some(layer.opacity), blend_mode: touch.blend_mode.then(|| layer.blend_mode.clone()) };
            let metadata = (patch != LowpolyPaintLayerPatch::default()).then_some(LowpolyPaintEdit::Patch { index, patch });
            let runs: Vec<PixelRun> = touch.runs.iter().map(|(offset, length)| PixelRun { offset: *offset, bytes: if layer.pixels.is_empty() { vec![0; *length] } else { layer.pixels.get(*offset as usize..*offset as usize + *length).map(<[u8]>::to_vec).unwrap_or_default() } }).collect();
            metadata.into_iter().chain((!runs.is_empty()).then_some(LowpolyPaintEdit::Stroke { index, runs })).collect()
        };
        rows
    });
    canonical_paint_edits(removals.chain(paint_moves_restoring(&slots)).chain(reinserts).chain(restores).collect())
}
//#endregion 🔖️PaintEdits

impl MutationDiff<LowpolySnapshot> for LowpolyDiff {}

impl protocol::ColdMutationDiff<LowpolySnapshot> for LowpolyDiff {
    fn absorb(&mut self, other: Self) {
        if other.schema.is_some() {
            self.schema = other.schema;
        }
        self.objects = match (self.objects.take(), other.objects) {
            (Some(mut first), Some(later)) => {
                first.absorb(later);
                Some(first)
            }
            (first, later) => later.or(first),
        };
        self.groups = match (self.groups.take(), other.groups) {
            (Some(mut first), Some(later)) => {
                first.absorb(later);
                Some(first)
            }
            (first, later) => later.or(first),
        };
    }

    fn apply(&self, unpublished: &mut LowpolySnapshot, capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        let invalid = |error: semio_s_artifact_lowpoly_lowpoly_model::paint_texture::PaintTextureError| paint_edit_error("lowpoly.paint.invalid-texture", &error.to_string(), 0);
        unpublished.validate_paint_pixels().map_err(invalid)?;
        let mut patched = None;
        let mut replaced = None;
        if let Some(delta) = &self.objects {
            let parts = delta.clone().into_parts();
            let staged = parts.stage_modifications(&unpublished.objects, capability);
            parts.retire_cold();
            match staged.map_err(|error| error.under(["objects"]))? {
                Some(rows) => patched = Some(rows),
                None => replaced = Some(delta.commit_onto(&unpublished.objects, capability).map_err(|error| error.under(["objects"]))?),
            }
        }
        let groups = self.groups.as_ref().map(|delta| delta.commit_onto(&unpublished.groups, capability).map_err(|error| error.under(["groups"]))).transpose()?;
        for object in patched.iter().flatten().map(|(_, object)| object).chain(replaced.iter().flatten()) {
            let bytes = object.texture_side() * object.texture_side() * 4;
            if let Some(layer) = object.paint_layers.iter().find(|layer| !layer.pixels.is_empty() && layer.pixels.len() != bytes) {
                return Err(invalid(semio_s_artifact_lowpoly_lowpoly_model::paint_texture::PaintTextureError { actual_bytes: layer.pixels.len() }));
            }
        }
        if let Some(schema) = &self.schema {
            unpublished.schema = schema.clone();
        }
        for (at, object) in patched.into_iter().flatten() {
            unpublished.objects[at] = object;
        }
        if let Some(objects) = replaced {
            unpublished.objects = objects;
        }
        if let Some(groups) = groups {
            unpublished.groups = groups;
        }
        Ok(())
    }
}

impl protocol::DiffAlgebra<LowpolySnapshot> for LowpolyDiff {
    fn is_empty(&self) -> bool {
        self.schema.is_none() && self.objects.as_ref().is_none_or(LowpolyObjectsDelta::is_empty) && self.groups.as_ref().is_none_or(LowpolyGroupsDelta::is_empty)
    }
}

impl protocol::ColdDiffAlgebra<LowpolySnapshot> for LowpolyDiff {
    fn inverse(&self, base: &LowpolySnapshot) -> Self {
        Self { schema: self.schema.as_ref().map(|_| base.schema.clone()), objects: self.objects.as_ref().map(|delta| delta.inverse(&base.objects)), groups: self.groups.as_ref().map(|delta| delta.inverse(&base.groups)) }
    }
}

//#region 🔖️Builders
/// 🏗️ Objects-add field delta (inserted at `index`, or appended when `index` is past the end).
pub fn diff_objects_add(index: usize, item: LowpolyObject, base: &LowpolySnapshot) -> LowpolyDiff {
    LowpolyDiff { objects: Some(LowpolyObjectsDelta::insertion(index.min(base.objects.len()), item)), ..LowpolyDiff::default() }
}

/// 🏗️ Objects-remove field delta: the object at `index` of `base`.
pub fn diff_objects_remove(index: usize, base: &LowpolySnapshot) -> LowpolyDiff {
    LowpolyDiff { objects: Some(LowpolyObjectsDelta::removal(&base.objects, index)), ..LowpolyDiff::default() }
}

/// 🏗️ Objects-move field delta: the object `id` moves to position `to_index` of the after list (clamped).
pub fn diff_objects_move(id: &str, to_index: usize, base: &LowpolySnapshot) -> LowpolyDiff {
    let objects = match base.objects.iter().position(|existing| existing.id == id) {
        Some(from) => LowpolyObjectsDelta::relocation(&base.objects, from, to_index.min(base.objects.len() - 1)),
        None => LowpolyObjectsDelta::default(),
    };
    LowpolyDiff { objects: Some(objects), ..LowpolyDiff::default() }
}

/// 🏗️ Group-add field delta (inserted at `index`, or appended when `index` is past the end).
pub fn diff_group_add(index: usize, group: LowpolyGroup, base: &LowpolySnapshot) -> LowpolyDiff {
    LowpolyDiff { groups: Some(LowpolyGroupsDelta::insertion(index.min(base.groups.len()), group)), ..LowpolyDiff::default() }
}

/// 🏗️ Group-remove field delta: the group at `index` of `base`.
pub fn diff_group_remove(index: usize, base: &LowpolySnapshot) -> LowpolyDiff {
    LowpolyDiff { groups: Some(LowpolyGroupsDelta::removal(&base.groups, index)), ..LowpolyDiff::default() }
}

/// 🏗️ Group-patch field delta.
pub fn diff_group_patch(id: String, patch: LowpolyGroupPatch) -> LowpolyDiff {
    LowpolyDiff { groups: Some(LowpolyGroupsDelta::modification(id, patch)), ..LowpolyDiff::default() }
}

fn diff_object_entry(id: String, entry: LowpolyObjectPatchEntry) -> LowpolyDiff {
    LowpolyDiff { objects: Some(LowpolyObjectsDelta::modification(id, entry)), ..LowpolyDiff::default() }
}

/// 🏗️ Objects-patch field delta.
pub fn diff_objects_patch(id: String, patch: LowpolyObjectPatch) -> LowpolyDiff {
    diff_object_entry(id, LowpolyObjectPatchEntry { patch, ..Default::default() })
}

fn diff_paint_edit(object_id: String, edit: LowpolyPaintEdit) -> LowpolyDiff {
    diff_object_entry(object_id, LowpolyObjectPatchEntry { paint_layers: Some(LowpolyPaintLayersDelta { edits: vec![edit] }), ..Default::default() })
}

/// 🏗️ Add-paint-layer field delta.
pub fn diff_add_paint_layer(object_id: String, index: usize, layer: LowpolyPaintLayer) -> LowpolyDiff {
    diff_paint_edit(object_id, LowpolyPaintEdit::Insert { index: index as u32, layer })
}

/// 🏗️ Remove-paint-layer field delta.
pub fn diff_remove_paint_layer(object_id: String, index: usize) -> LowpolyDiff {
    diff_paint_edit(object_id, LowpolyPaintEdit::Remove { index: index as u32 })
}

/// 🏗️ Move-paint-layer field delta.
pub fn diff_move_paint_layer(object_id: String, index: usize, to: usize) -> LowpolyDiff {
    diff_paint_edit(object_id, paint_move(index as u32, to as u32))
}

/// 🏗️ Resize-paint-texture field delta: the object's new side and every repainted layer.
pub fn diff_resize_paint_texture(object_id: String, size: u32, layers: Vec<(usize, LowpolyPaintLayer)>) -> LowpolyDiff {
    let edits: Vec<LowpolyPaintEdit> = layers.into_iter().map(|(index, layer)| LowpolyPaintEdit::Replace { index: index as u32, layer }).collect();
    diff_object_entry(object_id, LowpolyObjectPatchEntry { patch: LowpolyObjectPatch { texture_size: Some(size), ..Default::default() }, paint_layers: (!edits.is_empty()).then_some(LowpolyPaintLayersDelta { edits }), ..Default::default() })
}

/// 🏗️ Patch-paint-layer field delta.
pub fn diff_patch_paint_layer(object_id: String, index: usize, patch: LowpolyPaintLayerPatch) -> LowpolyDiff {
    diff_paint_edit(object_id, LowpolyPaintEdit::Patch { index: index as u32, patch })
}

/// 🏗️ Paint-stroke field delta.
pub fn diff_paint_stroke(object_id: String, layer_index: usize, runs: Vec<PixelRun>) -> LowpolyDiff {
    diff_paint_edit(object_id, LowpolyPaintEdit::Stroke { index: layer_index as u32, runs })
}

/// 🏗️ Mesh-vertex field delta: the absolute positions the named vertices of the object's managed mesh move to, and the absolute
/// content of the Normal channels the same motion rewrote.
pub fn diff_mesh_vertices(object_id: String, mesh_vertices: Vec<LowpolyVertexPosition>, mesh_attributes: Vec<semio_s_artifact_lowpoly_lowpoly_model::managed_mesh::LowpolyMeshAttribute>) -> LowpolyDiff {
    diff_object_entry(object_id, LowpolyObjectPatchEntry { mesh_vertices, mesh_attributes, ..Default::default() })
}

/// 🏗️ Sparse-mesh-change field delta of one object.
pub fn diff_mesh_delta(object_id: String, delta: semio_s_artifact_lowpoly_lowpoly_model::managed_mesh::LowpolyMeshDelta) -> LowpolyDiff {
    diff_object_entry(object_id, LowpolyObjectPatchEntry { mesh_deltas: vec![delta], ..Default::default() })
}
//#endregion 🔖️Builders

use semio_s_artifact_lowpoly_lowpoly_model::PixelRun;

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

//#region 🧲️SelectionMotion
/// 🧲️ What one relative selection leaf (`move-selection`, `rotate-selection`, `scale-selection`) does to the vertices it
/// names on one object's persisted mesh. Offsets and pivots are in mesh coordinates. Rotation axes and scale factors use
/// document coordinates so a placed object follows the visible gumball axes. The leaf carries the motion, so it replays
/// onto whatever mesh the object holds by then (design `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️30/NON-DESTRUCTIVE-HISTORY-EDITING/📋️design.md` §5, §17.6).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LowpolySelectionMotion {
    Offset([f32; 3]),
    Turn { pivot: [f32; 3], axis: [f32; 3], angle: f32 },
    Stretch { pivot: [f32; 3], factor: [f32; 3], frame: [f32; 4] },
}
/// 📐️ A scale in its captured document-space quaternion frame, or its inverse for normal transport.
pub fn lowpoly_oriented_scale_linear(factor: [f32; 3], frame: [f32; 4], inverse: bool) -> Option<[[f64; 3]; 3]> {
    if factor.iter().any(|value| !value.is_finite() || *value <= 0.0) || frame.iter().any(|value| !value.is_finite()) { return None; }
    let length = frame.iter().map(|value| f64::from(*value)).fold(0.0_f64, f64::hypot);
    if length == 0.0 || !length.is_finite() { return None; }
    let [x, y, z, w] = frame.map(|value| f64::from(value) / length);
    let rotation = [
        [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y - z * w), 2.0 * (x * z + y * w)],
        [2.0 * (x * y + z * w), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z - x * w)],
        [2.0 * (x * z - y * w), 2.0 * (y * z + x * w), 1.0 - 2.0 * (x * x + y * y)],
    ];
    let scale = factor.map(|value| if inverse { 1.0 / f64::from(value) } else { f64::from(value) });
    Some(std::array::from_fn(|row| std::array::from_fn(|column| (0..3).map(|axis| rotation[row][axis] * scale[axis] * rotation[column][axis]).sum())))
}

#[cfg(test)]
mod oriented_scale_tests {
    use super::lowpoly_oriented_scale_linear;

    #[test]
    fn framed_scale_and_inverse_match_the_neutral_fixture() {
        let fixture = semio_framework_pack_json::parse(include_str!("../🧬️mutations/🔍️scale-selection/🧪️tests/🎯️oriented-frame.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        for case in fixture.get("cases").unwrap().as_array().unwrap().iter().filter(|case| case.get("expected").is_some()) {
            let vector = |name: &str| std::array::from_fn::<f32, 3, _>(|axis| case.get(name).unwrap().as_array().unwrap()[axis].as_f64().unwrap() as f32);
            let frame = std::array::from_fn(|axis| case.get("frame").unwrap().as_array().unwrap()[axis].as_f64().unwrap() as f32);
            let point = vector("point");
            let expected = vector("expected");
            let matrix = lowpoly_oriented_scale_linear(vector("factor"), frame, false).unwrap();
            let inverse = lowpoly_oriented_scale_linear(vector("factor"), frame, true).unwrap();
            let moved: [f64; 3] = std::array::from_fn(|row| (0..3).map(|column| matrix[row][column] * f64::from(point[column])).sum());
            for axis in 0..3 {
                assert!((moved[axis] - f64::from(expected[axis])).abs() < 1e-6);
                assert!(((0..3).map(|column| inverse[axis][column] * moved[column]).sum::<f64>() - f64::from(point[axis])).abs() < 1e-6);
            }
        }
        assert!(lowpoly_oriented_scale_linear([1.0; 3], [0.0; 4], false).is_none());
    }
}

impl LowpolySelectionMotion {
    /// 🫥️ Whether the motion leaves every vertex where it is: no offset, no angle, unit factors.
    pub fn is_identity(&self) -> bool {
        match self {
            Self::Offset(offset) => *offset == [0.0; 3],
            Self::Turn { angle, .. } => *angle == 0.0,
            Self::Stretch { factor, .. } => *factor == [1.0; 3],
        }
    }

    /// 🚫️ Whether the motion's own parameters degenerate any mesh: a non-finite offset, axis, pivot, angle or factor, a zero-length
    /// axis, a zero factor.
    pub fn is_degenerate(&self) -> bool {
        match self {
            Self::Offset(offset) => offset.iter().any(|value| !value.is_finite()),
            Self::Turn { pivot, axis, angle } => axis.iter().chain(pivot.iter()).any(|value| !value.is_finite()) || !angle.is_finite() || axis.iter().map(|value| f64::from(*value)).fold(0.0_f64, f64::hypot) == 0.0,
            Self::Stretch { pivot, factor, frame } => pivot.iter().any(|value| !value.is_finite()) || lowpoly_oriented_scale_linear(*factor, *frame, false).is_none(),
        }
    }

    /// 🏷️ The history label of moving `vertices` (the whole object when 0): "Move 2 vertices by (0.5, 0, 0)" /
    /// "2 Eckpunkte um (0,5; 0; 0) verschieben", and the rotate and scale twins.
    pub fn label(&self, vertices: usize) -> semio_ui_locale::LocalizedLabel {
        let number = |value: f32, german: bool| {
            let text = format!("{}", (f64::from(value) * 1_000.0).round() / 1_000.0);
            if german { text.replace('.', ",") } else { text }
        };
        let triple = |values: &[f32; 3], german: bool| values.iter().map(|value| number(*value, german)).collect::<Vec<_>>().join(if german { "; " } else { ", " });
        let (en, de) = match vertices {
            0 => ("object".to_string(), "Objekt".to_string()),
            1 => ("1 vertex".to_string(), "1 Eckpunkt".to_string()),
            count => (format!("{count} vertices"), format!("{count} Eckpunkte")),
        };
        match self {
            Self::Offset(offset) => semio_ui_locale::LocalizedLabel::native(&format!("Move {en} by ({})", triple(offset, false)), &format!("{de} um ({}) verschieben", triple(offset, true))),
            Self::Turn { axis, angle, .. } => {
                let degrees = angle.to_degrees();
                semio_ui_locale::LocalizedLabel::native(&format!("Rotate {en} by {}° about ({})", number(degrees, false), triple(axis, false)), &format!("{de} um die Achse ({}) um {}° drehen", triple(axis, true), number(degrees, true)))
            }
            Self::Stretch { factor, .. } => semio_ui_locale::LocalizedLabel::native(&format!("Scale {en} by ({})", triple(factor, false)), &format!("{de} mit ({}) skalieren", triple(factor, true))),
        }
    }
}
impl LowpolySelectionMotion {
    /// 📐️ Converts the linear motion, or its inverse for normal transport, into the current mesh frame.
    fn local_linear(&self, transform: &LowpolyTransform, inverse: bool) -> Option<[[f64; 3]; 3]> {
        let linear = match *self {
            Self::Offset(_) => return None,
            Self::Turn { axis, angle, .. } => {
                let [x, y, z] = axis.map(f64::from);
                let length = x.hypot(y).hypot(z);
                let [x, y, z] = [x / length, y / length, z / length];
                let angle = f64::from(if inverse { -angle } else { angle });
                let (s, c) = angle.sin_cos();
                let t = 1.0 - c;
                [[t * x * x + c, t * x * y - s * z, t * x * z + s * y], [t * x * y + s * z, t * y * y + c, t * y * z - s * x], [t * x * z - s * y, t * y * z + s * x, t * z * z + c]]
            }
            Self::Stretch { factor, frame, .. } => lowpoly_oriented_scale_linear(factor, frame, inverse)?,
        };
        transform.mesh_placement().document_linear_in_mesh(linear)
    }
}
/// 🧭️ The Normal-semantic attribute channels a relative selection motion rewrites, as whole absolute channels: every sample of every
/// Normal channel whose vertex is among `selected` is multiplied by the motion's normal matrix and normalised, the others stay —
/// the result of transporting normals through the document motion in the current mesh frame.
/// Only the channels whose content actually changes are returned; `None` when the motion degenerates a channel.
pub fn lowpoly_selection_normal_channels(state: &semio_s_artifact_lowpoly_lowpoly_model::managed_mesh::LowpolyMeshState, selected: &[u32], motion: &LowpolySelectionMotion, transform: &LowpolyTransform) -> Option<Vec<semio_s_artifact_lowpoly_lowpoly_model::managed_mesh::LowpolyMeshAttribute>> {
    if matches!(motion, LowpolySelectionMotion::Offset(_)) || motion.is_identity() {
        return Some(Vec::new());
    }
    if motion.is_degenerate() {
        return None;
    }
    let inverse = motion.local_linear(transform, true)?;
    let matrix = [0, 1, 2].map(|row| [0, 1, 2].map(|column| inverse[column][row]));;
    let ids: std::collections::BTreeSet<usize> = selected.iter().map(|id| *id as usize).collect();
    let mut channels = Vec::new();
    for attribute in state.attributes.iter().filter(|attribute| attribute.semantic == semio_s_artifact_lowpoly_lowpoly_model::managed_mesh::LowpolyMeshAttributeSemantic::Normal) {
        let length = attribute.indices.as_ref().map_or(attribute.values.len(), Vec::len);
        let mut values = Vec::new();
        let mut indices = Vec::new();
        let mut samples: std::collections::BTreeMap<(u32, bool), u32> = std::collections::BTreeMap::new();
        for domain in 0..length {
            let vertex = if attribute.domain == semio_s_artifact_lowpoly_lowpoly_model::managed_mesh::LowpolyMeshAttributeDomain::Corner { state.halfedges.get(domain)?.vertex as usize } else { domain };
            let affected = ids.contains(&vertex);
            let source = attribute.indices.as_ref().map_or(domain as u32, |indices| indices[domain]);
            let sample = match samples.get(&(source, affected)) {
                Some(sample) => *sample,
                None => {
                    let original = attribute.values.get(source as usize)?.as_array()?;
                    let mut components = [0.0_f64; 3];
                    for axis in 0..3 {
                        components[axis] = original.get(axis)?.as_f64()?;
                    }
                    if affected {
                        components = [0, 1, 2].map(|axis| matrix[axis][0] * components[0] + matrix[axis][1] * components[1] + matrix[axis][2] * components[2]);
                        let norm = components[0].hypot(components[1]).hypot(components[2]);
                        components = components.map(|value| value / norm);
                        if components.iter().any(|value| !value.is_finite() || !(*value as f32).is_finite()) {
                            return None;
                        }
                    }
                    let sample = values.len() as u32;
                    values.push(semio_framework_value::DslValue::Array(components.into_iter().map(semio_framework_value::DslValue::float).collect()));
                    samples.insert((source, affected), sample);
                    sample
                }
            };
            indices.push(sample);
        }
        let rewritten = semio_s_artifact_lowpoly_lowpoly_model::managed_mesh::LowpolyMeshAttribute { name: attribute.name.clone(), domain: attribute.domain, semantic: attribute.semantic, interpolation: attribute.interpolation, values, indices: Some(indices) };
        if rewritten != *attribute {
            channels.push(rewritten);
        }
    }
    Some(channels)
}
/// 🪪️ The vertex-set half of every selection leaf's own invariant: each vertex named at most once.
pub fn lowpoly_selection_vertex_violation(vertex_ids: &[u32]) -> Option<String> {
    let mut seen = std::collections::BTreeSet::new();
    vertex_ids.iter().find(|id| !seen.insert(**id)).map(|twice| format!("Vertex {twice} is named more than once."))
}
/// 📍️ The `(vertex, new position, base position)` rows of every vertex among `present` (ascending, each once) the invariant-clean
/// `motion` actually moves, using the base vertex positions and placement. Returns `None` when the motion degenerates the mesh.
pub fn lowpoly_selection_moves(state: &semio_s_artifact_lowpoly_lowpoly_model::managed_mesh::LowpolyMeshState, present: &[u32], motion: &LowpolySelectionMotion, transform: &LowpolyTransform) -> Option<Vec<(u32, [f32; 3], [f32; 3])>> {
    if motion.is_degenerate() {
        return None;
    }
    if motion.is_identity() {
        return Some(Vec::new());
    }
    let (pivot, matrix, offset) = match *motion {
        LowpolySelectionMotion::Offset(offset) => ([0.0; 3], None, offset.map(f64::from)),
        LowpolySelectionMotion::Turn { pivot, .. } | LowpolySelectionMotion::Stretch { pivot, .. } => (pivot.map(f64::from), Some(motion.local_linear(transform, false)?), [0.0; 3]),
    };
    let sorted: std::collections::BTreeSet<u32> = present.iter().copied().collect();
    let rows = sorted.into_iter().map(|id| {
        let base = state.vertices[id as usize].position;
        let point = base.map(f64::from);
        let position: [f32; 3] = if let Some(matrix) = matrix {
            let from_pivot: [f64; 3] = std::array::from_fn(|axis| point[axis] - pivot[axis]);
            std::array::from_fn(|axis| (pivot[axis] + (0..3).map(|k| matrix[axis][k] * from_pivot[k]).sum::<f64>()) as f32)
        } else {
            std::array::from_fn(|axis| (point[axis] + offset[axis]) as f32)
        };
        position.iter().all(|coordinate| coordinate.is_finite()).then_some((id, position, base))
    });
    Some(rows.collect::<Option<Vec<_>>>()?.into_iter().filter(|(_, position, base)| position.map(f32::to_bits) != base.map(f32::to_bits)).collect())
}
/// 👻️ A leaf whose target another person's edit removed folds as a warned no-op on every replica. An error would let the default
/// merge policy drop the edit on the replica that receives it late and keep it on its author's, and would refuse the undo that removed the target.
pub fn lowpoly_vanished_target(object_id: &str, reason: String) -> protocol::MutationOutcome<LowpolyDiff> {
    protocol::MutationOutcome::new(LowpolyDiff::default()).absorb_messages([protocol::MutationMessage::warning("mutation.no-op", reason).at([object_id.to_string()])])
}

/// 🌊️ A leaf whose target another person's edit changed underneath it folds as a warned no-op on every replica: its absolute
/// records or vertex indices describe a state that is gone, so nothing is written and the history row says why.
pub fn lowpoly_drifted_target(target_id: &str, reason: String) -> protocol::MutationOutcome<LowpolyDiff> {
    protocol::MutationOutcome::new(LowpolyDiff::default()).absorb_messages([protocol::MutationMessage::warning("mutation.precondition-drifted", reason).at([target_id.to_string()])])
}

/// 🔺️ The sparse diff of applying an invariant-clean `motion` to `vertex_ids` (every vertex when empty) of `object_id`'s
/// persisted mesh: one absolute position row per vertex the motion actually moves, computed from the base positions and placement.
/// The central applier re-derives the mesh handle. Each leaf's diff
/// refuses its own payload invariant first; here Fatal `invariant` is a motion that degenerates the mesh, Warning `no-op` (see [`lowpoly_vanished_target`])
/// an absent object, mesh or every named vertex, Warning `precondition-drifted` (see [`lowpoly_drifted_target`]) a mesh whose `topology`
/// is no longer the one the vertex indices were read from, Warning `partial` the named vertices it skips and Warning `no-op` a motion that
/// moves nothing.
pub fn lowpoly_selection_motion_diff(base: &LowpolySnapshot, object_id: &str, vertex_ids: &[u32], topology: Option<&str>, motion: &LowpolySelectionMotion) -> protocol::MutationOutcome<LowpolyDiff> {
    let Some(object) = base.objects.iter().find(|object| object.id == object_id) else {
        return lowpoly_vanished_target(object_id, format!("Object \"{object_id}\" does not exist."));
    };
    let Some(state) = object.mesh.as_ref().and(object.mesh_state.as_ref()) else {
        return lowpoly_vanished_target(object_id, format!("Object \"{object_id}\" carries no mesh."));
    };
    if object.renumbered_since(topology) {
        return lowpoly_drifted_target(object_id, format!("The vertices of object \"{object_id}\" were renumbered since this motion was made."));
    }
    let count = u32::try_from(state.vertices.len()).unwrap_or(u32::MAX);
    let (present, skipped): (Vec<u32>, Vec<u32>) = if vertex_ids.is_empty() { ((0..count).collect(), Vec::new()) } else { vertex_ids.iter().partition(|id| **id < count) };
    if present.is_empty() {
        return lowpoly_vanished_target(object_id, format!("None of the {} named vertices exists on object \"{object_id}\".", vertex_ids.len()));
    }
    let partial = (!skipped.is_empty()).then(|| protocol::MutationMessage::warning("mutation.partial", format!("{} of {} named vertices skipped (not on object \"{object_id}\"): {skipped:?}", skipped.len(), vertex_ids.len())).at([object_id.to_string()]));
    let no_op = || protocol::MutationMessage::warning("mutation.no-op", format!("The motion moves no vertex of object \"{object_id}\".")).at([object_id.to_string()]);
    if motion.is_identity() {
        return protocol::MutationOutcome::new(LowpolyDiff::default()).absorb_messages(partial.into_iter().chain([no_op()]));
    }
    let degenerate = || protocol::MutationOutcome::fatal("mutation.invariant", format!("The motion degenerates the mesh of object \"{object_id}\"."), [object_id.to_string()]);
    let Some(moved) = lowpoly_selection_moves(state, &present, motion, &object.transform) else {
        return degenerate();
    };
    let Some(channels) = lowpoly_selection_normal_channels(state, &present, motion, &object.transform) else {
        return degenerate();
    };
    let rows: Vec<LowpolyVertexPosition> = moved.into_iter().map(|(vertex, position, _)| LowpolyVertexPosition { vertex, position }).collect();
    if rows.is_empty() && channels.is_empty() {
        return protocol::MutationOutcome::new(LowpolyDiff::default()).absorb_messages(partial.into_iter().chain([no_op()]));
    }
    protocol::MutationOutcome::new(crate::diff_mesh_vertices(object_id.to_string(), rows, channels)).absorb_messages(partial)
}
//#endregion 🧲️SelectionMotion

/// 🔺️ The diff facet's schema leaves (rust, typescript, graphql, json schema, proto).
pub const DIFF_LEAVES: semio_framework_schema_registry::FacetLeaves = semio_framework_schema_registry::FacetLeaves { rust: include_str!("🦀️.rs"), typescript: include_str!("🟦️.ts"), graphql: include_str!("🔗️.graphql"), json_schema: include_str!("🔣️.json"), proto: include_str!("🛰️.proto"), };
