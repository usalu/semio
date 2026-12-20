//! 🌳️ Process 3d play app commands — the derivation tree's verbs: select, isolate, rename, show the state after a step, and delete a whole branch.

use semio_s_artifact_process_process3d_config::{Process3dConfig, Process3dConfigMutation, Process3dConfigSetIsolated};
use semio_s_artifact_process_process3d_kit::piece_actions::{delete_branch_plan, is_piece, step_of_target, target_object, DeletePlan};
use semio_s_artifact_process_process3d_kit::{PROCESS3D_GRANULARITY_OBJECT, PROCESS3D_INTERACTION_DOMAIN};
use semio_s_artifact_process_process3d_model::snapshot::Process3dSnapshot;
use semio_s_artifact_process_process3d_mut_steps::change_step_input::ChangeStepInput;
use semio_s_artifact_process_process3d_mut_steps::delete_step::DeleteStep;
use semio_s_artifact_process_process3d_mut_steps::rename_step::RenameStep;
use semio_s_artifact_process_process3d_mutations::Process3dMutation;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, InteractionWrite};
use semio_framework_value_derive::{FromValue, ToValue};
use crate::cursor::process3d_cursor_moves;

type Process3dEmit = Emit<Process3dMutation, Process3dConfigMutation>;
type Ctx<'view> = semio_s_artifact_process_process3d_kit::Process3dDispatchCtx<'view>;

/// 🗑️ The emit of one delete plan: the steps leave leaf-first, then the consumer of the removed step's first output takes the step's input (free only once the step is gone), as ONE edit; the replay cursor is pulled back by the removed steps before it.
pub fn plan_emit(fixture: &Process3dSnapshot, config: &Process3dConfig, plan: &DeletePlan) -> Process3dEmit {
    let artifact_mutations = plan.delete.iter().map(|id| Process3dMutation::DeleteStep(DeleteStep { id: id.clone() })).chain(plan.rebind.iter().map(|(id, input)| Process3dMutation::ChangeStepInput(ChangeStepInput { id: id.clone(), new_input: input.clone() }))).collect();
    let cursor = config.resolved_up_to.map(|cursor| cursor - fixture.step_payloads.iter().take(cursor).filter(|step| plan.delete.contains(&step.id)).count());
    Emit { artifact_mutations, config_mutations: process3d_cursor_moves(fixture, config, cursor), ..Default::default() }
}

//#region 🔖️SelectPiece
pub mod select_piece {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "select-piece")]
    pub struct SelectPiece {
        pub id: String,
    }

    /// 🎯️ Replaces the `geometry` selection with the row's target, the same selection a click on the row or a pick in the viewport makes.
    pub fn handle(payload: &SelectPiece, _doc: &ArtifactView<'_, Process3dSnapshot>, _cfg: &ConfigView<'_, Process3dConfig>, _ctx: &mut Ctx<'_>) -> Result<Process3dEmit, Fault> {
        Ok(Emit { interaction_writes: vec![InteractionWrite::replace(PROCESS3D_INTERACTION_DOMAIN, PROCESS3D_GRANULARITY_OBJECT, [payload.id.clone()])], ..Default::default() })
    }
}
//#endregion 🔖️SelectPiece

//#region 🔖️Isolate
pub mod isolate_piece {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "isolate-piece")]
    pub struct IsolatePiece {
        pub id: String,
    }

    /// 🔬️ Hides every other piece in the viewer: view state on the config lane, never a document event.
    pub fn handle(payload: &IsolatePiece, doc: &ArtifactView<'_, Process3dSnapshot>, cfg: &ConfigView<'_, Process3dConfig>, _ctx: &mut Ctx<'_>) -> Result<Process3dEmit, Fault> {
        let id = target_object(&payload.id);
        if !is_piece(doc.snapshot, id) || cfg.snapshot.isolated_piece.as_deref() == Some(id) {
            return Ok(Emit::default());
        }
        Ok(Emit::config(vec![Process3dConfigMutation::SetIsolated(Process3dConfigSetIsolated { value: Some(id.to_owned()) })]))
    }
}

pub mod show_all_pieces {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "show-all-pieces")]
    pub struct ShowAllPieces {}

    pub fn handle(_payload: &ShowAllPieces, _doc: &ArtifactView<'_, Process3dSnapshot>, cfg: &ConfigView<'_, Process3dConfig>, _ctx: &mut Ctx<'_>) -> Result<Process3dEmit, Fault> {
        if cfg.snapshot.isolated_piece.is_none() {
            return Ok(Emit::default());
        }
        Ok(Emit::config(vec![Process3dConfigMutation::SetIsolated(Process3dConfigSetIsolated { value: None })]))
    }
}
//#endregion 🔖️Isolate



//#region 🔖️StepVerbs
pub mod rename_step_label {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "rename-step")]
    pub struct RenameStepLabel {
        pub id: String,
        pub label: String,
    }

    pub fn handle(payload: &RenameStepLabel, doc: &ArtifactView<'_, Process3dSnapshot>, _cfg: &ConfigView<'_, Process3dConfig>, _ctx: &mut Ctx<'_>) -> Result<Process3dEmit, Fault> {
        let Some(step) = step_of_target(doc.snapshot, &payload.id).filter(|step| step.label != payload.label && !payload.label.is_empty()) else {
            return Ok(Emit::default());
        };
        Ok(Emit::mutations(vec![Process3dMutation::RenameStep(RenameStep { id: step.id.clone(), new_label: payload.label.clone() })]))
    }
}

pub mod show_state_after_step {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "show-state-after-step")]
    pub struct ShowStateAfterStep {
        pub id: String,
    }

    /// ⏱️ Moves the replay cursor just past the step, so the viewport shows the document right after it.
    pub fn handle(payload: &ShowStateAfterStep, doc: &ArtifactView<'_, Process3dSnapshot>, cfg: &ConfigView<'_, Process3dConfig>, _ctx: &mut Ctx<'_>) -> Result<Process3dEmit, Fault> {
        let Some(position) = step_of_target(doc.snapshot, &payload.id).and_then(|step| doc.snapshot.step_payloads.iter().position(|other| other.id == step.id)) else {
            return Ok(Emit::default());
        };
        Ok(Emit::config(process3d_cursor_moves(doc.snapshot, cfg.snapshot, Some(position + 1))))
    }
}

pub mod delete_branch {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "delete-branch")]
    pub struct DeleteBranch {
        pub id: String,
    }

    /// 🪓️ Deletes the step and its whole subtree, leaf-first, as ONE edit.
    pub fn handle(payload: &DeleteBranch, doc: &ArtifactView<'_, Process3dSnapshot>, cfg: &ConfigView<'_, Process3dConfig>, _ctx: &mut Ctx<'_>) -> Result<Process3dEmit, Fault> {
        Ok(delete_branch_plan(doc.snapshot, &payload.id).map_or_else(Emit::default, |plan| plan_emit(doc.snapshot, cfg.snapshot, &plan)))
    }
}
//#endregion 🔖️StepVerbs
