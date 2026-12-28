//! 🎛️ The modal mesh operation commands: open, adjust, confirm, cancel and repeat. An open operation is local view state
//! that the model window previews on the unchanged document; only confirm edits the document, as one undo step.

use semio_s_artifact_lowpoly_lowpoly_config::{LowpolyConfig, LowpolyConfigMutation, SetUtilityParamsEdit};
use semio_s_artifact_lowpoly_lowpoly_view::{editor::lowpoly::session::mesh_edit, editor::lowpoly::session::LowpolyScratch};
use semio_s_artifact_lowpoly_lowpoly_view::{resolve_active_object_id, utility_param_bool, utility_params_value};
use semio_s_artifact_lowpoly_lowpoly_kit::gumball::world_origin_in;
use semio_s_artifact_lowpoly_lowpoly_kit::framing::{screen_axes, CAMERA_VIEW_PARAM};
use semio_s_artifact_lowpoly_lowpoly_kit::operation::{params_with, LowpolyOperation, MirrorOrigin, OperationKind, SelectionStamp, LAST_OPERATION_PARAM, OPERATION_PARAM};
use semio_s_artifact_lowpoly_lowpoly_engine::cached_mesh;
use semio_s_artifact_lowpoly_lowpoly_mutations::LowpolyMutation;
use semio_s_artifact_lowpoly_lowpoly_model::faults::LowpolyFaultKind;
use semio_s_artifact_lowpoly_lowpoly_model::managed_mesh::LowpolyMeshState;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::{managed_mesh_child_handle, LowpolyObject, LowpolySelection, LowpolySnapshot};
use semio_framework_3d::mesh::operations::{self, BevelParams, DecimateParams, ExtrudeParams, InsetParams, LoopCutParams, MergeMode, MergeParams, MeshEdit, MeshFault, MeshSelection, MirrorParams, SnapParams, SubdivideParams};
use semio_framework_3d::mesh::{EdgeId, FaceId, HalfedgeMesh, MirrorAxis, VertexId};
use semio_plugin::{ActionKind, ArtifactView, ConfigView, Effect, Emit, Fault, RequestId};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// 🧲️ Utility-param key of grid snapping while the gumball drags.
pub const SNAP_DRAG_PARAM: &str = "snapDrag";

/// 🎯️ The dispatch's selected component ids when they are of the operation's granularity.
fn selected_ids(kind: OperationKind, ctx: &LowpolyScratch) -> Vec<u32> {
    let selection = ctx.current_selection();
    if kind.granularity() == Some(selection.mode.as_str()) { selection.ids.clone() } else { Vec::new() }
}

fn mesh_fault(fault: MeshFault) -> Fault {
    match fault {
        MeshFault::NoChange => LowpolyFaultKind::NothingChanged,
        MeshFault::NothingSelected | MeshFault::NeedFaces | MeshFault::NeedEdges | MeshFault::NeedVertices | MeshFault::NeedTwoVertices | MeshFault::UnknownElement => LowpolyFaultKind::OperationSelection,
        _ => LowpolyFaultKind::OperationRefused,
    }
    .fault(fault.code())
}

/// 🪞️ The coordinate of the mirror plane on the chosen axis, in the object's own space.
fn mirror_offset(object: &LowpolyObject, operation: &LowpolyOperation) -> f32 {
    let axis = (operation.value as usize).min(2);
    let origin = match operation.mirror.origin {
        MirrorOrigin::Object => 0.0,
        MirrorOrigin::Selection => operation.mirror.centre[axis],
        MirrorOrigin::World => world_origin_in(&object.transform)[axis],
    };
    (origin + operation.mirror.offset) as f32
}

/// 🎯️ The mean of the selected vertices (of all vertices without a selection), in the object's own space.
fn selection_centre(mesh: &HalfedgeMesh, selection: &LowpolySelection) -> [f64; 3] {
    let mut held: std::collections::BTreeSet<u32> = selection
        .ids
        .iter()
        .flat_map(|&id| match selection.mode.as_str() {
            "vertex" => vec![VertexId(id)],
            "edge" => mesh.edge_endpoints(EdgeId(id)).map(|(a, b)| vec![a, b]).unwrap_or_default(),
            "face" => mesh.face_vertex_ids(FaceId(id)).unwrap_or_default(),
            _ => Vec::new(),
        })
        .map(|vertex| vertex.0)
        .collect();
    if held.is_empty() {
        held = (0..mesh.vertex_count() as u32).collect();
    }
    let points: Vec<[f32; 3]> = held.into_iter().filter_map(|id| mesh.vertex_position(VertexId(id)).ok()).map(|position| position.0).collect();
    std::array::from_fn(|axis| points.iter().map(|point| f64::from(point[axis])).sum::<f64>() / points.len().max(1) as f64)
}

/// 🧮️ The pure kernel call of `operation` on the components `ids` of `object`'s mesh.
fn run(mesh: &HalfedgeMesh, object: &LowpolyObject, operation: &LowpolyOperation, ids: &[u32]) -> Result<MeshEdit, MeshFault> {
    let value = operation.value as f32;
    let selection = match operation.kind.granularity() {
        Some("face") => MeshSelection::Faces(ids.iter().copied().map(FaceId).collect()),
        Some("edge") => MeshSelection::Edges(ids.iter().copied().map(EdgeId).collect()),
        Some(_) => MeshSelection::Vertices(ids.iter().copied().map(VertexId).collect()),
        None => MeshSelection::All,
    };
    match operation.kind {
        OperationKind::Extrude => operations::extrude(mesh, &selection, &ExtrudeParams { distance: value, individual: false }),
        OperationKind::Inset => operations::inset(mesh, &selection, &InsetParams { amount: value, individual: true }),
        OperationKind::Bevel => operations::bevel(mesh, &selection, &BevelParams { amount: value, segments: operation.segments }),
        OperationKind::LoopCut => operations::loop_cut(mesh, &selection, &LoopCutParams { cuts: operation.value as u32 }),
        OperationKind::Subdivide => operations::subdivide(mesh, &selection, &SubdivideParams { levels: operation.value as u32, smooth: false }),
        OperationKind::Mirror => operations::mirror(mesh, &selection, &MirrorParams { axis: match operation.value as u32 { 1 => MirrorAxis::Y, 2 => MirrorAxis::Z, _ => MirrorAxis::X }, bisect: true, weld: 0.001, offset: mirror_offset(object, operation) }),
        OperationKind::Decimate => operations::decimate(mesh, &selection, &DecimateParams { ratio: value }),
        OperationKind::Merge => operations::merge(mesh, &selection, &MergeParams { mode: MergeMode::ByDistance, distance: value }),
        OperationKind::Snap => operations::snap(mesh, &selection, &SnapParams { grid: value, position: object.transform.position, rotation: object.transform.mesh_placement().rotation.map(f32::to_radians), scale: object.transform.scale }),
    }
}

/// 🔑️ Everything a kernel result depends on: the mesh, the operation with its values and components, and the object's placement.
#[derive(PartialEq)]
struct ResultKey {
    mesh: String,
    kind: OperationKind,
    value: u64,
    segments: u32,
    ids: Vec<u32>,
    placement: [u32; 9],
    plane: u32,
}

thread_local! {
    static FINISHED: RefCell<Option<(ResultKey, Rc<MeshEdit>)>> = const { RefCell::new(None) };
    static KERNEL_RUNS: Cell<u64> = const { Cell::new(0) };
}

/// 📏️ Kernel operations this thread has run for modal previews and confirmations.
pub fn kernel_runs() -> u64 {
    KERNEL_RUNS.with(Cell::get)
}

/// 🧮️ The index of the operation's object and the kernel result on its current mesh. The last finished result is kept, so the
/// preview, its redraws and the confirmation of one value run the kernel once.
fn evaluate(snapshot: &LowpolySnapshot, operation: &LowpolyOperation, ids: &[u32]) -> Result<(usize, Rc<MeshEdit>), Fault> {
    let index = snapshot.objects.iter().position(|object| object.id == operation.object_id).ok_or_else(|| LowpolyFaultKind::ObjectMissing.fault(operation.object_id.clone()))?;
    let object = &snapshot.objects[index];
    let transform = &object.transform;
    let key = object.mesh.as_ref().map(|mesh| ResultKey {
        mesh: mesh.child_id.clone(),
        kind: operation.kind,
        value: operation.value.to_bits(),
        segments: operation.segments,
        ids: ids.to_vec(),
        plane: mirror_offset(object, operation).to_bits(),
        placement: std::array::from_fn(|axis| [transform.position, transform.rotation, transform.scale][axis / 3][axis % 3].to_bits()),
    });
    if let Some(hit) = FINISHED.with(|finished| finished.borrow().as_ref().filter(|(held, _)| Some(held) == key.as_ref()).map(|(_, edit)| Rc::clone(edit))) {
        return Ok((index, hit));
    }
    let mesh = cached_mesh(object)?;
    KERNEL_RUNS.with(|runs| runs.set(runs.get() + 1));
    let edit = Rc::new(run(&mesh.halfedge, object, operation, ids).map_err(mesh_fault)?);
    if let Some(key) = key {
        FINISHED.with(|finished| *finished.borrow_mut() = Some((key, Rc::clone(&edit))));
    }
    Ok((index, edit))
}

/// 👁️ The document showing `operation` applied; `snapshot` itself is untouched.
pub fn preview(snapshot: &LowpolySnapshot, operation: &LowpolyOperation, ids: &[u32]) -> Result<LowpolySnapshot, Fault> {
    let (index, edit) = evaluate(snapshot, operation, ids)?;
    let mut shown = snapshot.clone();
    let object = &mut shown.objects[index];
    let state = LowpolyMeshState::from_mesh(edit.mesh.clone());
    object.mesh = Some(managed_mesh_child_handle(&object.id, &state));
    object.mesh_state = Some(state);
    Ok(shown)
}

fn store(config: &LowpolyConfig, entries: &[(&str, Option<&LowpolyOperation>)]) -> LowpolyConfigMutation {
    LowpolyConfigMutation::SetUtilityParams(SetUtilityParamsEdit { json: params_with(&utility_params_value(config), entries) })
}

fn opened(config: &LowpolyConfig) -> Result<LowpolyOperation, Fault> {
    LowpolyOperation::read(&utility_params_value(config), OPERATION_PARAM).ok_or_else(|| LowpolyFaultKind::OperationClosed.fault("no operation is open"))
}

fn open(mut operation: LowpolyOperation, snapshot: &LowpolySnapshot, config: &LowpolyConfig, ctx: &LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
    let kind = operation.kind;
    let ids = selected_ids(kind, ctx);
    operation.selection = SelectionStamp::of(&ids);
    operation.drag = None;
    if ids.is_empty() && kind.granularity().is_some() && kind != OperationKind::LoopCut {
        return Err(LowpolyFaultKind::OperationSelection.fault(format!("{} needs selected {} components", kind.id(), kind.granularity().unwrap_or_default())));
    }
    if kind == OperationKind::Mirror {
        if let Some(object) = snapshot.objects.iter().find(|object| object.id == operation.object_id) {
            operation.mirror.centre = selection_centre(&cached_mesh(object)?.halfedge, ctx.current_selection());
        }
    }
    if !ids.is_empty() || kind.granularity().is_none() {
        evaluate(snapshot, &operation, &ids)?;
    }
    Ok(Emit::config(vec![store(config, &[(OPERATION_PARAM, Some(&operation))])]))
}

fn target_object(snapshot: &LowpolySnapshot, config: &LowpolyConfig, ctx: &LowpolyScratch) -> String {
    ctx.selection_object_id().map_or_else(|| resolve_active_object_id(snapshot, config), str::to_string)
}

fn dispatched(action: &str) -> Effect {
    Effect::DispatchAction { req: RequestId(0), action: action.to_string(), args: None, delay_ms: 0 }
}

//#region 🔖️StartOperation
pub mod start_operation {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "start-operation")]
    pub struct StartOperation {
        pub kind: String,
        pub value: Option<f32>,
        pub segments: Option<u32>,
    }

    pub fn handle(payload: &StartOperation, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        let kind = OperationKind::from_id(&payload.kind).ok_or_else(|| LowpolyFaultKind::OperationRefused.fault(format!("unknown operation {}", payload.kind)))?;
        let mut operation = LowpolyOperation::new(kind, target_object(doc.snapshot, cfg.snapshot, ctx), &[]);
        if let Some(value) = payload.value {
            operation = operation.with_value(f64::from(value));
        }
        if let Some(segments) = payload.segments {
            operation = operation.with_segments(segments);
        }
        open(operation, doc.snapshot, cfg.snapshot, ctx)
    }
}
//#endregion 🔖️StartOperation

//#region 🔖️UpdateOperation
pub mod update_operation {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "update-operation")]
    pub struct UpdateOperation {
        pub value: Option<f32>,
        pub segments: Option<u32>,
        pub steps: Option<f32>,
        pub origin: Option<String>,
        pub offset: Option<f32>,
    }

    pub fn handle(payload: &UpdateOperation, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        let mut operation = opened(cfg.snapshot)?;
        if let Some(value) = payload.value {
            operation = operation.with_value(f64::from(value));
        }
        if let Some(segments) = payload.segments {
            operation = operation.with_segments(segments);
        }
        if let Some(steps) = payload.steps {
            operation = operation.stepped(f64::from(steps));
        }
        if let Some(origin) = payload.origin.as_deref() {
            operation = operation.with_mirror_origin(MirrorOrigin::from_id(origin).ok_or_else(|| LowpolyFaultKind::OperationRefused.fault(format!("unknown mirror origin {origin}")))?);
        }
        if let Some(offset) = payload.offset {
            operation = operation.with_mirror_offset(f64::from(offset));
        }
        let ids = selected_ids(operation.kind, ctx);
        let effective = operation.effective_ids(&ids, None).filter(|ids| !ids.is_empty() || operation.kind.granularity().is_none());
        if let Some(ids) = effective {
            evaluate(doc.snapshot, &operation, &ids)?;
        }
        Ok(Emit::config(vec![store(cfg.snapshot, &[(OPERATION_PARAM, Some(&operation))])]))
    }
}
//#endregion 🔖️UpdateOperation

//#region 🔖️ConfirmOperation
pub mod confirm_operation {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "confirm-operation")]
    pub struct ConfirmOperation {}

    pub fn handle(_payload: &ConfirmOperation, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        let mut operation = opened(cfg.snapshot)?;
        operation.drag = None;
        let ids = operation.effective_ids(&selected_ids(operation.kind, ctx), None).ok_or_else(|| LowpolyFaultKind::OperationClosed.fault("the selection changed since the operation opened"))?;
        operation.selection = SelectionStamp::of(&ids);
        let (_, edit) = evaluate(doc.snapshot, &operation, &ids)?;
        ctx.set_current_selection(LowpolySelection { mode: operation.kind.granularity().unwrap_or("mesh").to_string(), ids, ..LowpolySelection::default() });
        ctx.set_selection_object_id(Some(operation.object_id.clone()));
        let mut emit = mesh_edit(doc.snapshot, cfg.snapshot, ctx, move |doc| {
            *doc.active_mesh_mut().map_err(|error| error.to_string())? = edit.mesh.clone();
            Ok(())
        })?;
        emit.config_mutations.push(store(cfg.snapshot, &[(OPERATION_PARAM, None), (LAST_OPERATION_PARAM, Some(&operation))]));
        Ok(emit)
    }
}
//#endregion 🔖️ConfirmOperation

//#region 🔖️AdjustOperation
pub mod adjust_operation {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "adjust-operation")]
    pub struct AdjustOperation {}

    /// ✏️ Takes the just confirmed operation back and reopens it, so the next confirm replaces that one history step.
    /// Refused once anything else edited the document.
    pub fn handle(_payload: &AdjustOperation, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, _ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        let last = LowpolyOperation::read(&utility_params_value(cfg.snapshot), LAST_OPERATION_PARAM).ok_or_else(|| LowpolyFaultKind::OperationClosed.fault("no operation was confirmed yet"))?;
        let newest = doc.history.commands.iter().find(|command| command.applied && command.kind == ActionKind::Mutation);
        if !newest.is_some_and(|command| command.action_id == "confirmOperation") {
            return Err(LowpolyFaultKind::OperationClosed.fault("the document was edited after the operation"));
        }
        let mut emit = Emit::config(vec![store(cfg.snapshot, &[(OPERATION_PARAM, Some(&last))])]);
        emit.effects.push(dispatched("undo"));
        Ok(emit)
    }
}
//#endregion 🔖️AdjustOperation

//#region 🔖️Pointer
/// 🤏️ The operation with its drag moved to the view-space `position`: shift divides the movement by ten, ctrl holds whole steps.
fn dragged(operation: LowpolyOperation, config: &LowpolyConfig, position: [f64; 3], units_per_pixel: f64, fine: bool, stepped: bool) -> LowpolyOperation {
    let view = utility_params_value(config).get(CAMERA_VIEW_PARAM).and_then(serde_json::Value::as_str).unwrap_or_default().to_string();
    let (right, up) = screen_axes(config.world_camera_position, config.world_camera_target, &view);
    operation.dragged(position, right, up, units_per_pixel, fine, stepped)
}

fn open_operation(config: &LowpolyConfig) -> Option<LowpolyOperation> {
    LowpolyOperation::read(&utility_params_value(config), OPERATION_PARAM)
}

pub mod world_pointer_down {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "world-pointer-down")]
    pub struct WorldPointerDown {
        #[dsl(coord)]
        pub position: [f64; 3],
        pub units_per_pixel: f64,
        pub shift_key: bool,
        pub ctrl_key: bool,
    }

    /// 🖱️ A press on the view anchors a value drag of the open operation.
    pub fn handle(payload: &WorldPointerDown, _doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, _ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        let Some(operation) = open_operation(cfg.snapshot) else { return Ok(Emit::default()) };
        Ok(Emit::config(vec![store(cfg.snapshot, &[(OPERATION_PARAM, Some(&operation.pressed(payload.position)))])]))
    }
}

pub mod world_pointer_move {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "world-pointer-move")]
    pub struct WorldPointerMove {
        #[dsl(coord)]
        pub position: [f64; 3],
        pub units_per_pixel: f64,
        pub shift_key: bool,
        pub ctrl_key: bool,
    }

    /// 🖱️ A held pointer drags the value; a hovering one changes nothing.
    pub fn handle(payload: &WorldPointerMove, _doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, _ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        let Some(operation) = open_operation(cfg.snapshot).filter(|operation| operation.drag.is_some()) else { return Ok(Emit::default()) };
        let next = dragged(operation, cfg.snapshot, payload.position, payload.units_per_pixel, payload.shift_key, payload.ctrl_key);
        Ok(Emit::config(vec![store(cfg.snapshot, &[(OPERATION_PARAM, Some(&next))])]))
    }
}

pub mod world_pointer_up {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "world-pointer-up")]
    pub struct WorldPointerUp {
        #[dsl(coord)]
        pub position: [f64; 3],
        pub units_per_pixel: f64,
        pub shift_key: bool,
        pub ctrl_key: bool,
    }

    /// 🖱️ The release ends the drag; a click without movement confirms the operation.
    pub fn handle(payload: &WorldPointerUp, _doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, _ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        let Some(operation) = open_operation(cfg.snapshot).filter(|operation| operation.drag.is_some()) else { return Ok(Emit::default()) };
        let click = operation.is_click(payload.position, payload.units_per_pixel) && operation.drag.is_some_and(|drag| drag.start == operation.value);
        let mut next = if click { operation } else { dragged(operation, cfg.snapshot, payload.position, payload.units_per_pixel, payload.shift_key, payload.ctrl_key) };
        next.drag = None;
        let mut emit = Emit::config(vec![store(cfg.snapshot, &[(OPERATION_PARAM, Some(&next))])]);
        if click {
            emit.effects.push(dispatched("confirmOperation"));
        }
        Ok(emit)
    }
}
pub mod world_pointer_cancel {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "world-pointer-cancel")]
    pub struct WorldPointerCancel {}

    /// ↪️ Rolls back the drag and leaves the operation open.
    pub fn handle(_payload: &WorldPointerCancel, _doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, _ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        let Some(operation) = open_operation(cfg.snapshot).and_then(LowpolyOperation::cancel_drag) else { return Ok(Emit::default()) };
        Ok(Emit::config(vec![store(cfg.snapshot, &[(OPERATION_PARAM, Some(&operation))])]))
    }
}
//#endregion 🔖️Pointer

//#region 🔖️CancelOperation
pub mod cancel_operation {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "cancel-operation")]
    pub struct CancelOperation {}

    pub fn handle(_payload: &CancelOperation, _doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, _ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        Ok(Emit::config(vec![store(cfg.snapshot, &[(OPERATION_PARAM, None)])]))
    }
}
//#endregion 🔖️CancelOperation

//#region 🔖️CanvasEscape
pub mod canvas_escape {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "canvas-escape")]
    pub struct CanvasEscape {}

    /// ⎋️ Escape on the drawing surface closes the open operation and keeps the selection.
    pub fn handle(_payload: &CanvasEscape, _doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, _ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        Ok(Emit::config(vec![store(cfg.snapshot, &[(OPERATION_PARAM, None)])]))
    }
}
//#endregion 🔖️CanvasEscape

//#region 🔖️RepeatOperation
pub mod repeat_operation {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "repeat-operation")]
    pub struct RepeatOperation {}

    pub fn handle(_payload: &RepeatOperation, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        let mut operation = LowpolyOperation::read(&utility_params_value(cfg.snapshot), LAST_OPERATION_PARAM).ok_or_else(|| LowpolyFaultKind::OperationClosed.fault("no operation was confirmed yet"))?;
        operation.object_id = target_object(doc.snapshot, cfg.snapshot, ctx);
        open(operation, doc.snapshot, cfg.snapshot, ctx)
    }
}
//#endregion 🔖️RepeatOperation

//#region 🔖️ToggleSnapping
pub mod toggle_snapping {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "toggle-snapping")]
    pub struct ToggleSnapping {}

    pub fn handle(_payload: &ToggleSnapping, _doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, _ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        let mut params = utility_params_value(cfg.snapshot).as_object().cloned().unwrap_or_default();
        let on = utility_param_bool(&utility_params_value(cfg.snapshot), SNAP_DRAG_PARAM, false);
        params.insert(SNAP_DRAG_PARAM.to_string(), serde_json::Value::Bool(!on));
        Ok(Emit::config(vec![LowpolyConfigMutation::SetUtilityParams(SetUtilityParamsEdit { json: serde_json::Value::Object(params).to_string() })]))
    }
}
//#endregion 🔖️ToggleSnapping
