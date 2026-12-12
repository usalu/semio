//! 🌳️ Process 3d play app commands — the derivation tree's verbs: select, isolate, cut / drill / attach a piece, rename, show the state after a step, insert a step before another, delete a step or a whole branch.

use semio_s_artifact_process_process3d_config::{Process3dConfig, Process3dConfigMutation, Process3dConfigSetIsolated};
use semio_s_artifact_process_process3d_inferences::capability_for_measure_kind;
use semio_s_artifact_process_process3d_inferences::measure_for_capability;
use semio_s_artifact_process_process3d_kit::piece_actions::{delete_branch_plan, is_available_piece, is_piece, step_of_target, target_object, DeletePlan};
use semio_s_artifact_process_process3d_kit::{process3d_notice_fault, PROCESS3D_GRANULARITY_OBJECT, PROCESS3D_INTERACTION_DOMAIN};
use semio_s_artifact_process_process3d_model::snapshot::{piece_id, MeasureKind, Process3dSnapshot, ProcessStep, StepOrigin, WorkingSolid};
use semio_s_artifact_process_process3d_model::next_step_id;
use semio_s_artifact_process_process3d_mut_steps::change_step_input::ChangeStepInput;
use semio_s_artifact_process_process3d_mut_steps::create_step::CreateStep;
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

fn unavailable(id: &str) -> Fault {
    process3d_notice_fault("process3d.step.input-unavailable", &[("id", id.to_owned())])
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

//#region 🔖️OnPiece
fn on_piece(measure: &str, id: &str, doc: &ArtifactView<'_, Process3dSnapshot>, cfg: &ConfigView<'_, Process3dConfig>, ctx: &mut Ctx<'_>) -> Result<Process3dEmit, Fault> {
    let piece = target_object(id);
    if !is_available_piece(doc.snapshot, piece) {
        return Err(unavailable(piece));
    }
    crate::step::add_step::handle_on(&crate::step::add_step::AddStep { measure: Some(measure.to_owned()), machine_id: None, capability_id: None, position: None }, doc, cfg, ctx, piece.to_owned())
}

pub mod cut_piece {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "cut-piece")]
    pub struct CutPiece {
        pub id: String,
    }

    /// ✂️ Adds a cut step consuming the piece.
    pub fn handle(payload: &CutPiece, doc: &ArtifactView<'_, Process3dSnapshot>, cfg: &ConfigView<'_, Process3dConfig>, ctx: &mut Ctx<'_>) -> Result<Process3dEmit, Fault> {
        on_piece("cut", &payload.id, doc, cfg, ctx)
    }
}

pub mod drill_piece {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "drill-piece")]
    pub struct DrillPiece {
        pub id: String,
    }

    /// 🕳️ Adds a drill step consuming the piece.
    pub fn handle(payload: &DrillPiece, doc: &ArtifactView<'_, Process3dSnapshot>, cfg: &ConfigView<'_, Process3dConfig>, ctx: &mut Ctx<'_>) -> Result<Process3dEmit, Fault> {
        on_piece("drill", &payload.id, doc, cfg, ctx)
    }
}

pub mod attach_piece {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "attach-piece")]
    pub struct AttachPiece {
        pub id: String,
    }

    /// 🔩️ Adds an attach step consuming the piece.
    pub fn handle(payload: &AttachPiece, doc: &ArtifactView<'_, Process3dSnapshot>, cfg: &ConfigView<'_, Process3dConfig>, ctx: &mut Ctx<'_>) -> Result<Process3dEmit, Fault> {
        on_piece("attach", &payload.id, doc, cfg, ctx)
    }
}
//#endregion 🔖️OnPiece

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

pub mod insert_step_before {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "insert-step-before")]
    pub struct InsertStepBefore {
        pub id: String,
        pub measure: Option<String>,
    }

    /// ⬆️ Inserts a new step between a step and its input: the new step takes the input, the step takes the new step's first output. A step's input is taken as long as the step exists, so the step is removed and recreated behind the new one, in ONE edit, keeping its id, label, origin and measure.
    pub fn handle(payload: &InsertStepBefore, doc: &ArtifactView<'_, Process3dSnapshot>, cfg: &ConfigView<'_, Process3dConfig>, ctx: &mut Ctx<'_>) -> Result<Process3dEmit, Fault> {
        let fixture = doc.snapshot;
        let Some((index, step)) = step_of_target(fixture, &payload.id).and_then(|step| fixture.step_payloads.iter().position(|other| other.id == step.id).map(|index| (index, step))) else {
            return Ok(Emit::default());
        };
        if matches!(fixture.stock_payload.solid, WorkingSolid::ImportedMesh { .. }) {
            return Err(process3d_notice_fault("process3d.stock.display-only", &[]));
        }
        let kind = match payload.measure.as_deref().unwrap_or("cut") {
            "drill" => MeasureKind::Drill,
            "attach" => MeasureKind::Attach,
            _ => MeasureKind::Cut,
        };
        let (machine, capability) = capability_for_measure_kind(&fixture.workshop, kind);
        let inserted = ProcessStep { id: next_step_id(fixture), label: capability.label.resolve(ctx.locale()).to_owned(), input: step.input.clone(), enabled: true, origin: Some(StepOrigin { machine_id: machine.id, capability_id: capability.id.clone() }), measure: measure_for_capability(&capability, None) };
        let rebound = ProcessStep { input: piece_id(&inserted.id, 0), ..step.clone() };
        let artifact_mutations = vec![Process3dMutation::DeleteStep(DeleteStep { id: step.id.clone() }), Process3dMutation::CreateStep(CreateStep { index, step: inserted }), Process3dMutation::CreateStep(CreateStep { index: index + 1, step: rebound })];
        let cursor = cfg.snapshot.resolved_up_to.map(|cursor| if cursor > index { cursor + 1 } else { cursor });
        Ok(Emit { artifact_mutations, config_mutations: process3d_cursor_moves_unclamped(cfg.snapshot, cursor), ..Default::default() })
    }

    fn process3d_cursor_moves_unclamped(config: &Process3dConfig, next: Option<usize>) -> Vec<Process3dConfigMutation> {
        if next == config.resolved_up_to { Vec::new() } else { vec![Process3dConfigMutation::SetCursor(semio_s_artifact_process_process3d_config::Process3dConfigSetCursor { value: next })] }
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
