//! 🖌️ Lowpoly play app — the `app_commands!` dispatch context (`LowpolyScratch`: the dispatch's mesh-domain selection
//! and the render-side paint textures) and the artifact-level local-only transient (`LowpolyTransient`): every window's
//! open paint gesture — its tool statechart
//! configuration by stable ids, the admission and base revision it opened on, and its open `ToolTransaction`'s one
//! provisional leaf. The gesture is artifact-level rather than window-level so the SIBLING windows paint its preview
//! too (a stroke on the UV canvas shows on the model and back), keyed by the owning window id so two windows never
//! clobber each other; never history, never shared (design
//! `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️30/NON-DESTRUCTIVE-HISTORY-EDITING/📋️design.md` §5, the FEM gumball's
//! documented deviation).
#![allow(unexpected_cfgs)]

use semio_s_artifact_lowpoly_lowpoly_config::LowpolyConfig;
use semio_s_artifact_lowpoly_lowpoly_engine::LowpolyDocument;
use crate::resolve_active_object_id;
use semio_s_artifact_lowpoly_lowpoly_mutations::LowpolyMutation;
use semio_s_artifact_lowpoly_lowpoly_model::PixelRun;
use semio_s_artifact_lowpoly_lowpoly_mut_paint::edit_paint_layer::EditPaintLayer;
use semio_s_artifact_lowpoly_lowpoly_mut_geometry::splice_mesh::SpliceMesh;
use semio_s_artifact_lowpoly_lowpoly_model::managed_mesh::LowpolyMeshDelta;
use protocol::os_store::one_item as store_limits;
use semio_s_artifact_lowpoly_lowpoly_engine::{cached_chart, cached_texture, show_previews, shown_texture, stroke_texture};
use semio_s_artifact_lowpoly_lowpoly_model::faults::LowpolyFaultKind;
use semio_s_artifact_lowpoly_lowpoly_model::{snapshot::LowpolyObject, snapshot::LowpolyObjectPatch, snapshot::LowpolySelection, snapshot::LowpolySnapshot};
use machine::Command;
use protocol::Mutation;
use semio_plugin::{Emit, Fault};
use semio_framework_tool_machine::{GesturePhase, GestureTool, ToolAbortReason, ToolMachineRunner, ToolRefusal, ToolStep, ToolTransaction, ToolTransactionState, ToolYield};
use std::collections::{BTreeMap, HashMap};
use pack::snapshot::ArtifactPack;

//#region 🔖️MeshEdit
/// 🧯️ `clippy::needless_pass_by_value` — takes `MeshKernelError` by value on purpose: every call site uses it as a
/// `.map_err(map_kernel_err)` callback, and `map_err`'s closure signature hands the error by value.
#[allow(clippy::needless_pass_by_value)]
pub fn map_kernel_err(error: semio_framework_3d::mesh::MeshKernelError) -> String {
    format!("{error:?}")
}

/// 🎯️ Extracts UV (0..1) from a paint command's fields — either direct `u`/`v` (world 3d picks) or canvas `x`/`y`
/// positions mapped through the paint-texture extent (UV canvas).
pub fn paint_uv_from_command(u: Option<f32>, v: Option<f32>, x: Option<f32>, y: Option<f32>) -> Option<(f32, f32)> {
    if let (Some(u), Some(v)) = (u, v) {
        return (u.is_finite() && v.is_finite()).then_some((u, v));
    }
    let x = x.filter(|x| x.is_finite())?;
    let y = y.filter(|y| y.is_finite())?;
    let size = f64::from(semio_s_artifact_lowpoly_lowpoly_model::paint_texture::LOWPOLY_UV_CANVAS_EXTENT);
    let u = ((x as f64 / size) + 0.5).clamp(0.0, 1.0);
    let v = (1.0 - ((y as f64 / size) + 0.5).clamp(0.0, 1.0)).clamp(0.0, 1.0);
    Some((u as f32, v as f32))
}

/// 🧮️ The changed-field patch turning `before` into `after` — an internal diff-fragment type (never a mutation
/// payload itself), consumed by `semantic_mutation_for_patch` below to pick the one real semantic mutation kind a
/// kernel edit touched. A mesh change shows in the content-addressed `mesh` handle.
pub fn object_patch_diff(before: &LowpolyObject, after: &LowpolyObject) -> LowpolyObjectPatch {
    LowpolyObjectPatch {
        name: (before.name != after.name).then(|| after.name.clone()),
        smooth_shading: (before.smooth_shading != after.smooth_shading).then_some(after.smooth_shading),
        position: (before.transform.position != after.transform.position).then_some(after.transform.position),
        rotation: (before.transform.rotation != after.transform.rotation).then_some(after.transform.rotation),
        scale: (before.transform.scale != after.transform.scale).then_some(after.transform.scale),
        mesh: (before.mesh != after.mesh).then(|| after.mesh.clone()),
        mesh_content: (before.mesh_content != after.mesh_content).then(|| after.mesh_content.clone()),
        mesh_state: (before.mesh != after.mesh).then(|| after.mesh_state.clone()),
        texture_size: (before.texture_size != after.texture_size).then(|| after.texture_side() as u32),
    }
}

/// 📍️ The absolute positions of the vertices a kernel edit moved and the absolute content of the Normal attribute channels it
/// rewrote, when `after` is `before` with only vertex positions, Normal channels (and the normals the central applier recomputes)
/// changed — the topology, every other attribute, the materials and the textures all equal; `None` otherwise.
fn repositioned_vertices(before: &semio_s_artifact_lowpoly_lowpoly_model::managed_mesh::LowpolyMeshState, after: &semio_s_artifact_lowpoly_lowpoly_model::managed_mesh::LowpolyMeshState) -> Option<(Vec<semio_s_artifact_lowpoly_lowpoly_model_diff::LowpolyVertexPosition>, Vec<semio_s_artifact_lowpoly_lowpoly_model::managed_mesh::LowpolyMeshAttribute>)> {
    let same_channels = before.attributes.len() == after.attributes.len()
        && before.attributes.iter().zip(&after.attributes).all(|(held, moved)| held == moved || (held.name == moved.name && held.domain == moved.domain && held.semantic == moved.semantic && held.interpolation == moved.interpolation && held.semantic == semio_s_artifact_lowpoly_lowpoly_model::managed_mesh::LowpolyMeshAttributeSemantic::Normal));
    let same_topology = before.vertices.len() == after.vertices.len()
        && before.vertices.iter().zip(&after.vertices).all(|(held, moved)| held.halfedge == moved.halfedge)
        && before.halfedges == after.halfedges
        && before.faces == after.faces
        && before.uv_seams == after.uv_seams
        && same_channels
        && before.materials == after.materials
        && before.textures == after.textures;
    let rows: Vec<semio_s_artifact_lowpoly_lowpoly_model_diff::LowpolyVertexPosition> = before
        .vertices
        .iter()
        .zip(&after.vertices)
        .enumerate()
        .filter(|(_, (held, moved))| held.position.map(f32::to_bits) != moved.position.map(f32::to_bits))
        .map(|(vertex, (_, moved))| semio_s_artifact_lowpoly_lowpoly_model_diff::LowpolyVertexPosition { vertex: vertex as u32, position: moved.position })
        .collect();
    let channels: Vec<semio_s_artifact_lowpoly_lowpoly_model::managed_mesh::LowpolyMeshAttribute> = before.attributes.iter().zip(&after.attributes).filter(|(held, moved)| held != moved).map(|(_, moved)| moved.clone()).collect();
    (same_topology && !(rows.is_empty() && channels.is_empty())).then_some((rows, channels))
}

/// 🎯️ Maps an `object_patch_diff` result (plus the object's mesh state before and after) to the one semantic
/// `LowpolyMutation` it represents — a kernel mesh edit changes exactly one facet per commit (name XOR smooth-shading
/// XOR one transform axis XOR mesh), so the first populated field wins.
fn semantic_mutation_for_patch(id: String, before: &LowpolyObject, patch: &LowpolyObjectPatch, after: &LowpolyObject) -> Option<LowpolyMutation> {
    let before_transform = &before.transform;
    let before_mesh = before.mesh_state.as_ref();
    let after_mesh = after.mesh_state.as_ref();
    if let Some(new_name) = &patch.name {
        return Some(LowpolyMutation::RenameObject(semio_s_artifact_lowpoly_lowpoly_mut_objects::rename_object::RenameObject { id, new_name: new_name.clone() }));
    }
    if let Some(new_smooth_shading) = patch.smooth_shading {
        return Some(LowpolyMutation::ChangeObjectSmoothShading(semio_s_artifact_lowpoly_lowpoly_mut_objects::change_object_smooth_shading::ChangeObjectSmoothShading { id, new_smooth_shading }));
    }
    if let Some(position) = patch.position.filter(|position| *position != before_transform.position) {
        return Some(LowpolyMutation::MoveObject(semio_s_artifact_lowpoly_lowpoly_mut_objects::move_object::MoveObject { id, new_position: position }));
    }
    if let Some(rotation) = patch.rotation.filter(|rotation| *rotation != before_transform.rotation) {
        return Some(LowpolyMutation::RotateObject(semio_s_artifact_lowpoly_lowpoly_mut_objects::rotate_object::RotateObject { id, new_rotation: rotation }));
    }
    if let Some(scale) = patch.scale.filter(|scale| *scale != before_transform.scale) {
        return Some(LowpolyMutation::ScaleObject(semio_s_artifact_lowpoly_lowpoly_mut_objects::scale_object::ScaleObject { id, new_scale: scale }));
    }
    if before_mesh != after_mesh {
        if after_mesh.is_none() {
            return Some(LowpolyMutation::DeleteMesh(semio_s_artifact_lowpoly_lowpoly_mut_geometry::delete_mesh::DeleteMesh { id }));
        }
        let state=after_mesh.expect("populated typed mesh state");
        if let Some((positions, channels)) = before_mesh.and_then(|before| repositioned_vertices(before, state)) {
            return Some(LowpolyMutation::SetVertexPositions(semio_s_artifact_lowpoly_lowpoly_mut_geometry::set_vertex_positions::SetVertexPositions { object_id: id, positions, channels, topology: None }));
        }
        if let Some(before) = before_mesh.filter(|_| state.estimated_bytes() > LOWPOLY_PAINT_LEAF_BYTES) {
            return Some(LowpolyMutation::SpliceMesh(SpliceMesh { object_id: id, delta: LowpolyMeshDelta::between(before, state), base: None }));
        }
        let handle = patch.mesh.clone().flatten().unwrap_or_else(|| semio_s_artifact_lowpoly_lowpoly_model::snapshot::managed_mesh_child_handle(&id, state));
        return Some(LowpolyMutation::CreateMesh(semio_s_artifact_lowpoly_lowpoly_mut_geometry::create_mesh::CreateMesh { id, child_id: handle.child_id, target: handle.target, mesh_workspace: after.mesh_content.clone(), mesh_state: Some(state.clone()), base: None }));
    }
    None
}

/// 🔧️ Runs a kernel mesh edit against a compute session that holds the ACTIVE object alone (no paint pixels, so the
/// cost follows that one mesh, not the document), then returns the resulting single semantic mutation.
///
/// 🔊️ Every refusal is a [`Fault`]: no active object, a session that cannot be built, an edit the kernel rejects, and
/// an edit that changes nothing.
pub fn mesh_edit(projection: &LowpolySnapshot, config: &LowpolyConfig, ctx: &mut LowpolyScratch, edit: impl FnOnce(&mut LowpolyDocument) -> Result<(), String>) -> Result<Emit<LowpolyMutation, semio_s_artifact_lowpoly_lowpoly_config::LowpolyConfigMutation>, Fault> {
    let object_id = ctx.selection_object_id().filter(|id| projection.objects.iter().any(|object| object.id == *id)).map_or_else(|| resolve_active_object_id(projection, config), str::to_string);
    let before = projection.objects.iter().find(|object| object.id == object_id).ok_or_else(|| LowpolyFaultKind::ObjectNoneActive.fault(format!("lowpoly mesh edit: active object {object_id:?} is not in the document")))?;
    let target = LowpolyObject { paint_layers: Vec::new(), mesh_content: String::new(), ..before.clone() };
    let mut doc = LowpolyDocument::with_context(LowpolySnapshot { schema: projection.schema.clone(), objects: vec![target], groups: Vec::new() }, object_id.clone(), ctx.current_selection().clone())?;
    doc.check_selection()?;
    edit(&mut doc).map_err(|error| LowpolyFaultKind::OperationRefused.fault(format!("lowpoly mesh edit on {object_id} (selection {:?}): {error}", doc.selection())))?;
    doc.sync_meshes_to_snapshot()?;
    let mut after = doc.snapshot().objects.iter().find(|object| object.id == object_id).cloned().ok_or_else(|| LowpolyFaultKind::Internal.fault(format!("lowpoly mesh edit: active object {object_id} vanished from the edited document")))?;
    after.mesh_content.clone_from(&before.mesh_content);
    let patch = object_patch_diff(before, &after);
    match semantic_mutation_for_patch(object_id, before, &patch, &after) {
        Some(mutation) => Ok(Emit::mutations(lowpoly_fit_leaves(projection, vec![mutation]))),
        None => Err(LowpolyFaultKind::NothingChanged.fault("the edit left the object as it was")),
    }
}
//#endregion 🔖️MeshEdit

//#region 🔖️LowpolyScratch
/// 🖌️ The dispatch context every `🎮️commands/*` handler receives: the dispatch's mesh-domain selection, the render's
/// paint textures and the window paint gestures the transient carries, passed through untouched so a republished
/// transient never drops an open stroke.
#[derive(Default)]
pub struct LowpolyScratch {
    model_camera: Option<semio_s_artifact_lowpoly_lowpoly_config::ModelCamera>,
    textures: HashMap<String, std::sync::Arc<str>>,
    current_selection: LowpolySelection,
    selection_object_id: Option<String>,
    selected_object_ids: Vec<String>,
    paint: BTreeMap<String, LowpolyPaintGesture>,
    uv: Vec<LowpolyUvDrag>,
}

impl LowpolyScratch {
    pub fn set_model_camera(&mut self, camera: Option<semio_s_artifact_lowpoly_lowpoly_config::ModelCamera>) { self.model_camera = camera; }

    pub fn model_camera(&self) -> Option<&semio_s_artifact_lowpoly_lowpoly_config::ModelCamera> { self.model_camera.as_ref() }

    /// 🕹️ Sets THIS dispatch's mesh-domain selection.
    pub fn set_current_selection(&mut self, selection: LowpolySelection) {
        self.current_selection = selection;
    }

    /// 🕹️ THIS dispatch's mesh-domain selection (the default/empty one outside a command dispatch, e.g. `render`).
    pub fn current_selection(&self) -> &LowpolySelection {
        &self.current_selection
    }

    /// 🎯️ Sets the object ids THIS dispatch's selection names at object granularity.
    pub fn set_selected_object_ids(&mut self, object_ids: Vec<String>) {
        self.selected_object_ids = object_ids;
    }

    pub fn selected_object_ids(&self) -> &[String] {
        &self.selected_object_ids
    }

    pub fn set_selection_object_id(&mut self, object_id: Option<String>) {
        self.selection_object_id = object_id;
    }

    pub fn selection_object_id(&self) -> Option<&str> {
        self.selection_object_id.as_deref()
    }

    /// 🎨️ Collects every object's paint texture from the render cache, open paint gestures previewed: one live stroke
    /// on an object is stamped incrementally, anything else (a fill, two windows on one object) is applied to a copy of
    /// that object's layers. Only changed stacks are recomposited and re-encoded.
    pub fn refresh_texture_cache(&mut self, projection: &LowpolySnapshot) {
        let gestures: Vec<(&String, LowpolyMutation)> = self.paint.iter().filter_map(|(window, gesture)| Some((window, gesture.leaf().ok()?))).collect();
        let painted = |leaf: &LowpolyMutation| match leaf {
            LowpolyMutation::ApplyPaintStroke(stroke) => Some(stroke.object_id.clone()),
            LowpolyMutation::EditPaintLayer(fill) => Some(fill.object_id.clone()),
            _ => None,
        };
        let mut previews = HashMap::new();
        let mut applied: Option<Vec<LowpolyObject>> = None;
        for object in &projection.objects {
            let on_object: Vec<&(&String, LowpolyMutation)> = gestures.iter().filter(|(_, leaf)| painted(leaf).as_deref() == Some(object.id.as_str())).collect();
            let texture = match on_object.as_slice() {
                [] => continue,
                [(window, LowpolyMutation::ApplyPaintStroke(stroke))] if stroke.invariant_violation().is_none() => {
                    let chart = stroke.surface.then(|| cached_chart(object)).flatten();
                    object.layer_position(stroke.layer_index, stroke.layer_id.as_deref()).and_then(|layer| stroke_texture(window, object, layer, &stroke.brush(chart.as_deref())).ok())
                }
                _ => applied.get_or_insert_with(|| LowpolyTransient { paint: self.paint.iter().map(|(window, gesture)| LowpolyWindowPaint { window: window.clone(), gesture: gesture.clone() }).collect(), uv: Vec::new() }.paint_preview_objects(projection)).iter().find(|shown| shown.id == object.id).and_then(|shown| cached_texture(shown).ok()),
            };
            if let Some(texture) = texture {
                previews.insert(object.id.clone(), texture);
            }
        }
        show_previews(previews, &self.paint.keys().cloned().collect::<Vec<_>>());
        self.textures = projection.objects.iter().filter_map(|object| Some((object.id.clone(), shown_texture(object).and_then(|texture| texture.png_base64()).ok()?))).collect();
    }

    /// 🧵️ `window`'s open texture drag.
    pub fn uv_drag(&self, window: &str) -> Option<&LowpolyUvDrag> {
        self.uv.iter().find(|drag| drag.window == window)
    }

    /// 👁️ `snapshot` with every open texture drag's provisional leaf applied, `None` while no drag moves anything.
    pub fn uv_preview(&self, snapshot: &LowpolySnapshot) -> Option<LowpolySnapshot> {
        let leaves = self.uv.iter().filter_map(|drag| <LowpolyMutation as semio_framework_value::FromValue>::from_value(drag.leaf.clone()?).ok());
        leaves.fold(None, |shown, leaf| protocol::apply_mutation(shown.as_ref().unwrap_or(snapshot), &leaf).map(|(next, _)| next).ok().or(shown))
    }

    pub fn textures(&self) -> &HashMap<String, std::sync::Arc<str>> {
        &self.textures
    }
}
//#endregion 🔖️LowpolyScratch

//#region 🖌️PaintGesture
/// 💾️ One window's in-flight paint gesture between dispatches: the paint tool's statechart configuration by stable
/// ids, the admission's authoring seed and the base revision it opened on, the open transaction's ref and its ONE
/// provisional leaf — an `apply-paint-stroke` whose dabs grow tick by tick, or the `edit-paint-layer` of a fill.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct LowpolyPaintGesture {
    pub states: Vec<String>,
    pub authoring_seed: String,
    pub base_revision: String,
    pub transaction: protocol::TransactionRef,
    pub leaf: semio_framework_value::DslValue,
}

impl LowpolyPaintGesture {
    /// 🧷️ The gesture's one provisional leaf in value form, the shape the transient keeps it in.
    pub fn leaf_value(leaf: &LowpolyMutation) -> semio_framework_value::DslValue {
        semio_framework_value::ToValue::to_value(leaf)
    }

    /// 🧷️ The provisional leaf decoded back into its mutation; one that no longer decodes refuses the gesture (`Closed`).
    pub fn leaf(&self) -> Result<LowpolyMutation, ToolRefusal> {
        semio_framework_value::FromValue::from_value(self.leaf.clone()).map_err(|_| ToolRefusal::Closed)
    }
}
//#endregion 🖌️PaintGesture

//#region 🔖️Transient
/// 🪟️ One window's open paint gesture in the transient, keyed by its owning window id.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct LowpolyWindowPaint {
    pub window: String,
    pub gesture: LowpolyPaintGesture,
}

/// 🧵️ One window's open drag on the texture channel: the box, lasso or island transform of the UV window. `path` holds texture
/// points, `corners` what a transform moves, `leaf` the provisional edit every view previews until the release commits it.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct LowpolyUvDrag {
    pub window: String,
    pub object_id: String,
    pub mode: String,
    pub path: Vec<[f32; 2]>,
    pub corners: Vec<u32>,
    pub leaf: Option<semio_framework_value::DslValue>,
}

/// 🫧️ Immutable request-owned Lowpoly editing session snapshot: every window's open paint gesture, ordered by window id.
/// No document content lives here, so a publication costs the size of the open gestures, never of the meshes.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::SnapshotProjection, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", by_value_projection)]
pub struct LowpolyTransient {
    #[value(default)]
    pub paint: Vec<LowpolyWindowPaint>,
    #[value(default)]
    pub uv: Vec<LowpolyUvDrag>,
}

impl LowpolyTransient {
    /// 🧵️ The texture drag `window` has in flight.
    pub fn uv(&self, window: &str) -> Option<&LowpolyUvDrag> {
        self.uv.iter().find(|drag| drag.window == window)
    }

    /// 🪟️ This transient with `window`'s texture drag replaced by `drag` (`None` clears it).
    pub fn with_uv(&self, window: &str, drag: Option<LowpolyUvDrag>) -> Self {
        let mut uv: Vec<LowpolyUvDrag> = self.uv.iter().filter(|held| held.window != window).cloned().collect();
        uv.extend(drag);
        uv.sort_by(|left, right| left.window.cmp(&right.window));
        Self { paint: self.paint.clone(), uv }
    }

    /// 🖌️ The paint gesture `window` has in flight.
    pub fn paint(&self, window: &str) -> Option<&LowpolyPaintGesture> {
        self.paint.iter().find(|entry| entry.window == window).map(|entry| &entry.gesture)
    }

    /// 🪟️ This transient with `window`'s paint gesture replaced by `gesture` (`None` clears it).
    pub fn with_paint(&self, window: &str, gesture: Option<LowpolyPaintGesture>) -> Self {
        let mut paint: Vec<LowpolyWindowPaint> = self.paint.iter().filter(|entry| entry.window != window).cloned().collect();
        paint.extend(gesture.map(|gesture| LowpolyWindowPaint { window: window.to_string(), gesture }));
        paint.sort_by(|left, right| left.window.cmp(&right.window));
        Self { paint, uv: self.uv.clone() }
    }

    /// 👁️ The painted objects with every window's provisional leaf applied to their paint layers — what the textures
    /// show, never history. Only the paint layers of objects under a gesture are copied; a leaf that does not apply is
    /// skipped (its commit reports why).
    pub fn paint_preview_objects(&self, document: &LowpolySnapshot) -> Vec<LowpolyObject> {
        let mut previews: Vec<LowpolyObject> = Vec::new();
        for entry in &self.paint {
            let Ok(leaf) = entry.gesture.leaf() else { continue };
            let object_id = match &leaf {
                LowpolyMutation::ApplyPaintStroke(stroke) => &stroke.object_id,
                LowpolyMutation::EditPaintLayer(fill) => &fill.object_id,
                _ => continue,
            };
            let held = previews.iter().position(|object| &object.id == object_id);
            let Some(object) = held.map(|index| &previews[index]).or_else(|| document.objects.iter().find(|object| &object.id == object_id)) else { continue };
            let light = LowpolyObject { id: object.id.clone(), name: String::new(), transform: object.transform.clone(), smooth_shading: false, mesh: None, paint_layers: object.paint_layers.clone(), mesh_content: String::new(), mesh_state: None, texture_size: object.texture_size };
            let Ok((next, _)) = protocol::apply_mutation(&LowpolySnapshot { schema: document.schema.clone(), objects: vec![light], groups: Vec::new() }, &leaf) else { continue };
            let Some(shown) = next.objects.into_iter().next() else { continue };
            match held {
                Some(index) => previews[index] = shown,
                None => previews.push(shown),
            }
        }
        previews
    }
}

semio_plugin::transient_root! {
    state: LowpolyTransient,
    mutation: LowpolyTransientMutation,
    diff: LowpolyTransientDiff,
    owner: "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖌️session/🖌️set-snapshot",
    kind: "set-snapshot",
    display_name: "Set Snapshot",
    payload_schema: "🧬️schema/🔣️.json",
    envelope: "lowpoly.transient",
    extension: "lowpoly.transient",
    retained: true,
    fields: { paint: Vec<LowpolyWindowPaint>, uv: Vec<LowpolyUvDrag> },
}

semio_os_kernel::original_decoded_operation_receiving!(LowpolyTransientMutation);

impl semio_framework_pack_json::ArtifactCanonicalJsonTree for LowpolyTransientMutation {
    fn canonical_tree_node(&self) -> Result<semio_framework_pack_json::ArtifactCanonicalJsonNode<'_>, semio_framework_value::ValueError> {
        Ok(semio_framework_pack_json::ArtifactCanonicalJsonNode::Object(2))
    }
    fn canonical_tree_child(&self, ordinal: usize) -> Result<&dyn semio_framework_pack_json::ArtifactCanonicalJsonTree, semio_framework_value::ValueError> {
        static KIND: &str = "snapshot";
        match (self, ordinal) {
            (_, 0) => Ok(&KIND),
            (Self::Snapshot { transient }, 1) => Ok(transient),
            _ => Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "canonical lowpoly transient mutation ordinal is absent")),
        }
    }
    fn canonical_tree_key(&self, ordinal: usize) -> Result<semio_framework_pack_json::ArtifactCanonicalJsonText<'_>, semio_framework_value::ValueError> {
        match ordinal {
            0 => Ok("kind".into()),
            1 => Ok("transient".into()),
            _ => Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "canonical lowpoly transient mutation key ordinal is absent")),
        }
    }
}

semio_plugin::window_transient_transfer! { state: LowpolyTransient, mutation: LowpolyTransientMutation }

impl LowpolyScratch {
    /// 🫧️ The dispatch context rehydrated from the live transient: its window paint gestures.
    pub fn from_transient(transient: &LowpolyTransient, current_selection: LowpolySelection) -> Self {
        Self { current_selection, paint: transient.paint.iter().map(|entry| (entry.window.clone(), entry.gesture.clone())).collect(), uv: transient.uv.clone(), ..Self::default() }
    }

    /// 🫧️ The transient this context republishes: the window paint gestures it rehydrated, untouched.
    pub fn transient_snapshot(&self) -> LowpolyTransient {
        LowpolyTransient { paint: self.paint.iter().map(|(window, gesture)| LowpolyWindowPaint { window: window.clone(), gesture: gesture.clone() }).collect(), uv: self.uv.clone() }
    }
}
//#endregion 🔖️Transient

//#region 🛠️Tool
/// 🪪️ The editor id every lowpoly tool transaction's `tool` is scoped by: `<appId>#<verb>`.
pub const LOWPOLY_TOOL_APP_ID: &str = "s.lowpoly.lowpoly@1/*#editor";

/// 🔑️ The transaction key of a streamed gesture's one leaf; a one-shot keys its leaves `"leaf:<index>"`.
pub const LOWPOLY_TOOL_STREAM_KEY: &str = "stream:0";

/// 🖍️ The paint gesture's verb: the one streamed tool of a lowpoly window, stamped `<appId>#paint`.
pub const LOWPOLY_PAINT_VERB: &str = "paint";

/// 📨️ One tool event's leaves: a one-shot's whole set, or a stream tick's single leaf (none for a bare release).
#[derive(Clone, Debug)]
pub struct LowpolyToolRequest {
    pub leaves: Vec<LowpolyMutation>,
}

/// 🧰️ The tool's context: the net leaf a streamed gesture has accumulated so far (`None` at rest).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LowpolyToolContext {
    pub stream: Option<LowpolyMutation>,
}

/// ➕️ `net` followed by `tick` as ONE net leaf: a paint stroke appends the tick's dabs when the brush is unchanged;
/// everything else (a fill, a changed brush) keeps the net leaf the gesture opened with.
pub fn lowpoly_stream_then(net: LowpolyMutation, tick: &LowpolyMutation) -> LowpolyMutation {
    let merged = match (&net, tick) {
        (LowpolyMutation::ApplyPaintStroke(stroke), LowpolyMutation::ApplyPaintStroke(next)) => stroke.then(next),
        _ => None,
    };
    merged.map_or(net, LowpolyMutation::ApplyPaintStroke)
}

fn lowpoly_tool_context(input: LowpolyToolContext) -> LowpolyToolContext {
    input
}

fn request_moves(_context: &LowpolyToolContext, event: Option<&lowpoly_tool::Event>) -> bool {
    matches!(event, Some(lowpoly_tool::Event::Once(request) | lowpoly_tool::Event::Stream(request)) if !request.leaves.is_empty())
}

fn yield_once(_context: &mut LowpolyToolContext, event: Option<&lowpoly_tool::Event>, sink: &mut Vec<Command<lowpoly_tool::LowpolyTool>>) {
    let Some(lowpoly_tool::Event::Once(request)) = event else { return };
    sink.extend(request.leaves.iter().enumerate().map(|(index, leaf)| Command::Effect(ToolYield::upsert(format!("leaf:{index}"), leaf.clone()))));
    sink.push(Command::Effect(ToolYield::Commit));
}

fn begin_stream(context: &mut LowpolyToolContext, event: Option<&lowpoly_tool::Event>, sink: &mut Vec<Command<lowpoly_tool::LowpolyTool>>) {
    let Some(lowpoly_tool::Event::Stream(LowpolyToolRequest { leaves })) = event else { return };
    let Some(tick) = leaves.first() else { return };
    sink.push(Command::Effect(ToolYield::upsert(LOWPOLY_TOOL_STREAM_KEY, tick.clone())));
    context.stream = Some(tick.clone());
}

fn continue_stream(context: &mut LowpolyToolContext, event: Option<&lowpoly_tool::Event>, sink: &mut Vec<Command<lowpoly_tool::LowpolyTool>>) {
    let (Some(lowpoly_tool::Event::Stream(request)), Some(stream)) = (event, context.stream.take()) else { return };
    let net = match request.leaves.first() {
        Some(tick) => lowpoly_stream_then(stream, tick),
        None => stream,
    };
    sink.push(Command::Effect(ToolYield::upsert(LOWPOLY_TOOL_STREAM_KEY, net.clone())));
    context.stream = Some(net);
}

fn finish_stream(context: &mut LowpolyToolContext, event: Option<&lowpoly_tool::Event>, sink: &mut Vec<Command<lowpoly_tool::LowpolyTool>>) {
    let (Some(lowpoly_tool::Event::Finish(request)), Some(stream)) = (event, context.stream.take()) else { return };
    let net = match request.leaves.first() {
        Some(tick) => lowpoly_stream_then(stream, tick),
        None => stream,
    };
    sink.push(Command::Effect(ToolYield::upsert(LOWPOLY_TOOL_STREAM_KEY, net)));
    sink.push(Command::Effect(ToolYield::Commit));
}

fn cancel_stream(context: &mut LowpolyToolContext, _event: Option<&lowpoly_tool::Event>, sink: &mut Vec<Command<lowpoly_tool::LowpolyTool>>) {
    context.stream = None;
    sink.push(Command::Effect(ToolYield::Abort));
}

machine::statechart! {
    machine lowpoly_tool {
        context: LowpolyToolContext;
        event Event { Once(LowpolyToolRequest), Stream(LowpolyToolRequest), Finish(LowpolyToolRequest), Cancel }
        input: LowpolyToolContext;
        output: ();
        effect: ToolYield<LowpolyMutation>;
        context_from_input: lowpoly_tool_context;
        initial: idle;
        state idle {
            on Once if request_moves => idle do yield_once;
            on Stream if request_moves => streaming do begin_stream;
        }
        state streaming {
            on Stream => streaming do continue_stream;
            on Finish => idle do finish_stream;
            on Cancel => idle do cancel_stream;
        }
    }
}

/// 🧷️ The lowpoly tool's host: its chart declares no timer, no invoke and no foreign effect.
pub struct LowpolyToolHost;

impl machine::Host<lowpoly_tool::LowpolyTool> for LowpolyToolHost {
    fn execute_effect(&mut self, _actor: machine::ActorId, _effect: ToolYield<LowpolyMutation>) {}
    fn schedule(&mut self, _actor: machine::ActorId, _timer: machine::TimerId, _delay_ms: u64) {}
    fn cancel_timer(&mut self, _actor: machine::ActorId, _timer: machine::TimerId) {}
    fn start_task(&mut self, _actor: machine::ActorId, _invoke: machine::InvokeId) {}
    fn cancel_task(&mut self, _actor: machine::ActorId, _invoke: machine::InvokeId) {}
    fn now_ms(&self) -> u64 {
        semio_framework_job::default_now_ms().unwrap_or(0)
    }
}

/// 🛠️ Runs one gesture through a lowpoly tool at rest as ONE transaction of `<appId>#<verb>`, its ref minted from the
/// admission's `authoring_seed` and the host clock. A gesture with no leaf, or one the tool refuses, is a fault.
pub fn lowpoly_tool_once(verb: &str, authoring_seed: &str, leaves: Vec<LowpolyMutation>) -> Result<(protocol::TransactionRef, Vec<LowpolyMutation>), Fault> {
    if leaves.is_empty() {
        return Err(LowpolyFaultKind::NothingChanged.fault(format!("lowpoly {verb}: the gesture yields no operation")));
    }
    let refused = |cause: String| LowpolyFaultKind::Internal.fault(format!("lowpoly {verb}: the tool machine refused the gesture: {cause}"));
    let mut runner = ToolMachineRunner::<lowpoly_tool::LowpolyTool, LowpolyToolHost>::start(format!("{LOWPOLY_TOOL_APP_ID}#{verb}"), protocol::ActorId(authoring_seed.into()), LowpolyToolContext::default(), LowpolyToolHost).map_err(|refusal| refused(refusal.code().to_string()))?;
    match runner.send(lowpoly_tool::Event::Once(LowpolyToolRequest { leaves }), semio_framework_tool_machine::authoring_clock(0)).map_err(|refusal| refused(refusal.code().to_string()))? {
        ToolStep::Committed(transaction, mutations) => Ok((transaction, mutations)),
        _ => Err(refused("it did not commit".into())),
    }
}

/// 📏️ The most pixel or mesh bytes one leaf carries: half of what one operation may encode to, so its wire form and its
/// forward and inverse rows both stay inside the store's one-item accounting.
pub const LOWPOLY_PAINT_LEAF_BYTES: usize = store_limits::ARTIFACT_STORE_OPERATION_MAXIMUM_BYTES / 2;

/// 📏️ The wire and retained cost of a run beside its pixel bytes.
const LOWPOLY_PAINT_RUN_OVERHEAD: usize = 48;

/// 🪧️ States on every mesh leaf what it was made on: the mesh a whole or sparse change replaces (each part of a split change
/// the mesh its predecessors leave), and the topology a leaf's vertex ids were named on. A leaf that already states it keeps it.
fn lowpoly_stamp(snapshot: &LowpolySnapshot, leaves: &mut [LowpolyMutation]) {
    let held = |id: &str| snapshot.objects.iter().find(|object| object.id == id);
    let topology = |id: &str| held(id).and_then(|object| object.mesh_state.as_ref()).map(semio_s_artifact_lowpoly_lowpoly_model::snapshot::mesh_topology_id);
    let handle = |id: &str| held(id).map(|object| object.mesh.as_ref().map_or_else(String::new, |mesh| mesh.child_id.clone()));
    let mut spliced: BTreeMap<String, (semio_s_artifact_lowpoly_lowpoly_model::managed_mesh::LowpolyMeshState, String)> = BTreeMap::new();
    for leaf in leaves {
        match leaf {
            LowpolyMutation::MoveSelection(leaf) if !leaf.vertex_ids.is_empty() => leaf.topology = leaf.topology.take().or_else(|| topology(&leaf.object_id)),
            LowpolyMutation::RotateSelection(leaf) if !leaf.vertex_ids.is_empty() => leaf.topology = leaf.topology.take().or_else(|| topology(&leaf.object_id)),
            LowpolyMutation::ScaleSelection(leaf) if !leaf.vertex_ids.is_empty() => leaf.topology = leaf.topology.take().or_else(|| topology(&leaf.object_id)),
            LowpolyMutation::SetVertexPositions(leaf) => leaf.topology = leaf.topology.take().or_else(|| topology(&leaf.object_id)),
            LowpolyMutation::CreateMesh(leaf) => leaf.base = leaf.base.take().or_else(|| handle(&leaf.id)),
            LowpolyMutation::SpliceMesh(leaf) => {
                if !spliced.contains_key(&leaf.object_id) {
                    if let Some((state, child)) = held(&leaf.object_id).and_then(|object| object.mesh_state.clone()).zip(handle(&leaf.object_id)) {
                        spliced.insert(leaf.object_id.clone(), (state, child));
                    }
                }
                if let Some((state, child)) = spliced.get_mut(&leaf.object_id) {
                    leaf.base = Some(child.clone());
                    if leaf.delta.apply(state).is_ok() {
                        *child = semio_s_artifact_lowpoly_lowpoly_model::snapshot::managed_mesh_child_handle(&leaf.object_id, state).child_id;
                    }
                }
            }
            _ => {}
        }
    }
}

/// ✂️ `leaves` with every fill and mesh change larger than one operation split into several leaves, applied in order, so
/// neither is refused for its size, each stating what it was made on in `snapshot`.
pub fn lowpoly_fit_leaves(snapshot: &LowpolySnapshot, leaves: Vec<LowpolyMutation>) -> Vec<LowpolyMutation> {
    let mut fitted = Vec::with_capacity(leaves.len());
    for leaf in leaves {
        let fill = match leaf {
            LowpolyMutation::EditPaintLayer(fill) => fill,
            LowpolyMutation::SpliceMesh(splice) => {
                fitted.extend(splice.delta.split(LOWPOLY_PAINT_LEAF_BYTES).into_iter().map(|delta| LowpolyMutation::SpliceMesh(SpliceMesh { object_id: splice.object_id.clone(), delta, base: None })));
                continue;
            }
            other => {
                fitted.push(other);
                continue;
            }
        };
        let mut part = Vec::new();
        let mut bytes = 0;
        for run in fill.runs {
            let mut offset = run.offset;
            for piece in run.bytes.chunks(LOWPOLY_PAINT_LEAF_BYTES - LOWPOLY_PAINT_RUN_OVERHEAD & !3) {
                if bytes + piece.len() + LOWPOLY_PAINT_RUN_OVERHEAD > LOWPOLY_PAINT_LEAF_BYTES && !part.is_empty() {
                    fitted.push(LowpolyMutation::EditPaintLayer(EditPaintLayer { object_id: fill.object_id.clone(), layer_index: fill.layer_index, runs: std::mem::take(&mut part), layer_id: fill.layer_id.clone() }));
                    bytes = 0;
                }
                bytes += piece.len() + LOWPOLY_PAINT_RUN_OVERHEAD;
                part.push(PixelRun { offset, bytes: piece.to_vec() });
                offset += piece.len() as u32;
            }
        }
        if !part.is_empty() {
            fitted.push(LowpolyMutation::EditPaintLayer(EditPaintLayer { object_id: fill.object_id, layer_index: fill.layer_index, runs: part, layer_id: fill.layer_id }));
        }
    }
    lowpoly_stamp(snapshot, &mut fitted);
    fitted
}

/// 📤️ The emission of one one-shot gesture: its committed transaction as ONE edit stamped with the ref — plain when the
/// view carries no admission (a render or test view without command authority).
pub fn lowpoly_tool_emit(verb: &str, doc: &semio_plugin::ArtifactView<'_, LowpolySnapshot>, leaves: Vec<LowpolyMutation>) -> Result<Emit<LowpolyMutation, semio_s_artifact_lowpoly_lowpoly_config::LowpolyConfigMutation>, Fault> {
    let seed = doc.operation_optional().map(|operation| operation.authoring_seed.as_str()).unwrap_or_default();
    let (transaction, mutations) = lowpoly_tool_once(verb, seed, lowpoly_fit_leaves(doc.snapshot, leaves))?;
    Ok(if seed.is_empty() { Emit::mutations(mutations) } else { Emit::commit_transaction(transaction, mutations) })
}

/// 🛠️ One window's paint tool for one dispatch, a `🛠️tool-machine` runner scoped `<appId>#paint`, started at rest or
/// resumed from the gesture its window persisted.
struct LowpolyPaintTool {
    runner: ToolMachineRunner<lowpoly_tool::LowpolyTool, LowpolyToolHost>,
    authoring_seed: String,
    base_revision: String,
}

impl LowpolyPaintTool {
    fn tool_id() -> String {
        format!("{LOWPOLY_TOOL_APP_ID}#{LOWPOLY_PAINT_VERB}")
    }
}

impl GestureTool for LowpolyPaintTool {
    type Gesture = LowpolyPaintGesture;
    type Tick = LowpolyMutation;
    type Mutation = LowpolyMutation;

    fn start(_verb: &str, authoring_seed: &str, base_revision: &str) -> Result<Self, ToolRefusal> {
        let runner = ToolMachineRunner::start(Self::tool_id(), protocol::ActorId(authoring_seed.into()), LowpolyToolContext::default(), LowpolyToolHost)?;
        Ok(Self { runner, authoring_seed: authoring_seed.to_string(), base_revision: base_revision.to_string() })
    }

    fn resume(gesture: &LowpolyPaintGesture) -> Result<Self, ToolRefusal> {
        let leaf = gesture.leaf()?;
        let context = LowpolyToolContext { stream: Some(leaf.clone()) };
        let persisted = machine::PersistedSnapshot { version: 1, fingerprint: <lowpoly_tool::LowpolyTool as machine::Machine>::definition().fingerprint, states: gesture.states.clone(), history: Vec::new(), done: false };
        let snapshot = machine::restore::<lowpoly_tool::LowpolyTool, machine::NoMigrations>(&persisted, context, &[]).map_err(|_| ToolRefusal::Closed)?;
        let transaction = ToolTransaction::resume(gesture.transaction.clone(), vec![(LOWPOLY_TOOL_STREAM_KEY.to_string(), leaf)]);
        let runner = ToolMachineRunner::resume(Self::tool_id(), protocol::ActorId(gesture.authoring_seed.as_str().into()), LowpolyToolContext::default(), snapshot, Some(transaction), LowpolyToolHost)?;
        Ok(Self { runner, authoring_seed: gesture.authoring_seed.clone(), base_revision: gesture.base_revision.clone() })
    }

    fn verb(&self) -> &str {
        LOWPOLY_PAINT_VERB
    }

    fn base_revision(&self) -> &str {
        &self.base_revision
    }

    fn abort(&mut self, reason: ToolAbortReason) {
        self.runner.abort(reason);
    }

    fn send(&mut self, phase: GesturePhase, tick: Option<LowpolyMutation>) -> Result<ToolStep<LowpolyMutation>, ToolRefusal> {
        let request = LowpolyToolRequest { leaves: tick.into_iter().collect() };
        let event = match phase {
            GesturePhase::Stream => lowpoly_tool::Event::Stream(request),
            GesturePhase::Commit if !self.runner.at_rest() => lowpoly_tool::Event::Finish(request),
            GesturePhase::Abort(_) => lowpoly_tool::Event::Cancel,
            GesturePhase::Once | GesturePhase::Commit => lowpoly_tool::Event::Once(request),
        };
        self.runner.send(event, semio_framework_tool_machine::authoring_clock(0))
    }

    fn persist(self) -> Option<LowpolyPaintGesture> {
        let (snapshot, transaction) = self.runner.into_parts();
        let transaction = transaction.filter(|transaction| transaction.state() == ToolTransactionState::Open)?;
        let leaf = transaction.entries().iter().find(|(key, _)| key == LOWPOLY_TOOL_STREAM_KEY).map(|(_, leaf)| leaf.clone())?;
        Some(LowpolyPaintGesture { states: machine::persist(&snapshot).states, authoring_seed: self.authoring_seed, base_revision: self.base_revision, transaction: transaction.reference().clone(), leaf: LowpolyPaintGesture::leaf_value(&leaf) })
    }
}

/// 🧮️ What one paint dispatch did: the transaction it committed (publish it as ONE edit) and the next transient when
/// the dispatch opened, advanced, committed or dropped the window's gesture.
pub struct LowpolyPaintDrive {
    pub committed: Option<(protocol::TransactionRef, Vec<LowpolyMutation>)>,
    pub transient: Option<LowpolyTransient>,
}

/// 🪣️ The most pixel bytes of a fill the transient holds until the release (a whole 256² layer); a larger one commits at
/// the press, which the transient's one-item ceiling could not carry.
const LOWPOLY_PAINT_HELD_FILL_BYTES: usize = 262_144;

/// 🛞️ Drives `window`'s paint tool through ONE dispatch on the shared streamed-gesture runner
/// ([`semio_framework_tool_machine::drive_gesture`]) against the gesture this transient holds for that window. A brush or
/// eraser stroke states its intent and replays onto any base, so it is not pinned to the revision it opened on; a fill
/// holds pixels and is. A refused start or tick is a [`LowpolyFaultKind::GestureRefused`] fault.
pub fn lowpoly_paint_drive(snapshot: &LowpolySnapshot, transient: &LowpolyTransient, window: &str, phase: GesturePhase, tick: Option<LowpolyMutation>, authoring_seed: &str, base_revision: &str) -> Result<LowpolyPaintDrive, Fault> {
    let phase = match &tick {
        Some(LowpolyMutation::EditPaintLayer(fill)) if phase == GesturePhase::Stream && fill.runs.iter().map(|run| run.bytes.len()).sum::<usize>() > LOWPOLY_PAINT_HELD_FILL_BYTES => GesturePhase::Once,
        _ => phase,
    };
    let held = transient.paint(window);
    let pinned = tick.clone().or_else(|| held.and_then(|gesture| gesture.leaf().ok()));
    let base_revision = if matches!(pinned, Some(LowpolyMutation::ApplyPaintStroke(_))) { "" } else { base_revision };
    let drive = semio_framework_tool_machine::drive_gesture::<LowpolyPaintTool>(held, LOWPOLY_PAINT_VERB, phase, tick, authoring_seed, base_revision)
        .map_err(|refusal| LowpolyFaultKind::GestureRefused.fault(format!("the paint tool refused the dispatch: {}", refusal.code())))?;
    Ok(LowpolyPaintDrive { committed: drive.committed.map(|(reference, leaves)| (reference, lowpoly_fit_leaves(snapshot, leaves))), transient: drive.next.map(|gesture| transient.with_paint(window, gesture)) })
}
//#endregion 🛠️Tool

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

#[cfg(test)]
#[path = "🧪️tests/⏱️bench/🦀️.rs"]
mod bench;
//#endregion 🧪️Tests
