//! ➕️ Process 3d play app commands — the generic add-step command.

use semio_s_artifact_process_process3d_inferences::{blocks, evaluate_capability, find_capability, measure_for_capability, outcome_reason, parameter_range_outcomes, validation_context_for_stock};
use semio_s_artifact_process_process3d_model::snapshot::{RuleSeverity};
use semio_s_artifact_process_process3d_mutations::{insert_step_index};
use semio_s_artifact_process_process3d_model::{next_step_id};
use semio_s_artifact_process_process3d_mutations::Process3dMutation;
use semio_s_artifact_process_process3d_config::{Process3dConfig, Process3dConfigMutation};
use semio_s_artifact_process_process3d_model::{snapshot::Process3dSnapshot, snapshot::ProcessMeasure, snapshot::ProcessStep, snapshot::StepOrigin};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};
use crate::{insert_step_emit, validate_position};

pub mod add_step {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "add-step")]
    pub struct AddStep {
        pub machine_id: String,
        pub capability_id: String,
        #[dsl(coord)]
        pub position: Option<[f64; 3]>,
    }

    /// ➕️ Adds the step on the selected piece still free to be processed, else at the end of the document.
    pub fn handle(payload: &AddStep, doc: &ArtifactView<'_, Process3dSnapshot>, cfg: &ConfigView<'_, Process3dConfig>, ctx: &mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx) -> Result<Emit<Process3dMutation, Process3dConfigMutation>, Fault> {
        let input = semio_s_artifact_process_process3d_kit::piece_actions::placement_input(doc.snapshot, &ctx.interaction.ids);
        handle_on(payload, doc, cfg, ctx, input)
    }

    /// ➕️ Adds the step consuming the piece `input`.
    pub fn handle_on(payload: &AddStep, doc: &ArtifactView<'_, Process3dSnapshot>, cfg: &ConfigView<'_, Process3dConfig>, ctx: &mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx, input: String) -> Result<Emit<Process3dMutation, Process3dConfigMutation>, Fault> {
        handle_on_angle(payload,doc,cfg,ctx,input,None)
    }

    pub(crate) fn handle_on_angle(payload:&AddStep,doc:&ArtifactView<'_,Process3dSnapshot>,cfg:&ConfigView<'_,Process3dConfig>,ctx:&mut semio_s_artifact_process_process3d_kit::Process3dDispatchCtx,input:String,angle_override:Option<f64>)->Result<Emit<Process3dMutation,Process3dConfigMutation>,Fault> {
        if let Some(position) = payload.position {
            crate::validate_position("addStep", position)?;
        }
        let fixture = doc.snapshot;
        let locale = ctx.locale();
        let Some((machine, capability)) = find_capability(&fixture.workshop, &payload.machine_id, &payload.capability_id) else {
            return Err(semio_s_artifact_process_process3d_kit::process3d_notice_fault("process3d.capability.missing", &[]));
        };
        if matches!(&capability.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::BlindRivet { .. }) {
            return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("process3d.blind-rivet.bores-required"),
                ctx.labels().requires_rivet_bores.as_str().to_owned()));
        }
        if matches!(&capability.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::SpotWeld { .. }) {
            return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("process3d.spot-weld.contact-required"),
                ctx.labels().requires_weld_contact.as_str().to_owned()));
        }
        if matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::PlungeGroove { .. }) {return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.plunge.required"),ctx.labels().plunge_invalid.as_str().to_owned()));}
        if matches!(&capability.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::RoutedPass { .. } | semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::BandSawCurve { .. } | semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::ThroughProfile { .. }) {
            return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("process3d.route.required"), ctx.labels().route_required.as_str().to_owned()));
        }
        if matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::OrbitalSand { .. }) {return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.orbital.hold-required"),if ctx.labels().is_de(){"Ein ausgewähltes Holzbauteil und angenommene Vakuumspannung angeben."}else{"Choose one timber member and provide assumed vacuum holding."}));}
        if matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::WallSawPanel { .. }) {return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.wall-saw.hold-required"),if ctx.labels().is_de(){"Betonplatte, Schiene und Auflagen angeben."}else{"Choose a concrete panel and author its rail and supports."}));}
        if matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::DiamondPowerCrosscut { .. }) {return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.diamond-power.supports-required"),if ctx.labels().is_de(){"Zwei bestehende Auflagen angeben."}else{"Specify two existing support members."}));}
        if matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::FloorSawCrosscut { .. }) {return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.floor-saw.invalid"),if ctx.labels().is_de(){"Angenommene Radauflagen und Betonplatte angeben."}else{"Provide the concrete slab and assumed wheel supports."}));}
        if matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::RotaryHammerAnchorBore { .. }) {return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.rotary-hammer.invalid"),if ctx.labels().is_de(){"Betonauflage, Absaugung und Bohrpunkt angeben."}else{"Provide slab support, extraction confirmation and a bore datum."}));}
        if matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::CncRouterSlotRoute { .. }) {return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.cnc-router.invalid"),if ctx.labels().is_de() {"Bestätigte Vakuumspannung und Fräsposition angeben."} else {"Provide a confirmed vacuum fixture and routed position."}));}
        if matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::PalletizeLayer { .. }) {return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.palletizer.members-required"),if ctx.labels().is_de(){"Quelle, Auflage, Palette und Nutzlast angeben."}else{"Choose a layer, pickup bed, pallet and payload mass."}));}
        let wall_chaser = matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::WallChaserTwinKerf { .. });
        if wall_chaser && payload.position.is_none() {return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.wall-chaser.invalid"),ctx.labels().wall_chaser_pick.as_str().to_owned()));}
        let biscuit = matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::BiscuitJoinerSlot { .. });
        if biscuit && payload.position.is_none() {
            return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.biscuit-joiner.invalid"),ctx.labels().biscuit_pick.as_str().to_owned()));
        }
        let forstner = matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::ForstnerBore { .. });
        if forstner && payload.position.is_none() {
            return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.forstner-bore.invalid"),ctx.labels().forstner_pick.as_str().to_owned()));
        }
        if matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::AngleGrinderParting { .. }) {return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.grinder.clamp-required"),if ctx.labels().is_de(){"Virtuelle Spannung bestätigen."}else{"Confirm the virtual clamp."}));}
        if matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::CuringCompoundSpray { .. }) {return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.curing-compound.invalid"),if ctx.labels().is_de(){"Frischbeton wählen, die bereite Oberfläche bestätigen und eine passende Sprühbahn wählen."}else{"Select fresh concrete, confirm the ready surface and choose a spray path that fits."}));}
        if matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::PillarCounterbore { .. }) {return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.counterbore.fixture-required"),if ctx.labels().is_de(){"Tisch und Spannung angeben."}else{"Specify the table and clamp."}));}
        if matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::HollowChiselMortise { .. }) {return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.mortiser.fixture-required"),if ctx.labels().is_de(){"Virtuellen Tisch, Anschlag und Spannung angeben."}else{"Specify the virtual table, fence and clamp."}));}
        if matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::NailGunContact { .. }) {return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.nail-gun.fixture-required"),if ctx.labels().is_de(){"Unterlage, Auflagen und Auslösung angeben."}else{"Specify backing, fixtures and trigger."}));}
        if matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::ScrewGunDrive { .. }) {return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.screw-gun.fixture-required"),if ctx.labels().is_de(){"Virtuellen Tisch und Spannung angeben."}else{"Specify the virtual table and clamp."}));}
        let twist = matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::TwistDrill { .. });
        let dado = matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::DadoCut { .. });
        let horizontal_band = matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::HorizontalBandCrosscut { .. });
        let chain = matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::ChainBarCrosscut { .. });
        let cold_saw = matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::ColdSawCrosscut { .. });
        let circular = matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::CircularCrosscut { .. });
        let pocket_jig = matches!(&capability.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::PocketJigDrill { .. });
        if pocket_jig && payload.position.is_none() { return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("process3d.pocket-jig.pick-required"), ctx.labels().pocket_jig_pick.as_str().to_owned())); }
        let planer = matches!(&capability.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::ThicknesserPass { .. }
            | semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::JointerPass { .. });
        if planer && payload.position.is_none() {
            return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("process3d.drum-planer.pick-required"), ctx.labels().planer_pick.as_str().to_owned()));
        }
        let miter=matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::SlidingMiter { .. });
        if miter && payload.position.is_none(){return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.sliding-miter.station-required"),ctx.labels().sliding_miter_pick.as_str().to_owned()));}
        if circular && payload.position.is_none() {return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.circular-crosscut.station-required"),ctx.labels().circular_pick.as_str().to_owned()));}
        if cold_saw && payload.position.is_none() {return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.cold-saw.station-required"),ctx.labels().cold_saw_pick.as_str().to_owned()));}
        let wire = matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::DiamondWireCrosscut { .. });
        let rip = matches!(&capability.recipe,semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::TableRip { .. });
        if rip && payload.position.is_none() {return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.table-rip.station-required"),ctx.labels().table_rip_pick.as_str().to_owned()));}
        if wire && payload.position.is_none() {return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.wire.station-required"),ctx.labels().wire_pick.as_str().to_owned()));}
        if chain && payload.position.is_none() {return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.chain.station-required"),ctx.labels().chain_pick.as_str().to_owned()));}
        if horizontal_band && payload.position.is_none() { return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.band.station-required"),ctx.labels().horizontal_band_pick.as_str().to_owned())); }
        if dado && payload.position.is_none() {
            return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.dado.fence-required"),ctx.labels().requires_dado_fence.as_str().to_owned()));
        }
        if twist && payload.position.is_none() {
            return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.twist-drill.entry-required"),ctx.labels().requires_twist_entry.as_str().to_owned()));
        }
        if !wall_chaser && !biscuit && !forstner && !twist && !dado && !horizontal_band && !chain && !wire && !cold_saw && !rip && !circular && !planer && !pocket_jig && !miter && !matches!(&fixture.stock_payload.solid, semio_s_artifact_process_process3d_model::snapshot::WorkingSolid::ImportedMesh { .. }) {
            let stock_limit = |message| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("process3d.capability.stock-limit"), message);
            let mut context = validation_context_for_stock(&fixture.stock_payload).ok_or_else(|| stock_limit(ctx.labels().no_valid_stock.as_str().to_owned()))?;
            if let Some(position) = payload.position {
                context = context.with_world_placement(&fixture.stock_payload.pose, position);
            }
            let mut outcomes = parameter_range_outcomes(capability);
            outcomes.retain(|outcome| outcome.rule_id != "countersinkBoreProof");
            outcomes.extend(evaluate_capability(capability, &context));
            if blocks(&outcomes) {
                outcomes.retain(|outcome| outcome.severity == RuleSeverity::Error);
                return Err(stock_limit(outcome_reason(&outcomes, locale)));
            }
        }
        let (machine, capability) = (machine.clone(), capability.clone());
            if matches!(&capability.recipe, semio_s_artifact_process_process3d_model::snapshot::MeasureRecipe::WetCure { .. }) && !fixture.stock_payload.material.is_some_and(|material| material.is_concrete()) { return Ok(Emit::default()); }
        let measure = measure_for_capability(&capability, payload.position);
        if !semio_s_artifact_process_process3d_inferences::wet_cure_covers_stock(&fixture.stock_payload, &measure) {
            let message = semio_s_artifact_process_process3d_model::snapshot::CatalogText::new("The blanket must cover aligned concrete stock.", "Die Matte muss den ausgerichteten Beton vollständig abdecken.");
            return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("process3d.capability.coverage"), message.resolve(locale).to_owned()));
        }
        let origin = StepOrigin { machine_id: machine.id, capability_id: capability.id.clone() };
        let mut step = ProcessStep { id: next_step_id(doc.operation()?, "0")?, label: capability.label.resolve(locale).to_owned(), input, enabled: true, origin: Some(origin), measure };
        if miter {
            let angle=angle_override.or_else(||capability.parameters.iter().find(|p|p.id=="miterAngle").map(|p|p.value)).ok_or_else(||Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.sliding-miter.angle-required"),ctx.labels().sliding_miter_invalid.as_str().to_owned()))?;
            let scene=semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(fixture);
            let cursor=insert_step_index(fixture,&step,cfg.snapshot.resolved_up_to);
            let position=payload.position.expect("sliding miter requires a station");
            let (measure,plan)=semio_s_artifact_process_process3d_inferences::sliding_miter_placement_at(&scene,cursor,&step.input,step.measure,position,angle).map_err(|error|Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.sliding-miter.invalid"),error.to_string()))?;
            let context=semio_s_artifact_process_process3d_inferences::sliding_miter_rule_context(&plan);let mut outcomes=parameter_range_outcomes(&capability);outcomes.extend(evaluate_capability(&capability,&context));
            if blocks(&outcomes){outcomes.retain(|outcome|outcome.severity==RuleSeverity::Error);return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.sliding-miter.stock-limit"),outcome_reason(&outcomes,locale)));}
            step.measure=measure;
        }
        if rip {
            let scene=semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(fixture);
            let cursor=insert_step_index(fixture,&step,cfg.snapshot.resolved_up_to);
            let position=payload.position.expect("table rip requires a station");
            let (measure,plan)=semio_s_artifact_process_process3d_inferences::table_rip_placement_at(&scene,cursor,&step.input,step.measure,position)
                .map_err(|error|Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.table-rip.invalid"),error.to_string()))?;
            let context=semio_s_artifact_process_process3d_inferences::table_rip_rule_context(&plan);
            let mut outcomes=parameter_range_outcomes(&capability);outcomes.extend(evaluate_capability(&capability,&context));
            if blocks(&outcomes) {
                outcomes.retain(|outcome|outcome.severity==RuleSeverity::Error);
                return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.table-rip.stock-limit"),outcome_reason(&outcomes,locale)));
            }
            step.measure=measure;
        }
        if cold_saw {
            let scene=semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(fixture);
            let cursor=insert_step_index(fixture,&step,cfg.snapshot.resolved_up_to);
            let position=payload.position.expect("cold saw requires a station");
            let (measure,plan)=semio_s_artifact_process_process3d_inferences::cold_saw_placement_at(&scene,cursor,&step.input,step.measure,position)
                .map_err(|error|Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.cold-saw.invalid"),error.to_string()))?;
            let context=semio_s_artifact_process_process3d_inferences::cold_saw_rule_context(&plan);
            let mut outcomes=parameter_range_outcomes(&capability);outcomes.extend(evaluate_capability(&capability,&context));
            if blocks(&outcomes) {
                outcomes.retain(|outcome|outcome.severity==RuleSeverity::Error);
                return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.cold-saw.stock-limit"),outcome_reason(&outcomes,locale)));
            }
            step.measure=measure;
        }
        if wire {
            let scene=semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(fixture);
            let cursor=insert_step_index(fixture,&step,cfg.snapshot.resolved_up_to);
            let position=payload.position.expect("wire crosscut requires a station");
            let (measure,plan)=semio_s_artifact_process_process3d_inferences::diamond_wire_placement_at(&scene,cursor,&step.input,step.measure,position)
                .map_err(|error|Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.wire.invalid"),error.to_string()))?;
            let context=semio_s_artifact_process_process3d_inferences::diamond_wire_rule_context(&plan);
            let mut outcomes=parameter_range_outcomes(&capability);outcomes.extend(evaluate_capability(&capability,&context));
            if blocks(&outcomes) {
                outcomes.retain(|outcome|outcome.severity==RuleSeverity::Error);
                return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.wire.stock-limit"),outcome_reason(&outcomes,locale)));
            }
            step.measure=measure;
        }
        if cold_saw {
            let scene=semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(fixture);
            let cursor=insert_step_index(fixture,&step,cfg.snapshot.resolved_up_to);
            let position=payload.position.expect("cold saw requires a station");
            let (measure,plan)=semio_s_artifact_process_process3d_inferences::cold_saw_placement_at(&scene,cursor,&step.input,step.measure,position)
                .map_err(|error|Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.cold-saw.invalid"),error.to_string()))?;
            let context=semio_s_artifact_process_process3d_inferences::cold_saw_rule_context(&plan);
            let mut outcomes=parameter_range_outcomes(&capability);outcomes.extend(evaluate_capability(&capability,&context));
            if blocks(&outcomes) {
                outcomes.retain(|outcome|outcome.severity==RuleSeverity::Error);
                return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.cold-saw.stock-limit"),outcome_reason(&outcomes,locale)));
            }
            step.measure=measure;
        }
        if wire {
            let scene=semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(fixture);
            let cursor=insert_step_index(fixture,&step,cfg.snapshot.resolved_up_to);
            let position=payload.position.expect("wire crosscut requires a station");
            let (measure,plan)=semio_s_artifact_process_process3d_inferences::diamond_wire_placement_at(&scene,cursor,&step.input,step.measure,position)
                .map_err(|error|Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.wire.invalid"),error.to_string()))?;
            let context=semio_s_artifact_process_process3d_inferences::diamond_wire_rule_context(&plan);
            let mut outcomes=parameter_range_outcomes(&capability);outcomes.extend(evaluate_capability(&capability,&context));
            if blocks(&outcomes) {
                outcomes.retain(|outcome|outcome.severity==RuleSeverity::Error);
                return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.wire.stock-limit"),outcome_reason(&outcomes,locale)));
            }
            step.measure=measure;
        }
        if cold_saw {
            let scene=semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(fixture);
            let cursor=insert_step_index(fixture,&step,cfg.snapshot.resolved_up_to);
            let position=payload.position.expect("cold saw requires a station");
            let (measure,plan)=semio_s_artifact_process_process3d_inferences::cold_saw_placement_at(&scene,cursor,&step.input,step.measure,position)
                .map_err(|error|Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.cold-saw.invalid"),error.to_string()))?;
            let context=semio_s_artifact_process_process3d_inferences::cold_saw_rule_context(&plan);
            let mut outcomes=parameter_range_outcomes(&capability);outcomes.extend(evaluate_capability(&capability,&context));
            if blocks(&outcomes) {
                outcomes.retain(|outcome|outcome.severity==RuleSeverity::Error);
                return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.cold-saw.stock-limit"),outcome_reason(&outcomes,locale)));
            }
            step.measure=measure;
        }
        if pocket_jig {
            let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(fixture);
            let cursor = insert_step_index(fixture, &step, cfg.snapshot.resolved_up_to);
            let position = payload.position.expect("pocket jig requires a top-face pick");
            let (measure, plan) = semio_s_artifact_process_process3d_inferences::pocket_jig_placement_at(&scene, cursor, &step.input, step.measure, position)
                .map_err(|error| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("process3d.pocket-jig.invalid"), error.to_string()))?;
            let context = semio_s_artifact_process_process3d_inferences::pocket_jig_rule_context(&plan);
            let mut outcomes = parameter_range_outcomes(&capability);
            outcomes.extend(evaluate_capability(&capability, &context));
            if blocks(&outcomes) {
                outcomes.retain(|outcome| outcome.severity == RuleSeverity::Error);
                return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("process3d.pocket-jig.stock-limit"), outcome_reason(&outcomes, locale)));
            }
            step.measure = measure;
        }
        if planer {
            let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(fixture);
            let cursor = insert_step_index(fixture, &step, cfg.snapshot.resolved_up_to);
            let position = payload.position.expect("planer requires a top-face pick");
            let (measure, plan) = semio_s_artifact_process_process3d_inferences::drum_planer_placement_at(&scene, cursor, &step.input, step.measure, position)
                .map_err(|error| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("process3d.drum-planer.invalid"), error.to_string()))?;
            let context = semio_s_artifact_process_process3d_inferences::drum_planer_rule_context(&plan);
            let mut outcomes = parameter_range_outcomes(&capability);
            outcomes.extend(evaluate_capability(&capability, &context));
            if blocks(&outcomes) {
                outcomes.retain(|outcome| outcome.severity == RuleSeverity::Error);
                return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("process3d.drum-planer.stock-limit"), outcome_reason(&outcomes, locale)));
            }
            step.measure = measure;
        }
        if circular {
            let scene=semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(fixture);
            let cursor=insert_step_index(fixture,&step,cfg.snapshot.resolved_up_to);
            let position=payload.position.expect("circular crosscut requires a station");
            let (measure,plan)=semio_s_artifact_process_process3d_inferences::circular_crosscut_placement_at(&scene,cursor,&step.input,step.measure,position)
                .map_err(|error|Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.circular-crosscut.invalid"),error.to_string()))?;
            let context=semio_s_artifact_process_process3d_inferences::circular_crosscut_rule_context(&plan);
            let mut outcomes=parameter_range_outcomes(&capability);outcomes.extend(evaluate_capability(&capability,&context));
            if blocks(&outcomes) {
                outcomes.retain(|outcome|outcome.severity==RuleSeverity::Error);
                return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.circular-crosscut.stock-limit"),outcome_reason(&outcomes,locale)));
            }
            step.measure=measure;
        }
        if chain {
            let scene=semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(fixture);
            let cursor=insert_step_index(fixture,&step,cfg.snapshot.resolved_up_to);
            let position=payload.position.expect("chain crosscut requires a station");
            let (measure,plan)=semio_s_artifact_process_process3d_inferences::chain_crosscut_placement_at(&scene,cursor,&step.input,step.measure,position)
                .map_err(|error|Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.chain.invalid"),error.to_string()))?;
            let context=semio_s_artifact_process_process3d_inferences::chain_crosscut_rule_context(&plan);
            let mut outcomes=parameter_range_outcomes(&capability);
            outcomes.extend(evaluate_capability(&capability,&context));
            if blocks(&outcomes) {
                outcomes.retain(|outcome|outcome.severity==RuleSeverity::Error);
                return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.chain.stock-limit"),outcome_reason(&outcomes,locale)));
            }
            step.measure=measure;
        }
        if horizontal_band {
            let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(fixture);
            let cursor = insert_step_index(fixture,&step,cfg.snapshot.resolved_up_to);
            let position = payload.position.expect("horizontal band requires a station");
            let (measure,plan) = semio_s_artifact_process_process3d_inferences::horizontal_band_placement_at(&scene,cursor,&step.input,step.measure,position)
                .map_err(|error| Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.band.invalid"),error.to_string()))?;
            let context=semio_s_artifact_process_process3d_inferences::horizontal_band_rule_context(&plan);
            let mut outcomes=parameter_range_outcomes(&capability);
            outcomes.extend(evaluate_capability(&capability,&context));
            if blocks(&outcomes) {
                outcomes.retain(|outcome|outcome.severity==RuleSeverity::Error);
                return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.band.stock-limit"),outcome_reason(&outcomes,locale)));
            }
            step.measure=measure;
        }
        if dado {
            let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(fixture);
            let cursor = insert_step_index(fixture,&step,cfg.snapshot.resolved_up_to);
            let position = payload.position.expect("dado requires a fence pick");
            if blocks(&parameter_range_outcomes(&capability)) {
                return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.dado.parameters"),ctx.labels().placement_blocked.as_str().to_owned()));
            }
            let (measure,plan) = semio_s_artifact_process_process3d_inferences::dado_placement_at(&scene,cursor,&step.input,step.measure,position)
                .map_err(|error| Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.dado.invalid"),error.to_string()))?;
            let context = semio_s_artifact_process_process3d_inferences::dado_rule_context(&plan);
            let mut outcomes = evaluate_capability(&capability,&context);
            if blocks(&outcomes) {
                outcomes.retain(|outcome| outcome.severity==RuleSeverity::Error);
                return Err(Fault::new(semio_plugin::FaultOrigin::App,semio_plugin::FaultCode::new("process3d.dado.stock-limit"),outcome_reason(&outcomes,locale)));
            }
            step.measure = measure;
        }
        if wall_chaser {
            let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(fixture);
            let cursor = insert_step_index(fixture,&step,cfg.snapshot.resolved_up_to);
            let (measure,plan) = semio_s_artifact_process_process3d_inferences::wall_chaser_placement_at(&scene,cursor,&step.input,step.measure.clone(),payload.position.unwrap())
                .map_err(|_| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("process3d.wall-chaser.invalid"), ctx.labels().wall_chaser_pick.as_str().to_owned()))?;
            step.measure=measure;
            let mut outcomes = parameter_range_outcomes(&capability);
            outcomes.extend(evaluate_capability(&capability, &semio_s_artifact_process_process3d_inferences::wall_chaser_rule_context(&plan)));
            if blocks(&outcomes) {
                outcomes.retain(|outcome| outcome.severity == RuleSeverity::Error);
                return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("process3d.capability.stock-limit"), outcome_reason(&outcomes, locale)));
            }
        }
        if biscuit {
            let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(fixture);
            let cursor = insert_step_index(fixture,&step,cfg.snapshot.resolved_up_to);
            let plan = semio_s_artifact_process_process3d_inferences::biscuit_joiner_plan_at(&scene, cursor, &step.input, &step.measure)
                .map_err(|_| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("process3d.biscuit-joiner.invalid"), ctx.labels().biscuit_pick.as_str().to_owned()))?;
            let mut outcomes = parameter_range_outcomes(&capability);
            outcomes.extend(evaluate_capability(&capability, &semio_s_artifact_process_process3d_inferences::biscuit_joiner_rule_context(&plan)));
            if blocks(&outcomes) {
                outcomes.retain(|outcome| outcome.severity == RuleSeverity::Error);
                return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("process3d.capability.stock-limit"), outcome_reason(&outcomes, locale)));
            }
        }
        if forstner {
            let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(fixture);
            let cursor = insert_step_index(fixture,&step,cfg.snapshot.resolved_up_to);
            let plan = semio_s_artifact_process_process3d_inferences::forstner_bore_plan_at(&scene, cursor, &step.input, &step.measure)
                .map_err(|_| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("process3d.forstner-bore.invalid"), ctx.labels().forstner_pick.as_str().to_owned()))?;
            let mut outcomes = parameter_range_outcomes(&capability);
            outcomes.extend(evaluate_capability(&capability, &semio_s_artifact_process_process3d_inferences::forstner_bore_rule_context(&plan)));
            if blocks(&outcomes) {
                outcomes.retain(|outcome| outcome.severity == RuleSeverity::Error);
                return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("process3d.capability.stock-limit"), outcome_reason(&outcomes, locale)));
            }
        }
        if twist {
            let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(fixture);
            let cursor = insert_step_index(fixture,&step,cfg.snapshot.resolved_up_to);
            let plan = semio_s_artifact_process_process3d_inferences::twist_drill_plan_at(&scene, cursor, &step.input, &step.measure)
                .map_err(|error| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("process3d.twist-drill.invalid"), error.to_string()))?;
            let mut outcomes = parameter_range_outcomes(&capability);
            outcomes.extend(evaluate_capability(&capability, &plan.validation_context()));
            if blocks(&outcomes) {
                outcomes.retain(|outcome| outcome.severity == RuleSeverity::Error);
                return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("process3d.capability.stock-limit"), outcome_reason(&outcomes, locale)));
            }
        }
        if matches!(step.measure, ProcessMeasure::AnnularDrill { .. }) {
            let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(fixture);
            let cursor = insert_step_index(fixture, &step, cfg.snapshot.resolved_up_to);
            semio_s_artifact_process_process3d_inferences::validate_annular_drill_at(&scene, cursor, &step.input, &step.measure)
                .map_err(|error| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("process3d.annular-drill.invalid"), error.to_string()))?;
        }
        if matches!(step.measure, ProcessMeasure::AirBend { .. }) {
            let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(fixture);
            let cursor = insert_step_index(fixture, &step, cfg.snapshot.resolved_up_to);
            semio_s_artifact_process_process3d_inferences::validate_air_bend_at(&scene, cursor, &step.input, &step.measure).map_err(|error| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("process3d.air-bend.invalid"), error.to_string()))?;
        }
        if matches!(step.measure, ProcessMeasure::ShearSheet { .. }) {
            let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(fixture);
            let cursor = insert_step_index(fixture, &step, cfg.snapshot.resolved_up_to);
            semio_s_artifact_process_process3d_inferences::validate_shear_at(&scene, cursor, &step.input, &step.measure).map_err(|error| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("process3d.shear.invalid"), error.to_string()))?;
        }
        if matches!(step.measure, ProcessMeasure::VibrateConcrete { .. }) {
            let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(fixture);
            let cursor = insert_step_index(fixture, &step, cfg.snapshot.resolved_up_to);
            semio_s_artifact_process_process3d_inferences::validate_vibration_at(&scene, cursor, &step.input, &step.measure).map_err(|error| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("process3d.vibration.invalid"), error.to_string()))?;
        }
        if matches!(step.measure, ProcessMeasure::ToolChange { .. }) {
            let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(fixture);
            let cursor = insert_step_index(fixture, &step, cfg.snapshot.resolved_up_to);
            semio_s_artifact_process_process3d_inferences::validate_tool_change_at(&scene, cursor, &step.input, &step.measure).map_err(|error| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("process3d.tool-change.contact"), error.to_string()))?;
        }
        if matches!(step.measure, ProcessMeasure::Countersink { .. }) {
            let scene = semio_s_artifact_process_process3d_model::snapshot::process_working_scene_from_snapshot(fixture);
            let cursor = insert_step_index(fixture, &step, cfg.snapshot.resolved_up_to);
            semio_s_artifact_process_process3d_inferences::validate_countersink_at(&scene, cursor, &step.input, &step.measure).map_err(|error| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("process3d.countersink.bore"), error.to_string()))?;
        }
        insert_step_emit(fixture, cfg.snapshot, step)
    }
}
