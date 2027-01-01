use super::*;
use semio_ui_locale::Locale;
use semio_ui_locale::Terminology;
use semio_framework_artifact_reference::io::text::artifact_reference::ArtifactReferenceText;
use semio_framework_tool_run::{ToolRunId, ToolRunProgress, ToolRunStepRing, ToolRunTick};

const RUN_SCHEMA: &str = include_str!("../../../✏️editor/🧵️simulation-session/🔣️.json");
include!("📋️support.rs");



//#region 🦶️RunJob
#[test]
fn imported_air_design_with_missing_schedule_is_refused_before_numerical_work() {
    let mut document: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🌬️central-air/🔣️.json")).unwrap();
    document["model"]["air_system_designs"][0]["availability_schedule_id"] = serde_json::json!(4_000_000_000u32);
    let snapshot: EnergyModelSnapshot = semio_framework_pack_json::from_json_str(&document.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("import accepts structurally valid design");
    let mut job = RunFixture::new(identity(), Arc::new(snapshot), SimulationConfig::default());
    let run = drive(&mut job, semio_framework_job::INTERACTIVE_LANE_FUEL);
    assert_eq!(run.settled, Stepped::Fault);
    assert!(reason_ids(&run.ticks).contains(&"airDesignInvalid"));
    for progress in run.ticks.iter().filter_map(|tick| tick.progress.as_ref()) {
        assert_eq!(counter_value(progress, EnergySimulationRunCounter::WarmupTimesteps), 0);
        assert_eq!(counter_value(progress, EnergySimulationRunCounter::RunTimesteps), 0);
    }
    close(&mut job);
}

#[test]
fn the_pause_step_fuel_unit_is_one_computed_timestep() {
    let fixture = fixture();
    let (snapshot, template) = scenario();
    let mut job = RunFixture::new(identity(), snapshot, template);
    let run = drive(&mut job, number(&fixture["fuel"]["fuelPerStep"]));
    assert_eq!(run.settled, Stepped::Complete, "the run completes");
    let (before, last) = run.ticks.split_at(run.ticks.len() - 1);
    let preparing: Vec<_> = before.iter().filter(|tick| tick.progress.as_ref().expect("preparing progress").completed == 0).collect();
    assert!(!preparing.is_empty(), "original input identity publishes progress before numerical timesteps");
    for tick in preparing {
        let progress = tick.progress.as_ref().unwrap();
        assert_eq!(progress.stage, EnergySimulationRunStage::Prepare.index());
        assert!(progress.total.is_none());
        assert!(progress.counters.iter().any(|entry| entry.counter == EnergySimulationRunCounter::InputIdentityBytes.index() && entry.value > 0));
    }
    let before: Vec<_> = before.iter().filter(|tick| tick.progress.as_ref().unwrap().completed > 0).collect();
    assert_eq!(before.len() as u64, number(&fixture["fuel"]["ticksBeforeSettle"]));
    let mut completed = 0;
    for tick in before {
        let progress = tick.progress.as_ref().expect("every tick carries progress");
        assert_eq!(progress.completed, completed + number(&fixture["fuel"]["completedAdvancePerTick"]), "one fuel unit advanced exactly one timestep");
        assert_eq!(progress.state, ToolRunState::Running);
        completed = progress.completed;
    }
    let settled = last[0].progress.as_ref().expect("the settling tick carries progress");
    assert_eq!(settled.completed - completed, number(&fixture["fuel"]["settledTickCompletedAdvance"]));
    assert_eq!(settled.state.as_str(), fixture["run"]["finalState"]);
    assert_eq!(EnergySimulationRunStage::ALL[usize::from(settled.stage)].id(), fixture["run"]["finalStage"]);
    let counter = |counter: EnergySimulationRunCounter| settled.counters.iter().find(|entry| entry.counter == counter.index()).map(|entry| entry.value);
    assert_eq!(counter(EnergySimulationRunCounter::WarmupTimesteps), Some(number(&fixture["run"]["warmupTimesteps"])));
    assert_eq!(counter(EnergySimulationRunCounter::RunTimesteps), Some(number(&fixture["run"]["runTimesteps"])));
    let tiers: Vec<&str> = fixture["run"]["tiers"].as_array().unwrap().iter().map(|tier| tier.as_str().unwrap()).collect();
    assert_eq!(counter(EnergySimulationRunCounter::TiersPublished), Some(tiers.len() as u64));
    assert_eq!(reason_ids(&run.ticks), tiers, "every quality tier publishes exactly once, in order");
    let mut visited: Vec<&str> = run.ticks.iter().map(|tick| EnergySimulationRunStage::ALL[usize::from(tick.progress.as_ref().unwrap().stage)].id()).collect();
    visited.dedup();
    assert_eq!(visited, fixture["run"]["stagesVisited"].as_array().unwrap().iter().map(|stage| stage.as_str().unwrap()).collect::<Vec<_>>());
    assert!(run.calls as u64 > number(&fixture["fuel"]["ticksBeforeSettle"]), "preparation and finalization yield without a tick");
    assert_eq!(run.settled, Stepped::Complete);
    close(&mut job);
}

/// 🔮️ The streamed run must agree with the caller-driven `EnergyBatchRun` — the exact engine path the
/// ANSI/ASHRAE 140 EnergyPlus comparison (`🧪️tests/🏛️simulate-bestest-energyplus`) validates.
#[test]
fn run_job_results_and_final_readout_agree_with_the_batch_engine_oracle() {
    let (snapshot, template) = scenario();
    let model = plain_model(&snapshot);
    let config = simulation_config_for(&template, &model);
    let oracle = crate::sim::testing::run_preborn(model, config).expect("batch engine run");
    let mut job = RunFixture::new(identity(), snapshot, template);
    let run = drive(&mut job, semio_framework_job::INTERACTIVE_LANE_FUEL);
    assert_eq!(run.settled, Stepped::Complete, "the streamed run completes");
    let results = job.numerical.as_mut().expect("numerical owner").take_results().expect("streamed results");
    assert_eq!(results.ledger, oracle.ledger);
    assert_eq!(results.summaries, oracle.summaries);
    assert_eq!(results.time_series, oracle.time_series);
    assert_eq!(results.run_metadata.timesteps, oracle.run_metadata.timesteps);
    let final_step = run.ticks.iter().flat_map(|tick| tick.steps.iter()).find(|step| step.reason == EnergySimulationRunReason::Final.code()).expect("final tier step");
    let ToolRunStepArg::Float(kwh) = final_step.args[0] else { panic!("the final readout is a kWh float") };
    let oracle_kwh = job.numerical.as_ref().unwrap().cursor().facility_electricity_kwh;
    assert!((kwh - (oracle_kwh * 1_000.0).round() / 1_000.0).abs() < 1e-9, "the final step reports the facility electricity meter");
    assert_eq!(final_step.args[1], ToolRunStepArg::Unsigned(u64::from(oracle.run_metadata.timesteps)));
    close(&mut job);
}

#[test]
fn closing_during_input_capture_retires_the_whole_session() {
    let (snapshot, template) = scenario();
    let mut job = RunFixture::new(identity(), snapshot, template);
    for _ in 0..2_000 {
        if job.capturing_original_input() {
            break;
        }
        let deadline = semio_framework_job::default_now_us().unwrap() + semio_framework_job::INTERACTIVE_LANE_WALL_US * 4;
        assert!(matches!(step_once(&mut job, 64, deadline), Stepped::Yield | Stepped::Tick(_)));
    }
    assert!(job.capturing_original_input());
    job.cancel();
    close(&mut job);
}

#[test]
fn cancellation_mid_run_settles_cancelled_and_close_retires_every_owner() {
    let (snapshot, template) = scenario();
    let mut job = RunFixture::new(identity(), snapshot, template);
    let mut ticks = 0;
    let deadline = |now: u64| now + semio_framework_job::INTERACTIVE_LANE_WALL_US * 4;
    while ticks < 3 {
        match step_once(&mut job, 1, deadline(semio_framework_job::default_now_us().expect("clock"))) {
            Stepped::Tick(_) => ticks += 1,
            Stepped::Yield => {}
            _ => panic!("the run settled before it could be cancelled"),
        }
    }
    assert!(job.numerical.is_some(), "the run is simulating");
    job.cancel();
    assert_eq!(step_once(&mut job, 1, deadline(semio_framework_job::default_now_us().expect("clock"))), Stepped::Cancelled);
    close(&mut job);
}

#[test]
fn a_model_beyond_numerical_admission_publishes_a_danger_step_before_the_fault() {
    let (_, template) = scenario();
    let mut model = crate::examples::bestest_600::model();
    model.zones.clear();
    let mut job = RunFixture::new(identity(), document(&model), SimulationConfig { warmup_days: 0, ..template });
    let run = drive(&mut job, 1);
    assert_eq!(run.settled, Stepped::Fault, "an unsimulatable model faults the run");
    let last = run.ticks.last().expect("the refusal travels in a tick before the fault");
    let step = last.steps.last().expect("danger step");
    assert_eq!(step.kind, ToolRunStepKind::Danger);
    assert_eq!(EnergySimulationRunReason::from_code(step.reason), Some(EnergySimulationRunReason::ModelRefused(crate::model::ModelRule::NoZones)));
    close(&mut job);
}
//#endregion 🦶️RunJob


//#region 🧱️SurfacePayload
#[test]
fn the_run_refreshes_exactly_the_three_d_model_and_simulation_window_bodies() {
    let schema: serde_json::Value = serde_json::from_str(RUN_SCHEMA).unwrap();
    let declared: Vec<String> = schema["x-semio-toolRun"]["windows"].as_array().expect("the schema declares the refreshed windows").iter().map(|id| id.as_str().unwrap().to_string()).collect();
    assert_eq!(energy_simulation_run_definition().windows, declared, "the run definition mirrors its own source of record");
    assert_eq!(declared, vec![ENERGY_MODEL_3D_WINDOW_KIND_ID.to_string(), ENERGY_SIMULATION_WINDOW_KIND_ID.to_string(), ENERGY_RESULTS_WINDOW_KIND_ID.to_string()]);
}

#[test]
fn the_completing_publication_carries_the_surface_index_and_the_result_ledger() {
    let (snapshot, template) = scenario();
    let surfaces = snapshot.model.read().surfaces.len() + snapshot.model.read().fenestrations.len();
    let mut job = RunFixture::new(identity(), snapshot, template);
    let run = drive(&mut job, semio_framework_job::INTERACTIVE_LANE_FUEL);
    assert_eq!(run.settled, Stepped::Complete, "the streamed run completes");

    let mut publication = Vec::new();
    let mut complete = Vec::new();
    for tick in run.ticks.iter().filter(|tick| tick.payload.is_some()) {
        let chunk = tick.payload.as_deref().expect("payload");
        match tick.payload_update {
            Some(semio_framework_tool_run::ToolRunPayloadUpdate::Range { offset, final_chunk, .. }) => {
                if offset == 0 {
                    publication.clear();
                }
                publication.extend_from_slice(chunk);
                if final_chunk {
                    complete = publication.clone();
                }
            }
            _ => complete = chunk.to_vec(),
        }
    }
    assert_eq!(&complete[0..4], b"ESF2", "the wire carries its own magic");
    let count = u32::from_le_bytes(complete[4..8].try_into().unwrap()) as usize + u32::from_le_bytes(complete[8..12].try_into().unwrap()) as usize;
    assert_eq!(count, surfaces, "one row per opaque surface and per fenestration");
    let ledger = &complete[76 + count * 24..];
    let figures = crate::results::ledger::LedgerFigures::read(&ledger).expect("the ledger follows the surface index");
    assert_eq!(figures.hours_filled, figures.hours, "the completing publication covers the whole run");

    let results = job.numerical.as_mut().expect("numerical owner").take_results().expect("streamed results");
    assert_eq!(results.figures().expect("the run's own ledger"), figures, "the completing publication carries the run's figures");
    close(&mut job);
}

//#endregion 🧱️SurfacePayload

/// 🪪️ Original paid canonical bytes publish monotone activity with unknown total and untouched timestep units.
#[test]
fn input_identity_progress_matches_neutral_bytes_unknown_total_and_original_counter(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../../../../../../../🔨️modules/⚡️simulation/⚙️engine/🧪️sim/🪪️input-identity/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let mut cursor=EnergyRunCursor::new();let mut writer=ToolRunTickWriter::new(identity());
 for row in fixture["progress"]["samples"].as_array().unwrap(){let live=EnergyJobCursor{input_identity_bytes:row[0].as_u64().unwrap()as usize,input_identity_ready:row[1].as_bool().unwrap(),stage:EnergyJobStage::Validate,tier:EnergyQualityTier::SteadyStateEstimate,warmup_hour:0,warmup_hours:0,timestep:0,total_timesteps:0,facility_electricity_kwh:0.0};let(activity,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||cursor.observe(live,&mut writer));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(activity,row[2].as_bool().unwrap());let progress=cursor.progress(identity(),ToolRunState::Running,EnergySimulationRunStage::Prepare);assert_eq!(progress.completed,0);assert!(progress.total.is_none());assert_eq!(progress.counters.len(),9);assert_eq!(progress.counters[4].counter,EnergySimulationRunCounter::InputIdentityBytes.index());assert_eq!(progress.counters[4].value,row[0].as_u64().unwrap());}
 let mut owner=ControlledRetirement::new(writer).unwrap_or_else(|_|panic!("original progress writer close"));while !owner.terminal_is_empty(){let demand=RetirementDemand{copy_bytes:owner.next_copy_byte_demand().unwrap(),capacity_bytes:owner.next_capacity_byte_demand(4096).unwrap(),release_bytes:owner.next_release_byte_demand().unwrap(),depth:owner.next_depth_demand().unwrap()};test_effect(RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth},|effect|crate::settled_step(owner.step(4096,effect)).unwrap()).0.expect("admitted writer close");}
}

/// 🎟️ Authored nested work loans debit the same original source once and restore only the unused parent ceiling.
#[test]
fn original_session_child_loans_match_neutral_source_without_duplicate_receipts() {
    let policy = source_policy();
    let source = &policy["source"];
    let mut caller = semio_framework_job::OriginalJobFixtureCaller::admit(semio_framework_job::OperationId(number(&source["operation"])), semio_framework_job::Generation(number(&source["generation"])), source_stock(), semio_framework_job::default_now_us, u64::MAX, number(&source["fuel"]));
    for row in policy["loans"].as_array().unwrap() {
        let before = caller.fuel_remaining();
        let receipt = caller.cumulative_receipt();
        caller.turn(TEST_GRANT, |cx| {
            cx.with_original_work_loan(number(&row["parentFuel"]), cx.deadline_us(), |cx| {
                cx.with_original_work_loan(number(&row["requestedFuel"]), cx.deadline_us(), |cx| {
                    assert_eq!(cx.fuel_remaining(), number(&row["requestedFuel"]).min(number(&row["parentFuel"])));
                    cx.consume_fuel(number(&row["spentFuel"]));
                    Ok(())
                })?;
                assert_eq!(cx.fuel_remaining(), number(&row["remainingFuel"]));
                Ok(())
            })
        }).unwrap();
        assert_eq!(before - caller.fuel_remaining(), number(&row["spentFuel"]));
        assert_eq!(caller.cumulative_receipt(), receipt);
    }
    caller.retire(source_stock());
}

/// 🧮️ Actual retained meter values agree before and after the original final Results transfer.
#[test]
fn live_and_final_progress_publish_the_ledgers_heating_and_cooling(){
 let(snapshot,template)=scenario();
 let mut run=RunFixture::new(identity(),snapshot,template);
 let mut live=false;
 let mut final_result=false;
 for turn in 0..10_000_000{
  let result=step_once(&mut run,semio_framework_job::INTERACTIVE_LANE_FUEL,u64::MAX);
  match result{
   Stepped::Tick(bytes)=>{
    let tick=ToolRunTick::decode(&bytes).unwrap();
    if let Some(progress)=tick.progress{
     if let Some(image)=run.numerical.as_ref().and_then(|numerical|numerical.ledger_bytes()){
      for(counter,end_use)in [(EnergySimulationRunCounter::HeatingWh,crate::results::ledger::EndUse::Heating),(EnergySimulationRunCounter::CoolingWh,crate::results::ledger::EndUse::Cooling)]{
       let kwh=crate::results::ledger::LedgerFigures::read(&image).expect("live ledger").end_uses_kwh().into_iter().find(|(candidate,_)|*candidate==end_use).map_or(0.0,|(_,kwh)|kwh);
       let value=progress.counters.iter().find(|entry|entry.counter==counter.index()).expect("ledger counter").value;
       assert_eq!(value,(kwh*1000.0).round().max(0.0)as u64);
       if value>0&&progress.state==ToolRunState::Running{live=true;}
       if value>0&&progress.state==ToolRunState::Complete{final_result=true;}
      }
     }
    }
   }
   Stepped::Complete=>break,
   Stepped::Yield=>{},
   other=>panic!("meter run settled unexpectedly: {other:?}"),
  }
  assert!(turn<9_999_999,"meter run must settle");
 }
 assert!(live,"real meter progress is observable during the numerical run");
 assert!(final_result,"real meter progress survives the original Results move");
 close(&mut run);
}



/// 🚪️ Door refusal reasons keep stable codes and localized entity labels.
#[test]
fn door_refusal_reasons_are_localized_and_roundtrip() {
    use crate::model::ModelRule;
    for (offset, rule) in [ModelRule::DuplicateDoor, ModelRule::DoorHost, ModelRule::DoorProperties, ModelRule::DoorConstruction, ModelRule::DoorPolygon, ModelRule::OpeningArea, ModelRule::OpeningPair, ModelRule::DoorThermalUnsupported].into_iter().enumerate() {
        let reason = EnergySimulationRunReason::ModelRefused(rule);
        assert_eq!(reason.code(), 50 + offset as u16);
        assert_eq!(EnergySimulationRunReason::from_code(reason.code()), Some(reason));
        let label = reason.template();
        let en = label.resolve(Terminology::ALL[0], Locale::En);
        let de = label.resolve(Terminology::ALL[0], Locale::De);
        assert!(en.contains("{0}") && de.contains("{0}"));
        assert_ne!(en, de);
    }
}

#[test]
fn queue_issued_variant_is_bounded_revision_checked_and_survives_cancellation() {
    use crate::run_queue::{QueueEvent, RunQueue, VariantTag};
    use crate::variation::{Parameter, Setting};
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/variant-job.json")).unwrap();
    let revision = [number(&law["revisionByte"]) as u8; 32];
    let wrong = [number(&law["wrongRevisionByte"]) as u8; 32];
    let run = ToolRunIdentity { id: ToolRunId { app_instance_id: number(&law["appInstanceId"]), run: number(&law["runId"]) }, generation: number(&law["generation"]) as u32, base_revision: revision };
    let other = ToolRunIdentity::new(run.id, wrong);
    let setting = Setting { parameter: Parameter::from_id(law["parameter"].as_str().unwrap()).unwrap(), target: None, value: law["value"].as_f64().unwrap() };
    let mut queue = RunQueue::<()>::default();
    let index = number(&law["entry"]) as usize;
    queue.apply(QueueEvent::Queued { plan: vec![Vec::new(), vec![setting]], base_revision: revision, queue: number(&law["queue"]) });
    queue.apply(QueueEvent::Completed { index: 0, outcome: () });
    assert_eq!(VariantTicket::from_queue(&queue, run), Err(VariantTicketRefusal::NotRequested));
    queue.apply(QueueEvent::Requested { index });
    assert_eq!(VariantTicket::from_queue(&queue, other), Err(VariantTicketRefusal::RevisionChanged));
    let ticket = VariantTicket::from_queue(&queue, run).unwrap();
    let tag = VariantTag { queue: number(&law["queue"]), round: number(&law["round"]) as u32, entry: number(&law["entry"]) as u32 };
    assert_eq!(ticket.tag(), tag);
    assert_eq!(ticket.identity(), run);
    assert_eq!(ticket.settings()[0], Some(setting));
    assert_eq!(ticket.settings().iter().flatten().count(), 1);
    let mut too_many = RunQueue::<()>::default();
    too_many.apply(QueueEvent::Queued { plan: vec![Vec::new(), vec![setting; number(&law["maximumAxes"]) as usize + 1]], base_revision: revision, queue: tag.queue });
    too_many.apply(QueueEvent::Requested { index });
    assert!(too_many.plan().is_empty() && too_many.runs().is_empty());
    assert_eq!(too_many.base_revision(), [0; 32]);
    assert_eq!(too_many.id(), 0);
    assert_eq!(too_many.ticket(), None);
    assert_eq!(VariantTicket::from_queue(&too_many, run), Err(VariantTicketRefusal::RevisionChanged));
    let mut invalid = RunQueue::<()>::default();
    let invalid_plan = vec![Vec::new(), vec![setting, setting]];
    assert_eq!(invalid.start(invalid_plan.clone(), revision), Err(crate::run_queue::QueueRefusal::InvalidPlan));
    invalid.apply(QueueEvent::Queued { plan: invalid_plan, base_revision: revision, queue: tag.queue });
    assert!(invalid.plan().is_empty());
    assert_eq!(VariantTicket::from_queue(&invalid, run), Err(VariantTicketRefusal::RevisionChanged));
    queue.apply(QueueEvent::Bound { index, run: 44 });
    assert_eq!(VariantTicket::from_queue(&queue, run), Err(VariantTicketRefusal::NotRequested));
    let (snapshot, template) = scenario();
    let mut job = RunFixture::from_job(EnergySimulationRunJob::new_variant(snapshot, template, ticket));
    job.cancel();
    let deadline = semio_framework_job::default_now_us().unwrap() + semio_framework_job::INTERACTIVE_LANE_WALL_US * 4;
    assert_eq!(step_once(&mut job, 1, deadline), Stepped::Cancelled);
    close(&mut job);
}

#[test]
fn variant_tag_is_written_on_the_document_weather_run() {
    use crate::run_queue::{QueueEvent, RunQueue};
    let mut queue = RunQueue::<()>::default();
    queue.apply(QueueEvent::Queued { plan: vec![Vec::new()], base_revision: [7; 32], queue: 41 });
    queue.apply(QueueEvent::Requested { index: 0 });
    let ticket = VariantTicket::from_queue(&queue, ToolRunIdentity::new(identity().id, [7; 32])).unwrap();
    let expected = ticket.tag();
    let expected_identity = ticket.identity();
    let law = weather_law();
    let uri = law["builtIn"][0]["uri"].as_str().unwrap();
    let (_, template) = scenario();
    let model = crate::examples::bestest_600::model();
    let value = EnergyModelSnapshot::weathered_document_value(&model, &weather_link(uri));
    let snapshot = Arc::new(EnergyModelSnapshot::from_document(value).unwrap());
    let port = semio_plugin_decl_views::tool_run_contract::ToolRunJobPort::default();
    let run = EnergySimulationRunJob::for_document_variant(snapshot, template, port, ticket, |_, _| panic!("built-in weather needs no host request")).unwrap();
    let mut job = RunFixture::from_job(run);
    let mut seen = false;
    for _ in 0..10_000 {
        let deadline = semio_framework_job::default_now_us().unwrap() + semio_framework_job::INTERACTIVE_LANE_WALL_US * 4;
        match step_once(&mut job, 64, deadline) {
            Stepped::Tick(bytes) => {
                let tick = ToolRunTick::decode(&bytes).unwrap();
                if let Some(mut progress) = tick.progress { for step in tick.steps { progress.steps.push(step); } if run_record(&progress).variant == Some(expected) && progress.identity == expected_identity { seen = true; break; } }
            }
            Stepped::Yield => {},
            _ => break,
        }
    }
    assert!(seen, "the document run must publish its queue tag");
    job.cancel();
    close(&mut job);
}
