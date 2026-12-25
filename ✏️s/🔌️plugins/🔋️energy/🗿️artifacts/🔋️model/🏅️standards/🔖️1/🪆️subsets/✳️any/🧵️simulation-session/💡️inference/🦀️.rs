//! 💡️ `s.energy.model.simulation`: the numerical [`EnergyJob`] over the artifact's head document as a retained inference, one bounded turn per callback.

use super::run_job::acknowledge_checkpoint;
use super::{CaptureCensus, ModelCapture};
use crate::kernel::{SimulationConfig, SimulationEnvironment};
use crate::model::Model;
use crate::sim::EnergyJob;
use crate::sim_wire::{self, EnergyNumericalBounds};
use crate::snapshot::original::EnergyModelSnapshot;
use semio_framework_job::{Generation, InteractiveJob, InteractiveJobCloseStep, JobOutcomeBorrow, Operation, OperationId, OriginalTurnFailure, RevisionId, StepContext};
use semio_framework_pack_json::JsonMemberPolicy;
use semio_framework_value::retained_clone::RetainedCloneProgress;
use semio_framework_value::{RetirementDemand, ValueError};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{inference_document_pack, ArtifactInferenceDocumentBinding, ArtifactInferenceExecution, ArtifactInferenceExecutionError, ArtifactInferenceExecutionRequest, ArtifactInferenceExecutionStep, ArtifactInferencePayloadContract, ArtifactInferenceService, ArtifactInferenceServiceMetadata, RetainedArtifactInference, INFERENCE_PARTIAL_INTERVAL_US};

/// 🆔️ The inference's schema id.
pub const ENERGY_SIMULATION_INFERENCE_SCHEMA: &str = "s.energy.model.simulation";

/// 📜️ The published request, result and artifact binding.
const CONTRACT: ArtifactInferencePayloadContract = ArtifactInferencePayloadContract {
    payload_schema_id: "s.energy.model.simulation.payload",
    input_schema: include_str!("🧬️schema/📥️request.json"),
    output_schema: include_str!("🧬️schema/📤️result.json"),
    progress_unit: "timesteps",
    artifact_binding: Some(ArtifactInferenceDocumentBinding { field: "", encoding: semio_framework::INFERENCE_ARTIFACT_PACK_MEMBER, required: true }),
    commit: None,
};

/// 🧭️ Stable service identity.
pub const fn energy_simulation_inference_metadata() -> ArtifactInferenceServiceMetadata {
    ArtifactInferenceServiceMetadata { owner: "energy", artifact_kind: "s.energy.model", artifact_schema: "s.energy.model", artifact_schema_version: 1, inference_schema: ENERGY_SIMULATION_INFERENCE_SCHEMA, inference_schema_version: 1, algorithm_version: 1, policy_version: 1, payload: Some(CONTRACT) }
}

/// 🛣️ The production service of the simulation.
pub fn energy_simulation_inference_service() -> ArtifactInferenceService {
    ArtifactInferenceService::new_retained::<SimulationRoute>(energy_simulation_inference_metadata())
}

/// 📥️ The run's own inputs.
#[derive(Clone, Debug, Default, ToValue, FromValue)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct EnergySimulationRequest {
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub environment: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub weather_epw: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub zone_timestep_minutes: Option<u32>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub warmup_days: Option<u32>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub start_month: Option<u8>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub end_month: Option<u8>,
}

/// 📤️ Totals so far; the final result is the last one.
#[derive(Clone, Copy, Debug, Default, ToValue)]
#[value(rename_all = "camelCase")]
struct Totals {
    completed_timesteps: u32,
    total_timesteps: u32,
    heating_kwh: f64,
    cooling_kwh: f64,
    peak_zone_heating_kw: f64,
    peak_zone_cooling_kw: f64,
    facility_electricity_kwh: f64,
}

/// 🚦️ Where one run is.
#[derive(Default)]
enum Phase {
    #[default]
    Admit,
    Census(Box<Capture>),
    Capture(Box<Capture>),
    Simulate(Box<Run>),
    Close(Box<Run>),
    Done,
}

/// 🧲️ The document being read into the numerical model.
struct Capture {
    snapshot: EnergyModelSnapshot,
    template: SimulationConfig,
    census: CaptureCensus,
    model: Option<ModelCapture>,
}

/// 🏃️ The admitted numerical job and its undelivered checkpoint lease.
struct Run {
    job: EnergyJob,
    checkpoint: Option<sim_wire::EnergyWireLease>,
}

#[derive(Default)]
struct SimulationRoute {
    phase: Phase,
    result: Option<Vec<u8>>,
    published_timesteps: u32,
    published_at: Option<u64>,
}

fn refusal(code: &'static str, message: impl Into<String>) -> ArtifactInferenceExecutionError {
    ArtifactInferenceExecutionError::new(code, message)
}

fn original(failure: OriginalTurnFailure) -> ArtifactInferenceExecutionError {
    ArtifactInferenceExecutionError::original(failure, true)
}

/// ⚙️ The run's configuration before the model supplies its schedules and run period.
fn template(request: &EnergySimulationRequest, linked_weather: bool) -> Result<SimulationConfig, ArtifactInferenceExecutionError> {
    let environment = match request.environment.as_deref() {
        None | Some("weatherRunPeriod") => SimulationEnvironment::WeatherRunPeriod,
        Some("heatingDesignDay") => SimulationEnvironment::HeatingDesignDay,
        Some("coolingDesignDay") => SimulationEnvironment::CoolingDesignDay,
        Some(other) => return Err(refusal("artifact-inference.request", format!("unknown environment {other}"))),
    };
    let weather = request.weather_epw.as_deref().map(semio_s_plugin_energy_epw::parse).transpose().map_err(|error| refusal("artifact-inference.weather", format!("{error:?}")))?;
    if environment == SimulationEnvironment::WeatherRunPeriod && weather.is_none() {
        let reason = if linked_weather { "the linked weather artifact is not resolved by this inference" } else { "no weather is given" };
        return Err(refusal("artifact-inference.weather-missing", format!("{reason}: pass `weatherEpw`, or choose a design day `environment`")));
    }
    let minutes = request.zone_timestep_minutes.unwrap_or(60);
    if minutes == 0 || minutes > 60 || 60 % minutes != 0 {
        return Err(refusal("artifact-inference.request", "zoneTimestepMinutes must divide the hour"));
    }
    let warmup_days = request.warmup_days.unwrap_or(7);
    if warmup_days > 365 {
        return Err(refusal("artifact-inference.request", "warmupDays is at most 365"));
    }
    Ok(SimulationConfig { environment, zone_timestep_minutes: minutes, system_timestep_minutes: minutes, warmup_days, weather, ..SimulationConfig::default() })
}

/// 📅️ The last day of `month` in `year`.
fn month_days(year: u16, month: u8) -> u8 {
    match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// 🧮️ Binds the captured model to the template and admits the numerical job.
fn admit_job(operation: Operation, mut model: Model, mut config: SimulationConfig, request: &EnergySimulationRequest) -> Result<EnergyJob, ArtifactInferenceExecutionError> {
    let period = &model.run_period;
    let (start_month, end_month) = (request.start_month.unwrap_or(period.start_month), request.end_month.unwrap_or(period.end_month));
    if !(1..=12).contains(&start_month) || !(1..=12).contains(&end_month) || start_month > end_month {
        return Err(refusal("artifact-inference.request", "startMonth and endMonth must be months, in order"));
    }
    config.run_period_year = period.year;
    config.run_period_start_month = start_month;
    config.run_period_start_day = if request.start_month.is_some() { 1 } else { period.start_day };
    config.run_period_end_month = end_month;
    config.run_period_end_day = if request.end_month.is_some() { month_days(period.year, end_month) } else { period.end_day };
    config.schedules = std::mem::take(&mut model.schedules);
    EnergyJob::new(operation, model, config).map_err(|rejected| refusal("artifact-inference.admission", format!("the model exceeds the numerical bound {:?} of {:?}", rejected.dimension, EnergyNumericalBounds::default())))
}

/// 📊️ The totals the job holds now.
fn totals(job: &EnergyJob) -> Totals {
    let cursor = job.cursor();
    let mut totals = Totals { completed_timesteps: cursor.timestep, total_timesteps: cursor.total_timesteps, facility_electricity_kwh: cursor.facility_electricity_kwh, ..Totals::default() };
    let meters = &job.live_meters().meters;
    let mut index = 0;
    while let Some(meter) = meters.get_index(index) {
        index += 1;
        if meter.name.starts_with("Facility") {
            continue;
        }
        match meter.end_use {
            semio_s_plugin_energy_engine_meters::EndUse::Heating => {
                totals.heating_kwh += meter.energy_j / 3_600_000.0;
                totals.peak_zone_heating_kw = totals.peak_zone_heating_kw.max(meter.peak_demand_w / 1000.0);
            }
            semio_s_plugin_energy_engine_meters::EndUse::Cooling => {
                totals.cooling_kwh += meter.energy_j / 3_600_000.0;
                totals.peak_zone_cooling_kw = totals.peak_zone_cooling_kw.max(meter.peak_demand_w / 1000.0);
            }
            _ => {}
        }
    }
    totals
}

fn publication(request: &ArtifactInferenceExecutionRequest<'_>, payload: Vec<u8>, complete: bool) -> ArtifactInferenceExecution {
    ArtifactInferenceExecution { retirement_progress: Default::default(), canonical_payload: Some(payload), diagnostics: Vec::new(), validity: "valid".into(), quality: if complete { "exact" } else { "partial" }.into(), complete, actual_cache_mode: request.requested_cache_mode.clone() }
}

fn receipt(before: RetainedCloneProgress, after: RetainedCloneProgress) -> RetainedCloneProgress {
    let delta = RetainedCloneProgress { copied_items: after.copied_items - before.copied_items, copied_bytes: after.copied_bytes - before.copied_bytes, retained_capacity_bytes: after.retained_capacity_bytes - before.retained_capacity_bytes, released_bytes: after.released_bytes - before.released_bytes };
    if delta == Default::default() {
        RetainedCloneProgress { copied_items: 1, ..Default::default() }
    } else {
        delta
    }
}

/// ♻️ One close turn of the checkpoint lease and then the job; true once both are gone.
fn close_run(run: &mut Run, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
    if run.checkpoint.is_some() {
        acknowledge_checkpoint(&mut run.job, &mut run.checkpoint, cx)?;
        return Ok(false);
    }
    run.job.begin_close();
    if InteractiveJob::terminal_is_empty(&run.job) {
        return Ok(true);
    }
    Ok(matches!(InteractiveJob::close_step(&mut run.job, cx)?, InteractiveJobCloseStep::Complete { .. }) && InteractiveJob::terminal_is_empty(&run.job))
}

impl SimulationRoute {
    /// 🦶️ Advances the numerical job until the grant is spent; true once it completed and its result is encoded.
    fn simulate(run: &mut Run, result: &mut Option<Vec<u8>>, cx: &mut StepContext<'_>) -> Result<bool, ArtifactInferenceExecutionError> {
        while !cx.should_yield() && cx.retained_grant().maximum_items > 0 {
            let before = (cx.fuel_remaining(), cx.retained_progress());
            if run.checkpoint.is_some() {
                acknowledge_checkpoint(&mut run.job, &mut run.checkpoint, cx).map_err(original)?;
            } else {
                match run.job.step_owned(cx).map_err(original)? {
                    Some(JobOutcomeBorrow::CheckpointReady { .. }) => {
                        acknowledge_checkpoint(&mut run.job, &mut run.checkpoint, cx).map_err(original)?;
                    }
                    Some(JobOutcomeBorrow::Complete { .. }) => {
                        *result = Some(semio_framework_pack_json::to_json_string(&totals(&run.job)).into_bytes());
                        return Ok(true);
                    }
                    Some(JobOutcomeBorrow::Fault { .. }) => return Err(refusal("artifact-inference.faulted", "the simulation faulted")),
                    Some(JobOutcomeBorrow::Cancelled { .. }) => return Err(refusal("artifact-inference.cancelled", "the simulation was cancelled")),
                    _ => {}
                }
            }
            if before == (cx.fuel_remaining(), cx.retained_progress()) {
                break;
            }
        }
        Ok(false)
    }

    /// 👁️ The next partial result, when a timestep was added and the interval passed.
    fn publish(&mut self, request: &ArtifactInferenceExecutionRequest<'_>, now: Option<u64>) -> Option<ArtifactInferenceExecution> {
        if self.published_at.zip(now).is_some_and(|(at, now)| now.saturating_sub(at) < INFERENCE_PARTIAL_INTERVAL_US) {
            return None;
        }
        let Phase::Simulate(run) = &self.phase else { return None };
        let totals = totals(&run.job);
        if totals.completed_timesteps == self.published_timesteps {
            return None;
        }
        self.published_timesteps = totals.completed_timesteps;
        self.published_at = now;
        Some(publication(request, semio_framework_pack_json::to_json_string(&totals).into_bytes(), false))
    }

    fn advance(&mut self, request: &ArtifactInferenceExecutionRequest<'_>, revision: RevisionId, cx: &mut StepContext<'_>) -> Result<(), ArtifactInferenceExecutionError> {
        let parameters = || -> Result<EnergySimulationRequest, ArtifactInferenceExecutionError> {
            let text = std::str::from_utf8(request.canonical_payload).map_err(|error| refusal("artifact-inference.request", error.to_string()))?;
            if text.trim().is_empty() {
                return Ok(EnergySimulationRequest::default());
            }
            semio_framework_pack_json::from_json_str(text, JsonMemberPolicy::Reject).map_err(|error| refusal("artifact-inference.request", error.to_string()))
        };
        self.phase = match std::mem::take(&mut self.phase) {
            Phase::Admit => {
                let pack = inference_document_pack(request.dependencies).ok_or_else(|| refusal("artifact-inference.document-missing", "name the artifact with `artifactId`"))?;
                let snapshot = <EnergyModelSnapshot as pack::snapshot::ArtifactPack>::decode_pack(pack).map_err(|error| refusal("artifact-inference.document", format!("{error:?}")))?;
                let template = template(&parameters()?, snapshot.weather_link.get().is_some())?;
                Phase::Census(Box::new(Capture { snapshot, template, census: CaptureCensus::new(), model: None }))
            }
            Phase::Census(mut capture) => {
                let mut ready = false;
                while !ready && !cx.should_yield() {
                    ready = capture.census.step_one(&capture.snapshot.model.read()).map_err(|message| refusal("artifact-inference.admission", message))?;
                    cx.consume_fuel(1);
                }
                if ready {
                    Phase::Capture(capture)
                } else {
                    Phase::Census(capture)
                }
            }
            Phase::Capture(mut capture) => {
                let Capture { snapshot, model, .. } = &mut *capture;
                let builder = model.get_or_insert_with(ModelCapture::new);
                let mut ready = false;
                while !ready && !cx.should_yield() {
                    ready = builder.step_one(&snapshot.model.read()).map_err(|message| refusal("artifact-inference.admission", message))?;
                    cx.consume_fuel(1);
                }
                if ready {
                    let Capture { snapshot, template, model, .. } = *capture;
                    snapshot.retire().map_err(|error| refusal("artifact-inference.document", error.to_string()))?;
                    let model = model.expect("captured model").finish();
                    model.validate().map_err(|diagnostics| refusal("artifact-inference.model", format!("{diagnostics:?}")))?;
                    let operation = Operation::new(OperationId(request.operation), revision, Generation(request.generation), 0);
                    Phase::Simulate(Box::new(Run { job: admit_job(operation, model, template, &parameters()?)?, checkpoint: None }))
                } else {
                    Phase::Capture(capture)
                }
            }
            Phase::Simulate(mut run) => match Self::simulate(&mut run, &mut self.result, cx) {
                Ok(true) => Phase::Close(run),
                Ok(false) => Phase::Simulate(run),
                Err(error) => {
                    self.phase = Phase::Close(run);
                    return Err(error);
                }
            },
            Phase::Close(mut run) => match close_run(&mut run, cx) {
                Ok(true) => Phase::Done,
                Ok(false) => Phase::Close(run),
                Err(failure) => {
                    self.phase = Phase::Close(run);
                    return Err(original(failure));
                }
            },
            Phase::Done => Phase::Done,
        };
        Ok(())
    }
}

impl RetainedArtifactInference for SimulationRoute {
    fn step(&mut self, request: &ArtifactInferenceExecutionRequest<'_>, revision: RevisionId, cx: &mut StepContext<'_>) -> Result<ArtifactInferenceExecutionStep, ArtifactInferenceExecutionError> {
        if request.cancelled || cx.is_cancelled() {
            return Err(refusal("artifact-inference.cancelled", "the simulation was cancelled"));
        }
        let before = cx.retained_progress();
        let terminal = matches!(self.phase, Phase::Done);
        let execution = if terminal {
            self.result.take().map(|payload| publication(request, payload, true))
        } else {
            self.advance(request, revision, cx)?;
            self.publish(request, cx.now_us())
        };
        Ok(ArtifactInferenceExecutionStep { execution, retained_progress: receipt(before, cx.retained_progress()), terminal })
    }

    fn retirement_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        let (Phase::Simulate(run) | Phase::Close(run)) = &self.phase else { return Ok(RetirementDemand { depth: usize::from(!self.terminal_is_empty()), ..Default::default() }) };
        if run.checkpoint.is_some() {
            return super::run_job::checkpoint_demands(&run.checkpoint);
        }
        if InteractiveJob::terminal_is_empty(&run.job) {
            return Ok(RetirementDemand { depth: 1, ..Default::default() });
        }
        Ok(RetirementDemand { copy_bytes: run.job.next_close_copy_byte_demand()?, capacity_bytes: run.job.next_close_capacity_byte_demand(body)?, release_bytes: run.job.next_close_release_byte_demand()?, depth: run.job.next_close_depth_demand()?.max(1) })
    }

    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<RetainedCloneProgress, OriginalTurnFailure> {
        let before = cx.retained_progress();
        self.result = None;
        self.phase = match std::mem::take(&mut self.phase) {
            Phase::Simulate(mut run) | Phase::Close(mut run) => match close_run(&mut run, cx) {
                Ok(true) => Phase::Done,
                Ok(false) => Phase::Close(run),
                Err(failure) => {
                    self.phase = Phase::Close(run);
                    return Err(failure);
                }
            },
            _ => Phase::Done,
        };
        Ok(receipt(before, cx.retained_progress()))
    }

    fn terminal_is_empty(&self) -> bool {
        matches!(self.phase, Phase::Done | Phase::Admit) && self.result.is_none()
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
