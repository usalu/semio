//! 🪜️ Process 3d play app commands — process-step lifecycle (add / remove / move / update / enable).

use semio_s_artifact_process_process3d_config::{Process3dConfig, Process3dConfigMutation, Process3dConfigSetCursor};
use semio_s_artifact_process_process3d_mut_steps::change_step_enabled::ChangeStepEnabled;
use semio_s_artifact_process_process3d_mut_steps::change_step_origin::ChangeStepOrigin;
use semio_s_artifact_process_process3d_mut_steps::rename_step::RenameStep;
use semio_s_artifact_process_process3d_mut_steps::reorder_steps::ReorderSteps;
use semio_s_artifact_process_process3d_mut_steps::replace_step_measure::ReplaceStepMeasure;
use semio_s_artifact_process_process3d_inferences::{capability_for_measure_kind, find_capability, measure_for_capability, validate_capability, validation_context_for_stock, validation_reason};
use crate::cursor::process3d_cursor_moves;
use semio_s_artifact_process_process3d_mutations::{insert_step_mutations, remove_step_mutations};
use semio_s_artifact_process_process3d_model::{next_step_id, next_step_id_among, process3d_cursor_after_insert, process3d_cursor_after_remove, PROCESS3D_CLIPBOARD_SCHEMA};
use semio_s_artifact_process_process3d_mutations::Process3dMutation;
use semio_s_artifact_process_process3d_model::{snapshot::MeasureKind, snapshot::Process3dSnapshot, snapshot::ProcessMeasure, snapshot::ProcessStep, snapshot::StepOrigin};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️AddStep
pub mod add_step {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "add-step")]
    pub struct AddStep {
        pub measure: Option<String>,
        pub machine_id: Option<String>,
        pub capability_id: Option<String>,
        #[dsl(coord)]
        pub position: Option<[f64; 3]>,
    }

    pub fn handle(payload: &AddStep, doc: &ArtifactView<'_, Process3dSnapshot>, cfg: &ConfigView<'_, Process3dConfig>, _ctx: &mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx) -> Result<Emit<Process3dMutation, Process3dConfigMutation>, Fault> {
        let fixture = doc.snapshot;
        let (machine, capability) = if let (Some(machine_id), Some(capability_id)) = (payload.machine_id.as_deref(), payload.capability_id.as_deref()) {
            let Some((machine, capability)) = find_capability(&fixture.workshop, machine_id, capability_id) else {
                return Ok(Emit::default());
            };
            if !matches!(&fixture.stock_payload.solid, semio_s_artifact_process_process3d_model::snapshot::WorkingSolid::ImportedMesh { .. }) {
                let stock_limit = |message| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("process3d.capability.stock-limit"), message);
                let context = validation_context_for_stock(&fixture.stock_payload).ok_or_else(|| stock_limit("Load a closed solid with valid dimensions.".to_string()))?;
                let failures = validate_capability(capability, &context);
                if !failures.is_empty() {
                    return Err(stock_limit(validation_reason(&failures)));
                }
            }
            (machine.clone(), capability.clone())
        } else {
            let measure_kind = match payload.measure.as_deref().unwrap_or("cut") {
                "drill" => MeasureKind::Drill,
                "attach" => MeasureKind::Attach,
                _ => MeasureKind::Cut,
            };
            capability_for_measure_kind(&fixture.workshop, measure_kind)
        };
        let origin = StepOrigin { machine_id: machine.id, capability_id: capability.id.clone() };
        let step = ProcessStep { id: next_step_id(fixture), label: capability.label.clone(), enabled: true, origin: Some(origin), measure: measure_for_capability(&capability, payload.position) };
        insert_step_emit(fixture, cfg.snapshot, step)
    }
}

/// ➕️ The emit that inserts `step` at the viewer's replay cursor and moves that cursor past it on the config lane.
pub fn insert_step_emit(fixture: &Process3dSnapshot, config: &Process3dConfig, step: ProcessStep) -> Result<Emit<Process3dMutation, Process3dConfigMutation>, Fault> {
    if matches!(fixture.stock_payload.solid, semio_s_artifact_process_process3d_model::snapshot::WorkingSolid::ImportedMesh { .. }) {
        return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("process3d.stock.display-only"), "Load a closed solid to add process steps to this display-only mesh."));
    }
    let cursor = config.resolved_up_to;
    let next = process3d_cursor_after_insert(fixture, cursor);
    let config_mutations = if next == cursor { Vec::new() } else { vec![Process3dConfigMutation::SetCursor(Process3dConfigSetCursor{ value: next })] };
    Ok(Emit { artifact_mutations: insert_step_mutations(fixture, step, cursor), config_mutations, ..Default::default() })
}

/// ➖️ The emit that removes the step `id` and pulls the viewer's replay cursor back when it sat past it; nothing when
/// no such step exists.
pub fn remove_step_emit(fixture: &Process3dSnapshot, config: &Process3dConfig, id: &str) -> Emit<Process3dMutation, Process3dConfigMutation> {
    match remove_step_mutations(fixture, id) {
        Some(operations) => Emit { artifact_mutations: operations, config_mutations: process3d_cursor_moves(fixture, config, process3d_cursor_after_remove(fixture, id, config.resolved_up_to)), ..Default::default() },
        None => Emit::default(),
    }
}
//#endregion 🔖️AddStep

//#region 🔖️RemoveStep
pub mod remove_step {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "remove-step")]
    pub struct RemoveStep {
        pub id: String,
    }

    pub fn handle(payload: &RemoveStep, doc: &ArtifactView<'_, Process3dSnapshot>, cfg: &ConfigView<'_, Process3dConfig>, _ctx: &mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx) -> Result<Emit<Process3dMutation, Process3dConfigMutation>, Fault> {
        Ok(remove_step_emit(doc.snapshot, cfg.snapshot, &payload.id))
    }
}
//#endregion 🔖️RemoveStep

//#region 🔖️RemoveSelectedStep
pub mod remove_selected_step {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "remove-selected-step")]
    pub struct RemoveSelectedStep {}

    /// 🕹️ Retained selection-operating verb (FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM, 26/08/14):
    /// reads the framework-owned `"geometry"` domain selection (threaded through `ctx.interaction`
    /// by `Process3dPlayApp::handle`, since `dispatch`'s per-payload `handle` never sees
    /// `InteractionView` directly) instead of the deleted `Process3dConfig::selected_id`.
    pub fn handle(
        _payload: &RemoveSelectedStep,
        doc: &ArtifactView<'_, Process3dSnapshot>,
        cfg: &ConfigView<'_, Process3dConfig>,
        ctx: &mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx,
    ) -> Result<Emit<Process3dMutation, Process3dConfigMutation>, Fault> {
        Ok(ctx.interaction.ids.first().map_or_else(Emit::default, |id| remove_step_emit(doc.snapshot, cfg.snapshot, id)))
    }
}
//#endregion 🔖️RemoveSelectedStep

//#region 🔖️MoveStep
pub mod move_step {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "move-step")]
    pub struct MoveStep {
        pub id: String,
        pub index: usize,
    }

    /// 🔀 Existence is validated at diff time (`ReorderSteps`'s own `target-missing` error against
    /// `step_payloads`), so this handler stays a thin, unconditional dispatch.
    pub fn handle(payload: &MoveStep, doc: &ArtifactView<'_, Process3dSnapshot>, _cfg: &ConfigView<'_, Process3dConfig>, _ctx: &mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx) -> Result<Emit<Process3dMutation, Process3dConfigMutation>, Fault> {
        let _ = doc;
        Ok(Emit::mutations(vec![Process3dMutation::ReorderSteps(ReorderSteps { id: payload.id.clone(), to_index: payload.index })]))
    }
}
//#endregion 🔖️MoveStep

pub mod drop_step {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "drop-step")]
    pub struct DropStep {
        pub document_id: String,
        pub step_id: String,
        pub target_id: String,
        pub drop_position: String,
    }

    pub fn handle(payload: &DropStep, doc: &ArtifactView<'_, Process3dSnapshot>, cfg: &ConfigView<'_, Process3dConfig>, ctx: &mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx) -> Result<Emit<Process3dMutation, Process3dConfigMutation>, Fault> {
        if doc.operation_optional().is_none_or(|operation| operation.parent_document_id != payload.document_id) || payload.step_id == payload.target_id {
            return Ok(Emit::default());
        }
        let offset = match payload.drop_position.as_str() {
            "before" => 0,
            "after" => 1,
            _ => return Ok(Emit::default()),
        };
        let steps = &doc.snapshot.step_payloads;
        let Some(from) = steps.iter().position(|step| step.id == payload.step_id) else { return Ok(Emit::default()) };
        let Some(target) = steps.iter().position(|step| step.id == payload.target_id) else { return Ok(Emit::default()) };
        let index = target + offset - usize::from(from < target);
        if index == from {
            return Ok(Emit::default());
        }
        move_step::handle(&move_step::MoveStep { id: payload.step_id.clone(), index }, doc, cfg, ctx)
    }
}

//#region 🔖️UpdateStep
pub mod update_step {
    use super::*;

    /// 🌉️ Carries the full persisted step definition on the command wire.
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "update-step")]
    pub struct UpdateStep {
        pub step_json: String,
    }

    /// 🔧️ Emits the semantic mutations for the fields that differ from the persisted step.
    pub fn handle(payload: &UpdateStep, doc: &ArtifactView<'_, Process3dSnapshot>, _cfg: &ConfigView<'_, Process3dConfig>, _ctx: &mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx) -> Result<Emit<Process3dMutation, Process3dConfigMutation>, Fault> {
        let step: ProcessStep = semio_framework_pack_json::from_json_str(&payload.step_json, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| Fault::from(error.to_string()))?;
        let previous = doc.snapshot.step_payloads.iter().find(|previous| previous.id == step.id).ok_or_else(|| Fault::from(format!("Step \"{}\" does not exist.", step.id)))?;
        let operations = [
            (previous.label != step.label).then(|| Process3dMutation::RenameStep(RenameStep { id: step.id.clone(), new_label: step.label })),
            (previous.enabled != step.enabled).then(|| Process3dMutation::ChangeStepEnabled(ChangeStepEnabled { id: step.id.clone(), new_enabled: step.enabled })),
            (previous.origin != step.origin).then(|| Process3dMutation::ChangeStepOrigin(ChangeStepOrigin { id: step.id.clone(), new_origin: step.origin })),
            (previous.measure != step.measure).then(|| Process3dMutation::ReplaceStepMeasure(ReplaceStepMeasure { id: step.id, new_measure: step.measure })),
        ].into_iter().flatten().collect();
        Ok(Emit::mutations(operations))
    }
}
//#endregion 🔖️UpdateStep

//#region 🔖️SetStepEnabled
pub mod set_step_enabled {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "set-step-enabled")]
    pub struct SetStepEnabled {
        pub id: String,
        pub enabled: bool,
    }

    /// 🔘 Sets the step to exactly `enabled` — the step row target's explicit next state — and emits nothing when the step
    /// already holds it, so a replayed click leaves the one edit the first one made. An unknown id still reaches the
    /// mutation, whose diff validates existence (see `MoveStep::handle`'s doc comment).
    pub fn handle(
        payload: &SetStepEnabled,
        doc: &ArtifactView<'_, Process3dSnapshot>,
        _cfg: &ConfigView<'_, Process3dConfig>,
        _ctx: &mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx,
    ) -> Result<Emit<Process3dMutation, Process3dConfigMutation>, Fault> {
        if doc.snapshot.step_payloads.iter().any(|step| step.id == payload.id && step.enabled == payload.enabled) {
            return Ok(Emit::default());
        }
        Ok(Emit::mutations(vec![Process3dMutation::ChangeStepEnabled(ChangeStepEnabled { id: payload.id.clone(), new_enabled: payload.enabled })]))
    }
}
//#endregion 🔖️SetStepEnabled

//#region 📋️Clipboard
pub mod clipboard {
    use super::*;
    use semio_framework::kernel::{ClipboardError, ClipboardFragment};
    use semio_s_artifact_process_process3d_mut_steps::create_step::CreateStep;
    use semio_s_artifact_process_process3d_mut_steps::delete_step::DeleteStep;

    /// 📏️ The distance in metres a pasted step moves along x per occupied copy so it never lands coincident with an identical step, which the preview engine cannot evaluate.
    pub const PASTE_OFFSET: f64 = 0.02;

    fn pose_of(measure: &ProcessMeasure) -> &semio_s_artifact_process_process3d_model::snapshot::Pose {
        match measure {
            ProcessMeasure::Cut { pose, .. } | ProcessMeasure::Drill { pose, .. } | ProcessMeasure::Attach { pose, .. } => pose,
        }
    }

    fn pose_of_mut(measure: &mut ProcessMeasure) -> &mut semio_s_artifact_process_process3d_model::snapshot::Pose {
        match measure {
            ProcessMeasure::Cut { pose, .. } | ProcessMeasure::Drill { pose, .. } | ProcessMeasure::Attach { pose, .. } => pose,
        }
    }

    /// 🎨️ The clipboard media type of process-step fragments.
    pub fn media_type() -> semio_plugin::MediaType {
        semio_plugin::MediaType { class: semio_plugin::MediaClass::Computation, form: semio_plugin::MediaForm::Procedure }
    }

    /// 📋️ Copies the steps whose ids are in `selected` (anything else selected is ignored), in document order; nothing selected copies nothing.
    pub fn copy_fragment(snapshot: &Process3dSnapshot, selected: &[String]) -> Result<ClipboardFragment, ClipboardError> {
        let steps = snapshot.step_payloads.iter().filter(|step| selected.contains(&step.id)).cloned().collect::<Vec<_>>();
        if steps.is_empty() {
            return Err(ClipboardError::EmptySelection);
        }
        Ok(ClipboardFragment { schema: PROCESS3D_CLIPBOARD_SCHEMA.into(), media_type: media_type(), dsl_text: semio_framework_pack_json::to_json_string(&steps), pack_bytes: None, source_app: "process3d".into(), label: format!("{} steps", steps.len()) })
    }

    /// 📌️ Inserts the copied steps after the replay cursor (the end when unset) under fresh ids, as one batch, and moves the cursor past them.
    pub fn paste_emit(snapshot: &Process3dSnapshot, config: &Process3dConfig, fragment: &ClipboardFragment, placement: &semio_framework::kernel::PastePlacement) -> Result<Emit<Process3dMutation, Process3dConfigMutation>, ClipboardError> {
        if fragment.schema != PROCESS3D_CLIPBOARD_SCHEMA {
            return Err(ClipboardError::IncompatibleMediaType(fragment.media_type));
        }
        if matches!(snapshot.stock_payload.solid, semio_s_artifact_process_process3d_model::snapshot::WorkingSolid::ImportedMesh { .. }) {
            return Err(ClipboardError::ParseFailed("a display-only mesh takes no process steps".into()));
        }
        let copied: Vec<ProcessStep> = semio_framework_pack_json::from_json_str(&fragment.dsl_text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| ClipboardError::ParseFailed(error.to_string()))?;
        let mut ids: Vec<String> = snapshot.step_payloads.iter().map(|step| step.id.clone()).collect();
        let start = config.resolved_up_to.map_or(snapshot.step_payloads.len(), |cursor| cursor.min(snapshot.step_payloads.len()));
        let count = copied.len();
        let anchor = copied.first().map(|step| pose_of(&step.measure).position);
        let mut taken: Vec<ProcessMeasure> = snapshot.step_payloads.iter().map(|step| step.measure.clone()).collect();
        let mutations = copied.into_iter().enumerate().map(|(offset, mut step)| {
            step.id = next_step_id_among(&ids.iter().map(String::as_str).collect::<Vec<_>>());
            ids.push(step.id.clone());
            let origin = step.measure.clone();
            let shift = |k: usize| match (placement.position, anchor) {
                (Some(target), Some(anchor)) => [target[0] - anchor[0], target[1] - anchor[1], target[2] - anchor[2]],
                _ => [PASTE_OFFSET * k as f64, 0.0, 0.0],
            };
            let mut k = usize::from(placement.position.is_none());
            loop {
                step.measure = origin.clone();
                let delta = shift(k);
                let pose = pose_of_mut(&mut step.measure);
                pose.position = [pose.position[0] + delta[0], pose.position[1] + delta[1], pose.position[2] + delta[2]];
                if placement.position.is_some() || !taken.contains(&step.measure) {
                    break;
                }
                k += 1;
            }
            taken.push(step.measure.clone());
            Process3dMutation::CreateStep(CreateStep { index: start + offset, step })
        }).collect();
        let config_mutations = config.resolved_up_to.map(|_| start + count).filter(|next| Some(*next) != config.resolved_up_to).map(|next| Process3dConfigMutation::SetCursor(Process3dConfigSetCursor { value: Some(next) })).into_iter().collect();
        Ok(Emit { artifact_mutations: mutations, config_mutations, ..Default::default() })
    }

    /// ✂️ Removes exactly the steps [`copy_fragment`] copies as one batch, pulling the replay cursor back by the removed steps before it.
    pub fn cut_emit(snapshot: &Process3dSnapshot, config: &Process3dConfig, selected: &[String]) -> Emit<Process3dMutation, Process3dConfigMutation> {
        let removed = snapshot.step_payloads.iter().enumerate().filter(|(_, step)| selected.contains(&step.id)).collect::<Vec<_>>();
        let mutations = removed.iter().map(|(_, step)| Process3dMutation::DeleteStep(DeleteStep { id: step.id.clone() })).collect();
        let cursor = config.resolved_up_to.map(|cursor| cursor - removed.iter().filter(|(index, _)| *index < cursor).count());
        Emit { artifact_mutations: mutations, config_mutations: process3d_cursor_moves(snapshot, config, cursor), ..Default::default() }
    }
}
//#endregion 📋️Clipboard
