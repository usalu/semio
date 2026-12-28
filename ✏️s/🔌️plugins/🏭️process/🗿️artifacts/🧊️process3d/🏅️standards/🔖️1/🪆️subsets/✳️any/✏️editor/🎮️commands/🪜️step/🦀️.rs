//! 🪜️ Process 3d play app commands — process-step lifecycle (add / remove / move / update / enable).

use semio_s_artifact_process_process3d_config::{Process3dConfig, Process3dConfigMutation, Process3dConfigSetCursor};
use semio_s_artifact_process_process3d_mut_steps::change_step_enabled::ChangeStepEnabled;
use semio_s_artifact_process_process3d_mut_steps::change_step_input::ChangeStepInput;
use semio_s_artifact_process_process3d_mut_steps::change_step_origin::ChangeStepOrigin;
use semio_s_artifact_process_process3d_mut_steps::rename_step::RenameStep;
use semio_s_artifact_process_process3d_mut_steps::reorder_steps::ReorderSteps;
use semio_s_artifact_process_process3d_mut_steps::replace_step_measure::ReplaceStepMeasure;
use semio_s_artifact_process_process3d_inferences::{blocks, evaluate_capability, find_capability, measure_for_capability, outcome_reason, parameter_range_outcomes, validation_context_for_stock};
use semio_s_artifact_process_process3d_model::snapshot::{piece_id, piece_producer, process3d_append_input, RuleSeverity};
use semio_s_artifact_process_process3d_mut_steps::{step_input_fault, step_order_fault, step_read_fault};
use crate::cursor::process3d_cursor_moves;
use semio_s_artifact_process_process3d_mutations::{insert_step_index, insert_step_mutations};
use semio_s_artifact_process_process3d_model::{next_step_id, PROCESS3D_CLIPBOARD_SCHEMA};
use semio_s_artifact_process_process3d_mutations::Process3dMutation;
use semio_s_artifact_process_process3d_model::{snapshot::Process3dSnapshot, snapshot::ProcessMeasure, snapshot::ProcessStep, snapshot::StepOrigin};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

pub use semio_s_artifact_process_process3d_placement_commands::{insert_step_emit, add_step, add_routed_pass, add_plunge_groove, add_diamond_wire_crosscut, add_orbital_sand, arm_orbital_sand, add_wall_saw_panel, arm_wall_saw_panel, add_angle_grinder_parting, arm_angle_grinder_parting, add_curing_compound_spray, arm_curing_compound_spray, add_pillar_counterbore, arm_pillar_counterbore, add_hollow_chisel_mortise, arm_hollow_chisel_mortise, add_cnc_router_slot_route, arm_cnc_router_slot_route, add_rotary_hammer_anchor_bore, arm_rotary_hammer_anchor_bore, add_floor_saw_crosscut, arm_floor_saw_crosscut, add_nail_gun_contact, arm_nail_gun_contact, add_screw_gun_drive, arm_screw_gun_drive, add_diamond_power_crosscut, arm_diamond_power_crosscut, add_palletize_layer, arm_palletize_layer, add_sliding_miter, add_table_rip, place_member, move_member};

/// ➖️ The emit that deletes the step `id` (or the step owning the attachment `id`) as ONE edit — the consumer of its first output takes over its input, the consumers of its other outputs go with their subtrees, and the viewer's replay cursor is pulled back by the deleted steps before it; nothing when no such step exists.
pub fn remove_step_emit(fixture: &Process3dSnapshot, config: &Process3dConfig, id: &str) -> Emit<Process3dMutation, Process3dConfigMutation> {
    semio_s_artifact_process_process3d_kit::piece_actions::delete_step_plan(fixture, id).map_or_else(Emit::default, |plan| crate::pieces::plan_emit(fixture, config, &plan))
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
        Ok(ctx.interaction.ids.iter().find(|id| semio_s_artifact_process_process3d_kit::piece_actions::step_of_target(doc.snapshot, id).is_some()).map_or_else(Emit::default, |id| remove_step_emit(doc.snapshot, cfg.snapshot, id)))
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

    /// 🪂️ Drops a dragged step (a `document_id` names the document it was dragged from and must be this one; an agent call leaves it out) onto a free piece to re-parent it (`change-step-input`), or beside another step to reorder — only where the topological order of the timeline stays valid.
    pub fn handle(payload: &DropStep, doc: &ArtifactView<'_, Process3dSnapshot>, cfg: &ConfigView<'_, Process3dConfig>, ctx: &mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx) -> Result<Emit<Process3dMutation, Process3dConfigMutation>, Fault> {
        if doc.operation_optional().is_none_or(|operation| !payload.document_id.is_empty() && operation.parent_document_id != payload.document_id) || payload.step_id == payload.target_id {
            return Ok(Emit::default());
        }
        let snapshot = doc.snapshot;
        let steps = &snapshot.step_payloads;
        let Some(from) = steps.iter().position(|step| step.id == payload.step_id) else { return Ok(Emit::default()) };
        if semio_s_artifact_process_process3d_kit::piece_actions::is_piece(snapshot, &payload.target_id) {
            let others: Vec<ProcessStep> = steps.iter().filter(|step| step.id != payload.step_id).cloned().collect();
            if steps[from].input == payload.target_id || step_input_fault(&others, &snapshot.stock_id, &payload.step_id, &payload.target_id, from).is_some() {
                return Ok(Emit::default());
            }
            let mut changed = steps.clone();
            changed[from].input = payload.target_id.clone();
            if step_read_fault(&changed, &snapshot.stock_id).is_some() { return Ok(Emit::default()); }
            return Ok(Emit::mutations(vec![Process3dMutation::ChangeStepInput(ChangeStepInput { id: payload.step_id.clone(), new_input: payload.target_id.clone() })]));
        }
        let offset = match payload.drop_position.as_str() {
            "before" => 0,
            "after" => 1,
            _ => return Ok(Emit::default()),
        };
        let Some(target) = steps.iter().position(|step| step.id == payload.target_id) else { return Ok(Emit::default()) };
        let index = target + offset - usize::from(from < target);
        if index == from {
            return Ok(Emit::default());
        }
        let mut moved = steps.clone();
        let step = moved.remove(from);
        moved.insert(index, step);
        if step_order_fault(&moved).is_some() || step_read_fault(&moved, &snapshot.stock_id).is_some() {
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
    pub fn handle(payload: &UpdateStep, doc: &ArtifactView<'_, Process3dSnapshot>, _cfg: &ConfigView<'_, Process3dConfig>, ctx: &mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx) -> Result<Emit<Process3dMutation, Process3dConfigMutation>, Fault> {
        let step: ProcessStep = semio_framework_pack_json::from_json_str(&payload.step_json, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| Fault::from(error.to_string()))?;
        let previous = doc.snapshot.step_payloads.iter().find(|previous| previous.id == step.id).ok_or_else(|| semio_s_artifact_process_process3d_kit::process3d_notice_fault("process3d.step.missing", &[("id", step.id.clone())]))?;
        if previous.measure != step.measure || previous.origin != step.origin {
            if let ProcessMeasure::RoutedPass { path, pose, .. } = &step.measure {
                let invalid = || Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("process3d.route.invalid"), ctx.labels().route_invalid.as_str().to_owned());
                let origin = step.origin.as_ref().ok_or_else(invalid)?;
                let (_, capability) = find_capability(&doc.snapshot.workshop, &origin.machine_id, &origin.capability_id).ok_or_else(invalid)?;
            let resolved = semio_s_artifact_process_process3d_inferences::routed_measure_for_capability(capability, &doc.snapshot.stock_id, &doc.snapshot.stock_payload.solid, &doc.snapshot.stock_pose, &previous.input, pose.position, path).map_err(|_| invalid())?;
                if resolved != step.measure { return Err(invalid()); }
            }
        }
        if let ProcessMeasure::MoveMember { offset } = &step.measure {
            if step.enabled && (step.measure != previous.measure || !previous.enabled) {
                let snapshot = doc.snapshot;
                let index = snapshot.step_payloads.iter().position(|row| row.id == previous.id).expect("existing step");
                let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);
                semio_s_artifact_process_process3d_inferences::move_member_bounds_at(&scene,index,&previous.input,*offset)
                    .map_err(|_| Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.member.move"),ctx.labels().member_move_invalid.as_str().to_owned()))?;
            }
        }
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

    fn pose_of_mut(measure: &mut ProcessMeasure) -> Option<&mut semio_s_artifact_process_process3d_model::snapshot::Pose> {
        match measure {
            ProcessMeasure::RoutedPass { pose, .. } | ProcessMeasure::Cut { pose, .. } | ProcessMeasure::Drill { pose, .. } | ProcessMeasure::Attach { pose, .. } | ProcessMeasure::WetCure { pose, .. } | ProcessMeasure::ToolChange { pose, .. } | ProcessMeasure::Countersink { pose, .. } | ProcessMeasure::VibrateConcrete { pose, .. } | ProcessMeasure::ShearSheet { pose, .. } | ProcessMeasure::AirBend { pose, .. } | ProcessMeasure::BandSawCurve { pose, .. } | ProcessMeasure::AnnularDrill { pose, .. } | ProcessMeasure::ThroughProfile { pose, .. } | ProcessMeasure::PlaceMember { pose, .. } | ProcessMeasure::SpotWeld { pose, .. } | ProcessMeasure::BlindRivet { pose, .. } | ProcessMeasure::TwistDrill { pose, .. } => Some(pose),
            ProcessMeasure::MoveMember { .. } | ProcessMeasure::DadoCut { .. } | ProcessMeasure::PlungeGroove { .. } | ProcessMeasure::HorizontalBandCrosscut { .. } | ProcessMeasure::ChainBarCrosscut { .. } | ProcessMeasure::DiamondWireCrosscut { .. } | ProcessMeasure::ColdSawCrosscut { .. } | ProcessMeasure::TableRip { .. } | ProcessMeasure::CircularCrosscut { .. } | ProcessMeasure::SlidingMiter { .. } | ProcessMeasure::ThicknesserPass { .. } | ProcessMeasure::JointerPass { .. } | ProcessMeasure::PocketJigDrill { .. } | ProcessMeasure::OrbitalSand { .. } | ProcessMeasure::WallSawPanel { .. } | ProcessMeasure::DiamondPowerCrosscut { .. } | ProcessMeasure::BiscuitJoinerSlot { .. } | ProcessMeasure::ScrewGunDrive { .. } | ProcessMeasure::NailGunContact { .. } | ProcessMeasure::HollowChiselMortise { .. } | ProcessMeasure::PillarCounterbore { .. } | ProcessMeasure::ForstnerBore { .. } | ProcessMeasure::PalletizeLayer { .. } | ProcessMeasure::CuringCompoundSpray { .. } | ProcessMeasure::CncRouterSlotRoute { .. } | ProcessMeasure::RotaryHammerAnchorBore { .. } | ProcessMeasure::FloorSawCrosscut { .. } | ProcessMeasure::AngleGrinderParting { .. } | ProcessMeasure::WallChaserTwinKerf { .. } => None,
        }
    }

    pub use semio_s_artifact_process_process3d_model::clipboard::media_type;

    fn dependency_closure(snapshot: &Process3dSnapshot, selected: &[String]) -> Vec<String> {
        let mut ids = selected.to_vec();
        for step in &snapshot.step_payloads {
            let depends = std::iter::once(step.input.as_str()).chain(step.measure.lower_input()).filter_map(piece_producer)
                .any(|(producer, _)| ids.iter().any(|id| id == producer));
            if depends && !ids.contains(&step.id) { ids.push(step.id.clone()); }
        }
        ids
    }

    /// 📋️ Copies the steps whose ids are in `selected` (anything else selected is ignored), in document order; nothing selected copies nothing.
    pub fn copy_fragment(snapshot: &Process3dSnapshot, selected: &[String]) -> Result<ClipboardFragment, ClipboardError> {
        let ids = dependency_closure(snapshot, selected);
        let steps = snapshot.step_payloads.iter().filter(|step| ids.contains(&step.id)).cloned().collect::<Vec<_>>();
        semio_s_artifact_process_process3d_model::clipboard::copy_fragment(&steps)
    }

    /// 📌️ Appends the copied steps at the end under fresh ids, as one batch: a pasted step consuming another pasted step is rebound to that step's fresh output, every other pasted step consumes the running tail of the document; the cursor, when set, moves past them.
    pub fn paste_emit(snapshot: &Process3dSnapshot, config: &Process3dConfig, fragment: &ClipboardFragment, placement: &semio_framework::kernel::PastePlacement, operation: &semio_plugin::AppOperationContext) -> Result<Emit<Process3dMutation, Process3dConfigMutation>, ClipboardError> {
        if fragment.schema != PROCESS3D_CLIPBOARD_SCHEMA {
            return Err(ClipboardError::IncompatibleMediaType(fragment.media_type));
        }
        if matches!(snapshot.stock_payload.solid, semio_s_artifact_process_process3d_model::snapshot::WorkingSolid::ImportedMesh { .. }) {
            return Err(ClipboardError::ParseFailed("a display-only mesh takes no process steps".into()));
        }
        let copied: Vec<ProcessStep> = semio_framework_pack_json::from_json_str(&fragment.dsl_text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| ClipboardError::ParseFailed(error.to_string()))?;
        if copied.iter().any(|step| matches!(step.measure, ProcessMeasure::RoutedPass { .. })) { return Err(ClipboardError::ParseFailed("Routed passes must be authored on the selected stock".into())); }
        if copied.iter().any(|step| matches!(step.measure, ProcessMeasure::PlungeGroove { .. })) { return Err(ClipboardError::ParseFailed("Stopped grooves must be authored on the selected timber".into())); }
        if copied.iter().any(|step| matches!(step.measure, ProcessMeasure::HorizontalBandCrosscut { .. })) { return Err(ClipboardError::ParseFailed("Band saw crosscuts must be authored on the selected metal bar".into())); }
        if copied.iter().any(|step| matches!(step.measure, ProcessMeasure::ChainBarCrosscut { .. })) { return Err(ClipboardError::ParseFailed("Chain crosscuts must be authored on the selected stock".into())); }
        if copied.iter().any(|step| matches!(step.measure, ProcessMeasure::ColdSawCrosscut { .. })) { return Err(ClipboardError::ParseFailed("Cold saw crosscuts must be authored on the selected steel stock".into())); }
        if copied.iter().any(|step| matches!(step.measure, ProcessMeasure::OrbitalSand { .. })) { return Err(ClipboardError::ParseFailed("Orbital sanding needs a hold authored for the selected timber".into())); }
        if copied.iter().any(|step| matches!(step.measure, ProcessMeasure::PalletizeLayer { .. })) { return Err(ClipboardError::ParseFailed("Palletizer members must be reselected".into())); }
        if copied.iter().any(|step| matches!(step.measure, ProcessMeasure::WallSawPanel { .. })) { return Err(ClipboardError::ParseFailed("Wall saw fixture must be reauthored on the selected panel".into())); }
        if copied.iter().any(|step| matches!(step.measure, ProcessMeasure::PocketJigDrill { .. })) { return Err(ClipboardError::ParseFailed("Pocket jig placement must be fitted to the selected timber".into())); }
        if copied.iter().any(|step| matches!(step.measure, ProcessMeasure::ThicknesserPass { .. } | ProcessMeasure::JointerPass { .. })) { return Err(ClipboardError::ParseFailed("Planer feeds must be fitted to the selected timber".into())); }
        if copied.iter().any(|step| matches!(step.measure,ProcessMeasure::WallChaserTwinKerf { .. })) {return Err(ClipboardError::ParseFailed("Wall chaser cuts require a new panel datum".into()));}
        if copied.iter().any(|step| matches!(step.measure,ProcessMeasure::BiscuitJoinerSlot { .. })) {return Err(ClipboardError::ParseFailed("Biscuit slots require a new edge datum".into()));}
        if copied.iter().any(|step| matches!(step.measure,ProcessMeasure::ScrewGunDrive { .. })) {return Err(ClipboardError::ParseFailed("Wood Screw Guns require their certified pilot and fixture".into()));}
        if copied.iter().any(|step| matches!(step.measure,ProcessMeasure::NailGunContact { .. })) {return Err(ClipboardError::ParseFailed("Nail Guns require their selected backing and fixture".into()));}
        if copied.iter().any(|step| matches!(step.measure,ProcessMeasure::HollowChiselMortise { .. })) {return Err(ClipboardError::ParseFailed("Mortisers require their certified pilot and fixture".into()));}
        if copied.iter().any(|step| matches!(step.measure,ProcessMeasure::PillarCounterbore { .. })) {return Err(ClipboardError::ParseFailed("Counterbores require their certified pilot and fixture".into()));}
        if copied.iter().any(|step| matches!(step.measure,ProcessMeasure::ForstnerBore { .. })) {return Err(ClipboardError::ParseFailed("Forstner bores require a new top-face entry".into()));}
        if copied.iter().any(|step| matches!(step.measure,ProcessMeasure::DiamondPowerCrosscut { .. })) {return Err(ClipboardError::ParseFailed("Diamond cuts require live support selection".into()));}
        if copied.iter().any(|step| matches!(step.measure,ProcessMeasure::AngleGrinderParting { .. })) {return Err(ClipboardError::ParseFailed("Grinder cuts require the selected clamp setup".into()));}
        if copied.iter().any(|step| matches!(step.measure,ProcessMeasure::FloorSawCrosscut { .. })) {return Err(ClipboardError::ParseFailed("Floor saw passes require a new slab and support assumption".into()));}
        if copied.iter().any(|step| matches!(step.measure,ProcessMeasure::RotaryHammerAnchorBore { .. })) {return Err(ClipboardError::ParseFailed("Rotary hammer drilling requires a new cured slab setup".into()));}
        if copied.iter().any(|step| matches!(step.measure,ProcessMeasure::CncRouterSlotRoute { .. })) {return Err(ClipboardError::ParseFailed("CNC routing requires a new vacuum fixture".into()));}
        if copied.iter().any(|step| matches!(step.measure,ProcessMeasure::CuringCompoundSpray { .. })) {return Err(ClipboardError::ParseFailed("Curing compound requires a new ready surface and spray path".into()));}
        if copied.iter().any(|step| matches!(step.measure, ProcessMeasure::CircularCrosscut { .. })) { return Err(ClipboardError::ParseFailed("Circular crosscuts must be authored on the selected timber".into())); }
        if copied.iter().any(|step|matches!(step.measure,ProcessMeasure::SlidingMiter { .. })){return Err(ClipboardError::ParseFailed("Sliding miter cuts must be authored on the selected timber".into()));}
        if copied.iter().any(|step| matches!(step.measure, ProcessMeasure::DiamondWireCrosscut { .. })) { return Err(ClipboardError::ParseFailed("Wire crosscuts must be authored on the selected concrete stock".into())); }
        if copied.iter().any(|step| matches!(step.measure, ProcessMeasure::TableRip { .. })) { return Err(ClipboardError::ParseFailed("Table rips must be authored on the selected timber stock".into())); }
        let start = snapshot.step_payloads.len();
        let count = copied.len();
        let anchor = copied.iter().find_map(|step| step.measure.pose().map(|pose| pose.position));
        let mut taken: Vec<ProcessMeasure> = snapshot.step_payloads.iter().map(|step| step.measure.clone()).collect();
        let fresh_ids: Vec<String> = (0..copied.len()).map(|index| next_step_id(operation, &index.to_string()).map_err(ClipboardError::Refused)).collect::<Result<_, _>>()?;
        let remapped: Vec<Option<String>> = copied.iter().map(|step| piece_producer(&step.input).and_then(|(producer, index)| copied.iter().position(|other| other.id == producer).map(|position| piece_id(&fresh_ids[position], index)))).collect();
        let lower_remapped: Vec<Option<String>> = copied.iter().map(|step| step.measure.lower_input().map(|input| {
            piece_producer(input).and_then(|(producer, index)| {
                let position = copied.iter().position(|other| other.id == producer)?;
                Some(piece_id(&fresh_ids[position], index))
            }).unwrap_or_else(|| input.to_owned())
        })).collect();
        let has_joint = copied.iter().any(|step| step.measure.lower_input().is_some());
        if has_joint && placement.position.is_some() {
            return Err(ClipboardError::ParseFailed("A spot weld fragment must preserve its authored contact positions".into()));
        }
        let consumed: Vec<&String> = remapped.iter().flatten().collect();
        let mut tail = process3d_append_input(snapshot);
        let mutations: Vec<_> = copied.into_iter().enumerate().map(|(offset, mut step)| {
            step.id = fresh_ids[offset].clone();
            if let (Some(lower_input), Some(target)) = (step.measure.lower_input_mut(), lower_remapped[offset].as_ref()) {
                lower_input.clone_from(target);
            }
            step.input = remapped[offset].clone().unwrap_or_else(|| tail.clone());
            let own = piece_id(&step.id, 0);
            if !consumed.contains(&&own) {
                tail = own;
            }
            let origin = step.measure.clone();
            let shift = |k: usize| match (placement.position, anchor) {
                (Some(target), Some(anchor)) => [target[0] - anchor[0], target[1] - anchor[1], target[2] - anchor[2]],
                _ if has_joint => [0.0, 0.0, 0.0],
                _ => [PASTE_OFFSET * k as f64, 0.0, 0.0],
            };
            let mut placed = false;
            for k in 0..=taken.len() {
                step.measure = origin.clone();
                let delta = shift(k);
                if let ProcessMeasure::DadoCut { feed,fence,.. } = &mut step.measure {
                    *feed = feed.map(|coordinate| coordinate+delta[0]);
                    *fence += delta[1];
                } else {
                    let Some(pose) = pose_of_mut(&mut step.measure) else { placed = true; break; };
                    pose.position = std::array::from_fn(|axis| pose.position[axis] + delta[axis]);
                }
                if has_joint || placement.position.is_some() || !taken.contains(&step.measure) {
                    placed = true;
                    break;
                }
            }
            if !placed { return Err(ClipboardError::Refused(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("process3d.clipboard.no-distinct-position"), "Cannot find a distinct paste position / Keine eigene Einfügeposition gefunden"))); }
            taken.push(step.measure.clone());
            Ok(Process3dMutation::CreateStep(CreateStep { index: start + offset, step }))
        }).collect::<Result<_, ClipboardError>>()?;
        let mut timeline = snapshot.step_payloads.clone();
        for mutation in &mutations {
            if let Process3dMutation::CreateStep(create) = mutation { timeline.insert(create.index, create.step.clone()); }
        }
        if let Some((_, message)) = step_read_fault(&timeline, &snapshot.stock_id) { return Err(ClipboardError::ParseFailed(message)); }
        let config_mutations = config.resolved_up_to.map(|_| start + count).filter(|next| Some(*next) != config.resolved_up_to).map(|next| Process3dConfigMutation::SetCursor(Process3dConfigSetCursor { value: Some(next) })).into_iter().collect();
        Ok(Emit { artifact_mutations: mutations, config_mutations, ..Default::default() })
    }

    /// ✂️ Removes exactly the steps [`copy_fragment`] copies as one batch, pulling the replay cursor back by the removed steps before it.
    pub fn cut_emit(snapshot: &Process3dSnapshot, config: &Process3dConfig, selected: &[String]) -> Emit<Process3dMutation, Process3dConfigMutation> {
        let ids = dependency_closure(snapshot, selected);
        let removed = snapshot.step_payloads.iter().enumerate().filter(|(_, step)| ids.contains(&step.id)).collect::<Vec<_>>();
        let mutations = removed.iter().rev().map(|(_, step)| Process3dMutation::DeleteStep(DeleteStep { id: step.id.clone() })).collect();
        let cursor = config.resolved_up_to.map(|cursor| cursor - removed.iter().filter(|(index, _)| *index < cursor).count());
        Emit { artifact_mutations: mutations, config_mutations: process3d_cursor_moves(snapshot, config, cursor), ..Default::default() }
    }
}
//#endregion 📋️Clipboard
