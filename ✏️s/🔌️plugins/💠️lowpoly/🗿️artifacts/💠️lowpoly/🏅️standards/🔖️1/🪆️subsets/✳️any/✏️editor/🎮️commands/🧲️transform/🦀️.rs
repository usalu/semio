//! 🧲️ Lowpoly play app commands — the transform gumball: translate, rotate and scale the mesh-domain selection.
//!
//! 🛠️ Every gumball gesture runs through the lowpoly TOOL (`🖌️session`'s `lowpoly_tool` statechart under the
//! `🛠️tool-machine` runner). Both hosts accumulate a drag locally (`World3dHost`'s instance preview, the wgpu world
//! engine's gesture) and dispatch its NET pose delta once on release, so one gesture is one dispatch, one
//! `ToolTransaction`, one edit and one history row whose relative leaves (`move-`/`rotate-`/`scale-selection`, the
//! literal object, vertices, pivot and parameters) time travel edits. A cancelled drag dispatches nothing and leaves
//! zero trace (design `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️30/NON-DESTRUCTIVE-HISTORY-EDITING/📋️design.md` §5,
//! §17.6).

extern crate semio_os_kernel as protocol;
extern crate semio_framework_value_derive as value_derive;

#[path = "🕸️component-vertices/🦀️.rs"]
mod component_vertices;
use component_vertices::LowpolyComponentVertexCursor;

use semio_s_artifact_lowpoly_lowpoly_config::{LowpolyConfig, LowpolyConfigMutation};
use semio_s_artifact_lowpoly_lowpoly_view::{editor::lowpoly::session::lowpoly_tool_emit, editor::lowpoly::session::LowpolyScratch};
use semio_s_artifact_lowpoly_lowpoly_engine::{cached_mesh, mesh_selection_vertex_ids};
use semio_s_artifact_lowpoly_lowpoly_view::{ensure_objects_unlocked, session_object_id};
pub use semio_s_artifact_lowpoly_lowpoly_kit::gumball::LowpolyPivot;
use semio_s_artifact_lowpoly_lowpoly_mut_objects::{move_object::MoveObject, rotate_object::RotateObject, scale_object::ScaleObject};
use semio_s_artifact_lowpoly_lowpoly_model::axes::{euler_degrees_to_quaternion, intrinsic_xyz_degrees, quaternion_rotation_rows};
use semio_s_artifact_lowpoly_lowpoly_model::faults::LowpolyFaultKind;
use semio_framework_3d::mesh::operations::Placement;
use semio_s_artifact_lowpoly_lowpoly_mut_geometry::{move_selection::MoveSelection, rotate_selection::RotateSelection, scale_selection::ScaleSelection};
use semio_s_artifact_lowpoly_lowpoly_mutations::LowpolyMutation;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::{LowpolyObject, LowpolySnapshot};
use semio_framework_3d::mesh::VertexId;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};

//#region 🎯️Selection
/// 🎯️ The motion one gumball dispatch states, before it is bound to the selection's objects and vertices.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LowpolyGumballMotion {
    Translate([f32; 3]),
    Rotate { axis: [f32; 3], angle: f32 },
    Scale { factor: [f32; 3], frame: Option<[f32; 4]> },
}

type Matrix = [[f64; 3]; 3];

fn product(a: Matrix, b: Matrix) -> Matrix {
    std::array::from_fn(|row| std::array::from_fn(|column| (0..3).map(|k| a[row][k] * b[k][column]).sum()))
}

fn apply(m: Matrix, v: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|row| (0..3).map(|k| m[row][k] * v[k]).sum())
}

fn axis_matrix(axis: [f64; 3], angle: f64) -> Matrix {
    let length = axis.iter().map(|c| c * c).sum::<f64>().sqrt();
    let [x, y, z] = axis.map(|c| c / length);
    let ((s, c), t) = (angle.sin_cos(), 1.0 - angle.cos());
    [[t * x * x + c, t * x * y - s * z, t * x * z + s * y], [t * x * y + s * z, t * y * y + c, t * y * z - s * x], [t * x * z - s * y, t * y * z + s * x, t * z * z + c]]
}

/// 🧭️ The authored rotation after turning the object about a document axis.
pub fn turned_rotation(rotation: [f32; 3], axis: [f32; 3], angle: f32) -> [f32; 3] {
    let held = quaternion_rotation_rows(euler_degrees_to_quaternion(rotation));
    let turn = axis_matrix(axis.map(f64::from), f64::from(angle));
    intrinsic_xyz_degrees(product(turn, held))
}

/// 🧊️ The transform leaves of an object selection: each object's own position, rotation or scale changes, its mesh stays.
fn object_leaves(objects: &[&LowpolyObject], pivot_kind: LowpolyPivot, last: Option<[f64; 3]>, motion: LowpolyGumballMotion) -> Vec<LowpolyMutation> {
    let origins: Vec<[f64; 3]> = objects.iter().map(|object| object.transform.position.map(f64::from)).collect();
    let pivot = pivot_kind.of(&origins, origins.first().copied().unwrap_or_default(), last, [0.0; 3]);
    let narrow = |v: [f64; 3]| v.map(|c| c as f32);
    let mut leaves = Vec::new();
    for object in objects {
        let id = object.id.clone();
        let held = object.transform.position.map(f64::from);
        let around = |map: &dyn Fn([f64; 3]) -> [f64; 3]| {
            let turned = map(std::array::from_fn(|axis| held[axis] - pivot[axis]));
            narrow(std::array::from_fn(|axis| pivot[axis] + turned[axis]))
        };
        let (position, rest) = match motion {
            LowpolyGumballMotion::Translate(offset) => (narrow(std::array::from_fn(|axis| held[axis] + f64::from(offset[axis]))), None),
            LowpolyGumballMotion::Rotate { axis, angle } => {
                if angle == 0.0 || axis == [0.0; 3] {
                    continue;
                }
                let matrix = axis_matrix(axis.map(f64::from), f64::from(angle));
                let new_rotation = turned_rotation(object.transform.rotation, axis, angle);
                (around(&|v| apply(matrix, v)), Some(LowpolyMutation::RotateObject(RotateObject { id: id.clone(), new_rotation })))
            }
            LowpolyGumballMotion::Scale { factor, .. } => {
                if factor == [1.0; 3] || factor.contains(&0.0) {
                    continue;
                }
                let new_scale = std::array::from_fn(|axis| object.transform.scale[axis] * factor[axis]);
                (around(&|v| std::array::from_fn(|axis| v[axis] * f64::from(factor[axis]))), Some(LowpolyMutation::ScaleObject(ScaleObject { id: id.clone(), new_scale })))
            }
        };
        leaves.extend(rest);
        if position != object.transform.position {
            leaves.push(LowpolyMutation::MoveObject(MoveObject { id, new_position: position }));
        }
    }
    leaves
}

/// 🎯️ The exact interaction targets captured with one transform dispatch.
pub struct LowpolyGumballCapture {
    pub selection: semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySelection,
    pub object_id: Option<String>,
    pub object_ids: Vec<String>,
}

/// 🧷️ Validates an explicit gesture capture without consulting subsequent interaction state.
pub fn lowpoly_capture_gumball_selection(snapshot: &LowpolySnapshot, mode: Option<&str>, ids: Option<&[String]>) -> Result<Option<LowpolyGumballCapture>, Fault> {
    let (mode, ids) = match (mode, ids) { (None, None) => return Ok(None), (Some(mode), Some(ids)) => (mode, ids), _ => return Err(LowpolyFaultKind::SelectionStale.fault("incomplete gumball capture")) };
    let granularity = match mode { "mesh" | "object" => "object", "vertex" | "edge" | "face" => mode, _ => return Err(LowpolyFaultKind::SelectionStale.fault("invalid gumball granularity")) };
    if ids.is_empty() {
        return if granularity == "object" { Ok(None) } else { Err(LowpolyFaultKind::SelectionEmpty.fault("empty gumball capture")) };
    }
    let known: std::collections::HashSet<&str> = snapshot.objects.iter().map(|object| object.id.as_str()).collect();
    let mut seen = std::collections::HashSet::new();
    let mut keys = Vec::with_capacity(ids.len());
    let mut owners = Vec::new();
    for id in ids {
        let canonical = if granularity == "object" && known.contains(id.as_str()) { semio_s_artifact_lowpoly_lowpoly_view::document_object_row_id(id) } else { id.clone() };
        if !seen.insert(canonical.clone()) { return Err(LowpolyFaultKind::SelectionStale.fault("duplicate gumball target")); }
        let Some((owner, component)) = semio_s_artifact_lowpoly_lowpoly_view::parse_mesh_target_id(&canonical) else { return Err(LowpolyFaultKind::SelectionStale.fault("invalid gumball target")); };
        if !known.contains(owner.as_str()) || match &component { None => granularity != "object", Some((kind, _)) => kind != granularity } { return Err(LowpolyFaultKind::SelectionStale.fault("gumball target does not match capture")); }
        owners.push(owner);
        keys.push(canonical);
    }
    let object_id = owners.last().cloned();
    let mut domain = crate::protocol::DomainSelection::default();
    domain.granularity = granularity.into();
    domain.ids = keys;
    let selection = semio_s_artifact_lowpoly_lowpoly_view::selection_from_state(object_id.as_deref().unwrap_or_default(), &domain);
    let object_ids = if granularity == "object" { owners } else { Vec::new() };
    Ok(Some(LowpolyGumballCapture { selection, object_id, object_ids }))
}

/// 🎯️ A resolved mesh owner and its sorted source vertices.
#[derive(Clone, Debug, PartialEq)]
pub struct LowpolyComponentTarget {
    pub object_id: String,
    pub vertex_ids: Vec<u32>,
    pub mesh_revision: String,
    pub topology: String,
}

/// 🕸️ A topology identity sealed for one exact content-addressed mesh revision.
pub type LowpolyComponentSource = semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolyTopologySeal;

/// 🧲️ One coherent component selection in document coordinates.
#[derive(Clone, Debug, PartialEq)]
pub struct LowpolyComponentGroup {
    pub targets: Vec<LowpolyComponentTarget>,
    pub world_pivot: [f32; 3],
    pub world_frame: [f32; 4],
}

/// 🧮️ Resolves every retained component identity against its own mesh before creating any leaves.
pub fn lowpoly_component_group(projection: &LowpolySnapshot, config: &LowpolyConfig, doc: &semio_s_artifact_lowpoly_lowpoly_view::LowpolyComputeDocument, sources: &std::collections::HashMap<String, LowpolyComponentSource>, world_frame: [f32; 4]) -> Result<LowpolyComponentGroup, Fault> {
    if world_frame.iter().any(|value| !value.is_finite()) || world_frame.iter().all(|value| *value == 0.0) { return Err(LowpolyFaultKind::SelectionStale.fault("invalid gumball frame")); }
    let mode = doc.selection().mode.as_str();
    if !matches!(mode, "vertex" | "edge" | "face") { return Err(LowpolyFaultKind::SelectionEmpty.fault("component granularity required")); }
    let mut owners: Vec<(String, std::collections::BTreeSet<u32>)> = Vec::new();
    let mut slots = std::collections::HashMap::new();
    let mut last = None;
    for key in &doc.selection().keys {
        let Some((id, Some((kind, component)))) = semio_s_artifact_lowpoly_lowpoly_view::parse_mesh_target_id(key) else { return Err(LowpolyFaultKind::SelectionStale.fault("invalid component target")); };
        if kind != mode { return Err(LowpolyFaultKind::SelectionStale.fault("mixed component granularities")); }
        let index = doc.object_index(&id).map_err(|error| LowpolyFaultKind::SelectionStale.fault(format!("{error}")))?;
        let mesh = doc.mesh_at(index).ok_or_else(|| LowpolyFaultKind::MeshMissing.fault(id.clone()))?;
        ensure_objects_unlocked(config, std::slice::from_ref(&id))?;
        let object = &projection.objects[index];
        sources.get(&id).filter(|source| !source.topology.is_empty() && object.mesh.as_ref().is_some_and(|mesh| mesh.child_id == source.mesh_revision)).ok_or_else(|| LowpolyFaultKind::SelectionStale.fault("component mesh revision is not sealed"))?;
        let placement = object.transform.mesh_placement();
        if placement.scale.iter().any(|value| !value.is_finite() || *value == 0.0) || placement.position.iter().chain(&placement.rotation).any(|value| !value.is_finite()) { return Err(LowpolyFaultKind::MeshInvalid.fault("invalid component placement")); }
        let slot = *slots.entry(id.clone()).or_insert_with(|| { let slot = owners.len(); owners.push((id, std::collections::BTreeSet::new())); slot });
        let mut cursor = LowpolyComponentVertexCursor::new(mesh, mode, component).map_err(|error| LowpolyFaultKind::SelectionStale.fault(format!("{error}")))?;
        let mut sum = [0.0_f64; 3];
        let mut count = 0_u64;
        while let Some(vertex) = cursor.next(mesh).map_err(|error| LowpolyFaultKind::SelectionStale.fault(format!("{error}")))? {
            let point = mesh.vertex_position(vertex).map_err(|error| LowpolyFaultKind::SelectionStale.fault(format!("{error}")))?.0;
            let world = placement.apply(point);
            if !world.iter().all(|value| value.is_finite()) { return Err(LowpolyFaultKind::MeshInvalid.fault("invalid component position")); }
            for axis in 0..3 { sum[axis] += f64::from(world[axis]); }
            count += 1;
            owners[slot].1.insert(vertex.0);
        }
        if count == 0 { return Err(LowpolyFaultKind::SelectionEmpty.fault("empty component")); }
        last = Some(sum.map(|value| value / count as f64));
    }
    if owners.is_empty() { return Err(LowpolyFaultKind::SelectionEmpty.fault("the gumball needs selected vertices")); }
    let mut count = 0_u64;
    let mut sum = [0.0_f64; 3];
    let mut low = [f64::INFINITY; 3];
    let mut high = [f64::NEG_INFINITY; 3];
    let mut targets = Vec::with_capacity(owners.len());
    for (id, vertices) in owners {
        let index = doc.object_index(&id).map_err(|error| LowpolyFaultKind::SelectionStale.fault(format!("{error}")))?;
        let object = &projection.objects[index];
        let source = sources.get(&id).ok_or_else(|| LowpolyFaultKind::SelectionStale.fault("component mesh revision is not sealed"))?;
        let placement = object.transform.mesh_placement();
        let mesh = doc.mesh_at(index).ok_or_else(|| LowpolyFaultKind::MeshMissing.fault(id.clone()))?;
        for vertex in &vertices {
            let point = mesh.vertex_position(VertexId(*vertex)).map_err(|error| LowpolyFaultKind::SelectionStale.fault(format!("{error}")))?.0;
            let world = placement.apply(point);
            count += 1;
            for axis in 0..3 { let value = f64::from(world[axis]); sum[axis] += value; low[axis] = low[axis].min(value); high[axis] = high[axis].max(value); }
        }
        targets.push(LowpolyComponentTarget { object_id: id, vertex_ids: vertices.into_iter().collect(), mesh_revision: source.mesh_revision.clone(), topology: source.topology.clone() });
    }
    let origin = projection.objects.iter().find(|object| object.id == doc.active_object_id()).map_or([0.0; 3], |object| object.transform.position.map(f64::from));
    let pivot = match LowpolyPivot::read(config) {
        LowpolyPivot::Median => sum.map(|value| value / count as f64),
        LowpolyPivot::Bounds => std::array::from_fn(|axis| (low[axis] + high[axis]) * 0.5),
        LowpolyPivot::Origin => origin,
        LowpolyPivot::Last => last.unwrap_or(origin),
        LowpolyPivot::World => [0.0; 3],
    };
    Ok(LowpolyComponentGroup { targets, world_pivot: pivot.map(|value| value as f32), world_frame })
}

/// 🧲️ Builds one explicit, source-bound mutation for each resolved component owner.
pub fn lowpoly_grouped_component_leaves(projection: &LowpolySnapshot, group: &LowpolyComponentGroup, motion: LowpolyGumballMotion) -> Result<Vec<LowpolyMutation>, Fault> {
    let mut leaves = Vec::with_capacity(group.targets.len());
    for target in &group.targets {
        let object = projection.objects.iter().find(|object| object.id == target.object_id).ok_or_else(|| LowpolyFaultKind::MeshMissing.fault(target.object_id.clone()))?;
        if target.topology.is_empty() || object.mesh.as_ref().is_none_or(|mesh| mesh.child_id != target.mesh_revision) { return Err(LowpolyFaultKind::SelectionStale.fault("component mesh revision changed")); }
        let placement = object.transform.mesh_placement();
        if placement.scale.iter().any(|value| !value.is_finite() || *value == 0.0) || placement.position.iter().chain(&placement.rotation).any(|value| !value.is_finite()) { return Err(LowpolyFaultKind::MeshInvalid.fault("invalid component placement")); }
        let pivot = placement.invert(group.world_pivot);
        let topology = Some(target.topology.clone());
        let object_id = target.object_id.clone();
        let vertex_ids = target.vertex_ids.clone();
        leaves.push(match motion {
            LowpolyGumballMotion::Translate(offset) => LowpolyMutation::MoveSelection(MoveSelection { object_id, vertex_ids, offset: Placement { position: [0.0; 3], ..placement }.invert(offset), topology }),
            LowpolyGumballMotion::Rotate { axis, angle } => LowpolyMutation::RotateSelection(RotateSelection { object_id, vertex_ids, pivot, axis, angle, topology }),
            LowpolyGumballMotion::Scale { factor, frame } => LowpolyMutation::ScaleSelection(ScaleSelection { object_id, vertex_ids, pivot, factor, frame: frame.unwrap_or(group.world_frame), topology }),
        });
    }
    Ok(leaves)
}

/// 🧮️ The leaves one gumball dispatch yields on `projection`: a component selection (vertices, edges, faces of the active
/// object) moves its vertices; an object selection (the active one when none is named) changes the objects' transforms. The
/// leaves name what the selection resolves to NOW, literally, so they replay without the selection.
pub fn lowpoly_gumball_leaves(projection: &LowpolySnapshot, config: &LowpolyConfig, ctx: &LowpolyScratch, motion: LowpolyGumballMotion) -> Result<Vec<LowpolyMutation>, Fault> {
    let object_id = session_object_id(projection, config, ctx);
    let pivot_kind = LowpolyPivot::read(config);
    let selection = ctx.current_selection();
    if !matches!(selection.mode.as_str(), "vertex" | "edge" | "face") {
        let named: Vec<&LowpolyObject> = projection.objects.iter().filter(|object| ctx.selected_object_ids().contains(&object.id)).collect();
        let chosen: Vec<&LowpolyObject> = if named.is_empty() { projection.objects.iter().filter(|object| object.id == object_id).collect() } else { named };
        let objects: Vec<&LowpolyObject> = chosen.iter().copied().filter(|object| ensure_objects_unlocked(config, std::slice::from_ref(&object.id)).is_ok()).collect();
        if let Some(held) = chosen.first().filter(|_| objects.is_empty()) {
            ensure_objects_unlocked(config, std::slice::from_ref(&held.id))?;
        }
        let last = ctx.selected_object_ids().last().and_then(|id| projection.objects.iter().find(|object| &object.id == id)).map(|object| object.transform.position.map(f64::from));
        return Ok(object_leaves(&objects, pivot_kind, last, motion));
    }
    ensure_objects_unlocked(config, std::slice::from_ref(&object_id))?;
    let object = projection.objects.iter().find(|object| object.id == object_id).ok_or_else(|| LowpolyFaultKind::MeshMissing.fault(object_id.clone()))?;
    let cached = cached_mesh(object).map_err(|error| LowpolyFaultKind::MeshInvalid.fault(format!("lowpoly gumball: {error}")))?;
    let mesh = cached.halfedge.as_ref();
    let vertex_ids: Vec<u32> = mesh_selection_vertex_ids(mesh, selection).map_err(|error| LowpolyFaultKind::SelectionStale.fault(format!("lowpoly gumball: {error}")))?.into_iter().map(|vertex| vertex.0).collect();
    if vertex_ids.is_empty() {
        return Err(LowpolyFaultKind::SelectionEmpty.fault("the gumball needs selected vertices"));
    }
    let stale = |error: semio_framework_3d::mesh::MeshKernelError| LowpolyFaultKind::SelectionStale.fault(format!("lowpoly gumball: {error}"));
    if vertex_ids.iter().any(|&vertex| mesh.vertex_position(VertexId(vertex)).is_err()) {
        return Err(LowpolyFaultKind::SelectionStale.fault("gumball vertices are stale"));
    }
    let transform = &object.transform;
    let pivot = || -> Result<[f32; 3], Fault> {
        let last = if let (LowpolyPivot::Last, Some(&id)) = (pivot_kind, selection.ids.last()) {
            let mut cursor = LowpolyComponentVertexCursor::new(mesh, &selection.mode, id).map_err(stale)?;
            let (sum, count) = std::iter::from_fn(|| cursor.next(mesh).transpose()).try_fold(([-0.0_f64; 3], 0_u64), |(sum, count), vertex| {
                let position = mesh.vertex_position(vertex?)?.0;
                Ok::<_, semio_framework_3d::mesh::MeshKernelError>((std::array::from_fn(|axis| sum[axis] + f64::from(position[axis])), count + 1))
            }).map_err(stale)?;
            (count > 0).then(|| sum.map(|value| value / count as f64))
        } else {
            None
        };
        let points = vertex_ids.iter().filter_map(|&vertex| mesh.vertex_position(VertexId(vertex)).ok()).map(|position| position.0.map(f64::from));
        Ok(pivot_kind.component_pivot_in_mesh_iter(transform, points, last).map(|value| value as f32))
    };
    Ok(vec![match motion {
        LowpolyGumballMotion::Translate(offset) => LowpolyMutation::MoveSelection(MoveSelection { object_id, vertex_ids, offset: Placement { position: [0.0; 3], ..transform.mesh_placement() }.invert(offset), topology: None }),
        LowpolyGumballMotion::Rotate { axis, angle } => LowpolyMutation::RotateSelection(RotateSelection { pivot: pivot()?, object_id, vertex_ids, axis, angle, topology: None }),
        LowpolyGumballMotion::Scale { factor, frame } => LowpolyMutation::ScaleSelection(ScaleSelection { pivot: pivot()?, object_id, vertex_ids, factor, frame: frame.unwrap_or([0.0, 0.0, 0.0, 1.0]), topology: None }),
    }])
}

/// 📤️ One gumball dispatch through the tool: its leaves as ONE committed transaction of `<appId>#<verb>`, or nothing.
fn gumball_emit(verb: &str, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch, motion: LowpolyGumballMotion, mode: Option<&str>, ids: Option<&[String]>) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
    if let Some(capture) = lowpoly_capture_gumball_selection(doc.snapshot, mode, ids)? {
        if matches!(capture.selection.mode.as_str(), "vertex" | "edge" | "face") && capture.selection.keys.iter().filter_map(|id| semio_s_artifact_lowpoly_lowpoly_view::parse_mesh_target_id(id).map(|target| target.0)).any(|id| Some(id.as_str()) != capture.object_id.as_deref()) {
            return Err(LowpolyFaultKind::SelectionStale.fault("grouped component preview is not yet available"));
        }
        ctx.set_current_selection(capture.selection);
        ctx.set_selection_object_id(capture.object_id);
        ctx.set_selected_object_ids(capture.object_ids);
    }
    lowpoly_tool_emit(verb, doc, lowpoly_gumball_leaves(doc.snapshot, cfg.snapshot, ctx, motion)?)
}
//#endregion 🎯️Selection

//#region 🔖️TranslateSelection
pub mod translate_selection {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "translate-selection")]
    pub struct TranslateSelection {
        pub dx: f32,
        pub dy: f32,
        pub dz: f32,
        pub mode: Option<String>,
        pub ids: Option<Vec<String>>,
    }

    pub fn handle(payload: &TranslateSelection, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        gumball_emit("translateSelection", doc, cfg, ctx, LowpolyGumballMotion::Translate([payload.dx, payload.dy, payload.dz]), payload.mode.as_deref(), payload.ids.as_deref())
    }
}
//#endregion 🔖️TranslateSelection

//#region 🔖️RotateSelection
pub mod rotate_selection {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
#[canonical_json(owner = semio_framework_pack_json)]
    #[dsl(keyword = "rotate-selection")]
    pub struct RotateSelection {
        pub ax: f32,
        pub ay: f32,
        pub az: f32,
        pub angle: f32,
        pub mode: Option<String>,
        pub ids: Option<Vec<String>>,
    }

    pub fn handle(payload: &RotateSelection, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        gumball_emit("rotateSelection", doc, cfg, ctx, LowpolyGumballMotion::Rotate { axis: [payload.ax, payload.ay, payload.az], angle: payload.angle }, payload.mode.as_deref(), payload.ids.as_deref())
    }
}
//#endregion 🔖️RotateSelection

//#region 🔖️ScaleSelection
pub mod scale_selection {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
#[canonical_json(owner = semio_framework_pack_json)]
    #[dsl(keyword = "scale-selection")]
    pub struct ScaleSelection {
        pub sx: f32,
        pub sy: f32,
        pub sz: f32,
        pub scale_frame: Option<[f32; 4]>,
        pub mode: Option<String>,
        pub ids: Option<Vec<String>>,
    }

    pub fn handle(payload: &ScaleSelection, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        gumball_emit("scaleSelection", doc, cfg, ctx, LowpolyGumballMotion::Scale { factor: [payload.sx, payload.sy, payload.sz], frame: payload.scale_frame }, payload.mode.as_deref(), payload.ids.as_deref())
    }
}
//#endregion 🔖️ScaleSelection

//#region 🧪️Tests
//#endregion 🧪️Tests
