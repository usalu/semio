//! 🗒️ CAD play app commands — the persistent dimensions, notes and construction planes: edit, delete, and choose the plane
//! a window draws on.

use semio_s_artifact_cad_cad_config::{CadConfig, CadConfigMutation};
use semio_s_artifact_cad_cad_interaction::work_plane::WORLD_PLANE_IDS;
use semio_s_artifact_cad_cad_kit::{assigned, command_value_json, resolve_number_edit, snapshot_of, CadDispatchCtx, CadInteractionSnapshot, CadPlayView, CAD_INTERACTION_DOMAIN};
use semio_s_artifact_cad_cad_modes::windows::config::{self as window_config, cad_pane_for_command, runtime_of};
use semio_s_artifact_cad_cad_modes::windows::{building, energy, shape, structure_classic};
use semio_s_artifact_cad_cad_modes::{annotations, CAD_WORLD_PICK_GRANULARITY};
use semio_s_artifact_cad_cad_mut_documents::create_construction_plane::CreateConstructionPlane;
use semio_s_artifact_cad_cad_mut_documents::delete_annotation::DeleteAnnotation as DeleteAnnotationMutation;
use semio_s_artifact_cad_cad_mut_documents::delete_construction_plane::DeleteConstructionPlane as DeleteConstructionPlaneMutation;
use semio_s_artifact_cad_cad_mut_documents::replace_annotation::ReplaceAnnotation;
use semio_s_artifact_cad_cad_mutations::CadMutation;
use semio_s_artifact_cad_cad_transient::CadWorldWindowTransient;
use semio_s_artifact_cad_cad_model::snapshot::{CadPaneId, CadSnapshot};
use semio_plugin::kernel::UiDirtyScope;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, InteractionWrite};
use semio_framework_value_derive::{FromValue, ToValue};

fn layer_is_locked(document: &CadSnapshot, layer_id: &str) -> bool {
    document.layers.iter().any(|layer| layer.locked && layer.id == layer_id)
}

//#region 🔖️DragAnnotation
pub mod drag_annotation {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "drag-annotation")]
    pub struct DragAnnotation {
        pub pane: Option<String>,
        pub handle: String,
        pub s: f64,
        pub origin: f64,
        pub phase: String,
    }

    /// ✋️ The pointer on an annotation handle: a click selects, a drag previews, its release writes one edit, a cancel
    /// forgets the preview.
    pub fn handle(payload: &DragAnnotation, doc: &ArtifactView<'_, CadSnapshot>, cfg: &ConfigView<'_, CadConfig>, ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        let pane = cad_pane_for_command(ctx, payload.pane.as_deref())?;
        let Some((id, _)) = payload.handle.strip_prefix("cad-handle:").and_then(|named| named.rsplit_once(':')) else { return Ok(Emit::default()) };
        let body = match pane {
            CadPaneId::Shape => shape::BODY_KEY,
            CadPaneId::Building => building::BODY_KEY,
            CadPaneId::Energy => energy::BODY_KEY,
            CadPaneId::StructureClassic => structure_classic::BODY_KEY,
        };
        let redraw = UiDirtyScope::Partial { window_bodies: vec![body.to_string()], panel_bodies: Vec::new(), utilities: false, tools: false, engagements: false, measures: false, labels: false };
        if matches!(payload.phase.as_str(), "stream" | "commit") && doc.snapshot.annotations.iter().find(|row| row.id == id).is_some_and(|row| layer_is_locked(doc.snapshot, &row.layer)) {
            annotations::preview_offset(id, None);
            return Ok(Emit { ui_scope: redraw, ..Default::default() });
        }
        let view = CadPlayView::of(doc.snapshot, &doc.children, runtime_of(cfg, &ctx.window_transient), CadInteractionSnapshot::default());
        let delta = payload.s - payload.origin;
        match payload.phase.as_str() {
            "stream" => {
                annotations::preview_offset(id, annotations::dragged_annotation(&view, &payload.handle, delta).map(|row| row.offset));
                Ok(Emit { ui_scope: redraw, ..Default::default() })
            }
            "commit" => {
                annotations::preview_offset(id, None);
                Ok(annotations::dragged_annotation(&view, &payload.handle, delta).map_or_else(Emit::default, |annotation| Emit::mutations(vec![CadMutation::ReplaceAnnotation(ReplaceAnnotation { annotation })])))
            }
            "abort" => {
                annotations::preview_offset(id, None);
                Ok(Emit { ui_scope: redraw, ..Default::default() })
            }
            _ => {
                if !doc.snapshot.annotations.iter().any(|row| row.id == id) {
                    return Ok(Emit::default());
                }
                let mut runtime = view.runtime.clone();
                runtime.selected_node_ids = vec![id.to_string()];
                runtime.selected_reference_id = None;
                runtime.selected_reference_model_definition_id = None;
                let mut emit = Emit::config(vec![snapshot_of(&runtime, cfg.snapshot)?]);
                if !ctx.interaction.ids.is_empty() {
                    let granularity = if ctx.interaction.granularity.is_empty() { CAD_WORLD_PICK_GRANULARITY } else { ctx.interaction.granularity.as_str() };
                    emit.interaction_writes.push(InteractionWrite { domain: CAD_INTERACTION_DOMAIN.into(), targets: ctx.interaction.ids.iter().map(|id| protocol::InteractionTarget { granularity: granularity.to_string(), id: id.clone() }).collect(), merge: protocol::MergeMode::Subtractive });
                }
                Ok(emit)
            }
        }
    }
}
//#endregion 🔖️DragAnnotation

//#region 🔖️PatchAnnotation
pub mod patch_annotation {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "patch-annotation")]
    pub struct PatchAnnotation {
        pub annotation_id: String,
        pub field: String,
        pub value: Option<String>,
        pub delta: Option<f64>,
    }

    pub fn handle(payload: &PatchAnnotation, doc: &ArtifactView<'_, CadSnapshot>, _cfg: &ConfigView<'_, CadConfig>, _ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        let Some(current) = doc.snapshot.annotations.iter().find(|row| row.id == payload.annotation_id) else { return Ok(Emit::default()) };
        if layer_is_locked(doc.snapshot, &current.layer) {
            return Ok(Emit::default());
        }
        let mut next = current.clone();
        if payload.field == "text" {
            let Some(text) = payload.value.clone() else { return Ok(Emit::default()) };
            next.text = text;
        } else if payload.field == "layer" {
            let Some(layer) = payload.value.as_deref() else { return Ok(Emit::default()) };
            next.layer = assigned(layer).unwrap_or_default();
        } else {
            let Some(axis) = ["offset.x", "offset.y", "offset.z"].iter().position(|field| *field == payload.field) else { return Ok(Emit::default()) };
            let value = payload.value.as_deref().map(|entry| command_value_json(&payload.field, entry));
            let delta = payload.delta.map(semio_framework_value::DslValue::float);
            let Some(offset) = resolve_number_edit(next.offset[axis], value.as_ref(), delta.as_ref()) else { return Ok(Emit::default()) };
            next.offset[axis] = offset;
        }
        Ok(if next == *current || (next.kind == "note" && next.text.trim().is_empty()) { Emit::default() } else { Emit::mutations(vec![CadMutation::ReplaceAnnotation(ReplaceAnnotation { annotation: next })]) })
    }
}
//#endregion 🔖️PatchAnnotation

//#region 🔖️DeleteAnnotation
pub mod delete_annotation {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "delete-annotation")]
    pub struct DeleteAnnotation {
        pub annotation_id: String,
    }

    /// 🚮️ Deletes the named annotation, or the selected one when none is named; one on a locked layer stays.
    pub fn handle(payload: &DeleteAnnotation, doc: &ArtifactView<'_, CadSnapshot>, cfg: &ConfigView<'_, CadConfig>, ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        let mut runtime = runtime_of(cfg, &ctx.window_transient);
        let named = if payload.annotation_id.is_empty() { runtime.selected_node_ids.first().cloned().unwrap_or_default() } else { payload.annotation_id.clone() };
        let Some(row) = doc.snapshot.annotations.iter().find(|row| row.id == named) else { return Ok(Emit::default()) };
        if layer_is_locked(doc.snapshot, &row.layer) {
            return Ok(Emit::default());
        }
        runtime.selected_node_ids.retain(|id| *id != named);
        let mut emit = Emit::mutations(vec![CadMutation::DeleteAnnotation(DeleteAnnotationMutation { annotation_id: named })]);
        emit.config_mutations = vec![snapshot_of(&runtime, cfg.snapshot)?];
        Ok(emit)
    }
}
//#endregion 🔖️DeleteAnnotation

//#region 🔖️SetConstructionPlane
pub mod set_construction_plane {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "set-construction-plane")]
    pub struct SetConstructionPlane {
        pub pane: Option<String>,
        pub plane_id: String,
    }

    /// 🧭️ Makes a world or named plane the one the addressed window draws on; a running tool starts over, since its
    /// picked points were taken on the previous plane.
    pub fn handle(payload: &SetConstructionPlane, doc: &ArtifactView<'_, CadSnapshot>, cfg: &ConfigView<'_, CadConfig>, ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        cad_pane_for_command(ctx, payload.pane.as_deref())?;
        let mut config = window_config::current(cfg);
        let shown = doc.snapshot.construction_planes.iter().filter(|plane| !doc.snapshot.layers.iter().any(|layer| layer.hidden && layer.id == plane.layer));
        let known: Vec<&str> = WORLD_PLANE_IDS.into_iter().chain(shown.map(|plane| plane.id.as_str())).collect();
        let wanted = if payload.plane_id == "next" {
            let held = known.iter().position(|id| *id == config.active_plane_id).unwrap_or(0);
            known[(held + 1) % known.len()]
        } else if let Some(id) = known.iter().find(|id| **id == payload.plane_id) {
            id
        } else {
            return Ok(Emit::default());
        };
        let chosen = if wanted == WORLD_PLANE_IDS[0] { String::new() } else { wanted.to_string() };
        if config.active_plane_id == chosen {
            return Ok(Emit::default());
        }
        config.active_plane_id = chosen;
        if ctx.window_transient.engagement_session_json.is_some() {
            ctx.next_window_transient = Some(CadWorldWindowTransient { engagement_session_json: None, engagement_step: "Idle".into(), ..ctx.window_transient.clone() });
        }
        Ok(Emit { window_config_mutations: vec![window_config::addressed_for_pane(ctx, payload.pane.as_deref(), config)?], ..Default::default() })
    }
}
//#endregion 🔖️SetConstructionPlane

//#region 🔖️RenameConstructionPlane
pub mod rename_construction_plane {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "rename-construction-plane")]
    pub struct RenameConstructionPlane {
        pub plane_id: String,
        pub value: String,
        /// 🗂️ `layer` assigns the plane to the layer `value` names (`none` clears); absent renames it.
        pub field: Option<String>,
    }

    pub fn handle(payload: &RenameConstructionPlane, doc: &ArtifactView<'_, CadSnapshot>, _cfg: &ConfigView<'_, CadConfig>, _ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        let Some((index, plane)) = doc.snapshot.construction_planes.iter().enumerate().find(|(_, plane)| plane.id == payload.plane_id) else { return Ok(Emit::default()) };
        if layer_is_locked(doc.snapshot, &plane.layer) {
            return Ok(Emit::default());
        }
        let mut renamed = plane.clone();
        match payload.field.as_deref() {
            Some("layer") => renamed.layer = assigned(&payload.value).unwrap_or_default(),
            _ if !payload.value.is_empty() => renamed.label = payload.value.clone(),
            _ => {}
        }
        if renamed == *plane {
            return Ok(Emit::default());
        }
        Ok(Emit::mutations(vec![
            CadMutation::DeleteConstructionPlane(DeleteConstructionPlaneMutation { plane_id: payload.plane_id.clone() }),
            CadMutation::CreateConstructionPlane(CreateConstructionPlane { plane: renamed, index: u32::try_from(index).ok() }),
        ]))
    }
}
//#endregion 🔖️RenameConstructionPlane

//#region 🔖️DeleteConstructionPlane
pub mod delete_construction_plane {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "delete-construction-plane")]
    pub struct DeleteConstructionPlane {
        pub plane_id: String,
    }

    pub fn handle(payload: &DeleteConstructionPlane, doc: &ArtifactView<'_, CadSnapshot>, _cfg: &ConfigView<'_, CadConfig>, _ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        Ok(if doc.snapshot.construction_planes.iter().any(|plane| plane.id == payload.plane_id && !layer_is_locked(doc.snapshot, &plane.layer)) { Emit::mutations(vec![CadMutation::DeleteConstructionPlane(DeleteConstructionPlaneMutation { plane_id: payload.plane_id.clone() })]) } else { Emit::default() })
    }
}
//#endregion 🔖️DeleteConstructionPlane
