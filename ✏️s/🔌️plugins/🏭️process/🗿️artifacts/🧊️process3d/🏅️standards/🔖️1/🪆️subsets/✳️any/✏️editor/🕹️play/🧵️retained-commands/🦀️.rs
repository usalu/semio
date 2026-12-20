//! 🧵️ Process3d retained command contracts, dispositions, bounded and resumable job factories.

use super::*;
use semio_s_artifact_process_process3d_kit::Process3dDispatchCtx;
use semio_s_artifact_process_process3d_kit::Process3dInteractionSnapshot;
use semio_plugin::{ArtifactToolPublicationContract as C, ArtifactToolPublicationLane as L};

//#region 🧵️RetainedCommands
/// 🧵️ Every UI-reachable command that reduces in one bounded first step. A command left off this list
/// (and off `PROCESS3D_RESUMABLE_TOOL_IDS`) is unreachable at runtime, not merely untested:
/// `validate_ui_dispatch_classification` rejects any dispatch whose registry classification is not
/// `Migrated`, and `qualified_tool_proof` refuses a typed command that owns no tool proof — so the
/// twenty-two ids that used to sit in a batch-only pending-rewrite list (the whole step timeline, the
/// stock, the workshop, the cursor, the engagement line, the world pointer and both media round-trips)
/// could not be invoked from the browser at all.
pub const PROCESS3D_BOUNDED_TOOL_IDS: &[&str] = &[
    "engagementAbort",
    "setCamera",
    "loadModelRequest",
    "setSnapshot",
    "setActiveExample",
    "addStep",
    "addRoutedPass",
    "addPlungeGroove",
    "addDiamondWireCrosscut",
    "addTableRip",
    "addDiamondPowerCrosscut",
    "addNailGunContact",
    "armNailGunContact",
    "addRotaryHammerAnchorBore",
    "armRotaryHammerAnchorBore",
    "addScrewGunDrive",
    "addCncRouterSlotRoute",
    "armCncRouterSlotRoute",
    "armScrewGunDrive",
    "addHollowChiselMortise",
    "armHollowChiselMortise",
    "addPillarCounterbore",
    "armPillarCounterbore",
    "addAngleGrinderParting",
    "armAngleGrinderParting",
    "armDiamondPowerCrosscut",
    "addWallSawPanel",
    "addPalletizeLayer",
    "armPalletizeLayer",
    "armWallSawPanel",
    "addOrbitalSand",
    "armOrbitalSand",
    "addFloorSawCrosscut",
    "armFloorSawCrosscut",
    "addCuringCompoundSpray",
    "armCuringCompoundSpray",
    "addSlidingMiter",
    "placeMember",
    "moveMember",
    "placeCapability",
    "addWorkshopMachine",
    "removeWorkshopMachine",
    "updateWorkshopMachine",
    "removeStep",
    "removeSelectedStep",
    "moveStep",
    "dropStep",
    "updateStep",
    "setStepEnabled",
    "setStock",
    "patchInspector",
    "engagementSubmit",
    "worldPointerDown",
    "worldPointerMove",
    "exportModel",
    "setCursor",
    "stepCursor",
    "stepCursorBack",
    "stepCursorForward",
    "selectPiece",
    "isolatePiece",
    "showAllPieces",
    "renameStep",
    "showStateAfterStep",
    "deleteBranch",
];
pub const PROCESS3D_MODEL_IMPORT_TOOL_IDS: &[&str] = &["importModelFile"];
pub const PROCESS3D_RESUMABLE_TOOL_IDS: &[&str] = &["engagementInput", "toggleSun", "setSunAzimuth", "setSunElevation", "setSunIntensity", "setContributions"];
const PROCESS3D_RETAINED_PAYLOAD_SCHEMA: &str = "process.3d.tool-command.v1";
/// 📎️ Allows a picker file name and retained action framing in addition to the data URL.
const PROCESS3D_MODEL_IMPORT_RAW_BYTES: usize = semio_s_artifact_process_process3d_io::PROCESS3D_MODEL_DATA_URL_BYTES + 1_024;
pub const PROCESS3D_RETAINED_WORK_ITEMS: usize = 64;
pub const PROCESS3D_SCAN_BYTES: usize = 256;
/// 📏️ What op-encoding one config mutation adds around its string field: the `OpBinary` format
/// byte, the variant-ordinal varint and the record body's field framing/length prefix.
const PROCESS3D_CONFIG_MUTATION_ENVELOPE_BYTES: usize = 64;
/// 📏️ The exact output cap of the resumable (config-lane) routes. Their largest output is ONE
/// `Process3dConfigMutation::SetContributions` or `AddContributions` whose `json` [`installable_contributions`] bounds to
/// [`PROCESS3D_CONFIG_CONTRIBUTIONS_UNIT_BYTES`], so the cap is one delivery unit plus the op envelope.
///
/// 🏁️ It used to be the 16 KiB gesture output every bounded route shares, while the contributions
/// lane beside it admits 24 KiB: the real four-extension roster (19 823 B) distilled fine, fit the
/// config store, and was then refused at the host-configuration gate with `host configuration
/// command 'setContributions' exceeds its exact output cap` — so the app never installed its
/// machine catalogs (ticket 26/09/19/SEMIO-TECH-PLAY-GRID-WITH-EVERY-APP). The input cap already
/// named the pack's own bound; the output cap now names the lane's.
pub const PROCESS3D_RESUMABLE_OUTPUT_BYTES: usize = PROCESS3D_CONFIG_CONTRIBUTIONS_UNIT_BYTES + PROCESS3D_CONFIG_MUTATION_ENVELOPE_BYTES;

/// 📏️ Wire admission uses the command's own envelope for contribution packs and model files.
pub fn process3d_retained_raw_bytes(tool_id: &str) -> usize {
    match tool_id {
        "setContributions" => semio_plugin::CONTRIBUTIONS_COMMAND_RAW_WIRE_BYTES,
        "importModelFile" => PROCESS3D_MODEL_IMPORT_RAW_BYTES,
        _ => PROCESS3D_RETAINED_RAW_BYTES,
    }
}

/// 🧮️ Counts the retained wire scans at the tool's exact capacity.
pub fn process3d_retained_work_items(tool_id: &str) -> usize {
    process3d_retained_raw_bytes(tool_id).div_ceil(PROCESS3D_SCAN_BYTES).max(PROCESS3D_RETAINED_WORK_ITEMS)
}

/// 🛤️ Which retained work shape a tool id reduces through — the two are exhaustive over this app's
/// whole action surface, so an id that answers `None` here is genuinely not a command of this app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Process3dCommandDisposition {
    Bounded,
    Config,
}

pub fn process3d_command_disposition(tool_id: &str) -> Option<Process3dCommandDisposition> {
    if PROCESS3D_BOUNDED_TOOL_IDS.contains(&tool_id) || PROCESS3D_MODEL_IMPORT_TOOL_IDS.contains(&tool_id) {
        return Some(Process3dCommandDisposition::Bounded);
    }
    PROCESS3D_RESUMABLE_TOOL_IDS.contains(&tool_id).then_some(Process3dCommandDisposition::Config)
}

pub fn process3d_bounded_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(PROCESS3D_RETAINED_RAW_BYTES, PROCESS3D_RETAINED_WORK_ITEMS, 1, 16_384, 7_500)
}

/// 📂️ The replacement pack travels through the host effect lane after this command reduces.
pub fn process3d_model_import_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(PROCESS3D_MODEL_IMPORT_RAW_BYTES, PROCESS3D_RETAINED_WORK_ITEMS, 1, 16_384, 7_500)
}

/// 🧾️ The ONE execution contract every RESUMABLE process3d tool is admitted under. Its wire ceiling
/// is [`semio_plugin::CONTRIBUTIONS_COMMAND_RAW_WIRE_BYTES`] because one of those tools —
/// `setContributions` — carries a host pack, not a gesture, and a factory declares one contract for
/// every tool it serves, which the proof catalogue must join exactly. Widening the ADMISSION does
/// not widen what a sun or engagement gesture may send: [`process3d_retained_raw_bytes`] is what
/// `process3d_resumable_extent` and the payload both bound, per tool id. Its output cap is
/// [`PROCESS3D_RESUMABLE_OUTPUT_BYTES`] for the same reason: the one config mutation that route emits.
pub fn process3d_resumable_contract() -> ToolExecutionContract {
    ToolExecutionContract::resumable(semio_plugin::CONTRIBUTIONS_COMMAND_RAW_WIRE_BYTES, 64, 1, PROCESS3D_RESUMABLE_OUTPUT_BYTES, 7_500, 1, 1)
}

fn process3d_string_units(value: &str) -> usize {
    value.len().div_ceil(PROCESS3D_SCAN_BYTES).max(1)
}

pub fn process3d_resumable_extent(command: &Process3dCommand, _snapshot: &Process3dSnapshot, config: &Process3dConfig, _interaction: &protocol::InteractionState) -> Option<usize> {
    let value = match command {
        Process3dCommand::EngagementInput(payload) => payload.value.as_str(),
        Process3dCommand::SetContributions(payload) => payload.json.as_str(),
        Process3dCommand::ToggleSun(_) | Process3dCommand::SetSunAzimuth(_) | Process3dCommand::SetSunElevation(_) | Process3dCommand::SetSunIntensity(_) => config.sun_color.as_str(),
        _ => return None,
    };
    let extent = process3d_string_units(value);
    (extent <= process3d_retained_work_items(command.command_id()) && value.len() <= process3d_retained_raw_bytes(command.command_id())).then_some(extent)
}

#[expect(clippy::too_many_arguments, reason = "Implements the framework ArtifactCommandReducer callback signature.")]
pub fn process3d_retained_reduce(
    command: &Process3dCommand,
    snapshot: &Process3dSnapshot,
    config: &Process3dConfig,
    history: &semio_plugin::HistoryView,
    interaction: &protocol::InteractionState,
    _hover: &semio_plugin::app::InteractionHoverState,
    context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<Process3dPlayApp>>>,
    operation: &AppOperationContext,
) -> Result<Emit<Process3dMutation, Process3dConfigMutation, NoDraftMutation>, Fault> {
    let doc = ArtifactView::with_operation(snapshot, history, operation.clone());
    let cfg = ConfigView { snapshot: config, window: None };
    let selection = interaction.selection.get(PROCESS3D_INTERACTION_DOMAIN);
    let mut ctx = Process3dDispatchCtx { interaction: Process3dInteractionSnapshot { ids: selection.map(|selection| selection.ids.clone()).unwrap_or_default() }, view_state: context.and_then(|context| context.view_state.as_deref()) };
    if let Process3dCommand::WorldPointerDown(payload) = command {
        let hover = placement_hover::from_snapshot(context.and_then(|context| context.window_transient.as_ref()));
        if let Some((machine, capability)) = hover.capability() {
            if let Some((machine_spec, capability_spec)) = semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop, machine, capability).filter(|(_, c)| matches!(c.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::ThroughProfile { .. })) {
                let Some(start) = hover.anchor() else { return Ok(Emit::default()); };
                let semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::ThroughProfile { process, .. } = &capability_spec.recipe else { return Ok(Emit::default()); };
                let input = semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot, &ctx.interaction.ids);
                let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);
                let producer = semio_s_artifact_process_process3d_model::snapshot::piece_producer(&input).and_then(|(producer, _)| snapshot.step_payloads.iter().position(|step| step.id == producer)).map_or(0, |index| index + 1);
                let cursor = config.resolved_up_to.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(producer);
                let Some(end) = semio_s_artifact_process_process3d_inferences::snap_profile_edge_at(&scene, cursor, &input, *process, payload.position) else { return Ok(Emit::default()); };
                let Some(measure) = workpiece::placement::through_profile_measure(capability_spec, start, end) else { return Ok(Emit::default()); };
                let step = semio_s_artifact_process_process3d_model::snapshot::ProcessStep { id: semio_s_artifact_process_process3d_model::next_step_id(operation, "0")?,
                    label: capability_spec.label.resolve(ctx.locale()).to_owned(), input, enabled: true,
                    origin: Some(semio_s_artifact_process_process3d_model::snapshot::StepOrigin { machine_id: machine_spec.id.clone(), capability_id: capability_spec.id.clone() }), measure };
                let cursor = semio_s_artifact_process_process3d_mutations::insert_step_index(snapshot, &step, config.resolved_up_to);
                if semio_s_artifact_process_process3d_inferences::validate_through_profile_at(&scene, cursor, &step.input, &step.measure).is_err() { return Ok(Emit::default()); }
                let mut emit = step::insert_step_emit(snapshot, config, step)?;
                emit.config_mutations.extend(workpiece::utility_request_mutation(ctx.view_state().ok(), config, "select"));
                return Ok(emit);
            }
            if let Some((machine_spec, capability_spec)) = semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop, machine, capability).filter(|(_, c)| matches!(c.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::BandSawCurve { .. })) {
                let (Some(anchor), Some(mid)) = (hover.anchor(), hover.curve_point()) else { return Ok(Emit::default()); };
                let input = semio_s_artifact_process_process3d_kit::piece_actions::placement_input(snapshot, &ctx.interaction.ids);
                let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(snapshot);
                let after_producer = semio_s_artifact_process_process3d_model::snapshot::piece_producer(&input).and_then(|(producer, _)| snapshot.step_payloads.iter().position(|step| step.id == producer)).map_or(0, |index| index + 1);
                let cursor = config.resolved_up_to.unwrap_or(scene.steps.len()).min(scene.steps.len()).max(after_producer);
                let Some(end) = semio_s_artifact_process_process3d_inferences::snap_band_saw_edge_at(&scene,cursor,&input,payload.position) else { return Ok(Emit::default()); };
                let mut measure = semio_s_artifact_process_process3d_inferences::measure_for_capability(capability_spec, Some(anchor));
                let semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::BandSawCurve { path, .. } = &mut measure else { return Ok(Emit::default()); };
                *path = [[0.0, 0.0], [mid[0]-anchor[0], mid[1]-anchor[1]], [end[0]-anchor[0], end[1]-anchor[1]]];
                let step = semio_s_artifact_process_process3d_model::snapshot::ProcessStep { id: semio_s_artifact_process_process3d_model::next_step_id(operation, "0")?, label: capability_spec.label.resolve(ctx.locale()).to_owned(), input, enabled: true, origin: Some(semio_s_artifact_process_process3d_model::snapshot::StepOrigin { machine_id: machine_spec.id.clone(), capability_id: capability_spec.id.clone() }), measure };
                let cursor = semio_s_artifact_process_process3d_mutations::insert_step_index(snapshot, &step, config.resolved_up_to);
                if semio_s_artifact_process_process3d_inferences::validate_band_saw_at(&scene, cursor, &step.input, &step.measure).is_err() { return Ok(Emit::default()); }
                let mut emit = step::insert_step_emit(snapshot, config, step)?;
                emit.config_mutations.extend(workpiece::utility_request_mutation(ctx.view_state().ok(), config, "select"));
                return Ok(emit);
            }
            if semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop,machine,capability).is_some_and(|(_,c)|matches!(c.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::OrbitalSand { .. })) {
                let Some(hold)=hover.orbital_hold_for(&ctx.interaction.ids) else{return Ok(Emit::default());};
                let command=step::add_orbital_sand::AddOrbitalSand{machine_id:machine.into(),capability_id:capability.into(),position:payload.position,hold:hold.clone()};
                let Ok(mut emit)=step::add_orbital_sand::handle(&command,&doc,&cfg,&mut ctx) else{return Ok(Emit::default());};
                emit.config_mutations.extend(workpiece::utility_request_mutation(ctx.view_state().ok(),config,"select"));return Ok(emit);
            }
            if semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop,machine,capability).is_some_and(|(_,c)|matches!(c.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::WallSawPanel { .. })) {
                let Some(hold)=hover.wall_saw_fixture_for(&ctx.interaction.ids,snapshot,config.resolved_up_to) else{return Ok(Emit::default());};
                let command=step::add_wall_saw_panel::AddWallSawPanel{machine_id:machine.into(),capability_id:capability.into(),position:payload.position,measure:hold.clone()};
                let Ok(mut emit)=step::add_wall_saw_panel::handle(&command,&doc,&cfg,&mut ctx) else{return Ok(Emit::default());};
                emit.config_mutations.extend(workpiece::utility_request_mutation(ctx.view_state().ok(),config,"select"));return Ok(emit);
            }
            if semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop,machine,capability).is_some_and(|(_,c)|matches!(c.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::CuringCompoundSpray { .. })) {
                if !hover.spray_ready_for(&ctx.interaction.ids,snapshot,config.resolved_up_to){return Ok(Emit::default());}
                let command=step::add_curing_compound_spray::AddCuringCompoundSpray{machine_id:machine.into(),capability_id:capability.into(),position:payload.position,surface_ready:true};
                let Ok(mut emit)=step::add_curing_compound_spray::handle(&command,&doc,&cfg,&mut ctx) else{return Ok(Emit::default());};
                emit.config_mutations.extend(workpiece::utility_request_mutation(ctx.view_state().ok(),config,"select"));return Ok(emit);
            }
            if semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop,machine,capability).is_some_and(|(_,c)|matches!(c.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::AngleGrinderParting { .. })) {
                if !hover.grinder_confirmed_for(&ctx.interaction.ids,snapshot,config.resolved_up_to){return Ok(Emit::default());}
                let command=step::add_angle_grinder_parting::AddAngleGrinderParting{machine_id:machine.into(),capability_id:capability.into(),position:payload.position,clamp_confirmed:true};
                let Ok(mut emit)=step::add_angle_grinder_parting::handle(&command,&doc,&cfg,&mut ctx) else{return Ok(Emit::default());};
                emit.config_mutations.extend(workpiece::utility_request_mutation(ctx.view_state().ok(),config,"select"));return Ok(emit);
            }
            if semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop,machine,capability).is_some_and(|(_,c)|matches!(c.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::PillarCounterbore { .. })) {
                let Some(fixture)=hover.counterbore_fixture_for(&ctx.interaction.ids,snapshot,config.resolved_up_to) else{return Ok(Emit::default());};
                let command=step::add_pillar_counterbore::AddPillarCounterbore{machine_id:machine.into(),capability_id:capability.into(),position:payload.position,table_min:fixture[0][0],table_max:fixture[0][1],clamp_min:fixture[1][0],clamp_max:fixture[1][1]};
                let Ok(mut emit)=step::add_pillar_counterbore::handle(&command,&doc,&cfg,&mut ctx) else{return Ok(Emit::default());};
                emit.config_mutations.extend(workpiece::utility_request_mutation(ctx.view_state().ok(),config,"select"));return Ok(emit);
            }
            if semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop,machine,capability).is_some_and(|(_,c)|matches!(c.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::HollowChiselMortise { .. })) {
                let Some(fixture)=hover.mortiser_fixture_for(&ctx.interaction.ids,snapshot,config.resolved_up_to) else{return Ok(Emit::default());};
                let command=step::add_hollow_chisel_mortise::AddHollowChiselMortise{machine_id:machine.into(),capability_id:capability.into(),position:payload.position,table_min:fixture[0][0],table_max:fixture[0][1],fence_min:fixture[1][0],fence_max:fixture[1][1],clamp_min:fixture[2][0],clamp_max:fixture[2][1]};
                let Ok(mut emit)=step::add_hollow_chisel_mortise::handle(&command,&doc,&cfg,&mut ctx) else{return Ok(Emit::default());};
                emit.config_mutations.extend(workpiece::utility_request_mutation(ctx.view_state().ok(),config,"select"));return Ok(emit);
            }
            if semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop,machine,capability).is_some_and(|(_,c)|matches!(c.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::CncRouterSlotRoute { .. })) {let Some(semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::CncRouterSlotRoute{bed_min,bed_max,cup_one,cup_two,cup_three,vacuum_confirmed,..})=hover.cnc_fixture_for(&ctx.interaction.ids,snapshot,config.resolved_up_to) else{return Ok(Emit::default());};let command=step::add_cnc_router_slot_route::AddCncRouterSlotRoute{machine_id:machine.into(),capability_id:capability.into(),position:payload.position,bed_min:*bed_min,bed_max:*bed_max,cup_one:*cup_one,cup_two:*cup_two,cup_three:*cup_three,vacuum_confirmed:*vacuum_confirmed};let Ok(mut emit)=step::add_cnc_router_slot_route::handle(&command,&doc,&cfg,&mut ctx) else{return Ok(Emit::default());};emit.config_mutations.extend(workpiece::utility_request_mutation(ctx.view_state().ok(),config,"select"));return Ok(emit);}
            if semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop,machine,capability).is_some_and(|(_,c)|matches!(c.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::FloorSawCrosscut { .. })) {let Some(supports)=hover.floor_saw_supports_for(&ctx.interaction.ids,snapshot,config.resolved_up_to) else{return Ok(Emit::default());};let command=step::add_floor_saw_crosscut::AddFloorSawCrosscut{machine_id:machine.into(),capability_id:capability.into(),position:payload.position,supports:*supports};let Ok(mut emit)=step::add_floor_saw_crosscut::handle(&command,&doc,&cfg,&mut ctx) else{return Ok(Emit::default());};emit.config_mutations.extend(workpiece::utility_request_mutation(ctx.view_state().ok(),config,"select"));return Ok(emit);}

            if semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop,machine,capability).is_some_and(|(_,c)|matches!(c.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::NailGunContact { .. })) {
                let Some((backing,fixture))=hover.nail_fixture_for(&ctx.interaction.ids,snapshot,config.resolved_up_to) else{return Ok(Emit::default());};
                let command=step::add_nail_gun_contact::AddNailGunContact{machine_id:machine.into(),capability_id:capability.into(),backing_input:backing.into(),position:payload.position,table_min:fixture[0][0],table_max:fixture[0][1],clamp_min:fixture[1][0],clamp_max:fixture[1][1],contact_depressed:true,trigger_intent:true};
                let Ok(mut emit)=step::add_nail_gun_contact::handle(&command,&doc,&cfg,&mut ctx) else{return Ok(Emit::default());};
                emit.config_mutations.extend(workpiece::utility_request_mutation(ctx.view_state().ok(),config,"select"));return Ok(emit);
            }

            if semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop,machine,capability).is_some_and(|(_,c)|matches!(c.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::RotaryHammerAnchorBore { .. })) {
                let Some(fixture)=hover.rotary_fixture_for(&ctx.interaction.ids,snapshot,config.resolved_up_to) else{return Ok(Emit::default());};
                let command=step::add_rotary_hammer_anchor_bore::AddRotaryHammerAnchorBore{machine_id:machine.into(),capability_id:capability.into(),position:payload.position,table_min:fixture[0][0],table_max:fixture[0][1],clamp_min:fixture[1][0],clamp_max:fixture[1][1],dust_extraction_confirmed:true};
                let Ok(mut emit)=step::add_rotary_hammer_anchor_bore::handle(&command,&doc,&cfg,&mut ctx) else{return Ok(Emit::default());};
                emit.config_mutations.extend(workpiece::utility_request_mutation(ctx.view_state().ok(),config,"select"));return Ok(emit);
            }
            if semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop,machine,capability).is_some_and(|(_,c)|matches!(c.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::ScrewGunDrive { .. })) {
                let Some(fixture)=hover.screw_gun_fixture_for(&ctx.interaction.ids,snapshot,config.resolved_up_to) else{return Ok(Emit::default());};
                let command=step::add_screw_gun_drive::AddScrewGunDrive{machine_id:machine.into(),capability_id:capability.into(),position:payload.position,table_min:fixture[0][0],table_max:fixture[0][1],clamp_min:fixture[1][0],clamp_max:fixture[1][1]};
                let Ok(mut emit)=step::add_screw_gun_drive::handle(&command,&doc,&cfg,&mut ctx) else{return Ok(Emit::default());};
                emit.config_mutations.extend(workpiece::utility_request_mutation(ctx.view_state().ok(),config,"select"));return Ok(emit);
            }
            if semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop,machine,capability).is_some_and(|(_,c)|matches!(c.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::DiamondPowerCrosscut { .. })) {
                let Some(hold)=hover.diamond_power_fixture_for(&ctx.interaction.ids,snapshot,config.resolved_up_to) else{return Ok(Emit::default());};
                let command=step::add_diamond_power_crosscut::AddDiamondPowerCrosscut{machine_id:machine.into(),capability_id:capability.into(),position:payload.position,supports:*hold};
                let Ok(mut emit)=step::add_diamond_power_crosscut::handle(&command,&doc,&cfg,&mut ctx) else{return Ok(Emit::default());};
                emit.config_mutations.extend(workpiece::utility_request_mutation(ctx.view_state().ok(),config,"select"));return Ok(emit);
            }
            if semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop,machine,capability).is_some_and(|(_,c)|matches!(c.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::PalletizeLayer { .. })) {
                let Some(measure)=hover.palletizer_for(&ctx.interaction.ids,snapshot,config.resolved_up_to) else{return Ok(Emit::default())};
                let command=step::add_palletize_layer::AddPalletizeLayer{machine_id:machine.into(),capability_id:capability.into(),position:payload.position,measure:measure.clone()};let Ok(mut emit)=step::add_palletize_layer::handle(&command,&doc,&cfg,&mut ctx) else{return Ok(Emit::default())};emit.config_mutations.extend(workpiece::utility_request_mutation(ctx.view_state().ok(),config,"select"));return Ok(emit);
            }
            if semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop,machine,capability).is_some_and(|(_,c)|matches!(c.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::PlungeGroove { .. })) {
                let Some(start)=hover.anchor() else{return Ok(Emit::default());};
                let command=step::add_plunge_groove::AddPlungeGroove {machine_id:machine.into(),capability_id:capability.into(),start,end:payload.position};
                let Ok(mut emit)=step::add_plunge_groove::handle(&command,&doc,&cfg,&mut ctx) else{return Ok(Emit::default());};
                emit.config_mutations.extend(workpiece::utility_request_mutation(ctx.view_state().ok(),config,"select"));
                return Ok(emit);
            }
            if semio_s_artifact_process_process3d_inferences::find_capability(&snapshot.workshop, machine, capability).is_some_and(|(_, c)| matches!(c.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::RoutedPass { .. })) {
                let Some(anchor) = hover.anchor() else { return Ok(Emit::default()); };
                let Some(path) = semio_s_artifact_process_process3d_inferences::routed_segment_path(anchor, payload.position) else { return Ok(Emit::default()); };
                let route = step::add_routed_pass::AddRoutedPass { machine_id: machine.into(), capability_id: capability.into(), position: anchor, path };
                let mut emit = step::add_routed_pass::handle(&route, &doc, &cfg, &mut ctx)?;
                emit.config_mutations.extend(workpiece::utility_request_mutation(ctx.view_state().ok(), config, "select"));
                return Ok(emit);
            }
        }
        return world_pointer_down::handle_placement(payload, &doc, &cfg, &ctx, hover.capability());
    }
    command.dispatch(&doc, &cfg, &mut ctx)
}

fn process3d_resumable_bytes<'a>(command: &'a Process3dCommand, config: &'a Process3dConfig) -> Option<&'a [u8]> {
    match command {
        Process3dCommand::EngagementInput(payload) => Some(payload.value.as_bytes()),
        Process3dCommand::SetContributions(payload) => Some(payload.json.as_bytes()),
        Process3dCommand::ToggleSun(_) | Process3dCommand::SetSunAzimuth(_) | Process3dCommand::SetSunElevation(_) | Process3dCommand::SetSunIntensity(_) => Some(config.sun_color.as_bytes()),
        _ => None,
    }
}

fn process3d_tool_identity(tool_id: &str) -> u64 {
    tool_id.as_bytes().iter().fold(0xcbf2_9ce4_8422_2325, |hash, byte| (hash ^ u64::from(*byte)).wrapping_mul(0x1000_0000_01b3))
}

pub struct Process3dResumableCommandWork {
    pub tool_id: &'static str,
    extent: usize,
    pub cursor: usize,
    pub digest: u64,
    complete: bool,
    closing: bool,
}

impl Process3dResumableCommandWork {
    pub fn new(tool_id: &'static str, extent: usize) -> Self {
        Self { tool_id, extent, cursor: 0, digest: 0xcbf2_9ce4_8422_2325, complete: false, closing: false }
    }

    fn observe_bytes(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.digest = (self.digest ^ u64::from(*byte)).wrapping_mul(0x1000_0000_01b3);
        }
    }

    fn observe_input(&mut self, command: &Process3dCommand, config: &Process3dConfig) -> Result<(), Fault> {
        let bytes = process3d_resumable_bytes(command, config).ok_or_else(|| Fault::from("process3d-retained-route-not-resumable"))?;
        let start = self.cursor.checked_mul(PROCESS3D_SCAN_BYTES).ok_or_else(|| Fault::from("process3d-retained-cursor-overflow"))?.min(bytes.len());
        let end = start.saturating_add(PROCESS3D_SCAN_BYTES).min(bytes.len());
        self.observe_bytes(&bytes[start..end]);
        Ok(())
    }

    fn complete_emit(&self, command: &Process3dCommand, config: &Process3dConfig) -> Result<Emit<Process3dMutation, Process3dConfigMutation, NoDraftMutation>, Fault> {
        let mutation = match command {
            Process3dCommand::EngagementInput(payload) => Process3dConfigMutation::SetEngagementInput(Process3dConfigSetEngagementInput{ value: payload.value.clone() }),
            Process3dCommand::ToggleSun(_) => Process3dConfigMutation::SetSun(Process3dConfigSetSun{ enabled: !config.sun_enabled, azimuth: config.sun_azimuth, elevation: config.sun_elevation, intensity: config.sun_intensity, color: config.sun_color.clone() }),
            Process3dCommand::SetSunAzimuth(payload) => Process3dConfigMutation::SetSun(Process3dConfigSetSun{ enabled: config.sun_enabled, azimuth: payload.value, elevation: config.sun_elevation, intensity: config.sun_intensity, color: config.sun_color.clone() }),
            Process3dCommand::SetSunElevation(payload) => Process3dConfigMutation::SetSun(Process3dConfigSetSun{ enabled: config.sun_enabled, azimuth: config.sun_azimuth, elevation: payload.value, intensity: config.sun_intensity, color: config.sun_color.clone() }),
            Process3dCommand::SetSunIntensity(payload) => Process3dConfigMutation::SetSun(Process3dConfigSetSun{ enabled: config.sun_enabled, azimuth: config.sun_azimuth, elevation: config.sun_elevation, intensity: payload.value, color: config.sun_color.clone() }),
            Process3dCommand::SetContributions(payload) => set_contributions::mutation(payload.json.clone(), payload.unit),
            _ => return Err(Fault::from("process3d-retained-route-not-resumable")),
        };
        Ok(Emit::config(vec![mutation]))
    }
}

impl ArtifactCommandWork<EditorApp<Process3dPlayApp>> for Process3dResumableCommandWork {
    fn tool_id(&self) -> &'static str {
        self.tool_id
    }

    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        Some(size_of::<Self>())
    }

    fn extent(&self, command: &Process3dCommand, snapshot: &Process3dSnapshot, interaction: &protocol::InteractionState, _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<Process3dPlayApp>>>) -> Option<usize> {
        let _ = (command, snapshot, interaction);
        Some(self.extent)
    }

    fn step(&mut self, input: &semio_plugin::retained_command::ArtifactCommandInputs<'_, EditorApp<Process3dPlayApp>>, _cx: &mut semio_framework_job::StepContext<'_>) -> Result<ArtifactCommandWorkStep<EditorApp<Process3dPlayApp>>, semio_framework_job::OriginalTurnFailure> {
        let original: Result<_, Fault> = (|| {
        let semio_plugin::retained_command::ArtifactCommandInputs { snapshot_owner: _, command, snapshot: _snapshot, config, history: _history, interaction: _interaction, hover: _hover, context: _context, operation: _operation, snapshot_read: _ } = *input;
        if self.complete {
            return Err(Fault::from("process3d-retained-work-repeated"));
        }
        if self.cursor > self.extent {
            return Err(Fault::from("process3d-retained-checkpoint-cursor-out-of-range"));
        }
        if self.cursor < self.extent {
            self.observe_input(command, config)?;
            self.cursor += 1;
            return Ok(ArtifactCommandWorkStep::Progress { stage: "process3d-config-prepare", preview: b"{\"en\":\"Preparing configuration\",\"de\":\"Konfiguration wird vorbereitet\"}" });
        }
        self.complete = true;
        self.complete_emit(command, config).map(ArtifactCommandWorkStep::Complete)
    
        })();
        original.map_err(semio_framework_job::OriginalTurnFailure::from)
    }

    fn checkpoint_byte(&self,index:usize)->Option<u8>{match index{0..=3=>Some(b"P3C1"[index]),4=>Some(u8::from(self.complete)),5..=7=>Some(0),8..=15=>Some(((self.cursor as u64)>>((index-8)*8))as u8),16..=23=>Some((self.digest>>((index-16)*8))as u8),24..=31=>Some((process3d_tool_identity(self.tool_id)>>((index-24)*8))as u8),32..=39=>Some(((self.extent as u64)>>((index-32)*8))as u8),_=>None}}

    fn restore(&mut self, checkpoint: &[u8]) -> Result<(), Fault> {
        if checkpoint.len() != 40 || &checkpoint[..4] != b"P3C1" || checkpoint[4] > 1 || checkpoint[5] != 0 {
            return Err(Fault::from("process3d-retained-checkpoint-invalid"));
        }
        let identity = u64::from_le_bytes(checkpoint[24..32].try_into().map_err(|_| Fault::from("process3d-retained-checkpoint-identity"))?);
        if identity != process3d_tool_identity(self.tool_id) {
            return Err(Fault::new(FaultOrigin::App, FaultCode::new("app.command.tool-mismatch"), "Process 3D checkpoint belongs to another registered tool"));
        }
        let extent = u64::from_le_bytes(checkpoint[32..40].try_into().map_err(|_| Fault::from("process3d-retained-checkpoint-extent"))?);
        if extent != self.extent as u64 {
            return Err(Fault::from("process3d-retained-checkpoint-extent-mismatch"));
        }
        let cursor = u64::from_le_bytes(checkpoint[8..16].try_into().map_err(|_| Fault::from("process3d-retained-checkpoint-cursor"))?);
        if cursor > usize::MAX as u64 {
            return Err(Fault::from("process3d-retained-checkpoint-cursor"));
        }
        self.cursor = cursor as usize;
        self.digest = u64::from_le_bytes(checkpoint[16..24].try_into().map_err(|_| Fault::from("process3d-retained-checkpoint-digest"))?);
        self.complete = checkpoint[4] == 1;
        Ok(())
    }

    fn begin_close(&mut self) {
        self.closing = true;
    }

    fn close_step(&mut self,cx:&mut semio_framework_job::StepContext<'_>)->Result<semio_framework_job::InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{
        semio_framework_job::close_original_granted_step(cx,|_grant|{
            semio_framework_value::RetainedWorkOutcome::<_, semio_framework_value::ValueError> {
                result: Ok(if self.closing {
                    InteractiveJobCloseStep::Complete { progress: semio_framework_value::retained_clone::RetainedCloneProgress::default() }
                } else {
                    InteractiveJobCloseStep::Blocked
                }),
                work: 0,
            }
        })
    }

    fn close_demand_without_owner(&self) -> Result<usize, semio_framework_value::ValueError> {
        Ok(0)
    }

    fn terminal_is_empty(&self) -> bool {
        self.closing
    }
}

pub struct Process3dBoundedCommandJobFactory {
    keys: Vec<ToolFactoryKey>,
}

impl Process3dBoundedCommandJobFactory {
    pub fn new(controller_id: &str) -> Self {
        Self { keys: Self::TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl ToolJobFactory for Process3dBoundedCommandJobFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<Process3dPlayApp>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<Process3dPlayApp>>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        PROCESS3D_RETAINED_PAYLOAD_SCHEMA
    }

    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> ToolExecutionContract {
        process3d_bounded_contract()
    }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: |payload| payload.maximum_raw_bytes, checkpoint_resume: false);

}

impl ArtifactOwnedToolJobFactory for Process3dBoundedCommandJobFactory {
    type Owner = EditorApp<Process3dPlayApp>;
    const TOOL_IDS: &'static [&'static str] = PROCESS3D_BOUNDED_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA;
    /// 🛤️ The lane each tool publishes on, read off what its `🎮️commands/*` handler actually emits.
    /// `HostOnly` is a whole-document replacement or a shell round-trip carried as an `Effect`
    /// (`setSnapshot`/`setActiveExample`/`setStock`/`importModelFile` build
    /// `reset_process3d_document_effect`, `exportModel` a `DownloadMediaExport`, `loadModelRequest` a
    /// `RequestFileOpen`) rather than a store edit; `Artifact` is every verb that emits a
    /// `Process3dMutation` against the timeline, the stock or the workshop, admitted by
    /// `process3d_document_preparation_factory`; `Config` is the viewer's replay cursor and the engagement line — view
    /// state, never history — so the cursor verbs and `engagementSubmit` publish there only, and every verb that
    /// inserts or removes a step publishes BOTH lanes (the step, and the cursor moved past it).
    const PUBLICATION_CONTRACTS: &'static [semio_plugin::ArtifactToolPublicationContract] = &[
        semio_plugin::ArtifactToolPublicationContract { tool_id: "engagementAbort", lanes: &[semio_plugin::ArtifactToolPublicationLane::Config, semio_plugin::ArtifactToolPublicationLane::WindowTransient] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "setCamera", lanes: &[semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "loadModelRequest", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "setSnapshot", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "setActiveExample", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "placeCapability", lanes: &[semio_plugin::ArtifactToolPublicationLane::EphemeralWrite, semio_plugin::ArtifactToolPublicationLane::Interaction] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "armPalletizeLayer", lanes: &[semio_plugin::ArtifactToolPublicationLane::EphemeralWrite] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "armDiamondPowerCrosscut", lanes: &[semio_plugin::ArtifactToolPublicationLane::EphemeralWrite] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "armNailGunContact", lanes: &[semio_plugin::ArtifactToolPublicationLane::EphemeralWrite] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "armScrewGunDrive", lanes: &[semio_plugin::ArtifactToolPublicationLane::EphemeralWrite] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "armRotaryHammerAnchorBore", lanes: &[semio_plugin::ArtifactToolPublicationLane::EphemeralWrite] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "addRotaryHammerAnchorBore", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "armCncRouterSlotRoute", lanes: &[semio_plugin::ArtifactToolPublicationLane::EphemeralWrite] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "addCncRouterSlotRoute", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "armHollowChiselMortise", lanes: &[semio_plugin::ArtifactToolPublicationLane::EphemeralWrite] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "armPillarCounterbore", lanes: &[semio_plugin::ArtifactToolPublicationLane::EphemeralWrite] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "armAngleGrinderParting", lanes: &[semio_plugin::ArtifactToolPublicationLane::EphemeralWrite] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "armWallSawPanel", lanes: &[semio_plugin::ArtifactToolPublicationLane::EphemeralWrite] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "armOrbitalSand", lanes: &[semio_plugin::ArtifactToolPublicationLane::EphemeralWrite] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "armFloorSawCrosscut", lanes: &[semio_plugin::ArtifactToolPublicationLane::EphemeralWrite] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "armCuringCompoundSpray", lanes: &[semio_plugin::ArtifactToolPublicationLane::EphemeralWrite] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "addStep", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "addRoutedPass", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "addPlungeGroove", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "addDiamondWireCrosscut", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "addTableRip", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "addDiamondPowerCrosscut", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "addNailGunContact", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "addScrewGunDrive", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "addHollowChiselMortise", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "addPillarCounterbore", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "addAngleGrinderParting", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "addWallSawPanel", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "addPalletizeLayer", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "addOrbitalSand", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "addFloorSawCrosscut", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "addCuringCompoundSpray", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "addSlidingMiter", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "placeMember", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "moveMember", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "addWorkshopMachine", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "removeWorkshopMachine", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "updateWorkshopMachine", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "removeStep", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "removeSelectedStep", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "moveStep", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "dropStep", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "updateStep", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "setStepEnabled", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "setStock", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "patchInspector", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "engagementSubmit", lanes: &[semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "worldPointerDown", lanes: &[semio_plugin::ArtifactToolPublicationLane::Artifact, semio_plugin::ArtifactToolPublicationLane::Config, semio_plugin::ArtifactToolPublicationLane::WindowTransient] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "worldPointerMove", lanes: &[semio_plugin::ArtifactToolPublicationLane::EphemeralWrite] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "exportModel", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "setCursor", lanes: &[semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "stepCursor", lanes: &[semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "stepCursorBack", lanes: &[semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "stepCursorForward", lanes: &[semio_plugin::ArtifactToolPublicationLane::Config] },
        C { tool_id: "selectPiece", lanes: &[L::Interaction] },
        C { tool_id: "isolatePiece", lanes: &[L::Config] },
        C { tool_id: "showAllPieces", lanes: &[L::Config] },
        C { tool_id: "renameStep", lanes: &[L::Artifact] },
        C { tool_id: "showStateAfterStep", lanes: &[L::Config] },
        C { tool_id: "deleteBranch", lanes: &[L::Artifact, L::Config] },
    ];
}

pub struct Process3dModelImportJobFactory {
    keys: Vec<ToolFactoryKey>,
}

impl Process3dModelImportJobFactory {
    pub fn new(controller_id: &str) -> Self {
        Self { keys: Self::TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl ToolJobFactory for Process3dModelImportJobFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<Process3dPlayApp>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<Process3dPlayApp>>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        PROCESS3D_RETAINED_PAYLOAD_SCHEMA
    }

    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> ToolExecutionContract {
        process3d_model_import_contract()
    }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: |payload| payload.maximum_raw_bytes, checkpoint_resume: false);

}

impl ArtifactOwnedToolJobFactory for Process3dModelImportJobFactory {
    type Owner = EditorApp<Process3dPlayApp>;
    const TOOL_IDS: &'static [&'static str] = PROCESS3D_MODEL_IMPORT_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [semio_plugin::ArtifactToolPublicationContract] = &[semio_plugin::ArtifactToolPublicationContract { tool_id: "importModelFile", lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] }];
}

pub struct Process3dResumableCommandJobFactory {
    keys: Vec<ToolFactoryKey>,
}

impl Process3dResumableCommandJobFactory {
    pub fn new(controller_id: &str) -> Self {
        Self { keys: PROCESS3D_RESUMABLE_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl ToolJobFactory for Process3dResumableCommandJobFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<Process3dPlayApp>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<Process3dPlayApp>>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        PROCESS3D_RETAINED_PAYLOAD_SCHEMA
    }

    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> ToolExecutionContract {
        process3d_resumable_contract()
    }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: |payload| payload.maximum_raw_bytes, checkpoint_resume: true);

}

impl ArtifactOwnedToolJobFactory for Process3dResumableCommandJobFactory {
    type Owner = EditorApp<Process3dPlayApp>;
    const TOOL_IDS: &'static [&'static str] = PROCESS3D_RESUMABLE_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = semio_s_artifact_process_process3d_model::snapshot::PROCESS_3D_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [semio_plugin::ArtifactToolPublicationContract] = &[
        semio_plugin::ArtifactToolPublicationContract { tool_id: "engagementInput", lanes: &[semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "toggleSun", lanes: &[semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "setSunAzimuth", lanes: &[semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "setSunElevation", lanes: &[semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "setSunIntensity", lanes: &[semio_plugin::ArtifactToolPublicationLane::Config] },
        semio_plugin::ArtifactToolPublicationContract { tool_id: "setContributions", lanes: &[semio_plugin::ArtifactToolPublicationLane::Config] },
    ];
}
//#endregion 🧵️RetainedCommands
