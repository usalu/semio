//! 🌍️ Process 3d play app commands — 3D viewport interactions: capability placement and pointer movement.
//!
//! 🛠️ Every world gesture runs through the world TOOL: a `🔄️machine` statechart whose effects are `ToolYield`s,
//! driven as a one-shot by the shared gesture runner (`drive_chart_gesture`, design §22.10). Each click-to-place is one dispatch, so one gesture is one
//! dispatch, one `ToolTransaction`, one edit and one history row whose `create-step` leaf — the step with its
//! measure and pose — time travel edits. A gesture that places nothing leaves zero trace. Tool state is never
//! history; the yielded leaf is (design `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️30/NON-DESTRUCTIVE-HISTORY-EDITING/📋️design.md` §5).
#![allow(unexpected_cfgs)]

use semio_s_artifact_process_process3d_config::{Process3dConfig, Process3dConfigMutation};
use semio_s_artifact_process_process3d_modes::windows::workpiece::{placement, set_active_utility_effect, utility_request_mutation};
use crate::step::insert_step_emit;
use semio_s_artifact_process_process3d_model::next_step_id;
use semio_s_artifact_process_process3d_kit::piece_actions::placement_input;
use semio_s_artifact_process_process3d_mutations::Process3dMutation;
use semio_s_artifact_process_process3d_model::{snapshot::Process3dSnapshot, snapshot::ProcessMeasure, snapshot::ProcessStep, snapshot::StepOrigin};
use machine::Command;
use semio_plugin::{ArtifactView, ConfigView, Effect, Emit, Fault};
use semio_framework_tool_machine::{drive_chart_gesture, GestureChart, GesturePhase, ToolRefusal, ToolYield};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🛠️WorldTool
/// 🪪️ The editor whose world tool authors every gesture transaction: `<appId>#<verb>`.
pub const PROCESS3D_EDITOR_APP_ID: &str = "s.process.process3d@1/*#editor";

/// 📨️ One world gesture: the document mutations its placement yields (the `create-step` of the placed step) — a
/// dispatch input, never tool state.
#[derive(Clone, Debug)]
pub struct WorldToolRequest {
    pub mutations: Vec<Process3dMutation>,
}

/// 🧰️ The world tool's context: nothing survives an event, because a world gesture is one event.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WorldToolContext;

fn world_tool_context(input: WorldToolContext) -> WorldToolContext {
    input
}

fn gesture_places(_context: &WorldToolContext, event: Option<&world_tool::Event>) -> bool {
    matches!(event, Some(world_tool::Event::Gesture(request)) if !request.mutations.is_empty())
}

fn yield_gesture(_context: &mut WorldToolContext, event: Option<&world_tool::Event>, sink: &mut Vec<Command<world_tool::WorldTool>>) {
    let Some(world_tool::Event::Gesture(request)) = event else { return };
    sink.extend(request.mutations.iter().enumerate().map(|(index, mutation)| Command::Effect(ToolYield::upsert(format!("step:{index}"), mutation.clone()))));
    sink.push(Command::Effect(ToolYield::Commit));
}

machine::statechart! {
    machine world_tool {
        context: WorldToolContext;
        event Event { Gesture(WorldToolRequest) }
        input: WorldToolContext;
        output: ();
        effect: ToolYield<Process3dMutation>;
        context_from_input: world_tool_context;
        initial: idle;
        state idle {
            on Gesture if gesture_places => idle do yield_gesture;
        }
    }
}

/// 🧷️ The world tool's host: its chart declares no timer, no invoke and no foreign effect.
pub struct WorldToolHost;

impl machine::Host<world_tool::WorldTool> for WorldToolHost {
    fn execute_effect(&mut self, _actor: machine::ActorId, _effect: ToolYield<Process3dMutation>) {}
    fn schedule(&mut self, _actor: machine::ActorId, _timer: machine::TimerId, _delay_ms: u64) {}
    fn cancel_timer(&mut self, _actor: machine::ActorId, _timer: machine::TimerId) {}
    fn start_task(&mut self, _actor: machine::ActorId, _invoke: machine::InvokeId) {}
    fn cancel_task(&mut self, _actor: machine::ActorId, _invoke: machine::InvokeId) {}
    fn now_ms(&self) -> u64 {
        semio_framework_job::default_now_ms().unwrap_or(0)
    }
}

/// 🧭️ The world chart on the shared gesture runner: every gesture is one event, so nothing is ever persisted or restored.
impl GestureChart for world_tool::WorldTool {
    type Tick = WorldToolRequest;
    type Host = WorldToolHost;

    fn tool(verb: &str) -> String {
        format!("{PROCESS3D_EDITOR_APP_ID}#{verb}")
    }

    fn host() -> WorldToolHost {
        WorldToolHost
    }

    fn input() -> WorldToolContext {
        WorldToolContext
    }

    fn restore(_entries: &[(String, Process3dMutation)], _context: &semio_framework_value::DslValue) -> Option<WorldToolContext> {
        None
    }

    fn event(phase: GesturePhase, _at_rest: bool, tick: Option<WorldToolRequest>) -> Option<world_tool::Event> {
        match phase {
            GesturePhase::Once => tick.map(world_tool::Event::Gesture),
            GesturePhase::Stream | GesturePhase::Commit | GesturePhase::Abort(_) => None,
        }
    }
}

/// 🛠️ Runs one gesture through the world tool at rest as ONE transaction of `<appId>#<verb>`, its ref minted from the
/// admission's `authoring_seed` and the host clock. `None` when the gesture places nothing: zero trace.
pub fn process3d_world_commit(verb: &str, authoring_seed: &str, request: WorldToolRequest) -> Result<Option<(protocol::TransactionRef, Vec<Process3dMutation>)>, ToolRefusal> {
    Ok(drive_chart_gesture::<world_tool::WorldTool>(None, verb, GesturePhase::Once, Some(request), authoring_seed, "")?.committed)
}

/// 📤️ The emission of one world gesture placing `step`: its committed transaction as ONE edit stamped with the ref
/// (plain when the view carries no admission — a render or test view), the viewer's cursor moved past the step on the
/// config lane, and `effects`. A gesture its tool refuses is the dispatch's fault.
fn world_emit(verb: &str, doc: &ArtifactView<'_, Process3dSnapshot>, cfg: &ConfigView<'_, Process3dConfig>, step: ProcessStep, requests: Vec<Process3dConfigMutation>) -> Result<Emit<Process3dMutation, Process3dConfigMutation>, Fault> {
    let mut placed = insert_step_emit(doc.snapshot, cfg.snapshot, step)?;
    let seed = doc.operation_optional().map(|operation| operation.authoring_seed.as_str()).unwrap_or_default();
    let committed = process3d_world_commit(verb, seed, WorldToolRequest { mutations: placed.artifact_mutations })
        .map_err(|refusal| Fault::new(semio_plugin::FaultOrigin::Framework, semio_plugin::FaultCode::new(refusal.code()), format!("gesture tool {verb:?} refused its dispatch")))?;
    placed.config_mutations.extend(requests);
    Ok(Emit { config_mutations: placed.config_mutations, ..semio_plugin::app::gesture_emit(committed, seed) })
}
//#endregion 🛠️WorldTool



pub use semio_s_artifact_process_process3d_placement_commands::{place_capability, validate_position};

//#region 🔖️WorldPointerDown
pub mod world_pointer_down {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "world-pointer-down")]
    pub struct WorldPointerDown {
        #[dsl(coord)]
        pub position: [f64; 3],
    }

    pub fn handle(
        payload: &WorldPointerDown,
        doc: &ArtifactView<'_, Process3dSnapshot>,
        cfg: &ConfigView<'_, Process3dConfig>,
        ctx: &mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx,
    ) -> Result<Emit<Process3dMutation, Process3dConfigMutation>, Fault> {
        handle_placement(payload, doc, cfg, ctx, None)
    }

    /// 🎯️ Commits only the captured window's live placement capability.
    pub fn handle_placement(payload: &WorldPointerDown, doc: &ArtifactView<'_, Process3dSnapshot>, cfg: &ConfigView<'_, Process3dConfig>, ctx: &semio_s_artifact_process_process3d_kit::Process3dDispatchCtx, chosen: Option<(&str, &str)>) -> Result<Emit<Process3dMutation, Process3dConfigMutation>, Fault> {
        validate_position("worldPointerDown", payload.position)?;
        let fixture = doc.snapshot;
        let utility = ctx.active_utility()?;
        let is_countersink = chosen.and_then(|(machine, capability)| semio_s_artifact_process_process3d_inferences::find_capability(&fixture.workshop, machine, capability))
            .is_some_and(|(_, capability)| matches!(capability.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::CountersinkCut { .. }));
        let step_id = next_step_id(doc.operation()?, "0")?;
        let step = if let Some((machine, capability)) = chosen.and_then(|(machine, capability)| {
            semio_s_artifact_process_process3d_inferences::find_capability(&fixture.workshop, machine, capability)
        }).filter(|(_, row)| matches!(row.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::SpotWeld { .. } | semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::BlindRivet { .. })) {
            placement::assess_placement(fixture, utility, chosen, payload.position).and_then(|assessment| {
                if semio_s_artifact_process_process3d_inferences::blocks(&assessment.preview.outcomes) { return None; }
                let pair = &ctx.interaction.ids;
                let cursor = cfg.snapshot.resolved_up_to;
                let (input, measure) = if matches!(assessment.measure, ProcessMeasure::BlindRivet { .. }) {
                    placement::selected_blind_rivet(fixture, cursor, pair, assessment.measure).map(|(input, measure, _)| (input, measure))
                } else {
                    placement::selected_spot_weld(fixture, cursor, pair, assessment.measure).map(|(input, measure, _)| (input, measure))
                }?;
                Some(ProcessStep { id: step_id.clone(), label: capability.label.resolve(ctx.locale()).to_owned(), input,
                    enabled: true, origin: Some(StepOrigin { machine_id: machine.id.clone(), capability_id: capability.id.clone() }), measure })
            })
        } else if is_countersink {
            placement::assess_placement(fixture, utility, chosen, payload.position).and_then(|mut assessment| {
                assessment.preview.outcomes.retain(|outcome| outcome.rule_id != "countersinkBoreProof");
                if semio_s_artifact_process_process3d_inferences::blocks(&assessment.preview.outcomes) { return None; }
                let origin = StepOrigin { machine_id: assessment.machine_id, capability_id: assessment.capability.id.clone() };
                let step = ProcessStep { id: step_id.clone(), label: assessment.capability.label.resolve(ctx.locale()).to_owned(), input: placement_input(fixture, &ctx.interaction.ids), enabled: true, origin: Some(origin), measure: assessment.measure };
                let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(fixture);
                let cursor = semio_s_artifact_process_process3d_mutations::insert_step_index(fixture, &step, cfg.snapshot.resolved_up_to);
                semio_s_artifact_process_process3d_inferences::validate_countersink_at(&scene, cursor, &step.input, &step.measure).ok().map(|_| step)
            })
        } else {
            placement::resolve_placement(fixture, utility, chosen, payload.position, |machine_id, capability, measure| {
                let origin = StepOrigin { machine_id: machine_id.into(), capability_id: capability.id.clone() };
                ProcessStep { id: step_id.clone(), label: capability.label.resolve(ctx.locale()).to_owned(), input: placement_input(fixture, &ctx.interaction.ids), enabled: true, origin: Some(origin), measure }
            })
        };
        let step = step.and_then(|mut step| {
            if matches!(step.measure, ProcessMeasure::PlungeGroove { .. }) { return None; }
            if matches!(step.measure, ProcessMeasure::DiamondPowerCrosscut { .. }) { return None; }
            if matches!(step.measure, ProcessMeasure::ScrewGunDrive { .. }) { return None; }
            if matches!(step.measure, ProcessMeasure::NailGunContact { .. }) { return None; }
            if matches!(step.measure, ProcessMeasure::HollowChiselMortise { .. }) { return None; }
            if matches!(step.measure, ProcessMeasure::PillarCounterbore { .. }) { return None; }
            if matches!(step.measure, ProcessMeasure::AngleGrinderParting { .. }) { return None; }
            if matches!(step.measure,ProcessMeasure::FloorSawCrosscut { .. }) {return None;}
            if matches!(step.measure,ProcessMeasure::RotaryHammerAnchorBore { .. }) {return None;}
            if matches!(step.measure,ProcessMeasure::CncRouterSlotRoute { .. }) {return None;}
            if matches!(step.measure, ProcessMeasure::CuringCompoundSpray { .. }) { return None; }
            if matches!(step.measure, ProcessMeasure::WallSawPanel { .. }) { return None; }
            if matches!(step.measure, ProcessMeasure::PalletizeLayer { .. }) { return None; }
            if matches!(step.measure, ProcessMeasure::OrbitalSand { .. }) { return None; }
            if !matches!(step.measure, ProcessMeasure::VibrateConcrete { .. } | ProcessMeasure::ToolChange { .. } | ProcessMeasure::ShearSheet { .. } | ProcessMeasure::AirBend { .. } | ProcessMeasure::AnnularDrill { .. } | ProcessMeasure::WallChaserTwinKerf { .. } | ProcessMeasure::BiscuitJoinerSlot { .. } | ProcessMeasure::ForstnerBore { .. } | ProcessMeasure::TwistDrill { .. } | ProcessMeasure::DadoCut { .. } | ProcessMeasure::HorizontalBandCrosscut { .. } | ProcessMeasure::ChainBarCrosscut { .. } | ProcessMeasure::DiamondWireCrosscut { .. } | ProcessMeasure::ColdSawCrosscut { .. } | ProcessMeasure::TableRip { .. } | ProcessMeasure::CircularCrosscut { .. } | ProcessMeasure::SlidingMiter { .. } | ProcessMeasure::ThicknesserPass { .. } | ProcessMeasure::JointerPass { .. } | ProcessMeasure::PocketJigDrill { .. } | ProcessMeasure::WallSawPanel { .. } | ProcessMeasure::PalletizeLayer { .. }) { return Some(step); }
            let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(fixture);
            let cursor = semio_s_artifact_process_process3d_mutations::insert_step_index(fixture, &step, cfg.snapshot.resolved_up_to);
            if matches!(step.measure,ProcessMeasure::SlidingMiter { .. }){
                use semio_s_artifact_process_process3d_inferences::{blocks,evaluate_capability,find_capability,parameter_range_outcomes,sliding_miter_placement_at,sliding_miter_rule_context};
                let origin=step.origin.as_ref()?;let (_,capability)=find_capability(&fixture.workshop,&origin.machine_id,&origin.capability_id)?;
                let angle=capability.parameters.iter().find(|p|p.id=="miterAngle")?.value;
                let (measure,plan)=sliding_miter_placement_at(&scene,cursor,&step.input,step.measure,payload.position,angle).ok()?;
                let mut outcomes=parameter_range_outcomes(capability);outcomes.extend(evaluate_capability(capability,&sliding_miter_rule_context(&plan)));
                step.measure=measure;return (!blocks(&outcomes)).then_some(step);
            }
            if matches!(step.measure, ProcessMeasure::TableRip { .. }) {
                use semio_s_artifact_process_process3d_inferences::{blocks,evaluate_capability,find_capability,parameter_range_outcomes,table_rip_placement_at,table_rip_rule_context};
                let (measure,plan)=table_rip_placement_at(&scene,cursor,&step.input,step.measure,payload.position).ok()?;
                let origin=step.origin.as_ref()?;
                let (_,capability)=find_capability(&fixture.workshop,&origin.machine_id,&origin.capability_id)?;
                let mut outcomes=parameter_range_outcomes(capability);outcomes.extend(evaluate_capability(capability,&table_rip_rule_context(&plan)));
                step.measure=measure;return (!blocks(&outcomes)).then_some(step);
            }
            if matches!(step.measure, ProcessMeasure::ColdSawCrosscut { .. }) {
                use semio_s_artifact_process_process3d_inferences::{blocks,evaluate_capability,find_capability,parameter_range_outcomes,cold_saw_placement_at,cold_saw_rule_context};
                let (measure,plan)=cold_saw_placement_at(&scene,cursor,&step.input,step.measure,payload.position).ok()?;
                let origin=step.origin.as_ref()?;
                let (_,capability)=find_capability(&fixture.workshop,&origin.machine_id,&origin.capability_id)?;
                let mut outcomes=parameter_range_outcomes(capability);outcomes.extend(evaluate_capability(capability,&cold_saw_rule_context(&plan)));
                step.measure=measure;return (!blocks(&outcomes)).then_some(step);
            }
            if matches!(step.measure, ProcessMeasure::DiamondWireCrosscut { .. }) {
                use semio_s_artifact_process_process3d_inferences::{blocks,evaluate_capability,find_capability,parameter_range_outcomes,diamond_wire_placement_at,diamond_wire_rule_context};
                let (measure,plan)=diamond_wire_placement_at(&scene,cursor,&step.input,step.measure,payload.position).ok()?;
                let origin=step.origin.as_ref()?;
                let (_,capability)=find_capability(&fixture.workshop,&origin.machine_id,&origin.capability_id)?;
                let mut outcomes=parameter_range_outcomes(capability);outcomes.extend(evaluate_capability(capability,&diamond_wire_rule_context(&plan)));
                step.measure=measure;return (!blocks(&outcomes)).then_some(step);
            }
            if matches!(step.measure, ProcessMeasure::ColdSawCrosscut { .. }) {
                use semio_s_artifact_process_process3d_inferences::{blocks,evaluate_capability,find_capability,parameter_range_outcomes,cold_saw_placement_at,cold_saw_rule_context};
                let (measure,plan)=cold_saw_placement_at(&scene,cursor,&step.input,step.measure,payload.position).ok()?;
                let origin=step.origin.as_ref()?;
                let (_,capability)=find_capability(&fixture.workshop,&origin.machine_id,&origin.capability_id)?;
                let mut outcomes=parameter_range_outcomes(capability);outcomes.extend(evaluate_capability(capability,&cold_saw_rule_context(&plan)));
                step.measure=measure;return (!blocks(&outcomes)).then_some(step);
            }
            if matches!(step.measure, ProcessMeasure::DiamondWireCrosscut { .. }) {
                use semio_s_artifact_process_process3d_inferences::{blocks,evaluate_capability,find_capability,parameter_range_outcomes,diamond_wire_placement_at,diamond_wire_rule_context};
                let (measure,plan)=diamond_wire_placement_at(&scene,cursor,&step.input,step.measure,payload.position).ok()?;
                let origin=step.origin.as_ref()?;
                let (_,capability)=find_capability(&fixture.workshop,&origin.machine_id,&origin.capability_id)?;
                let mut outcomes=parameter_range_outcomes(capability);outcomes.extend(evaluate_capability(capability,&diamond_wire_rule_context(&plan)));
                step.measure=measure;return (!blocks(&outcomes)).then_some(step);
            }
            if matches!(step.measure, ProcessMeasure::ColdSawCrosscut { .. }) {
                use semio_s_artifact_process_process3d_inferences::{blocks,evaluate_capability,find_capability,parameter_range_outcomes,cold_saw_placement_at,cold_saw_rule_context};
                let (measure,plan)=cold_saw_placement_at(&scene,cursor,&step.input,step.measure,payload.position).ok()?;
                let origin=step.origin.as_ref()?;
                let (_,capability)=find_capability(&fixture.workshop,&origin.machine_id,&origin.capability_id)?;
                let mut outcomes=parameter_range_outcomes(capability);outcomes.extend(evaluate_capability(capability,&cold_saw_rule_context(&plan)));
                step.measure=measure;return (!blocks(&outcomes)).then_some(step);
            }
            if matches!(step.measure, ProcessMeasure::PocketJigDrill { .. }) {
                use semio_s_artifact_process_process3d_inferences::{blocks, pocket_jig_placement_at, pocket_jig_rule_context, evaluate_capability, find_capability, parameter_range_outcomes};
                let (measure, plan) = pocket_jig_placement_at(&scene, cursor, &step.input, step.measure, payload.position).ok()?;
                let origin = step.origin.as_ref()?;
                let (_, capability) = find_capability(&fixture.workshop, &origin.machine_id, &origin.capability_id)?;
                let mut outcomes = parameter_range_outcomes(capability);
                outcomes.extend(evaluate_capability(capability, &pocket_jig_rule_context(&plan)));
                step.measure = measure;
                return (!blocks(&outcomes)).then_some(step);
            }
            if matches!(step.measure, ProcessMeasure::ThicknesserPass { .. } | ProcessMeasure::JointerPass { .. }) {
                use semio_s_artifact_process_process3d_inferences::{blocks, drum_planer_placement_at, drum_planer_rule_context, evaluate_capability, find_capability, parameter_range_outcomes};
                let (measure, plan) = drum_planer_placement_at(&scene, cursor, &step.input, step.measure, payload.position).ok()?;
                let origin = step.origin.as_ref()?;
                let (_, capability) = find_capability(&fixture.workshop, &origin.machine_id, &origin.capability_id)?;
                let mut outcomes = parameter_range_outcomes(capability);
                outcomes.extend(evaluate_capability(capability, &drum_planer_rule_context(&plan)));
                step.measure = measure;
                return (!blocks(&outcomes)).then_some(step);
            }
            if matches!(step.measure, ProcessMeasure::CircularCrosscut { .. }) {
                use semio_s_artifact_process_process3d_inferences::{blocks,evaluate_capability,find_capability,parameter_range_outcomes,circular_crosscut_placement_at,circular_crosscut_rule_context};
                let (measure,plan)=circular_crosscut_placement_at(&scene,cursor,&step.input,step.measure,payload.position).ok()?;
                let origin=step.origin.as_ref()?;
                let (_,capability)=find_capability(&fixture.workshop,&origin.machine_id,&origin.capability_id)?;
                let mut outcomes=parameter_range_outcomes(capability);outcomes.extend(evaluate_capability(capability,&circular_crosscut_rule_context(&plan)));
                step.measure=measure;return (!blocks(&outcomes)).then_some(step);
            }
            if matches!(step.measure, ProcessMeasure::ChainBarCrosscut { .. }) {
                use semio_s_artifact_process_process3d_inferences::{blocks,evaluate_capability,find_capability,parameter_range_outcomes,chain_crosscut_placement_at,chain_crosscut_rule_context};
                let (measure,plan)=chain_crosscut_placement_at(&scene,cursor,&step.input,step.measure,payload.position).ok()?;
                let origin=step.origin.as_ref()?;
                let (_,capability)=find_capability(&fixture.workshop,&origin.machine_id,&origin.capability_id)?;
                let mut outcomes=parameter_range_outcomes(capability);
                outcomes.extend(evaluate_capability(capability,&chain_crosscut_rule_context(&plan)));
                step.measure=measure;
                return (!blocks(&outcomes)).then_some(step);
            }
            if matches!(step.measure, ProcessMeasure::HorizontalBandCrosscut { .. }) {
                use semio_s_artifact_process_process3d_inferences::{blocks,evaluate_capability,find_capability,horizontal_band_placement_at,horizontal_band_rule_context};
                let (measure,plan)=horizontal_band_placement_at(&scene,cursor,&step.input,step.measure,payload.position).ok()?;
                let origin=step.origin.as_ref()?;
                let (_,capability)=find_capability(&fixture.workshop,&origin.machine_id,&origin.capability_id)?;
                step.measure=measure;
                return (!blocks(&evaluate_capability(capability,&horizontal_band_rule_context(&plan)))).then_some(step);
            }
            if matches!(step.measure, ProcessMeasure::DadoCut { .. }) {
                use semio_s_artifact_process_process3d_inferences::{blocks,dado_placement_at,dado_rule_context,evaluate_capability,find_capability};
                let (measure,plan) = dado_placement_at(&scene,cursor,&step.input,step.measure,payload.position).ok()?;
                let origin = step.origin.as_ref()?;
                let (_,capability) = find_capability(&fixture.workshop,&origin.machine_id,&origin.capability_id)?;
                step.measure = measure;
                return (!blocks(&evaluate_capability(capability,&dado_rule_context(&plan)))).then_some(step);
            }
            if matches!(step.measure, ProcessMeasure::WallChaserTwinKerf { .. }) {
                use semio_s_artifact_process_process3d_inferences::{blocks,evaluate_capability,find_capability,parameter_range_outcomes,wall_chaser_placement_at,wall_chaser_rule_context};
                let (measure,plan)=wall_chaser_placement_at(&scene,cursor,&step.input,step.measure,payload.position).ok()?;
                let origin=step.origin.as_ref()?;let (_,capability)=find_capability(&fixture.workshop,&origin.machine_id,&origin.capability_id)?;
                let mut outcomes=parameter_range_outcomes(capability);outcomes.extend(evaluate_capability(capability,&wall_chaser_rule_context(&plan)));
                step.measure=measure;return (!blocks(&outcomes)).then_some(step);
            }
            if matches!(step.measure, ProcessMeasure::BiscuitJoinerSlot { .. }) {
                use semio_s_artifact_process_process3d_inferences::{blocks, evaluate_capability, find_capability, biscuit_joiner_plan_at, biscuit_joiner_rule_context, parameter_range_outcomes};
                let plan = biscuit_joiner_plan_at(&scene, cursor, &step.input, &step.measure).ok()?;
                let origin = step.origin.as_ref()?;
                let (_, capability) = find_capability(&fixture.workshop, &origin.machine_id, &origin.capability_id)?;
                let mut outcomes = parameter_range_outcomes(capability);
                outcomes.extend(evaluate_capability(capability,&biscuit_joiner_rule_context(&plan)));
                return (!blocks(&outcomes)).then_some(step);
            }
            if matches!(step.measure, ProcessMeasure::ForstnerBore { .. }) {
                use semio_s_artifact_process_process3d_inferences::{blocks, evaluate_capability, find_capability, forstner_bore_plan_at, forstner_bore_rule_context, parameter_range_outcomes};
                let plan = forstner_bore_plan_at(&scene, cursor, &step.input, &step.measure).ok()?;
                let origin = step.origin.as_ref()?;
                let (_, capability) = find_capability(&fixture.workshop, &origin.machine_id, &origin.capability_id)?;
                let mut outcomes = parameter_range_outcomes(capability);
                outcomes.extend(evaluate_capability(capability,&forstner_bore_rule_context(&plan)));
                return (!blocks(&outcomes)).then_some(step);
            }
            if matches!(step.measure, ProcessMeasure::TwistDrill { .. }) {
                use semio_s_artifact_process_process3d_inferences::{blocks, evaluate_capability, find_capability, twist_drill_plan_at};
                let plan = twist_drill_plan_at(&scene, cursor, &step.input, &step.measure).ok()?;
                let origin = step.origin.as_ref()?;
                let (_, capability) = find_capability(&fixture.workshop, &origin.machine_id, &origin.capability_id)?;
                return (!blocks(&evaluate_capability(capability, &plan.validation_context()))).then_some(step);
            }
            let result = if matches!(step.measure, ProcessMeasure::AnnularDrill { .. }) {
                semio_s_artifact_process_process3d_inferences::validate_annular_drill_at(&scene, cursor, &step.input, &step.measure)
            } else if matches!(step.measure, ProcessMeasure::AirBend { .. }) {
                semio_s_artifact_process_process3d_inferences::validate_air_bend_at(&scene, cursor, &step.input, &step.measure)
            } else if matches!(step.measure, ProcessMeasure::ShearSheet { .. }) {
                semio_s_artifact_process_process3d_inferences::validate_shear_at(&scene, cursor, &step.input, &step.measure)
            } else if matches!(step.measure, ProcessMeasure::VibrateConcrete { .. }) {
                semio_s_artifact_process_process3d_inferences::validate_vibration_at(&scene, cursor, &step.input, &step.measure)
            } else {
                semio_s_artifact_process_process3d_inferences::validate_tool_change_at(&scene, cursor, &step.input, &step.measure)
            };
            result.ok().map(|_| step)
        });
        let requests: Vec<Process3dConfigMutation> = utility_request_mutation(Some(ctx.view_state()?), cfg.snapshot, "select").into_iter().collect();
        match step {
            Some(step) => world_emit("worldPointerDown", doc, cfg, step, requests),
            None => Ok(Emit::default()),
        }
    }
}
//#endregion 🔖️WorldPointerDown

pub mod world_pointer_move {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "world-pointer-move")]
    pub struct WorldPointerMove {
        #[dsl(coord)]
        pub position: [f64; 3],
    }

    pub fn handle(payload: &WorldPointerMove, _doc: &ArtifactView<'_, Process3dSnapshot>, _cfg: &ConfigView<'_, Process3dConfig>, _ctx: &mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx) -> Result<Emit<Process3dMutation, Process3dConfigMutation>, Fault> {
        validate_position("worldPointerMove", payload.position)?;
        Ok(Emit::default())
    }
}




//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
