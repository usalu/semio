#![cfg(test)]
#![allow(unused_imports, unused_qualifications)]

extern crate semio_s_plugin_energy_engine_calendar as calendar;
extern crate semio_s_plugin_energy_engine_kernel as kernel;
extern crate semio_s_plugin_energy_engine_meters as meters;
extern crate semio_s_plugin_energy_engine_model as model;
extern crate semio_s_plugin_energy_engine_output as output;
extern crate semio_s_plugin_energy_engine_precompute as precompute;
extern crate semio_s_plugin_energy_engine_results as results;
extern crate semio_s_plugin_energy_engine_site as site;
extern crate semio_s_plugin_energy_engine_sizing as sizing;
extern crate semio_s_plugin_energy_engine_schedule as schedule;
extern crate semio_s_plugin_energy_engine_sim_wire as wire;
extern crate semio_s_plugin_energy_engine_sim_retirement as retirement;
extern crate semio_s_plugin_energy_engine_units as units;
use semio_s_plugin_energy_engine_sim::*;
use semio_s_plugin_energy_engine_sim::testkit::*;
use crate::wire::{ENERGY_WIRE_HEADER_BYTES, EnergyJobPreview, EnergyJobStage, EnergyNumericalBounds, EnergyNumericalCensus, EnergyNumericalDimension, EnergyQualityTier, EnergyWireKind, EnergyWirePacket, EnergyWireRejection, close_retained_packet, decode_preview_packet};
use crate::kernel::{SimulationConfig, SimulationEnvironment, TimestepWork};
use crate::meters::EndUse;
use crate::model::Model;
use crate::results::Results;
use crate::site::{WeatherRecord, design_day_hour};
use semio_framework_job::{allocate_operation_id, default_now_us, CancelToken, Generation, InteractiveJob, InteractiveJobCloseStep, JobOutcomeBorrow, Operation, RetainedCloneGrant, RetainedCloneProgress, RevisionId, StepBudget, StepContext};
use semio_framework_job_payload::{JobPayloadStream, RetainedJobPayload};
use std::time::Instant;

use crate::wire::ENERGY_WIRE_MAGIC;
use crate::calendar::RunPeriod;
use crate::model::{test_model_full_topology, test_model_single_zone};
use semio_s_plugin_energy_engine_precompute::PrecomputeBuilder;
use semio_framework_job::OriginalTurnFailure;
use semio_s_plugin_energy_engine_sim_wire::EnergyWireLease;

#[derive(Debug, PartialEq, Eq)]
enum Seen {
    Yield,
    Preview,
    Checkpoint,
    Fault,
    Cancelled,
    Complete(Vec<u8>),
}

fn page_bytes(payload: &RetainedJobPayload) -> Vec<u8> {
    (0..payload.page_count()).flat_map(|index| payload.page(index).expect("retained output page").iter().copied()).collect()
}

fn project_step(job: &mut EnergyJob, caller: &mut crate::testing::OriginalEnergyCaller, grant: RetainedCloneGrant, fuel: u64, deadline_us: u64) -> Result<Seen,OriginalTurnFailure> {
    caller.step_job(job, grant, fuel, deadline_us, |outcome| match outcome {
        None | Some(JobOutcomeBorrow::Yield { .. }) => Seen::Yield,
        Some(JobOutcomeBorrow::PreviewReady { .. }) => Seen::Preview,
        Some(JobOutcomeBorrow::CheckpointReady { .. }) => Seen::Checkpoint,
        Some(JobOutcomeBorrow::Fault { .. }) => Seen::Fault,
        Some(JobOutcomeBorrow::Cancelled { .. }) => Seen::Cancelled,
        Some(JobOutcomeBorrow::Complete { output, .. }) => Seen::Complete(output.map(page_bytes).unwrap_or_default()),
    })
}


struct NativeEnergyJob{job:EnergyJob,original:Option<crate::testing::OriginalEnergyCaller>}
impl std::ops::Deref for NativeEnergyJob{type Target=EnergyJob;fn deref(&self)->&Self::Target{&self.job}}
impl std::ops::DerefMut for NativeEnergyJob{fn deref_mut(&mut self)->&mut Self::Target{&mut self.job}}
impl NativeEnergyJob{
 fn from_preborn(job:EnergyJob)->Self{let original=crate::testing::OriginalEnergyCaller::new(job.operation().operation,job.operation().generation);Self{job,original:Some(original)}}
 fn turn<R>(&mut self,grant:RetainedCloneGrant,fuel:u64,deadline:u64,run:impl FnOnce(&mut EnergyJob,&mut StepContext<'_>)->Result<R,OriginalTurnFailure>)->Result<R,OriginalTurnFailure>{self.original.as_mut().unwrap().turn(grant,fuel,deadline,|cx|run(&mut self.job,cx))}
 fn close_on_original(&mut self,grant:RetainedCloneGrant)->InteractiveJobCloseStep{self.turn(grant,64,u64::MAX,|job,cx|cx.with_original_retirement(|cx|job.close_step(cx))).expect("native exact original Energy close")}
 fn close_packet(&mut self,packet:&mut EnergyWirePacket){self.original.as_mut().unwrap().close_packet(packet);}
 fn acknowledge(&mut self,lease:&mut Option<EnergyWireLease>,kind:EnergyWireKind){self.original.as_mut().unwrap().acknowledge(&mut self.job,lease,kind);}
 fn close_original(&mut self){if self.original.is_some(){self.original.as_mut().unwrap().close_job(&mut self.job);self.original.take().unwrap().finish();}}
}
impl Drop for NativeEnergyJob{fn drop(&mut self){if !std::thread::panicking(){self.close_original();}}}
#[derive(Clone,Copy)]
enum Probe{Original,Cancelled,Foreign(Generation)}
fn fixture_step(job:&mut NativeEnergyJob,budget:StepBudget,probe:Probe)->Seen{match probe{Probe::Original=>project_step(&mut job.job,job.original.as_mut().unwrap(),budget.retained,budget.fuel,budget.deadline_us).expect("same original numerical step"),other=>{let generation=match other{Probe::Foreign(generation)=>generation,_=>job.operation().generation};let mut original=crate::testing::OriginalEnergyCaller::new(job.operation().operation,generation);original.prepare_return();if matches!(other,Probe::Cancelled){original.cancel()}let observed=project_step(&mut job.job,&mut original,budget.retained,budget.fuel,budget.deadline_us).expect("authentic negative source probe");original.finish();observed}}}
fn close_owned_job(job:&mut NativeEnergyJob){job.close_original();}



fn prepare_input_identity(job:&mut NativeEnergyJob){for _ in 0..1_000_000{if job.turn(ENERGY_BATCH_GRANT,1,u64::MAX,|job,cx|Ok(job.step_input_identity(cx))).expect("same original input identity source").expect("complete input identity semantic refusal"){return}}panic!("input identity did not finish within authored fixture bound")}

fn drive_energy_job(job: NativeEnergyJob) -> (NativeEnergyJob, Vec<EnergyJobPreview>, usize, Vec<u8>, std::time::Duration) {
    drive_energy_job_with_fuel(job, 1)
}

fn drive_energy_job_with_fuel(mut job: NativeEnergyJob, fuel: u64) -> (NativeEnergyJob, Vec<EnergyJobPreview>, usize, Vec<u8>, std::time::Duration) {
    let operation = job.operation().operation;
    let generation = job.operation().generation;
    let mut previews = Vec::new();
    let mut checkpoints = 0;
    let mut worst = std::time::Duration::ZERO;
    let mut completed_bytes=None;
    for _ in 0..50_000 {
        let start = Instant::now();

        let outcome = fixture_step(&mut job,StepBudget::new(fuel, u64::MAX, ENERGY_BATCH_GRANT),Probe::Original);
        let elapsed = start.elapsed();
        worst = worst.max(elapsed);
        if let Some(mut lease)=job.take_commit_packet(generation).unwrap(){completed_bytes=Some(page_bytes(&lease.packet().payload));job.close_packet(lease.packet_mut());let mut lease=Some(lease);job.acknowledge(&mut lease,EnergyWireKind::Commit);}
        match outcome {
            Seen::Preview => {
                let mut packet = job.take_preview_packet(generation).expect("fresh preview generation").expect("preview packet");
                previews.push(packet.preview().expect("typed projection belongs to canonical preview packet").clone());
                job.close_packet(&mut packet);
            }
            Seen::Checkpoint => {
                let mut lease = job.take_checkpoint_packet(generation).expect("fresh checkpoint generation").expect("checkpoint lease");
                job.close_packet(lease.packet_mut());
                let mut lease=Some(lease);job.acknowledge(&mut lease,EnergyWireKind::Checkpoint);
                checkpoints += 1;
            }
            Seen::Complete(bytes) => return (job, previews, checkpoints, completed_bytes.unwrap_or(bytes), worst),
            Seen::Fault => panic!("energy job faulted"),
            Seen::Cancelled => panic!("energy job unexpectedly cancelled"),
            Seen::Yield => {}
        }
    }
    panic!("energy job did not complete within the deterministic step bound")
}

/// 🧱️ `test_model_single_zone` with the one thermostat the fixture lacks, so the ideal loads actually
/// deliver heat and the zone heating load is non-zero.
fn thermostatted_single_zone() -> (Model, SimulationConfig) {
    use crate::model::{EntityId, Thermostat};
    use crate::schedule::ScheduleId;
    use crate::schedule::{ConstantSchedule, ScheduleSet};
    let mut model = test_model_single_zone();
    model.thermostats.push(Thermostat {
        id: EntityId(50),
        zone_id: EntityId(1),
        heating_setpoint_schedule_id: ScheduleId(1),
        cooling_setpoint_schedule_id: ScheduleId(2),
        heating_throttle_range_k: 2.0,
        cooling_throttle_range_k: 2.0,
    });
    let config = SimulationConfig {
        warmup_days: 3,
        run_period_end_month: 1,
        run_period_end_day: 1,
        environment: SimulationEnvironment::HeatingDesignDay,
        schedules: ScheduleSet { constants: vec![ConstantSchedule { id: ScheduleId(1), value: 20.0 }, ConstantSchedule { id: ScheduleId(2), value: 27.0 }], ..ScheduleSet::default() },
        ..Default::default()
    };
    (model, config)
}

#[test]
fn p7c3_commit_lease_ack_is_the_exact_terminal_detach_witness() {
    let operation = Operation::new(allocate_operation_id(), RevisionId(121), Generation(17), 0x7c3);
    let mut job = NativeEnergyJob::from_preborn(EnergyJob::new(operation, test_model_single_zone(), SimulationConfig::default()).expect("terminal witness admission"));
    job.stage = EnergyJobStage::Complete;
    let identity = job.wire_identity(1);
    job.publication
        .commits
        .push(EnergyWirePacket { kind: EnergyWireKind::Commit, identity, payload: RetainedJobPayload::empty(JobPayloadStream::CommitOutput), preview: None, reservation: None })
        .expect("prepared exact commit");

    let lease = job.take_commit_packet(operation.generation).expect("fresh generation").expect("exact final lease");

    assert_eq!(fixture_step(&mut job,StepBudget::new(1, u64::MAX, ENERGY_BATCH_GRANT),Probe::Original), Seen::Yield, "an unacknowledged exact lease must retain terminal ownership");
    assert_eq!(job.publication.commits.len, 1);
    assert!(job.publication.commits.in_flight.is_some());

    let mut lease=Some(lease);job.acknowledge(&mut lease,EnergyWireKind::Commit);
    assert_eq!(job.publication.commits.len, 0);
    assert!(job.publication.commits.in_flight.is_none());

    let terminal = fixture_step(&mut job,StepBudget::new(2, u64::MAX, ENERGY_BATCH_GRANT),Probe::Original);
    assert_eq!(terminal, Seen::Complete(Vec::new()), "the exact ACK must make the numerical authority terminal with an empty lent output");
    assert!(job.commit_output.is_none(), "the consumer retained and closed the only commit owner before terminal detach");

    close_owned_job(&mut job);
}

#[test]
fn p7c2_preview_typed_view_is_derived_from_canonical_wire_with_live_facility_total() {
    let operation = Operation::new(allocate_operation_id(), RevisionId(96), Generation(15), 0xcafe);
    let config = SimulationConfig { warmup_days: 0, run_period_end_month: 1, run_period_end_day: 1, environment: SimulationEnvironment::HeatingDesignDay, ..Default::default() };
    let mut job = NativeEnergyJob::from_preborn(EnergyJob::new(operation, test_model_full_topology(), config).expect("preview source admission"));
    for _ in 0..50_000 {

        match fixture_step(&mut job,StepBudget::new(1, u64::MAX, ENERGY_BATCH_GRANT),Probe::Original) {
            Seen::Preview => {
                let projected = job.preview().expect("installed packet owns typed preview projection").clone();
                let mut packet = job.take_preview_packet(operation.generation).expect("fresh preview generation").expect("canonical preview packet");
                assert_eq!(packet.payload.len(), ENERGY_WIRE_HEADER_BYTES + 20);
                let decoded = decode_preview_packet(&packet).expect("SMENERGY preview schema");
                assert_eq!(packet.preview(), Some(&decoded));
                assert_eq!(projected, decoded);
                job.close_packet(&mut packet);
                if decoded.facility_electricity_kwh > 0.0 {
                    close_owned_job(&mut job);
                    return;
                }
            }
            Seen::Checkpoint => {
                let mut lease = job.take_checkpoint_packet(operation.generation).expect("checkpoint generation").expect("checkpoint lease");
                job.close_packet(lease.packet_mut());
                let mut lease=Some(lease);job.acknowledge(&mut lease,EnergyWireKind::Checkpoint);
            }
            Seen::Yield => {}
            Seen::Fault => panic!("preview source faulted"),
            Seen::Cancelled => panic!("preview source cancelled"),
            Seen::Complete(_) => break,
        }
    }
    panic!("canonical preview never exposed a substantive retained facility total")
}

#[test]
fn p7c2_cancel_deadline_and_stale_generation_gate_wire_before_mutation() {
    let operation = Operation::new(allocate_operation_id(), RevisionId(92), Generation(5), 99);
    let mut job = NativeEnergyJob::from_preborn(EnergyJob::new(operation, test_model_single_zone(), SimulationConfig::default()).expect("admission"));
    prepare_input_identity(&mut job);
    job.start_wire(EnergyWireKind::Checkpoint, 0, JobPayloadStream::CheckpointState).expect("wire start");
    let before = job.wire_build.as_ref().expect("wire").field;

    assert_eq!(fixture_step(&mut job,StepBudget::new(1, u64::MAX, ENERGY_BATCH_GRANT),Probe::Cancelled), Seen::Cancelled);
    assert_eq!(job.wire_build.as_ref().expect("wire").field, before);

    assert_eq!(fixture_step(&mut job,StepBudget::new(0, 0, ENERGY_BATCH_GRANT),Probe::Original), Seen::Yield);
    assert_eq!(job.wire_build.as_ref().expect("wire").field, before);
    assert!(matches!(job.take_checkpoint_packet(Generation(6)), Err(EnergyWireRejection::Identity)));
}

#[test]
fn engine_runs_single_zone() {
    let model = test_model_single_zone();
    let config = SimulationConfig { warmup_days: 1, run_period_end_month: 1, run_period_end_day: 3, environment: SimulationEnvironment::WeatherRunPeriod, ..Default::default() };
    let results = crate::testing::run_preborn(model, config).unwrap();
    assert!(results.run_metadata.timesteps > 0);
    assert!(results.figures().expect("run figures").consumed_energy_kwh() >= 0.0);
}

#[test]
fn engine_deterministic_repeatability() {
    let model = test_model_single_zone();
    let config = SimulationConfig { warmup_days: 0, run_period_end_month: 1, run_period_end_day: 2, ..Default::default() };
    let r1 = crate::testing::run_preborn(model.clone(), config.clone()).unwrap();
    let r2 = crate::testing::run_preborn(model, config).unwrap();
    assert_eq!(r1.run_metadata.timesteps, r2.run_metadata.timesteps);
    assert_eq!(r1.ledger, r2.ledger);
}

#[test]
fn ashrae_140_case600_base() {
    let model = test_model_single_zone();
    let config = SimulationConfig { warmup_days: 0, run_period_end_month: 1, run_period_end_day: 1, environment: SimulationEnvironment::HeatingDesignDay, ..Default::default() };
    let results = crate::testing::run_preborn(model, config).unwrap();
    let temps = results.time_series.get("Zone Air Temperature [Zone1]");
    assert!(temps.is_some());
}

#[test]
fn invalid_model_rejected() {
    let model = Model::default();
    assert!(crate::testing::run_preborn(model, SimulationConfig::default()).is_err());
}

#[test]
fn energy_conservation_order_of_magnitude() {
    let model = test_model_single_zone();
    let config = SimulationConfig { warmup_days: 0, run_period_end_month: 1, run_period_end_day: 2, ..Default::default() };
    let results = crate::testing::run_preborn(model, config).unwrap();
    let total_kwh = results.figures().expect("run figures").site_energy_kwh();
    assert!(total_kwh < 1_000_000.0);
}

#[test]
fn full_topology_e2e() {
    let model = test_model_full_topology();
    let config = SimulationConfig { warmup_days: 0, run_period_end_month: 1, run_period_end_day: 2, ..Default::default() };
    let results = crate::testing::run_preborn(model, config).unwrap();
    assert!(results.run_metadata.timesteps >= 48);
    assert!(results.summaries.annual_energy.len() >= 3);
}

#[test]
fn hvac_bestest_heating_day() {
    let model = test_model_single_zone();
    let config = SimulationConfig { warmup_days: 0, run_period_end_month: 1, run_period_end_day: 1, environment: SimulationEnvironment::HeatingDesignDay, ..Default::default() };
    let results = crate::testing::run_preborn(model, config).unwrap();
    assert_eq!(results.run_metadata.timesteps, 24);
    assert!(results.time_series.get("Zone Air Temperature [Zone1]").is_some());
}

#[test]
fn run_period_honors_calendar() {
    let period = RunPeriod { start_month: 1, start_day: 1, end_month: 1, end_day: 7, year: 2026 };
    assert_eq!(period.total_hours(), 168);
    let config = SimulationConfig { run_period_start_month: 1, run_period_start_day: 1, run_period_end_month: 1, run_period_end_day: 7, warmup_days: 0, ..Default::default() };
    let model = test_model_single_zone();
    let results = crate::testing::run_preborn(model, config).unwrap();
    assert_eq!(results.run_metadata.timesteps, 168);
}

#[test]
fn energy_job_previews_checkpoints_and_commits_bounded_steps() {
    let model = test_model_single_zone();
    let config = SimulationConfig { warmup_days: 1, run_period_end_month: 1, run_period_end_day: 1, environment: SimulationEnvironment::HeatingDesignDay, ..Default::default() };
    let (mut job, previews, checkpoints, output, worst) = drive_energy_job(NativeEnergyJob::from_preborn(Engine::job(model, config).expect("energy admission")));
    assert!(!previews.is_empty());
    assert!(previews.windows(2).all(|pair| pair[0].sequence < pair[1].sequence));
    assert!(previews.iter().any(|preview| preview.tier == EnergyQualityTier::SteadyStateEstimate));
    assert_eq!(previews.last().map(|preview| preview.tier), Some(EnergyQualityTier::Final));
    assert!(checkpoints > 0, "P7c2 publishes retained lossless checkpoints");
    assert!(output.starts_with(&ENERGY_WIRE_MAGIC));
    assert!(worst < std::time::Duration::from_millis(8), "worst energy step was {worst:?}");
    let results = job.take_results().expect("completed job retains typed results for the batch adapter");
    assert_eq!(results.run_metadata.timesteps, 24);
}

#[test]
fn energy_job_cancellation_and_freshness_precede_mutation() {
    let model = test_model_single_zone();
    let config = SimulationConfig { warmup_days: 0, run_period_end_month: 1, run_period_end_day: 1, ..Default::default() };
    let operation = Operation::new(allocate_operation_id(), RevisionId(7), Generation(3), 11);
    let mut cancelled_job = NativeEnergyJob::from_preborn(EnergyJob::new(operation, model.clone(), config.clone()).expect("energy admission"));

    assert_eq!(fixture_step(&mut cancelled_job,StepBudget::new(1, u64::MAX, ENERGY_BATCH_GRANT),Probe::Cancelled), Seen::Cancelled);
    assert_eq!(cancelled_job.stage(), EnergyJobStage::Validate);

    let mut stale_job = NativeEnergyJob::from_preborn(EnergyJob::new(operation, model, config).expect("energy admission"));

    assert_eq!(fixture_step(&mut stale_job,StepBudget::new(1, u64::MAX, ENERGY_BATCH_GRANT),Probe::Foreign(Generation(4))), Seen::Fault);
    assert_eq!(stale_job.stage(), EnergyJobStage::Validate);
}

#[test]
fn p7c1_exact_max_rejection_preserves_and_retries_same_owner() {
    let model = test_model_full_topology();
    let config = SimulationConfig { warmup_days: 0, run_period_end_month: 1, run_period_end_day: 1, environment: SimulationEnvironment::HeatingDesignDay, ..Default::default() };
    let census = EnergyNumericalCensus::observe(&model, &config).expect("checked census");
    let operation = Operation::new(allocate_operation_id(), RevisionId(17), Generation(9), 31);
    assert!(EnergyJob::admit(operation, model.clone(), config.clone(), EnergyNumericalBounds(census)).map(NativeEnergyJob::from_preborn).is_ok(), "exact observed MAX must succeed");

    let pointer = model.zones.as_ptr();
    let mut maximum = census;
    maximum.zones -= 1;
    let rejected = EnergyJob::admit(operation, model, config, EnergyNumericalBounds(maximum)).expect_err("MAX+1 zone owner must reject before transfer");
    assert_eq!(rejected.dimension, EnergyNumericalDimension::Zones);
    assert_eq!(rejected.model.zones.as_ptr(), pointer, "rejected authority retains the exact allocation identity");
    assert!(rejected.retry(EnergyNumericalBounds(census)).map(NativeEnergyJob::from_preborn).is_ok(), "exact rejected owner retries after sufficient credit");
}

#[test]
fn p7c1_live_owner_capacity_mutations_reject_the_declared_dimension() {
    macro_rules! capacity_law {
        ($field:ident, $census_field:ident, $variant:ident) => {{
            let mut model = test_model_full_topology();
            let config = SimulationConfig::default();
            model.$field.shrink_to_fit();
            let before = EnergyNumericalCensus::observe(&model, &config).expect("baseline census");
            model.$field.reserve_exact(1);
            let after = EnergyNumericalCensus::observe(&model, &config).expect("mutated census");
            assert!(after.$census_field > before.$census_field, "live mutation did not increase {}", stringify!($census_field));
            let mut maximum = EnergyNumericalBounds::default().0;
            maximum.$census_field = before.$census_field;
            let rejected = EnergyJob::admit(Operation::new(allocate_operation_id(), RevisionId(52), Generation(6), 211), model, config, EnergyNumericalBounds(maximum)).expect_err("live MAX+1 owner must reject");
            assert_eq!(rejected.dimension, EnergyNumericalDimension::$variant);
        }};
    }
    capacity_law!(zones, zones, Zones);
    capacity_law!(surfaces, surfaces, Surfaces);
    capacity_law!(fenestrations, fenestrations, Fenestrations);
    capacity_law!(people, people, People);
    capacity_law!(lighting, lighting, Lighting);
    capacity_law!(equipment, equipment, Equipment);
    capacity_law!(infiltrations, infiltrations, Infiltrations);
    capacity_law!(mechanical_ventilations, mechanical_ventilations, MechanicalVentilations);
    capacity_law!(thermostats, thermostats, Thermostats);
    capacity_law!(humidistats, humidistats, Humidistats);
    capacity_law!(ideal_loads, ideal_loads, IdealLoads);
    capacity_law!(faults, faults, Faults);
    capacity_law!(zone_equipment, zone_equipment, ZoneEquipment);
    capacity_law!(plant_loops, plant_loops, PlantLoops);
    capacity_law!(pv_systems, pv_systems, PvSystems);
    capacity_law!(battery_storage, batteries, Batteries);
    capacity_law!(shw_systems, service_hot_water, ServiceHotWater);
    capacity_law!(refrigeration_systems, refrigeration, Refrigeration);
    capacity_law!(water_systems, water, Water);
}

#[test]
fn p7c1_weather_owner_is_exactly_admitted_never_grows_and_retries_maximum_plus_one() {
    let model = test_model_single_zone();
    let mut records = vec![site::design_day_hour(0, -10.0), site::design_day_hour(1, -9.0)];
    records.shrink_to_fit();
    let logical_records = records.len().max(1);
    records.reserve_exact(3);
    assert!(records.capacity() > logical_records, "reserve-only mutation must increase owned weather backing");
    let pointer = records.as_ptr();
    let config = SimulationConfig { weather: Some(site::WeatherData { calendar: crate::site::WeatherCalendar::ActualDates, location: "fixed".into(), latitude_deg: 0.0, longitude_deg: 0.0, elevation_m: 0.0, time_zone_hours: 0.0, records }), ..Default::default() };
    let census = EnergyNumericalCensus::observe(&model, &config).expect("weather census");
    assert_eq!(census.weather_records, config.weather.as_ref().expect("weather").records.capacity());
    assert!(census.weather_records > logical_records, "census must not collapse backing capacity to len/max1");
    let operation = Operation::new(allocate_operation_id(), RevisionId(63), Generation(12), 251);
    let mut maximum = EnergyNumericalBounds::default().0;
    maximum.weather_records = logical_records;
    let rejected = EnergyJob::admit(operation, model, config, EnergyNumericalBounds(maximum)).expect_err("weather MAX+1 rejects exact owner");
    assert_eq!(rejected.dimension, EnergyNumericalDimension::WeatherRecords);
    assert_eq!(rejected.config.weather.as_ref().expect("weather owner").records.as_ptr(), pointer);
    let mut job = NativeEnergyJob::from_preborn(rejected.retry(EnergyNumericalBounds::default()).expect("weather owner retry"));
    assert_eq!(configuration(&job).weather.as_ref().unwrap().records.as_ptr(),pointer);
    assert_eq!(configuration(&job).weather.as_ref().unwrap().records.capacity(),census.weather_records);
    assert_eq!(job.weather_cursor,0);job.stage=EnergyJobStage::ResolveWeather;
    for _ in 0..2{assert_eq!(fixture_step(&mut job,StepBudget::new(1,u64::MAX,ENERGY_BATCH_GRANT),Probe::Original),Seen::Yield);}
    assert_eq!(job.weather_cursor,2);assert_eq!(original_weather_record(&job,0),site::design_day_hour(0,-10.0));assert_eq!(original_weather_record(&job,1),site::design_day_hour(1,-9.0));assert_eq!(configuration(&job).weather.as_ref().unwrap().records.as_ptr(),pointer);assert_eq!(configuration(&job).weather.as_ref().unwrap().records.capacity(),census.weather_records);
    close_owned_job(&mut job);
}

#[test]
fn p7c1_weather_reserve_only_capacity_is_independently_charged_to_items() {
    let model = test_model_single_zone();
    let mut config =
        SimulationConfig { weather: Some(crate::site::WeatherData { calendar: crate::site::WeatherCalendar::ActualDates, location: "items".into(), latitude_deg: 0.0, longitude_deg: 0.0, elevation_m: 0.0, time_zone_hours: 0.0, records: vec![design_day_hour(0, -10.0)] }), ..Default::default() };
    config.weather.as_mut().expect("weather").records.shrink_to_fit();
    let before = EnergyNumericalCensus::observe(&model, &config).expect("baseline weather census");
    config.weather.as_mut().expect("weather").records.reserve_exact(7);
    let after = EnergyNumericalCensus::observe(&model, &config).expect("reserve-only weather census");
    assert!(after.weather_records > before.weather_records);
    let weather_delta = after.weather_records - before.weather_records;
    assert_eq!(after.observed_items - before.observed_items, weather_delta);
    assert_eq!(after.observed_bytes - before.observed_bytes, weather_delta * size_of::<WeatherRecord>());
    assert_eq!(after.pages, (after.observed_bytes + 16_383) / 16_384);
    let pointer = config.weather.as_ref().expect("weather").records.as_ptr();
    let mut maximum = EnergyNumericalBounds::default().0;
    maximum.observed_items = after.observed_items - 1;
    let operation = Operation::new(allocate_operation_id(), RevisionId(64), Generation(13), 257);
    let rejected = EnergyJob::admit(operation, model, config, EnergyNumericalBounds(maximum)).expect_err("weather backing item MAX+1 rejects before mount");
    assert_eq!(rejected.dimension, EnergyNumericalDimension::ObservedItems);
    assert_eq!(rejected.config.weather.as_ref().expect("weather").records.as_ptr(), pointer);
    let mut job = NativeEnergyJob::from_preborn(rejected.retry(EnergyNumericalBounds::default()).expect("weather item owner retry"));
    close_owned_job(&mut job);
}

#[test]
fn p7c1_one_fuel_chronology_is_identical_at_one_two_four_and_default_grants() {
    let model = test_model_single_zone();
    let config = SimulationConfig { warmup_days: 0, run_period_end_month: 1, run_period_end_day: 1, environment: SimulationEnvironment::HeatingDesignDay, ..Default::default() };
    let operation = Operation::new(allocate_operation_id(), RevisionId(21), Generation(4), 91);
    let output = |fuel| drive_energy_job_with_fuel(NativeEnergyJob::from_preborn(EnergyJob::new(operation, model.clone(), config.clone()).expect("energy admission")), fuel).3;
    assert_eq!(output(1), output(2));
    assert_eq!(output(1), output(4));
    assert_eq!(output(1), output(32));
}

#[test]
fn p7c1_close_releases_no_more_than_one_owner_or_character_per_grant(){
 let operation=Operation::new(allocate_operation_id(),RevisionId(1),Generation(1),1);let mut job=EnergyJob::new(operation,test_model_full_topology(),SimulationConfig::default()).expect("energy admission");let mut original=crate::testing::OriginalEnergyCaller::new(operation.operation,operation.generation);job.begin_close();
 for _ in 0..100_000{if job.terminal_is_empty(){original.finish();return}let demand=original_close_demands(&job).unwrap();let grant=energy_self_funded(demand);if demand.release_bytes>4{let denied=RetainedCloneGrant{maximum_release_bytes:4,..grant};let before=original_close_demands(&job).unwrap();let step=original.turn(denied,1,u64::MAX,|cx|job.close_step(cx)).expect("original subexact owner denial");assert_eq!(step.progress(),Default::default());assert_eq!(original_close_demands(&job).unwrap(),before);}let step=original.turn(grant,1,u64::MAX,|cx|job.close_step(cx)).expect("same original exact numerical frontier");assert!(step.progress().copied_items<=1);assert!(step.progress().released_bytes<=grant.maximum_release_bytes);assert!(step.progress().fits(grant));}panic!("Energy exact close did not retire within its admitted bound")
}

#[test]
fn p7c1_direct_drop_requeues_exact_generation_and_resumes_partial_close(){
 let operation=Operation::new(allocate_operation_id(),RevisionId(33),Generation(7),101);let mut job=EnergyJob::new(operation,test_model_full_topology(),SimulationConfig::default()).expect("energy admission");let mut original=crate::testing::OriginalEnergyCaller::new(operation.operation,operation.generation);let retained_pointer=job.model().zones.as_ptr();job.begin_close();let grant=energy_self_funded(original_close_demands(&job).unwrap());assert!(matches!(original.turn(grant,1,u64::MAX,|cx|job.close_step(cx)).unwrap(),InteractiveJobCloseStep::Pending{..}));drop(job);
 let mut recovered=EnergyJob::recover_abandoned(operation).expect("same generation abandonment authority");assert_eq!(recovered.model().zones.as_ptr(),retained_pointer);assert!(EnergyJob::recover_abandoned(Operation{generation:Generation(8),..operation}).is_none());original.close_job(&mut recovered);assert!(recovered.terminal_is_empty());original.finish();
}

#[test]
fn p7c1_panic_unwind_requeues_the_same_incomplete_authority_once() {
    let operation = Operation::new(allocate_operation_id(), RevisionId(34), Generation(11), 131);
    let job = EnergyJob::new(operation, test_model_single_zone(), SimulationConfig::default()).expect("energy admission");
    let mut original=crate::testing::OriginalEnergyCaller::new(operation.operation,operation.generation);
    let retained_pointer = job.model().zones.as_ptr();
    let unwind = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        let _authority = job;
        panic!("hostile Energy session unwind");
    }));
    assert!(unwind.is_err());
    let mut recovered = EnergyJob::recover_abandoned(operation).expect("panic requeued exact authority");
    assert_eq!(recovered.model().zones.as_ptr(), retained_pointer);
    assert!(EnergyJob::recover_abandoned(operation).is_none(), "recovery is single-owner");
    original.close_job(&mut recovered);original.finish();
}

#[test]
fn p7c1_cancel_and_deadline_gate_every_declared_numerical_substage_before_mutation() {
    let stages = [
        EnergyJobStage::Validate,
        EnergyJobStage::ResolveWeather,
        EnergyJobStage::Precompute,
        EnergyJobStage::InitializeZones,
        EnergyJobStage::InitializeSurfaces,
        EnergyJobStage::InitializeWarmupHistory,
        EnergyJobStage::WarmupTimestep,
        EnergyJobStage::WarmupConvergence,
        EnergyJobStage::StartRun,
        EnergyJobStage::RunZoneTimestep,
        EnergyJobStage::AggregateZone,
        EnergyJobStage::AggregateFacility,
        EnergyJobStage::PublishTimestep,
        EnergyJobStage::Finalize,
        EnergyJobStage::Size,
        EnergyJobStage::FinalizeSummaries,
        EnergyJobStage::FinalizeMetrics,
        EnergyJobStage::FinalizeEconomics,
        EnergyJobStage::BuildResults,
        EnergyJobStage::PublishFinal,
        EnergyJobStage::EncodeOutput,
        EnergyJobStage::Complete,
    ];
    let operation = Operation::new(allocate_operation_id(), RevisionId(41), Generation(5), 151);
    let mut job = NativeEnergyJob::from_preborn(EnergyJob::new(operation, test_model_single_zone(), SimulationConfig::default()).expect("energy admission"));
    for stage in stages {
        job.stage = stage;
        let before = job.numerical_cursor_signature();

        assert_eq!(fixture_step(&mut job,StepBudget::new(1, u64::MAX, ENERGY_BATCH_GRANT),Probe::Cancelled), Seen::Cancelled);
        assert_eq!(job.numerical_cursor_signature(), before, "cancel mutated {stage:?}");


        assert_eq!(fixture_step(&mut job,StepBudget::new(0, 0, ENERGY_BATCH_GRANT),Probe::Original), Seen::Yield);
        assert_eq!(job.numerical_cursor_signature(), before, "deadline mutated {stage:?}");
    }
    close_owned_job(&mut job);
}

#[test]
fn p7c1_live_nested_authorities_gate_cancel_deadline_and_stale_before_mutation() {
    use crate::kernel::{P7C1_PLANT_STAGES, P7C1_SCHEDULE_LOOKUP_STAGES, P7C1_BALANCE_STAGES, P7C1_TIMESTEP_BUILDER_STAGES, P7C1_TIMESTEP_STAGES, P7C1_ZONE_PREPARATION_STAGES};
    use crate::precompute::P7C1_PRECOMPUTE_STAGES;
    use crate::sizing::P7C1_SIZING_STAGES;

    fn assert_gates(job: &mut NativeEnergyJob, operation: Operation) {
        let before = job.numerical_cursor_signature();

        assert_eq!(fixture_step(job,StepBudget::new(1, u64::MAX, ENERGY_BATCH_GRANT),Probe::Cancelled), Seen::Cancelled);
        assert_eq!(job.numerical_cursor_signature(), before);


        assert_eq!(fixture_step(job,StepBudget::new(0, 0, ENERGY_BATCH_GRANT),Probe::Original), Seen::Yield);
        assert_eq!(job.numerical_cursor_signature(), before);


        assert_eq!(fixture_step(job,StepBudget::new(1, u64::MAX, ENERGY_BATCH_GRANT),Probe::Foreign(Generation(operation.generation.0 + 1))), Seen::Fault);
        assert_eq!(job.numerical_cursor_signature(), before);
    }

    let operation = Operation::new(allocate_operation_id(), RevisionId(61), Generation(9), 241);
    let config = SimulationConfig { warmup_days: 1, run_period_end_month: 1, run_period_end_day: 1, environment: SimulationEnvironment::HeatingDesignDay, ..Default::default() };
    let mut job = NativeEnergyJob::from_preborn(EnergyJob::new(operation, test_model_full_topology(), config).expect("live nested gate admission"));
    let validation_stage = validation_stage_index(&job);
    for stage in 0..validation_stage_count() {
        set_validation_stage_index(&mut job, stage);
        assert_gates(&mut job, operation);
    }
    set_validation_stage_index(&mut job, validation_stage);
    let finalization_stage = finalization_stage_index(&job);
    for stage in 0..finalization_stage_count() {
        set_finalization_stage_index(&mut job, stage);
        assert_gates(&mut job, operation);
    }
    set_finalization_stage_index(&mut job, finalization_stage);
    let result_stage = result_build_stage_index(&job);
    for stage in 0..result_build_stage_count() {
        set_result_build_stage_index(&mut job, stage);
        assert_gates(&mut job, operation);
    }
    set_result_build_stage_index(&mut job, result_stage);
    let initialize_backing_stage = job.initialize_backing_stage;
    for stage in 0..=2 {
        job.initialize_backing_stage = stage;
        assert_gates(&mut job, operation);
    }
    job.initialize_backing_stage = initialize_backing_stage;
    let run_backing_stage = job.run_backing_stage;
    for stage in 0..=6 {
        job.run_backing_stage = stage;
        assert_gates(&mut job, operation);
    }
    job.run_backing_stage = run_backing_stage;
    let encode_section = job.encode_section;
    for section in 0..=5 {
        job.encode_section = section;
        assert_gates(&mut job, operation);
    }
    job.encode_section = encode_section;
    let mut precompute_gated = false;
    let mut timestep_builder_gated = false;
    let mut timestep_gated = false;
    let mut zone_gated = false;
    let mut system_gated = false;
    let mut plant_gated = false;
    let mut schedule_gated = false;
    let mut warmup_gated = false;
    let mut aggregate_zone_gated = false;
    let mut sizing_gated = false;

    for _ in 0..200_000 {
        if !precompute_gated && job.precompute.is_some() {
            let original = job.precompute.as_ref().expect("precompute").stage();
            for stage in P7C1_PRECOMPUTE_STAGES {
                job.precompute.as_mut().expect("precompute").set_stage_for_gate(stage);
                assert_gates(&mut job, operation);
            }
            job.precompute.as_mut().expect("precompute").set_stage_for_gate(original);
            precompute_gated = true;
        }
        if !timestep_builder_gated && job.timestep_builder.is_some() {
            let original = job.timestep_builder.as_ref().expect("timestep builder").stage_for_gate();
            for stage in P7C1_TIMESTEP_BUILDER_STAGES {
                job.timestep_builder.as_mut().expect("timestep builder").set_stage_for_gate(stage);
                assert_gates(&mut job, operation);
            }
            job.timestep_builder.as_mut().expect("timestep builder").set_stage_for_gate(original);
            timestep_builder_gated = true;
        }
        if job.timestep_work.is_some() {
            if !timestep_gated {
                let original = job.timestep_work.as_ref().expect("timestep").stage();
                for stage in P7C1_TIMESTEP_STAGES {
                    job.timestep_work.as_mut().expect("timestep").set_stage_for_gate(stage);
                    assert_gates(&mut job, operation);
                }
                job.timestep_work.as_mut().expect("timestep").set_stage_for_gate(original);
                timestep_gated = true;
            }
            if !zone_gated && job.timestep_work.as_ref().and_then(TimestepWork::zone_preparation_stage).is_some() {
                let original = job.timestep_work.as_ref().and_then(TimestepWork::zone_preparation_stage).expect("zone stage");
                for stage in P7C1_ZONE_PREPARATION_STAGES {
                    assert!(job.timestep_work.as_mut().expect("timestep").set_zone_preparation_stage_for_gate(stage));
                    assert_gates(&mut job, operation);
                }
                job.timestep_work.as_mut().expect("timestep").set_zone_preparation_stage_for_gate(original);
                zone_gated = true;
            }
            if !system_gated && job.timestep_work.as_ref().and_then(TimestepWork::balance_stage).is_some() {
                let original = job.timestep_work.as_ref().and_then(TimestepWork::balance_stage).expect("balance stage");
                for stage in P7C1_BALANCE_STAGES {
                    assert!(job.timestep_work.as_mut().expect("timestep").set_balance_stage_for_gate(stage));
                    assert_gates(&mut job, operation);
                }
                job.timestep_work.as_mut().expect("timestep").set_balance_stage_for_gate(original);
                system_gated = true;
            }
            if !plant_gated && job.timestep_work.as_ref().and_then(TimestepWork::plant_stage).is_some() {
                let original = job.timestep_work.as_ref().and_then(TimestepWork::plant_stage).expect("plant stage");
                for stage in P7C1_PLANT_STAGES {
                    assert!(job.timestep_work.as_mut().expect("timestep").set_plant_stage_for_gate(stage));
                    assert_gates(&mut job, operation);
                }
                job.timestep_work.as_mut().expect("timestep").set_plant_stage_for_gate(original);
                plant_gated = true;
            }
            if !schedule_gated && job.timestep_work.as_ref().and_then(TimestepWork::schedule_lookup_stage).is_some() {
                let original = job.timestep_work.as_ref().and_then(TimestepWork::schedule_lookup_stage).expect("schedule stage");
                for stage in P7C1_SCHEDULE_LOOKUP_STAGES {
                    assert!(job.timestep_work.as_mut().expect("timestep").set_schedule_lookup_stage_for_gate(stage));
                    assert_gates(&mut job, operation);
                }
                job.timestep_work.as_mut().expect("timestep").set_schedule_lookup_stage_for_gate(original);
                schedule_gated = true;
            }
        }
        if !warmup_gated && has_warmup_convergence(&job) {
            let original = warmup_convergence_stage_index(&job);
            for stage in 0..warmup_convergence_stage_count() {
                set_warmup_convergence_stage_index(&mut job, stage);
                assert_gates(&mut job, operation);
            }
            set_warmup_convergence_stage_index(&mut job, original);
            warmup_gated = true;
        }
        if !aggregate_zone_gated && has_aggregate_zone(&job) {
            let original = aggregate_zone_stage_index(&job);
            for stage in 0..aggregate_zone_stage_count() {
                set_aggregate_zone_stage_index(&mut job, stage);
                assert_gates(&mut job, operation);
            }
            set_aggregate_zone_stage_index(&mut job, original);
            aggregate_zone_gated = true;
        }
        if !sizing_gated && job.sizing_builder.is_some() {
            let original = job.sizing_builder.as_ref().expect("sizing").stage_for_gate();
            for stage in P7C1_SIZING_STAGES {
                job.sizing_builder.as_mut().expect("sizing").set_stage_for_gate(stage);
                assert_gates(&mut job, operation);
            }
            job.sizing_builder.as_mut().expect("sizing").set_stage_for_gate(original);
            sizing_gated = true;
        }
        if precompute_gated && timestep_builder_gated && timestep_gated && zone_gated && system_gated && plant_gated && schedule_gated && warmup_gated && aggregate_zone_gated && sizing_gated {
            close_owned_job(&mut job);
            return;
        }

        let _ = fixture_step(&mut job,StepBudget::new(1, u64::MAX, ENERGY_BATCH_GRANT),Probe::Original);
    }
    panic!("live nested cursor family was never mounted")
}

#[test]
fn per_surface_conduction_losses_close_the_zone_air_balance_against_the_heating_load() {
    let (model, config) = thermostatted_single_zone();
    let results = crate::testing::run_preborn(model, config).expect("heating design day runs");

    assert_eq!(results.per_surface.len(), 1, "one opaque surface, no fenestrations");
    let wall = results.per_surface[0];
    assert_eq!(wall.id, model::EntityId(30), "the row is keyed by the surface's own EntityId");
    assert!(wall.conduction_loss_kwh > 0.0, "a 20 °C zone behind a −10 °C design day must lose heat through its one wall, got {wall:?}");

    let net_loss_kwh: f64 = results.per_surface.iter().map(|row| row.conduction_loss_kwh - row.conduction_gain_kwh).sum();
    let heating_kwh = results.figures().expect("run figures").zones[0].heating_kwh;
    assert!(heating_kwh > 0.0, "the ideal loads must have delivered heat, got {heating_kwh}");

    let relative = (net_loss_kwh - heating_kwh).abs() / heating_kwh.max(1e-9);
    assert!(relative <= 1e-6, "per-surface conduction {net_loss_kwh} kWh vs heating load {heating_kwh} kWh is {:.6} % apart", relative * 100.0);
}

#[test]
fn warmup_never_contributes_to_the_per_surface_totals() {
    let (model, short) = thermostatted_single_zone();
    let long = SimulationConfig { warmup_days: short.warmup_days + 4, ..short.clone() };
    let with_short_warmup = crate::testing::run_preborn(model.clone(), short).expect("short warmup runs");
    let with_long_warmup = crate::testing::run_preborn(model, long).expect("long warmup runs");
    let total = |results: &Results| results.per_surface.iter().map(|row| row.conduction_loss_kwh).sum::<f64>();
    let (a, b) = (total(&with_short_warmup), total(&with_long_warmup));
    assert!(a > 0.0 && b > 0.0);
    assert!((a - b).abs() / a.max(1e-9) < 0.05, "warmup days leak into the run-period totals: {a} vs {b}");
}



/// 🌦️ The original retained job admits authored rows, selects next-day sources and refuses gaps before precompute.
#[test]
fn weather_job_original48_midnight_and_chronology_refusals_match_neutral_sources(){
 let fixture:serde_json::Value=serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../../../../📍️site/📅️chronology/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
 for case in fixture["cases"].as_array().unwrap(){let records:Vec<WeatherRecord>=serde_json::from_value(case["records"].clone()).unwrap();let policy:crate::site::WeatherCalendar=serde_json::from_value(case["calendar"].clone()).unwrap();let p:RunPeriod=serde_json::from_value(case["run"].clone()).unwrap();let original=records.clone();let config=SimulationConfig{run_period_year:p.year,run_period_start_month:p.start_month,run_period_start_day:p.start_day,run_period_end_month:p.end_month,run_period_end_day:p.end_day,warmup_days:0,weather:Some(crate::site::WeatherData{calendar:policy,location:"neutral original".into(),latitude_deg:52.37,longitude_deg:9.74,elevation_m:55.0,time_zone_hours:1.0,records}),..Default::default()};let mut job=NativeEnergyJob::from_preborn(Engine::job(test_model_single_zone(),config).unwrap());let operation=job.operation();job.stage=EnergyJobStage::ResolveWeather;let mut sequence=0;
 for _ in 0..original.len()+2{let mut receipt=RetainedCloneProgress::default();let _=fixture_step(&mut job,semio_framework_job::StepBudget::new(1,u64::MAX,ENERGY_BATCH_GRANT),Probe::Original);if job.weather_fault.is_some()||job.stage!=EnergyJobStage::ResolveWeather{break;}}assert_eq!(job.weather_fault.is_none(),case["runAdmitted"].as_bool().unwrap(),"{}",case["id"]);assert_eq!(configuration(&job).weather.as_ref().unwrap().records,original);
 if job.weather_fault.is_none(){assert_eq!(job.stage,EnergyJobStage::Precompute);for query in case["queries"].as_array().unwrap(){if query["expected"].is_null(){continue;}let date=&query["date"];let selected=weather_index(&job, crate::calendar::SimDate::new(date[0].as_u64().unwrap()as u16,date[1].as_u64().unwrap()as u8,date[2].as_u64().unwrap()as u8),query["hour"].as_u64().unwrap()as u8).unwrap();let actual=hour_weather(&job, selected,query["policy"]=="RepeatDay").unwrap();for(i,row)in[actual.previous,actual.current,actual.next].iter().enumerate(){assert_eq!(*row,original[query["expected"][i].as_u64().unwrap()as usize]);}}}
 close_owned_job(&mut job);}
}

/// 🪪️ Genuine complete input projections match Serde's independent fields and retain exact paid cursor ownership.
#[test]
fn input_identity_original_full_fields_match_serde_and_paid_cancellation_frontiers(){
 use semio_os_store_canonical_json::{ArtifactCanonicalSourceIdentityCursor as Cursor,ArtifactCanonicalTreeSource,ArtifactCanonicalJson};
 let fixture:serde_json::Value=serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../../../../📍️site/📅️chronology/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
 let records:Vec<WeatherRecord>=serde_json::from_value(fixture["cases"][0]["records"].clone()).unwrap();
 let mut model=test_model_single_zone();model.name="München 🪪️ authored model".into();
 let config=SimulationConfig{weather:Some(crate::site::WeatherData{calendar:crate::site::WeatherCalendar::ActualDates,location:"full original48".into(),latitude_deg:52.37,longitude_deg:9.74,elevation_m:55.0,time_zone_hours:1.0,records}),..Default::default()};
 let mut expected=b"semio.canonical-source-identity/v1".to_vec();expected.push(0);expected.extend_from_slice(&2u64.to_be_bytes());serde_json::to_writer(&mut expected,&(&model,&config)).unwrap();
 let(mut cursor,_)=Cursor::admit(2,energy_self_funded(Cursor::constructor_demand())).unwrap().unwrap();let mut actual=Vec::with_capacity(expected.len());
 for _ in 0..1_000_000{let source:Option<&dyn ArtifactCanonicalJson>=match cursor.source_index(){Some(0)=>Some(ArtifactCanonicalTreeSource::view(&model)),Some(1)=>Some(ArtifactCanonicalTreeSource::view(&config)),None=>None,_=>unreachable!()};let step=cursor.advance(source,energy_self_funded(cursor.next_demand())).unwrap();if let Some(byte)=step.byte{actual.push(byte);}if step.ready{break;}}
 assert!(cursor.is_ready());assert_eq!(actual,expected,"all original fields and authored UTF8 match third-party Serde JSON bytes");let expected_digest=*cursor.digest().unwrap();cursor.begin_close();cursor.close_step(energy_self_funded(cursor.next_demand())).unwrap();drop(cursor);
 for stop in [None,Some(0),Some(1),Some(17),Some(113),Some(1000)]{let mut job=NativeEnergyJob::from_preborn(Engine::job(model.clone(),config.clone()).unwrap());let pointers=(job.model() as*const Model as usize,configuration(&job) as*const SimulationConfig as usize,configuration(&job).weather.as_ref().unwrap().records.as_ptr());let mut completed=false;
 for turn in 0..1_000_000{if stop==Some(turn){break;}let demand=job.input_identity.next_demand();assert!(demand.copy_bytes<=4096&&demand.capacity_bytes<=4096);let denied=RetainedCloneGrant{maximum_items:0,..energy_self_funded(demand)};let(step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||advance_input_identity(&mut job, denied).unwrap());assert_eq!(step,Default::default());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));let grant=energy_self_funded(demand);let(step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||advance_input_identity(&mut job, grant).unwrap());assert!(step.fits(grant));assert_ne!(step,Default::default());assert_eq!((heap.requested_bytes,heap.released_bytes),(step.retained_capacity_bytes,step.released_bytes));assert_eq!(pointers,(job.model() as*const Model as usize,configuration(&job) as*const SimulationConfig as usize,configuration(&job).weather.as_ref().unwrap().records.as_ptr()));if let Some(digest)=job.input_identity.digest(){assert_eq!(*digest,expected_digest);assert_eq!(job.cursor().input_identity_bytes,expected.len());assert!(job.cursor().input_identity_ready);completed=true;break;}}
 assert_eq!(completed,stop.is_none());while !job.input_identity.terminal_is_empty(){let demand=job.input_identity.close_demand();assert!(demand.copy_bytes<=4096&&demand.release_bytes<=4096);let denied=RetainedCloneGrant{maximum_items:0,..energy_self_funded(demand)};let(step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||job.input_identity.close_step(denied).unwrap());assert_eq!(step,Default::default());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));let grant=energy_self_funded(demand);let(step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||job.input_identity.close_step(grant).unwrap());assert!(step.fits(grant));assert_eq!((heap.requested_bytes,heap.released_bytes),(step.retained_capacity_bytes,step.released_bytes));}close_owned_job(&mut job);}
}
/// ♻️ Real Energy cancellation delegates original builder/model custody and every physical release to shared quotes.
#[test]
fn energy_precompute_close_delegates_original_factory_quotes_and_physical_receipts(){
 let corpus:serde_json::Value=serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../../../../🧠️precompute/♻️retirement/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let mut observed_turns=0;
 for case in corpus["cases"].as_array().unwrap(){for cutoff in corpus["cutoffs"].as_array().unwrap(){
  let model=match case["model"].as_str().unwrap(){"empty"=>Model::default(),"single"=>test_model_single_zone(),"600"=>semio_s_plugin_energy_engine_bestest::model("600").unwrap(),_=>unreachable!()};let mut builder=PrecomputeBuilder::new(10,10);let limit=if case["complete"].as_bool().unwrap(){usize::MAX}else{cutoff.as_u64().unwrap() as usize};let mut steps=0;while !builder.is_complete()&&steps<limit{builder.step(&model).expect("valid precompute input");steps+=1;assert!(steps<100_000);}
  let mut job=NativeEnergyJob::from_preborn(Engine::job(model,SimulationConfig::default()).unwrap());if case["complete"].as_bool().unwrap(){install_precomputed_model(&mut job, builder.finish());}else{job.precompute=Some(builder);}job.begin_close();
  for _ in 0..100_000{if job.input_identity.terminal_is_empty(){break;}let demand=job.close_demands().unwrap();let step=job.close_on_original(energy_self_funded(demand));assert!(matches!(step,InteractiveJobCloseStep::Pending{..}|InteractiveJobCloseStep::Complete{..}));}assert!(job.input_identity.terminal_is_empty());
  while job.precompute.is_some()||has_precomputed_model(&job)||!job.precompute_close.is_empty(){
   let demand=job.close_demands().unwrap();assert_eq!(precompute_close_demands(&job, 0).unwrap().unwrap(),demand);let full=energy_self_funded(demand);
   for axis in 0..5{let mut denied=full;match axis{0=>denied.maximum_items=0,1 if demand.copy_bytes>0=>denied.maximum_copy_bytes-=1,2 if demand.capacity_bytes>0=>denied.maximum_capacity_bytes-=1,3 if demand.release_bytes>0=>denied.maximum_release_bytes-=1,4 if demand.depth>0=>denied.maximum_depth-=1,_=>continue};let(step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||job.close_on_original(denied));assert!(!heap.overflowed);assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));match step{InteractiveJobCloseStep::Pending{progress}=>assert_eq!(progress,RetainedCloneProgress::default()),_=>panic!("denied original precompute frontier changed state")};assert_eq!(job.close_demands().unwrap(),demand);}
   let(step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||job.close_on_original(full));assert!(!heap.overflowed);let progress=match step{InteractiveJobCloseStep::Pending{progress}|InteractiveJobCloseStep::Complete{progress}=>progress,_=>panic!("quoted original precompute frontier refused")};assert!(progress.fits(full));assert!(heap.requested_bytes<=progress.retained_capacity_bytes);assert!(heap.released_bytes<=progress.released_bytes);observed_turns+=1;assert!(observed_turns<1_000_000);
  }
  close_owned_job(&mut job);assert!(job.terminal_is_empty());
 }}
}


#[test]
fn hourly_zone_power_series_integrate_to_the_ledger_and_exclude_warmup() {
    let law: serde_json::Value = serde_json::from_str(include_str!("power-series.json")).unwrap();
    for case in law["cases"].as_array().unwrap() {
        let (model, mut config) = thermostatted_single_zone();
        config.warmup_days = law["warmupDays"].as_u64().unwrap() as u32;
        config.environment = if case["environment"] == "HeatingDesignDay" { SimulationEnvironment::HeatingDesignDay } else { SimulationEnvironment::CoolingDesignDay };
        let names: Vec<_> = model.zones.iter().map(|zone| zone.name.clone()).collect();
        let result = crate::testing::run_preborn(model, config).unwrap();
        assert_eq!(result.time_series.series.len(), names.len() * law["seriesPerZone"].as_u64().unwrap() as usize);
        let figures = result.figures().expect("run figures");
        for (zone, name) in names.into_iter().enumerate() {
            let load = |kind: &str| if kind == "Heating" { figures.zones[zone].heating_kwh } else { figures.zones[zone].cooling_kwh };
            for kind in ["Heating", "Cooling"] {
                let series = result.time_series.get(&format!("Zone {kind} Power [{name}]")).expect("native hourly power series");
                assert_eq!(series.values.len(), law["hours"].as_u64().unwrap() as usize);
                assert_eq!(series.timestamps_hours, (0..24).map(|hour| hour as f64).collect::<Vec<_>>());
                assert_eq!(series.unit, semio_s_plugin_energy_engine_units::Unit::Watts);
                assert!(series.values.iter().all(|value| value.is_finite() && *value >= 0.0));
                let energy_j = series.values.iter().sum::<f64>() * law["wattsToJoules"].as_f64().unwrap();
                assert!((energy_j / 3_600_000.0 - load(kind)).abs() <= 1e-9 * load(kind).abs().max(1.0));
                assert!(load(case["positive"].as_str().unwrap()) > 0.0, "the design day must deliver real conditioning power");
            }
        }
    }
}

/// 🚫️ The retained job refuses every neutral invalid model in its first stage, naming the rule and the object that broke it.
#[test]
fn invalid_models_are_refused_before_precompute_with_their_rule_and_object() {
    let fixture: serde_json::Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../../../../🔋️model/🧪️tests/🧫️fixtures/refusals.json")).unwrap();
    let base: serde_json::Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../../../../../../../🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏛️bestest-600/🔋️model.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let mut document = base.clone();
        for patch in case["patches"].as_array().unwrap() {
            let pointer = patch["pointer"].as_str().unwrap();
            match pointer.strip_suffix("/-") {
                Some(list) => document.pointer_mut(list).unwrap().as_array_mut().unwrap().push(patch["value"].clone()),
                None => *document.pointer_mut(pointer).unwrap() = patch["value"].clone(),
            }
        }
        let model: Model = semio_framework_pack_json::from_json_str(&document.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let mut job = NativeEnergyJob::from_preborn(Engine::job(model, SimulationConfig::default()).expect("energy admission"));
        for _ in 0..1_000_000 {
            if job.refusal().is_some() || job.stage() != EnergyJobStage::Validate { break; }
            let _ = fixture_step(&mut job, StepBudget::new(1, u64::MAX, ENERGY_BATCH_GRANT), Probe::Original);
        }
        let refusal = job.refusal().unwrap_or_else(|| panic!("the job admitted {case}"));
        assert_eq!((refusal.rule.id(), u64::from(refusal.entity)), (case["rule"].as_str().unwrap(), case["entity"].as_u64().unwrap()), "{case}");
        assert_eq!(job.stage(), EnergyJobStage::Validate);
        close_owned_job(&mut job);
    }
}

#[test]
fn an_ideal_loads_run_publishes_heating_as_a_load_and_no_heating_or_cooling_electricity() {
    use crate::model::{EntityId, EquipmentGain, LightingGain, OutputReportFrequency, OutputVariableSpec};
    use crate::results::ledger::{Carrier, LedgerFigures, Load, Quantity};
    use crate::schedule::{ConstantSchedule, ScheduleId};
    let (mut model, mut config) = thermostatted_single_zone();
    model.surfaces.push(crate::model::Surface { id: EntityId(31), name: "Floor".into(), class: crate::model::SurfaceClass::Floor, vertices_m: vec![[0.0, 0.0, 0.0], [0.0, 2.0, 0.0], [10.0, 2.0, 0.0], [10.0, 0.0, 0.0]], outside_boundary_condition: crate::model::OutsideBoundary::Adiabatic, sun_exposed: false, wind_exposed: false, ..model.surfaces[0].clone() });
    model.lighting.push(LightingGain { id: EntityId(60), zone_id: EntityId(1), schedule_id: ScheduleId(3), watts_per_area: 5.0, radiant_fraction: 0.4, visible_fraction: 0.2, return_air_fraction: 0.0 });
    model.equipment.push(EquipmentGain { id: EntityId(61), zone_id: EntityId(1), schedule_id: ScheduleId(3), watts_per_area: 3.0, radiant_fraction: 0.2, latent_fraction: 0.0 });
    model.output_variables.push(OutputVariableSpec { name: "Zone Mean Air Temperature".into(), key: String::new(), reporting_frequency: OutputReportFrequency::Daily });
    config.schedules.constants.push(ConstantSchedule { id: ScheduleId(3), value: 1.0 });
    let (mut job, ..) = drive_energy_job(NativeEnergyJob::from_preborn(Engine::job(model, config).expect("energy admission")));
    let bytes = job.ledger_bytes().expect("the run published a ledger").to_vec();
    let source = bytes.as_slice();
    let figures = LedgerFigures::read(&source).expect("readable ledger");
    assert_eq!(figures.hours_filled, 24);
    assert!(figures.load(Load::Heating).annual_kwh() > 0.0, "the zone was heated");
    assert!((figures.carrier(Carrier::IdealHeating).annual_kwh() - figures.load(Load::Heating).annual_kwh()).abs() < 1e-9);
    assert!(figures.meters.iter().filter(|meter| meter.carrier == Carrier::Electricity).all(|meter| matches!(meter.end_use, EndUse::InteriorLighting | EndUse::InteriorEquipment | EndUse::Fans)));
    let area = figures.floor_area_m2();
    assert!((area - 20.0).abs() < 1e-9, "the 10 m by 2 m floor, small enough that its gains stay below the wall loss");
    assert!((figures.consumed_energy_kwh() - 8.0 * area * 24.0 / 1000.0).abs() < 1e-6, "lighting and equipment at 8 W/m² for a day");
    assert!((figures.energy_use_intensity().expect("floor area") - figures.site_energy_kwh() / area).abs() < 1e-12);
    assert_eq!(figures.series.len(), 1, "the requested output variable chooses the published series");
    assert_eq!(figures.series[0].spec.quantity, Quantity::AirTemperature);
    assert_eq!(figures.series_values(&source, 0).len(), 1);
    close_owned_job(&mut job);
}

/// ⏱️ Closing a year of hourly samples takes turns per series, not per sample.
#[test]
fn a_year_of_samples_closes_in_turns_independent_of_its_length(){
 let mut table=output::TimeSeriesTable::default();
 table.series.admit(1).unwrap();
 let series=output::TimeSeries{key:"zone".into(),timestamps_hours:(0..8760).map(f64::from).collect(),values:vec![20.0;8760],unit:units::Unit::Dimensionless,admitted_samples:8760};
 assert!(table.series.insert_stable("zone".into(),series).is_ok());
 let mut key=String::new();
 let mut turns=0;
 while retirement::close_time_series_step(&mut table,&mut key,4).is_some()||retirement::close_string_step(&mut key,4).is_some(){turns+=1;assert!(turns<32,"{turns} turns");}
 assert!(table.series.is_empty());
}


#[test]
fn exchanged_simulation_authorities_keep_their_abandonment_slots() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/original-close.json")).unwrap();
    let seeds = law["seeds"].as_array().unwrap();
    let operation = |index: usize| Operation::new(
        allocate_operation_id(),
        RevisionId(law["revision"].as_u64().unwrap()),
        Generation(law["generation"].as_u64().unwrap()),
        seeds[index].as_u64().unwrap(),
    );
    let (a, b) = (operation(0), operation(1));
    let mut first = EnergyJob::new(a, test_model_full_topology(), SimulationConfig::default()).unwrap();
    let mut second = EnergyJob::new(b, test_model_full_topology(), SimulationConfig::default()).unwrap();
    let retained = [first.model().zones.as_ptr(), second.model().zones.as_ptr()];
    std::mem::swap(&mut *first, &mut *second);
    drop(first);
    drop(second);
    for order in law["recoverOrder"].as_array().unwrap() {
        let index = order.as_u64().unwrap() as usize;
        let original = [a, b][index];
        let recovered = EnergyJob::recover_abandoned(original).expect("exact abandoned authority");
        assert_eq!(recovered.model().zones.as_ptr(), retained[index]);
        assert!(EnergyJob::recover_abandoned(original).is_none());
        let mut recovered = NativeEnergyJob::from_preborn(recovered);
        close_owned_job(&mut recovered);
    }
}

#[test]
fn simulation_retirement_fences_raw_turns_and_pending_publication() {
    let operation = Operation::new(allocate_operation_id(), RevisionId(1), Generation(1), 81);
    let mut job = NativeEnergyJob::from_preborn(EnergyJob::new(operation, test_model_full_topology(), SimulationConfig::default()).unwrap());
    set_pending_preview(&mut job);
    InteractiveJob::begin_close(&mut job.job);
    let before = job.numerical_cursor_signature();
    let raw = job.turn(ENERGY_BATCH_GRANT, 1, u64::MAX, |job, cx| Ok(job.run(cx))).unwrap();
    assert!(matches!(raw, EnergyRun::Cancelled));
    assert!(matches!(fixture_step(&mut job, StepBudget::new(1, u64::MAX, ENERGY_BATCH_GRANT), Probe::Original), Seen::Cancelled));
    assert_eq!(job.numerical_cursor_signature(), before);
    assert!(has_pending_preview(&job));
    close_owned_job(&mut job);
}


#[test]
fn simulation_validates_each_surface_before_advancing_its_original_cursor() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/surface-admission.json")).unwrap();
    for case in law["cases"].as_array().unwrap() {
        let mut model = test_model_single_zone();
        model.surfaces[0].vertices_m = serde_json::from_value(case["vertices"].clone()).unwrap();
        let id = model.surfaces[0].id.0;
        let mut job = NativeEnergyJob::from_preborn(Engine::job(model, SimulationConfig::default()).unwrap());
        prepare_input_identity(&mut job);
        let mut examined = 0;
        for _ in 0..1000 {
            let _ = fixture_step(&mut job, StepBudget::new(1, u64::MAX, ENERGY_BATCH_GRANT), Probe::Original);
            if job.refusal().is_some() || surface_validation_progress(&job).is_some_and(|(surface, _)| surface > 0) || job.stage() != EnergyJobStage::Validate { break; }
            if let Some((0, turns)) = surface_validation_progress(&job) {
                if turns > 0 {
                    assert_eq!(turns, examined + 1);
                    examined = turns;
                    let before = surface_validation_progress(&job);
                    let _ = fixture_step(&mut job, StepBudget::new(0, u64::MAX, ENERGY_BATCH_GRANT), Probe::Original);
                    assert_eq!(surface_validation_progress(&job), before);
                }
            }
        }
        if case["accept"] == true {
            assert!(examined > 3, "{}", case["id"]);
            assert!(job.refusal().is_none(), "{}", case["id"]);
            assert!(surface_validation_progress(&job).is_some_and(|(surface, _)| surface > 0));
        } else {
            let refusal = job.refusal().expect("invalid surface refusal");
            assert_eq!((refusal.rule, refusal.entity), (crate::model::ModelRule::SurfaceInvalid, id), "{}", case["id"]);
            assert_eq!(job.stage(), EnergyJobStage::Validate);
        }
        close_owned_job(&mut job);
    }
}


#[test]
fn simulation_precompute_uses_the_validated_original_gross_area() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/surface-admission.json")).unwrap();
    for case in law["cases"].as_array().unwrap().iter().filter(|case| case["grossAreaM2"].is_number()) {
        let (mut model, config) = thermostatted_single_zone();
        model.site.north_axis_deg = 33.0;
        model.surfaces[0].vertices_m = serde_json::from_value(case["vertices"].clone()).unwrap();
        let surface = model.surfaces[0].id;
        let expected = case["grossAreaM2"].as_f64().unwrap();
        let direct = precompute::PrecomputedModel::build(&model, 60, 60).expect("valid precompute input");
        let gross = direct.surfaces.get(&surface).unwrap().gross_area_m2;
        assert!((gross - expected).abs() < 1e-10, "{}: {gross}", case["id"]);
        let mut job = NativeEnergyJob::from_preborn(Engine::job(model, config).unwrap());
        let generation = job.operation().generation;
        for _ in 0..50_000 {
            let outcome = fixture_step(&mut job, StepBudget::new(1, u64::MAX, ENERGY_BATCH_GRANT), Probe::Original);
            if let Some(area) = precomputed_surface_gross_area(&job, surface) {
                assert!((area - expected).abs() < 1e-10, "{}: {area}", case["id"]);
                break;
            }
            assert!(!matches!(outcome, Seen::Fault | Seen::Cancelled), "{}", case["id"]);
            if let Some(mut preview) = job.take_preview_packet(generation).unwrap() {
                job.close_packet(&mut preview);
            }
        }
        assert!(precomputed_surface_gross_area(&job, surface).is_some());
        close_owned_job(&mut job);
    }
}


#[test]
fn precompute_with_admitted_areas_does_not_fall_back_to_a_fan() {
    use precompute::PrecomputeStage;
    let model = test_model_single_zone();
    let mut builder = PrecomputeBuilder::new(60, 60);
    while builder.stage() != PrecomputeStage::Surfaces {
        assert!(!builder.is_complete());
        builder.step(&model).expect("valid precompute input");
    }
    let before = builder.retained_wire_signature();
    let areas = crate::model::FixedTable::default();
    let refusal = builder.step_with_geometry(&model, &areas, &areas).unwrap_err();
    assert_eq!((refusal.rule, refusal.entity), (model::ModelRule::SurfaceInvalid, model.surfaces[0].id.0));
    assert_eq!(builder.retained_wire_signature(), before);
}


#[test]
fn simulation_validates_windows_and_uses_their_area_for_opaque_surfaces() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/window-admission.json")).unwrap();
    let ring = |row: &serde_json::Value| row.as_array().unwrap().iter().map(|p| {
        [p[0].as_f64().unwrap(), 0.0, p[1].as_f64().unwrap()]
    }).collect();
    let example = semio_s_plugin_energy_engine_bestest::model("650").unwrap();
    for case in law["cases"].as_array().unwrap() {
        let (mut model, config) = thermostatted_single_zone();
        let host = model.surfaces[0].id;
        model.surfaces[0].vertices_m = ring(&law["host"]);
        for (index, row) in case["windows"].as_array().unwrap().iter().enumerate() {
            let mut opening = example.fenestrations[0].clone();
            opening.id = model::EntityId(60 + index as u32);
            opening.surface_id = host;
            opening.vertices_m = ring(&row["ring"]);
            opening.area_m2 = row["area"].as_f64().unwrap();
            opening.glazing_construction_id = None;
            model.fenestrations.push(opening);
        }
        if let Some(expected) = case["net"].as_f64() {
            let direct = precompute::PrecomputedModel::build(&model, 60, 60).expect("valid precompute input");
            let area = direct.surfaces.get(&host).unwrap().area_m2;
            assert!((area - expected).abs() < 1e-10, "{}: {area}", case["id"]);
        }
        let mut job = NativeEnergyJob::from_preborn(Engine::job(model, config).unwrap());
        let generation = job.operation().generation;
        let mut finished = false;
        for _ in 0..50_000 {
            let _ = fixture_step(&mut job, StepBudget::new(1, u64::MAX, ENERGY_BATCH_GRANT), Probe::Original);
            if let Some(refusal) = job.refusal() {
                let entity = if case["id"] == "overfilled" { 61 } else { 60 };
                assert!(case["net"].is_null(), "{}", case["id"]);
                assert_eq!((refusal.rule.id(), refusal.entity), (case["refusal"].as_str().unwrap(), entity));
                finished = true;
                break;
            }
            if let Some(area) = precomputed_surface_net_area(&job, host) {
                assert!((area - case["net"].as_f64().unwrap()).abs() < 1e-10, "{}: {area}", case["id"]);
                finished = true;
                break;
            }
            if let Some(mut preview) = job.take_preview_packet(generation).unwrap() {
                job.close_packet(&mut preview);
            }
        }
        assert!(finished, "{}", case["id"]);
        close_owned_job(&mut job);
    }
}

#[test]
fn simulation_refuses_authored_windows_outside_their_host() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/window-containment.json")).unwrap();
    let ring = |row: &serde_json::Value| row.as_array().unwrap().iter().map(|p| [p[0].as_f64().unwrap(), 0.0, p[1].as_f64().unwrap()]).collect();
    let example = semio_s_plugin_energy_engine_bestest::model("650").unwrap();
    for case in law["cases"].as_array().unwrap() {
        let (mut model, config) = thermostatted_single_zone();
        let host = model.surfaces[0].id;
        model.surfaces[0].vertices_m = ring(&case["host"]);
        let mut opening = example.fenestrations[0].clone();
        opening.id = model::EntityId(60);
        opening.surface_id = host;
        opening.vertices_m = ring(&case["window"]);
        opening.area_m2 = 1.0;
        opening.glazing_construction_id = None;
        opening.overhang_depth_m = 0.0;
        opening.fin_depth_m = 0.0;
        model.fenestrations.push(opening);
        let mut job = NativeEnergyJob::from_preborn(Engine::job(model, config).unwrap());
        let generation = job.operation().generation;
        let mut finished = false;
        for _ in 0..50_000 {
            let outcome = fixture_step(&mut job, StepBudget::new(1, u64::MAX, ENERGY_BATCH_GRANT), Probe::Original);
            if let Some(refusal) = job.refusal() {
                assert_eq!((refusal.rule, refusal.entity), (model::ModelRule::FenestrationOutsideHost, 60), "{}", case["id"]);
                assert_eq!(case["contained"].as_bool(), Some(false), "{}", case["id"]);
                finished = true;
                break;
            }
            if precomputed_surface_net_area(&job, host).is_some() {
                assert_eq!(case["contained"].as_bool(), Some(true), "{}", case["id"]);
                finished = true;
                break;
            }
            assert!(!matches!(outcome, Seen::Fault | Seen::Cancelled), "{}", case["id"]);
            if let Some(mut preview) = job.take_preview_packet(generation).unwrap() { job.close_packet(&mut preview); }
        }
        assert!(finished, "{}", case["id"]);
        close_owned_job(&mut job);
    }
}

#[test]
fn direct_precompute_places_interleaved_windows_in_their_host_bays() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/aperture-bays.json")).unwrap();
    let width = law["hostWidth"].as_f64().unwrap();
    let aperture = law["apertureWidth"].as_f64().unwrap();
    let rectangle = |left, right, y, low, high| vec![[left, y, low], [right, y, low], [right, y, high], [left, y, high]];
    let mut model = test_model_single_zone();
    let first = model.surfaces[0].id;
    let second = model::EntityId(first.0 + 1);
    model.surfaces[0].vertices_m = rectangle(0.0, width, 0.0, 0.0, 4.0);
    let mut other = model.surfaces[0].clone();
    other.id = second;
    other.vertices_m = rectangle(0.0, width, 10.0, 0.0, 4.0);
    model.surfaces.push(other);
    let example = semio_s_plugin_energy_engine_bestest::model("650").unwrap();
    for (index, row) in law["windows"].as_array().unwrap().iter().enumerate() {
        let host = row["host"].as_u64().unwrap();
        let mut opening = example.fenestrations[0].clone();
        opening.id = model::EntityId(60 + index as u32);
        opening.surface_id = [first, second][host as usize];
        opening.vertices_m = row["authoredCenter"].as_f64().map(|center| rectangle(center - aperture / 2.0, center + aperture / 2.0, 10.0 * host as f64, 1.0, 2.0)).unwrap_or_default();
        opening.height_m = 1.0;
        opening.sill_height_m = 1.0;
        opening.area_m2 = aperture;
        opening.overhang_depth_m = 0.0;
        opening.fin_depth_m = 0.0;
        model.fenestrations.push(opening);
    }
    let prepared = precompute::PrecomputedModel::build(&model, 60, 60).expect("valid precompute input");
    for (index, row) in law["windows"].as_array().unwrap().iter().enumerate() {
        let opening = prepared.windows.get(&model::EntityId(60 + index as u32)).unwrap();
        let center = opening.polygon.iter().map(|point| point[0]).sum::<f64>() / opening.polygon.len() as f64;
        assert!((center - row["center"].as_f64().unwrap()).abs() < 1e-10);
    }
}

#[test]
fn invalid_projection_depth_reports_its_model_refusal() {
    for (overhang, fin) in [(-0.5, 0.0), (0.0, -0.5)] {
        let (mut model, config) = thermostatted_single_zone();
        let host = model.surfaces[0].id;
        model.surfaces[0].vertices_m = vec![[0.0, 0.0, 0.0], [4.0, 0.0, 0.0], [4.0, 0.0, 3.0], [0.0, 0.0, 3.0]];
        let example = semio_s_plugin_energy_engine_bestest::model("650").unwrap();
        let mut window = example.fenestrations[0].clone();
        window.id = model::EntityId(60);
        window.surface_id = host;
        window.vertices_m = vec![[1.0, 0.0, 1.0], [3.0, 0.0, 1.0], [1.0, 0.0, 2.0]];
        window.area_m2 = 1.0;
        window.glazing_construction_id = None;
        window.overhang_depth_m = overhang;
        window.fin_depth_m = fin;
        model.fenestrations.push(window);
        let mut job = NativeEnergyJob::from_preborn(Engine::job(model, config).unwrap());
        let generation = job.operation().generation;
        for _ in 0..50_000 {
            let outcome = fixture_step(&mut job, StepBudget::new(1, u64::MAX, ENERGY_BATCH_GRANT), Probe::Original);
            if job.refusal().is_some() { break; }
            assert!(!matches!(outcome, Seen::Fault | Seen::Cancelled));
            if let Some(mut preview) = job.take_preview_packet(generation).unwrap() { job.close_packet(&mut preview); }
        }
        let refusal = job.refusal().expect("invalid projection refusal");
        assert_eq!((refusal.rule, refusal.entity), (model::ModelRule::UnsupportedFenestrationProjection, 60));
        close_owned_job(&mut job);
    }
}

/// 🚪️ Retained simulation refuses a door before weather or precompute.
#[test]
fn simulation_refuses_doors_before_precompute() {
    let mut model = test_model_single_zone();
    model.doors.push(crate::model::Door { id: EntityId(41), name: "door".into(), surface_id: model.surfaces[0].id, construction_id: model.surfaces[0].construction_id, area_m2: 1.0, height_m: 2.0, sill_height_m: 0.0, vertices_m: Vec::new() });
    let mut job = NativeEnergyJob::from_preborn(Engine::job(model, SimulationConfig::default()).unwrap());
    for _ in 0..1000 {
        let _ = fixture_step(&mut job, StepBudget::new(1, u64::MAX, ENERGY_BATCH_GRANT), Probe::Original);
        if job.refusal().is_some() { break; }
    }
    let refusal = job.refusal().expect("door capability refusal");
    assert_eq!((refusal.rule, refusal.entity), (crate::model::ModelRule::DoorThermalUnsupported, 41));
    assert_eq!(job.stage(), EnergyJobStage::Validate);
    close_owned_job(&mut job);
}



#[test]
fn later_plant_fluid_fault_never_publishes_a_completed_job() {
    use crate::model::{EntityId,PlantLoopConfig,PlantLoopType};
    let mut model=test_model_single_zone();
    model.plant_loops=vec![
        PlantLoopConfig{id:EntityId(90),name:"supported".into(),loop_type:PlantLoopType::Heating,supply_temperature_c:60.0,return_temperature_c:50.0,design_flow_kg_s:2.0,equipment_ids:vec![]},
        PlantLoopConfig{id:EntityId(91),name:"unsupported".into(),loop_type:PlantLoopType::Heating,supply_temperature_c:101.0,return_temperature_c:50.0,design_flow_kg_s:2.0,equipment_ids:vec![]},
    ];
    let config=SimulationConfig{warmup_days:1,run_period_end_month:1,run_period_end_day:1,environment:SimulationEnvironment::HeatingDesignDay,..Default::default()};
    let mut job=NativeEnergyJob::from_preborn(Engine::job(model,config).unwrap());
    let mut fault=false;
    for _ in 0..1_000_000 {
        match fixture_step(&mut job,StepBudget::new(64,u64::MAX,ENERGY_BATCH_GRANT),Probe::Original) {
            Seen::Fault=>{fault=true;break},
            Seen::Complete(_)=>panic!("a faulting timestep must not publish completed output"),
            Seen::Cancelled=>panic!("faulting job cancelled"),
            _=>{},
        }
    }
    assert!(fault);
    let refusal=job.refusal().expect("the fluid fault retains its typed refusal");
    assert_eq!(refusal.rule,crate::model::ModelRule::PlantFluid);
    assert_eq!(refusal.entity,91);
    job.close_original();
}
