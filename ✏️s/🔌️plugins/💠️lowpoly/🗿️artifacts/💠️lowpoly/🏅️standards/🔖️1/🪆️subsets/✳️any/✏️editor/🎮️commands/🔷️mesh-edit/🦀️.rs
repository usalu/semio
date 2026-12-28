//! 🔷️ Lowpoly play app commands — the one-shot mesh edits (`extrude`/`inset`/`bevel`/`loopCut`/`subdivide`/`triangulate`/
//! `mirror`/`decimate`/`flipFaces`/`merge`/`dissolve`/`snap`/`toggleSmooth`). Every handler calls one pure
//! `semio_framework_3d::mesh::operations` function on the active object's mesh and the current selection, installs the result
//! as one history step through `session::mesh_edit` and selects the elements the operation produced. Options without a payload
//! field are utility params (`extrudeIndividual`, `insetIndividual`, `subdivideLevels`, `subdivideSmooth`, `mergeMode`,
//! `mergeDistance`, `mirrorBisect`).

use semio_s_artifact_lowpoly_lowpoly_config::{LowpolyConfig, LowpolyConfigMutation};
use semio_s_artifact_lowpoly_lowpoly_view::{editor::lowpoly::session::mesh_edit, editor::lowpoly::session::LowpolyScratch};
use semio_s_artifact_lowpoly_lowpoly_view::{document_target_row_id, mirror_axis_from_param, resolve_active_object_id, utility_param_bool, utility_param_f32, utility_param_u32, utility_params_value, parse_mesh_target_id, MESH_INTERACTION_DOMAIN};
use semio_s_artifact_lowpoly_lowpoly_engine::cached_mesh;
use semio_s_artifact_lowpoly_lowpoly_mut_objects::change_object_smooth_shading::ChangeObjectSmoothShading;
use semio_s_artifact_lowpoly_lowpoly_mutations::LowpolyMutation;
use semio_s_artifact_lowpoly_lowpoly_model::faults::LowpolyFaultKind;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::{LowpolyObject, LowpolySelection, LowpolySnapshot};
use semio_framework_3d::mesh::operations::{self, BevelParams, DecimateParams, ExtrudeParams, InsetParams, KnifeParams, LoopCutParams, MergeMode, MergeParams, MeshFault, MeshOperationResult, MeshSelection, MirrorParams, SnapParams, SubdivideParams};
use semio_framework_3d::mesh::{EdgeId, FaceId, HalfedgeMesh, MirrorAxis, VertexId};
use semio_plugin::{ArtifactView, ConfigView, Effect, Emit, Fault, RequestId};
#[cfg(test)]
use serde::{Deserialize, Serialize};

//#region 🔖️Apply
type Edit = Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault>;

/// 🎯️ The dispatch's selection in kernel terms; an object selection means every element.
pub fn component_selection(selection: &LowpolySelection) -> MeshSelection {
    let ids = selection.ids.iter().copied();
    match selection.mode.as_str() {
        "vertex" => MeshSelection::Vertices(ids.map(VertexId).collect()),
        "edge" => MeshSelection::Edges(ids.map(EdgeId).collect()),
        "face" => MeshSelection::Faces(ids.map(FaceId).collect()),
        _ => MeshSelection::All,
    }
}

/// 🎯️ The object a component command edits.
pub fn target_object<'a>(snapshot: &'a LowpolySnapshot, config: &LowpolyConfig, ctx: &LowpolyScratch) -> Result<&'a LowpolyObject, Fault> {
    let id = ctx.selection_object_id().filter(|id| snapshot.objects.iter().any(|object| object.id == *id)).map_or_else(|| resolve_active_object_id(snapshot, config), str::to_string);
    semio_s_artifact_lowpoly_lowpoly_view::ensure_objects_unlocked(config, std::slice::from_ref(&id))?;
    snapshot.objects.iter().find(|object| object.id == id).ok_or_else(|| LowpolyFaultKind::ObjectNoneActive.fault(format!("object {id:?} is not in the document")))
}

/// 🕹️ Replaces the mesh selection by the given elements of one object.
pub fn select_elements(object_id: &str, selection: &MeshSelection) -> Effect {
    select_targets(&[(object_id.to_string(), selection.clone())])
}

/// 🕹️ Replaces the mesh selection by the given elements of several objects.
pub fn select_targets(selections: &[(String, MeshSelection)]) -> Effect {
    let targets: Vec<serde_json::Value> = selections
        .iter()
        .flat_map(|(object_id, selection)| {
            let (granularity, ids): (&str, Vec<u32>) = match selection {
                MeshSelection::Vertices(ids) => ("vertex", ids.iter().map(|id| id.0).collect()),
                MeshSelection::Edges(ids) => ("edge", ids.iter().map(|id| id.0).collect()),
                MeshSelection::Faces(ids) => ("face", ids.iter().map(|id| id.0).collect()),
                MeshSelection::All => ("face", Vec::new()),
            };
            ids.into_iter().map(move |id| serde_json::json!({ "granularity": granularity, "id": document_target_row_id(object_id, granularity, id) }))
        })
        .collect();
    Effect::DispatchAction {
        req: RequestId(1_303),
        action: semio_framework::INTERACTION_SELECT_ACTION_ID.into(),
        args: Some(semio_framework::dsl_value!({ "domainId": MESH_INTERACTION_DOMAIN, "targets": serde_json::Value::Array(targets).to_string(), "merge": "replace", "method": "pick" })),
        delay_ms: 0,
    }
}

/// 🎯️ The selected components per object: every object the mesh selection names, else the target object alone.
pub fn component_targets(snapshot: &LowpolySnapshot, config: &LowpolyConfig, ctx: &LowpolyScratch) -> Result<Vec<(String, LowpolySelection)>, Fault> {
    let current = ctx.current_selection();
    let mut found: Vec<(String, LowpolySelection)> = Vec::new();
    for (object_id, component) in current.keys.iter().filter_map(|raw| parse_mesh_target_id(raw)) {
        let Some((_, id)) = component.filter(|(mode, _)| *mode == current.mode) else { continue };
        match found.iter_mut().find(|(held, _)| *held == object_id) {
            Some(entry) => entry.1.ids.push(id),
            None => found.push((object_id, LowpolySelection { mode: current.mode.clone(), ids: vec![id], ..LowpolySelection::default() })),
        }
    }
    found.retain(|(id, _)| snapshot.objects.iter().any(|object| &object.id == id));
    if found.len() < 2 {
        return Ok(vec![(target_object(snapshot, config, ctx)?.id.clone(), current.clone())]);
    }
    for (id, _) in &found {
        semio_s_artifact_lowpoly_lowpoly_view::ensure_objects_unlocked(config, std::slice::from_ref(id))?;
    }
    Ok(found)
}

/// 🔧️ Runs one kernel operation on every object with selected components, as one history step. An object the operation
/// would not change is skipped unless that is true of all of them.
pub fn apply_each(doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch, run: impl Fn(&HalfedgeMesh, &MeshSelection, &LowpolyObject) -> MeshOperationResult) -> Edit {
    let mut emit = Emit::default();
    let mut selections = Vec::new();
    for (object_id, selection) in component_targets(doc.snapshot, cfg.snapshot, ctx)? {
        let object = doc.snapshot.objects.iter().find(|object| object.id == object_id).ok_or_else(|| LowpolyFaultKind::ObjectMissing.fault(object_id.clone()))?;
        let mesh = cached_mesh(object)?;
        let edit = match run(&mesh.halfedge, &component_selection(&selection), object) {
            Ok(edit) => edit,
            Err(MeshFault::NoChange) => continue,
            Err(fault) => return Err(refused(fault)),
        };
        ctx.set_selection_object_id(Some(object_id.clone()));
        ctx.set_current_selection(selection);
        let step = mesh_edit(doc.snapshot, cfg.snapshot, ctx, move |session| {
            *session.active_mesh_mut().map_err(|error| error.to_string())? = edit.mesh;
            Ok(())
        })?;
        emit.artifact_mutations.extend(step.artifact_mutations);
        selections.push((object_id, edit.selection));
    }
    if selections.is_empty() {
        return Err(refused(MeshFault::NoChange));
    }
    emit.effects.push(select_targets(&selections));
    Ok(emit)
}

fn refused(fault: MeshFault) -> Fault {
    LowpolyFaultKind::of_mesh(fault).fault(fault.code())
}

/// 🔧️ Runs one kernel operation on the target object's mesh and the current selection, as one history step.
pub fn apply(doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch, run: impl FnOnce(&HalfedgeMesh, &MeshSelection, &LowpolyObject) -> MeshOperationResult) -> Edit {
    let object = target_object(doc.snapshot, cfg.snapshot, ctx)?;
    let mesh = cached_mesh(object)?;
    let edit = run(&mesh.halfedge, &component_selection(ctx.current_selection()), object).map_err(refused)?;
    let object_id = object.id.clone();
    let mut emit = mesh_edit(doc.snapshot, cfg.snapshot, ctx, move |session| {
        *session.active_mesh_mut().map_err(|error| error.to_string())? = edit.mesh;
        Ok(())
    })?;
    emit.effects.push(select_elements(&object_id, &edit.selection));
    Ok(emit)
}

/// 🌗️ Sets smooth or flat shading of a whole object: its flag and every face, in one step.
pub fn set_object_shading(doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch, object: &LowpolyObject, smooth: bool) -> Edit {
    let mesh = cached_mesh(object)?;
    let mut emit = match operations::set_shading(&mesh.halfedge, &MeshSelection::All, smooth) {
        Ok(edit) => {
            ctx.set_selection_object_id(Some(object.id.clone()));
            ctx.set_current_selection(LowpolySelection::default());
            mesh_edit(doc.snapshot, cfg.snapshot, ctx, move |session| {
                *session.active_mesh_mut().map_err(|error| error.to_string())? = edit.mesh;
                Ok(())
            })?
        }
        Err(MeshFault::NoChange) if object.smooth_shading != smooth => Emit::default(),
        Err(fault) => return Err(refused(fault)),
    };
    if object.smooth_shading != smooth {
        emit.artifact_mutations.push(LowpolyMutation::ChangeObjectSmoothShading(ChangeObjectSmoothShading { id: object.id.clone(), new_smooth_shading: smooth }));
    }
    Ok(emit)
}
//#endregion 🔖️Apply

//#region 🔖️Extrude
pub mod extrude {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[dsl(keyword = "extrude")]
    pub struct Extrude {
        pub extrude_distance: Option<f32>,
    }

    pub fn handle(payload: &Extrude, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        let params = utility_params_value(cfg.snapshot);
        let distance = payload.extrude_distance.unwrap_or_else(|| utility_param_f32(&params, "extrudeDistance", 0.25));
        let individual = utility_param_bool(&params, "extrudeIndividual", false);
        apply_each(doc, cfg, ctx, |mesh, selection, _| operations::extrude(mesh, selection, &ExtrudeParams { distance, individual }))
    }
}
//#endregion 🔖️Extrude

//#region 🔖️Inset
pub mod inset {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[dsl(keyword = "inset")]
    pub struct Inset {
        pub inset_amount: Option<f32>,
    }

    pub fn handle(payload: &Inset, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        let params = utility_params_value(cfg.snapshot);
        let amount = payload.inset_amount.unwrap_or_else(|| utility_param_f32(&params, "insetAmount", 0.1));
        let individual = utility_param_bool(&params, "insetIndividual", true);
        apply_each(doc, cfg, ctx, |mesh, selection, _| operations::inset(mesh, selection, &InsetParams { amount, individual }))
    }
}
//#endregion 🔖️Inset

//#region 🔖️Bevel
pub mod bevel {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[dsl(keyword = "bevel")]
    pub struct Bevel {
        pub bevel_amount: Option<f32>,
        pub bevel_segments: Option<u32>,
    }

    pub fn handle(payload: &Bevel, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        let params = utility_params_value(cfg.snapshot);
        let amount = payload.bevel_amount.unwrap_or_else(|| utility_param_f32(&params, "bevelAmount", 0.05));
        let segments = payload.bevel_segments.unwrap_or_else(|| utility_param_u32(&params, "bevelSegments", 1));
        apply_each(doc, cfg, ctx, |mesh, selection, _| operations::bevel(mesh, selection, &BevelParams { amount, segments }))
    }
}
//#endregion 🔖️Bevel

//#region 🔖️LoopCut
pub mod loop_cut {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[dsl(keyword = "loop-cut")]
    pub struct LoopCut {
        pub loop_cuts: Option<u32>,
    }

    pub fn handle(payload: &LoopCut, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        let params = utility_params_value(cfg.snapshot);
        let cuts = payload.loop_cuts.unwrap_or_else(|| utility_param_u32(&params, "loopCuts", 1));
        apply_each(doc, cfg, ctx, |mesh, selection, _| operations::loop_cut(mesh, selection, &LoopCutParams { cuts }))
    }
}
//#endregion 🔖️LoopCut

//#region 🔖️Subdivide
pub mod subdivide {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[dsl(keyword = "subdivide")]
    pub struct Subdivide {}

    pub fn handle(_payload: &Subdivide, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        let params = params(cfg.snapshot);
        apply_each(doc, cfg, ctx, |mesh, selection, _| operations::subdivide(mesh, selection, &params))
    }

    /// 🎛️ The kernel parameters of the command.
    pub fn params(config: &LowpolyConfig) -> SubdivideParams {
        let params = utility_params_value(config);
        SubdivideParams { levels: utility_param_u32(&params, "subdivideLevels", 1), smooth: utility_param_bool(&params, "subdivideSmooth", false) }
    }
}
//#endregion 🔖️Subdivide

//#region 🔖️Triangulate
pub mod triangulate {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[dsl(keyword = "triangulate")]
    pub struct Triangulate {}

    pub fn handle(_payload: &Triangulate, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        apply_each(doc, cfg, ctx, |mesh, selection, _| operations::triangulate(mesh, selection))
    }
}
//#endregion 🔖️Triangulate

//#region 🔖️Mirror
pub mod mirror {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[dsl(keyword = "mirror")]
    pub struct Mirror {
        pub axis: Option<String>,
    }

    pub fn handle(payload: &Mirror, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        let params = utility_params_value(cfg.snapshot);
        let axis = payload.axis.as_deref().map_or_else(
            || mirror_axis_from_param(&params),
            |value| match value {
                "y" => MirrorAxis::Y,
                "z" => MirrorAxis::Z,
                _ => MirrorAxis::X,
            },
        );
        let bisect = utility_param_bool(&params, "mirrorBisect", true);
        let offset = utility_param_f32(&params, "mirrorOffset", 0.0);
        apply_each(doc, cfg, ctx, |mesh, selection, _| operations::mirror(mesh, selection, &MirrorParams { axis, bisect, offset, ..MirrorParams::default() }))
    }
}
//#endregion 🔖️Mirror

//#region 🔖️Decimate
pub mod decimate {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[dsl(keyword = "decimate")]
    pub struct Decimate {
        pub decimate_ratio: Option<f32>,
    }

    pub fn handle(payload: &Decimate, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        let params = params(payload, cfg.snapshot);
        apply_each(doc, cfg, ctx, |mesh, selection, _| operations::decimate(mesh, selection, &params))
    }

    /// 🎛️ The kernel parameters of the command.
    pub fn params(payload: &Decimate, config: &LowpolyConfig) -> DecimateParams {
        let params = utility_params_value(config);
        DecimateParams { ratio: payload.decimate_ratio.unwrap_or_else(|| utility_param_f32(&params, "decimateRatio", 0.5)) }
    }
}
//#endregion 🔖️Decimate

//#region 🔖️FlipFaces
pub mod flip_faces {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[dsl(keyword = "flip-faces")]
    pub struct FlipFaces {
        pub face_ids: Vec<u32>,
        pub object_id: Option<String>,
        pub mesh_revision: Option<String>,
    }

    /// 🪞️ Resolves the exact Artifact row owner before a local face index may be used.
    fn face_row_owner<'a>(payload: &FlipFaces, snapshot: &'a LowpolySnapshot) -> Result<Option<&'a LowpolyObject>, Fault> {
        let (object_id, revision) = match (payload.object_id.as_deref(), payload.mesh_revision.as_deref()) {
            (None, None) => return Ok(None),
            (Some(object_id), Some(revision)) if !payload.face_ids.is_empty() => (object_id, revision),
            _ => return Err(LowpolyFaultKind::SelectionStale.fault("incomplete Artifact face target")),
        };
        let object = snapshot.objects.iter().find(|object| object.id == object_id)
            .ok_or_else(|| LowpolyFaultKind::ObjectMissing.fault(object_id))?;
        if !object.mesh.as_ref().is_some_and(|mesh| mesh.child_id == revision) {
            return Err(LowpolyFaultKind::SelectionStale.fault("Artifact face target mesh has changed"));
        }
        Ok(Some(object))
    }

    pub fn handle(payload: &FlipFaces, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        if let Some(owner) = face_row_owner(payload, doc.snapshot)? {
            ctx.set_selection_object_id(Some(owner.id.clone()));
            ctx.set_current_selection(LowpolySelection { mode: "face".into(), ids: payload.face_ids.clone(), ..LowpolySelection::default() });
            return apply(doc, cfg, ctx, |mesh, selection, _| operations::flip_faces(mesh, selection));
        }
        apply_each(doc, cfg, ctx, |mesh, selection, _| {
            if payload.face_ids.is_empty() {
                operations::flip_faces(mesh, selection)
            } else {
                operations::flip_faces(mesh, &MeshSelection::Faces(payload.face_ids.iter().copied().map(FaceId).collect()))
            }
        })
    }
}
//#endregion 🔖️FlipFaces

//#region 🔖️Merge
pub mod merge {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[dsl(keyword = "merge")]
    pub struct Merge {}

    pub fn handle(_payload: &Merge, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        let params = utility_params_value(cfg.snapshot);
        let mode = match params.get("mergeMode").and_then(serde_json::Value::as_str) {
            Some("first") => MergeMode::First,
            Some("last") => MergeMode::Last,
            Some("distance") => MergeMode::ByDistance,
            _ => MergeMode::Center,
        };
        let distance = utility_param_f32(&params, "mergeDistance", 0.001);
        apply_each(doc, cfg, ctx, |mesh, selection, _| operations::merge(mesh, selection, &MergeParams { mode, distance }))
    }
}
//#endregion 🔖️Merge

//#region 🔖️Dissolve
pub mod dissolve {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[dsl(keyword = "dissolve")]
    pub struct Dissolve {}

    pub fn handle(_payload: &Dissolve, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        apply_each(doc, cfg, ctx, |mesh, selection, _| operations::dissolve(mesh, selection))
    }
}
//#endregion 🔖️Dissolve

//#region 🔖️Snap
pub mod snap {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[dsl(keyword = "snap")]
    pub struct Snap {}

    pub fn handle(_payload: &Snap, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        let grid = utility_param_f32(&utility_params_value(cfg.snapshot), "snapGrid", 0.25);
        apply_each(doc, cfg, ctx, |mesh, selection, object| operations::snap(mesh, selection, &SnapParams { grid, position: object.transform.position, rotation: object.transform.mesh_placement().rotation.map(f32::to_radians), scale: object.transform.scale }))
    }
}
//#endregion 🔖️Snap

//#region 🔖️ToggleSmooth
pub mod toggle_smooth {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[dsl(keyword = "toggle-smooth")]
    pub struct ToggleSmooth {}

    pub fn handle(_payload: &ToggleSmooth, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        let object = target_object(doc.snapshot, cfg.snapshot, ctx)?;
        set_object_shading(doc, cfg, ctx, object, !object.smooth_shading)
    }
}
//#endregion 🔖️ToggleSmooth

//#region 🔖️Knife
pub mod knife {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[dsl(keyword = "knife")]
    pub struct Knife {}

    /// 🔪️ Cuts the selected faces along the plane given by `knifeAxis` and `knifeOffset`.
    pub fn handle(_payload: &Knife, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Edit {
        let params = utility_params_value(cfg.snapshot);
        let axis = match params.get("knifeAxis").and_then(serde_json::Value::as_str) {
            Some("x") => 0,
            Some("z") => 2,
            _ => 1,
        };
        let offset = utility_param_f32(&params, "knifeOffset", 0.0);
        let mut plane = KnifeParams { point: [0.0; 3], normal: [0.0; 3] };
        plane.point[axis] = offset;
        plane.normal[axis] = 1.0;
        apply_each(doc, cfg, ctx, |mesh, selection, _| operations::knife(mesh, selection, &plane))
    }
}
//#endregion 🔖️Knife

//#region 🔖️FillHoles
pub mod fill_holes {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[dsl(keyword = "fill-holes")]
    pub struct FillHoles {}

    /// 🕳️ Closes the open boundary loops the selection touches.
    pub fn handle(_payload: &FillHoles, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Edit {
        apply_each(doc, cfg, ctx, |mesh, selection, _| operations::fill_holes(mesh, selection))
    }
}
//#endregion 🔖️FillHoles

//#region 🔖️Bridge
pub mod bridge {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[dsl(keyword = "bridge")]
    pub struct Bridge {}

    /// 🌉️ Connects two faces or two boundary loops.
    pub fn handle(_payload: &Bridge, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Edit {
        apply_each(doc, cfg, ctx, |mesh, selection, _| operations::bridge(mesh, selection))
    }
}
//#endregion 🔖️Bridge

//#region 🔖️RecalculateNormals
pub mod recalculate_normals {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[dsl(keyword = "recalculate-normals")]
    pub struct RecalculateNormals {}

    /// 🧭️ Makes the face windings consistent and outward.
    pub fn handle(_payload: &RecalculateNormals, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Edit {
        let inside = utility_param_bool(&utility_params_value(cfg.snapshot), "normalsInside", false);
        apply_each(doc, cfg, ctx, |mesh, selection, _| operations::recalculate_normals(mesh, selection, inside))
    }
}
//#endregion 🔖️RecalculateNormals

//#region 🔖️KnifePath
pub mod knife_path {
    use super::*;

    #[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[dsl(keyword = "knife-path")]
    pub struct KnifePath {
        pub points: Vec<[f32; 3]>,
    }

    /// 🔪️ Cuts along a freehand path of object-space points on edges and vertices (`[x, y, z]` each); without points the path
    /// runs through the selected vertices or edge midpoints in the order they were picked.
    pub fn handle(payload: &KnifePath, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Edit {
        let reach = utility_param_f32(&utility_params_value(cfg.snapshot), "knifeReach", 0.05);
        apply(doc, cfg, ctx, |mesh, selection, _| {
            let points = if payload.points.is_empty() { operations::element_points(mesh, selection)? } else { payload.points.clone() };
            operations::knife_path(mesh, &points, reach)
        })
    }
}
//#endregion 🔖️KnifePath

//#region 🧪️Tests
//#endregion 🧪️Tests
