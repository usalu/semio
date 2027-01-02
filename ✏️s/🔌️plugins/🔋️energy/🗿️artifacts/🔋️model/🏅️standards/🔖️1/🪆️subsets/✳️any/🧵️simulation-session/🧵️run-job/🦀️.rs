//! 🧵️ Run job: the interactive job that drives the numerical `EnergyJob` inline and publishes progress ticks.

#[path = "🎟️variant/🦀️.rs"]
pub mod variant;

use crate::kernel::SimulationConfig;
use crate::sim::{EnergyJobAdmission,EnergyJob};
use crate::sim_wire::{EnergyJobCursor, EnergyJobStage, EnergyNumericalBounds, EnergyQualityTier};
use crate::snapshot::original::EnergyModelSnapshot;
use semio_framework_job::{InteractiveJob, InteractiveJobCloseStep, JobOutcomeBorrow, JobOutcomeDescriptor, JobOutcomeKind, JobOutcomeView, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, StepContext};
use semio_framework_job_payload::{RetainedPayloadBuilder, JobPayloadStagedSource, JobPayloadAdmissionFault, JobPayloadStream, RetainedJobPayload};
use semio_framework_value::{RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_tool_run::{ToolRunCounter, ToolRunIdentity, ToolRunProgress, ToolRunState, ToolRunStepArg, ToolRunStepKind, ToolRunStepRing, ToolRunTickWriter};
use semio_framework_tool_run_tick_wire::{ToolRunTickWireCursor, ToolRunTickPayloadSource};
use std::sync::Arc;
use std::mem::{size_of,MaybeUninit};
use semio_framework_value::retirement::controlled::ControlledRetirement;
use crate::sim_wire;
use crate::results::ledger::{end_use_kwh, EndUse, LEDGER_TOTAL_BYTES};
use super::{EnergyTickPublication, CaptureCensus, ResultSources, ENERGY_PAYLOAD_TICK_INTERVAL, EnergySimulationRunCounter, EnergySimulationRunReason, EnergySimulationRunStage, ModelCapture};
use semio_s_artifact_energy_model_native_mutations::row::air_design::validation::AirDesignValidation;

//#region 🧵️RunJob
fn weather_fault(code: &'static str, message: &'static str) -> semio_framework::Fault {
    semio_framework::Fault::new(semio_framework::FaultOrigin::App, semio_framework::FaultCode::new(code), message)
}

type SnapshotClose=ControlledRetirement<semio_framework_value::retirement::arc_custody::ArcLease<EnergyModelSnapshot>>;
fn construction_demand(copy_bytes:usize)->semio_framework_job::OriginalConstructionDemand{semio_framework_job::OriginalConstructionDemand{items:1,copy_bytes,capacity_bytes:0,release_bytes:0,depth:1}}
fn variation_preserves_air_design(parameter:crate::variation::Parameter)->bool{use crate::variation::Parameter::*;match parameter{MaterialThickness|MaterialConductivity|WindowUValue|WindowShgc|NorthAxis|InfiltrationRate|LightingPower|EquipmentPower=>true}}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EnergyRunPhase {
    Weather,
    Census,
    Capture,
    Admit,
    Simulate,
    Settled,
}

/// 🏁️ How the run ended; the lent outcome carries only empty marker payloads because the tool-run driver reads the ticks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EnergyRunSettled {
    Complete,
    Fault,
    Cancelled,
}

/// 🎟️ What one bounded grant of the run produced.
enum EnergyRunGrant {
    Continue,
    Activity,
    Timestep,
    Settled(EnergyRunSettled),
}

/// 🧭️ What one internal step decided before any outcome is lent to the caller.
enum EnergyRunAction {
    Yield,
    Cancelled,
    Publish,
    Settled(EnergyRunSettled),
}

/// 🏷️ Empty marker payloads lent as the settled outcome's payloads.
struct EnergyRunMarkers {
    pub(super) state: RetainedJobPayload,
    output: RetainedJobPayload,
    fault: RetainedJobPayload,
}

impl EnergyRunMarkers {
    pub(super) fn new() -> Self {
        Self { state: RetainedJobPayload::empty(JobPayloadStream::CommitState), output: RetainedJobPayload::empty(JobPayloadStream::CommitOutput), fault: RetainedJobPayload::empty(JobPayloadStream::Fault) }
    }
}

/// 🧭️ The run's projection of the numerical cursor: timestep units, tier publications and the live meter.
#[derive(Clone, Copy, Debug)]
pub(super) struct EnergyRunCursor {
    pub(super) input_identity_bytes: u64,
    pub(super) heating_wh:u64,
    pub(super) cooling_wh:u64,
    pub(super) weather_source_bytes:u64,
    pub(super) weather_records:u64,
    pub(super) input_identity_ready: bool,
    pub(super) stage: EnergyJobStage,
    pub(super) tier: EnergyQualityTier,
    timestep: u32,
    pub(super) total_timesteps: u32,
    warmup_hours: u32,
    pub(super) warmup_timesteps: u64,
    pub(super) run_timesteps: u64,
    pub(super) tiers_published: u64,
    pub(super) facility_electricity_kwh: f64,
    /// 🧱️ Set whenever a quality tier was published, so the next tick carries a fresh per-surface map.
    surface_payload_due: bool,
}

impl EnergyRunCursor {
    pub(super) fn new() -> Self {
        Self { input_identity_bytes: 0, heating_wh:0,cooling_wh:0,weather_source_bytes:0,weather_records:0, input_identity_ready: false, stage: EnergyJobStage::Validate, tier: EnergyQualityTier::SteadyStateEstimate, timestep: 0, total_timesteps: 0, warmup_hours: 0, warmup_timesteps: 0, run_timesteps: 0, tiers_published: 0, facility_electricity_kwh: 0.0, surface_payload_due: false }
    }

    pub(super) fn completed(&self) -> u64 {
        self.warmup_timesteps + self.run_timesteps
    }

    fn is_warmup(stage: EnergyJobStage) -> bool {
        matches!(stage, EnergyJobStage::WarmupTimestep | EnergyJobStage::WarmupConvergence)
    }

    fn publish_tier(&mut self, writer: &mut ToolRunTickWriter) {
        let kwh = (self.facility_electricity_kwh * 1_000.0).round() / 1_000.0;
        let args = [ToolRunStepArg::Float(kwh), ToolRunStepArg::Unsigned(self.run_timesteps), ToolRunStepArg::Unsigned(u64::from(self.total_timesteps))];
        let _ = writer.step(ToolRunStepKind::Success, EnergySimulationRunStage::of(self.stage).index(), EnergySimulationRunReason::of_tier(self.tier).code(), None, &args);
        self.tiers_published += 1;
        self.surface_payload_due = true;
    }

    /// 🔭️ Folds actual numerical activity while keeping identity bytes separate from timestep counters.
    pub(super) fn observe(&mut self, cursor: EnergyJobCursor, writer: &mut ToolRunTickWriter) -> bool {
        let input_progress = cursor.input_identity_bytes as u64 / 4096 > self.input_identity_bytes / 4096 || cursor.input_identity_ready && !self.input_identity_ready;
        self.input_identity_bytes = cursor.input_identity_bytes as u64;
        self.input_identity_ready = cursor.input_identity_ready;
        let warmup = self.stage == EnergyJobStage::WarmupTimestep && cursor.stage == EnergyJobStage::WarmupConvergence;
        let run = cursor.timestep > self.timestep;
        self.warmup_timesteps += u64::from(warmup);
        self.run_timesteps += u64::from(cursor.timestep.saturating_sub(self.timestep));
        if Self::is_warmup(self.stage) && !Self::is_warmup(cursor.stage) && self.warmup_timesteps < u64::from(cursor.warmup_hours) {
            let _ = writer.step(ToolRunStepKind::Info, EnergySimulationRunStage::Warmup.index(), EnergySimulationRunReason::WarmupConverged.code(), None, &[ToolRunStepArg::Unsigned(self.warmup_timesteps)]);
        }
        self.timestep = cursor.timestep;
        self.total_timesteps = cursor.total_timesteps;
        self.warmup_hours = cursor.warmup_hours;
        self.facility_electricity_kwh = cursor.facility_electricity_kwh;
        if cursor.tier != self.tier {
            self.publish_tier(writer);
            self.tier = cursor.tier;
        }
        self.stage = cursor.stage;
        warmup || run || input_progress
    }

    pub(super) fn progress(&self, identity: ToolRunIdentity, state: ToolRunState, stage: EnergySimulationRunStage) -> ToolRunProgress {
        let values = [self.warmup_timesteps, self.run_timesteps, self.tiers_published, (self.facility_electricity_kwh * 1_000.0).round().max(0.0) as u64, self.input_identity_bytes,self.heating_wh,self.cooling_wh,self.weather_source_bytes,self.weather_records];
        ToolRunProgress {
            identity,
            sequence: 0,
            state,
            stage: stage.index(),
            completed: self.completed(),
            total: (stage.index() >= EnergySimulationRunStage::Run.index()).then(|| self.warmup_timesteps + u64::from(self.total_timesteps)),
            counters: EnergySimulationRunCounter::ALL.iter().zip(values).map(|(counter, value)| ToolRunCounter { counter: counter.index(), value }).collect(),
            units_per_second: 0.0,
            conflicts: 0,
            steps: ToolRunStepRing::new(),
        }
    }
}

/// ⏱️ The shortest pause between two progress ticks: four a second read as live.
const ENERGY_TICK_PAUSE_US: u64 = 250_000;
/// ⏱️ The longest pause between two progress ticks, however long the previous one took.
const ENERGY_LONGEST_TICK_PAUSE_US: u64 = 1_000_000;
/// ⏲️ The longest visit of the run job, so that an edit or a cancel never waits noticeably.
const ENERGY_VISIT_US: u64 = 40_000;
/// ⚖️ Compute time granted per unit of time the previous tick took to deliver.
const ENERGY_COMPUTE_SHARE: u64 = 4;

/// ⏯️ The simulation `runJob`: captures the run's base model in bounded grants, admits the numerical
/// `EnergyJob` and steps it inline under the caller's physical work and deadline. It flushes a tick for input activity,
/// a computed timestep or settlement; the semantic completed count retains timestep units and the
/// settled outcome (`Complete` with the numerical commit candidate, `Fault`, `Cancelled`) follows on the next call.
pub struct EnergySimulationRunJob {
    identity: ToolRunIdentity,
    weather_source: Option<super::EnergyWeatherSource>,
    record_due: bool,
    /// 🎛️ The settings a parametric run writes into its private copy of the model, at most one per axis.
    variation: [Option<crate::variation::Setting>; crate::variation::MAXIMUM_AXES],
    variation_cursor: crate::variation::CaptureSettingCursor,
    variant: Option<crate::run_queue::VariantTag>,
    held_back: bool,
    linked_weather: Option<super::weather::LinkedWeather>,
    portable_weather: Option<super::weather::portable::PortableWeather>,
    writer: Option<ToolRunTickWriter>,
    writer_close:Option<ControlledRetirement<ToolRunTickWriter>>,
    tick_pending:bool,
    surface_requested:bool,
    pending_state:ToolRunState,
    pub(super) snapshot: Option<Arc<EnergyModelSnapshot>>,
    pub(super) template: Option<SimulationConfig>,
    template_close:Option<ControlledRetirement<SimulationConfig>>,
    snapshot_close:Option<SnapshotClose>,
    construction:crate::Construction,
    phase: EnergyRunPhase,
    census: CaptureCensus,
    capture: Option<ModelCapture>,
    capture_close: Option<ControlledRetirement<crate::model::Model>>,
    pub(super) numerical: Option<EnergyJob>,
    admission_model:Option<crate::model::Model>,
    admission:Option<EnergyJobAdmission>,
    schedules_close:Option<ControlledRetirement<crate::schedule::ScheduleSet>>,
    admission_stage:u8,
    air_design_index:usize,
    air_design_prior:usize,
    air_design_validation:AirDesignValidation,
    checkpoint: Option<sim_wire::EnergyWireLease>,
    cursor: EnergyRunCursor,
    /// 🧱️ The run timesteps the last published result payload covered.
    payload_published_at: u64,
    tick_started_us: u64,
    next_tick_us: u64,
    pub(super) settled: Option<EnergyRunSettled>,
    publication: Option<Box<EnergyTickPublication>>,
    markers: EnergyRunMarkers,
    closing: bool,
}

impl EnergySimulationRunJob {
    pub fn new(identity: ToolRunIdentity, snapshot: Arc<EnergyModelSnapshot>, template: SimulationConfig) -> Self {
        let phase=if snapshot.weather_link.is_some(){EnergyRunPhase::Weather}else{EnergyRunPhase::Census};
        Self {
            identity,
            weather_source:None,
            record_due:false,
            variation:[None;crate::variation::MAXIMUM_AXES],
            variation_cursor:Default::default(),
            variant:None,
            held_back:false,
            linked_weather:None,
            portable_weather:None,
            writer: Some(ToolRunTickWriter::new(identity)),
            writer_close:None,
            tick_pending:false,
            surface_requested:false,
            pending_state:ToolRunState::Running,
            snapshot: Some(snapshot),
            template:Some(template),
            template_close:None,
            snapshot_close:None,
            construction:Default::default(),
            phase,
            census: CaptureCensus::new(),
            capture: None,
            capture_close: None,
            numerical: None,
            admission_model:None,
            admission:None,
            schedules_close:None,
            admission_stage:0,
            air_design_index:0,
            air_design_prior:0,
            air_design_validation:Default::default(),
            checkpoint: None,
            cursor: EnergyRunCursor::new(),
            payload_published_at: 0,
            tick_started_us: 0,
            next_tick_us: 0,
            settled: None,
            publication: None,
            markers: EnergyRunMarkers::new(),
            closing: false,
        }
    }

    /// 🚪️ The one way a document starts a run: its weather link names the source, a document without one is refused, and a linked
    /// artifact is read through `resolve`. No path reaches the synthetic climate unless the document selects it.
    pub fn for_document(identity: ToolRunIdentity, snapshot: Arc<EnergyModelSnapshot>, mut template: SimulationConfig, port: semio_plugin_decl_views::tool_run_contract::ToolRunJobPort, resolve: impl FnOnce(&store::ArtifactLink, std::task::Waker) -> Result<semio_plugin_actor_host::requests::SharedRequestReceiver, semio_framework::Fault>) -> Result<Self, semio_framework::Fault> {
        let Some(link) = snapshot.weather_link.get().clone() else {
            return Err(weather_fault("energy.weather.required", "Choose a weather source before running the simulation. / Vor der Simulation eine Wetterquelle wählen."));
        };
        if link.target.dialect.artifact_kind != "s.stdio.epw" || link.target.dialect.standard != "energyplus" || link.target.dialect.subset != "*" {
            return Err(weather_fault("energy.weather.dialect", "The weather link must address a Stdio EPW EnergyPlus artifact. / Die Wetterverknüpfung muss auf ein Stdio-EPW-EnergyPlus-Artefakt verweisen."));
        }
        let captured = snapshot.selected_portable_weather().is_some();
        let source = if captured { super::EnergyWeatherSource::Linked } else { super::EnergyWeatherSource::of(&link) };
        template.environment = source.environment();
        template.weather = None;
        let mut job = Self::new(identity, snapshot, template);
        job.weather_source = Some(source);
        match source {
            super::EnergyWeatherSource::Linked => {
                if captured {
                    job.portable_weather=Some(super::weather::portable::PortableWeather::new());
                    return Ok(job);
                }
                let receiver = resolve(&link, port.request_waker())?;
                Ok(job.with_linked_weather(receiver, port))
            }
            super::EnergyWeatherSource::DenverTmy3 => {
                let weather = super::weather_sources::denver_weather().ok_or_else(|| weather_fault("energy.weather.built-in", "The built-in Denver weather file could not be read. / Die mitgelieferte Denver-Wetterdatei konnte nicht gelesen werden."))?;
                job.cursor.weather_records = weather.records.len() as u64;
                job.template.as_mut().expect("a new run holds its template").weather = Some(weather.clone());
                job.phase = EnergyRunPhase::Census;
                job.record_due = true;
                Ok(job)
            }
            _ => {
                job.phase = EnergyRunPhase::Census;
                job.record_due = true;
                Ok(job)
            }
        }
    }

    /// 🌦️ Binds a real actor-minted linked weather reply before any numerical source is admitted.
    pub fn with_linked_weather(mut self, receiver: semio_plugin_actor_host::requests::SharedRequestReceiver, port: semio_plugin_decl_views::tool_run_contract::ToolRunJobPort) -> Self {
        self.linked_weather=Some(super::weather::LinkedWeather::new(receiver,port));
        self.phase=EnergyRunPhase::Weather;
        self
    }

    /// 🎛️ Creates a direct run with the queue-issued variant before any capture starts.
    pub fn new_variant(snapshot: Arc<EnergyModelSnapshot>, template: SimulationConfig, variant: variant::VariantTicket) -> Self {
        Self::new(variant.identity, snapshot, template).variant(variant)
    }

    /// 🌦️ Creates a document-weather run with the variant fixed before the job is returned.
    pub fn for_document_variant(snapshot: Arc<EnergyModelSnapshot>, template: SimulationConfig, port: semio_plugin_decl_views::tool_run_contract::ToolRunJobPort, variant: variant::VariantTicket, resolve: impl FnOnce(&store::ArtifactLink, std::task::Waker) -> Result<semio_plugin_actor_host::requests::SharedRequestReceiver, semio_framework::Fault>) -> Result<Self, semio_framework::Fault> {
        Self::for_document(variant.identity, snapshot, template, port, resolve).map(|job| job.variant(variant))
    }

    fn variant(mut self, variant: variant::VariantTicket) -> Self {
        self.variant = Some(variant.tag);
        self.variation = variant.settings;
        self
    }

    /// ⏸️ A normal run started while parametric runs are in progress refuses with that reason.
    pub fn held_back(mut self, held_back: bool) -> Self {
        self.held_back = held_back;
        self
    }

    fn stage(&self) -> EnergySimulationRunStage {
        if self.phase==EnergyRunPhase::Weather { return EnergySimulationRunStage::Prepare; }
        if self.numerical.is_some() {
            EnergySimulationRunStage::of(self.cursor.stage)
        } else {
            EnergySimulationRunStage::Capture
        }
    }

    fn write_record(&mut self) {
        let (Some(source), Some(template), Some(writer)) = (self.weather_source, self.template.as_ref(), self.writer.as_mut()) else { return };
        let settings = super::EnergyRunSettings { zone_timestep_minutes: template.zone_timestep_minutes, system_timestep_minutes: template.system_timestep_minutes, warmup_days: template.warmup_days };
        super::write_run_record(writer, EnergySimulationRunStage::Prepare.index(), source, template.weather.as_ref(), settings);
        if let Some(tag) = self.variant {
            let _ = writer.step(ToolRunStepKind::Info, EnergySimulationRunStage::Prepare.index(), EnergySimulationRunReason::Variant.code(), None, &[ToolRunStepArg::Unsigned(tag.queue), ToolRunStepArg::Unsigned(u64::from(tag.round)), ToolRunStepArg::Unsigned(u64::from(tag.entry))]);
        }
        self.record_due = false;
    }

    fn refuse(&mut self, reason: EnergySimulationRunReason, args: &[ToolRunStepArg]) -> EnergyRunGrant {
        let stage = self.stage().index();
        let _ = self.writer.as_mut().expect("original running tick writer").step(ToolRunStepKind::Danger, stage, reason.code(), None, args);
        self.phase = EnergyRunPhase::Settled;
        EnergyRunGrant::Settled(EnergyRunSettled::Fault)
    }

    fn census_one(&mut self,cx:&mut StepContext<'_>)->Result<EnergyRunGrant,semio_framework_job::OriginalTurnFailure>{
        let Some(snapshot)=self.snapshot.as_ref()else{return Ok(self.refuse(EnergySimulationRunReason::CaptureRejected,&[]))};
        let view=snapshot.model.read();let copied=size_of::<CaptureCensus>()+size_of_val(&view);
        let complete=self.construction.run_flag(cx,construction_demand(copied),||{let ready=self.census.step_one(&view).map_err(|message|ValueError::literal(ValueRefusalKind::OwnershipLimit,message))?;Ok((ready,RetainedCloneProgress{copied_items:1,copied_bytes:copied,..Default::default()}))})?;
        if complete==Some(true){self.phase=EnergyRunPhase::Capture;}
        Ok(EnergyRunGrant::Continue)
    }

    fn capture_one(&mut self,cx:&mut StepContext<'_>)->Result<EnergyRunGrant,semio_framework_job::OriginalTurnFailure>{
        if self.capture.is_none(){let copied=size_of::<ModelCapture>()*2;self.construction.run_into(cx,&mut self.capture,construction_demand(copied),||Ok((ModelCapture::new(),RetainedCloneProgress{copied_items:1,copied_bytes:copied,..Default::default()})))?;return Ok(EnergyRunGrant::Continue)}
        let Some(snapshot)=self.snapshot.as_ref()else{return Ok(self.refuse(EnergySimulationRunReason::CaptureRejected,&[]))};
        if self.capture.as_mut().unwrap().step_original(&snapshot.model.read(),cx)?==Some(true){self.phase=EnergyRunPhase::Admit;}
        Ok(EnergyRunGrant::Continue)
    }

    fn admit(&mut self,cx:&mut StepContext<'_>)->Result<EnergyRunGrant,semio_framework_job::OriginalTurnFailure>{
        if self.admission_stage==0{let copied=size_of::<ModelCapture>()+size_of::<crate::model::Model>();self.construction.run_flag(cx,construction_demand(copied),||{if self.variation.iter().flatten().any(|setting|!variation_preserves_air_design(setting.parameter)){return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"variation changes the air-design validation authority"));}self.admission_model=Some(self.capture.take().ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"original Energy capture is absent at numerical admission"))?.finish());self.admission_stage=1;Ok((true,RetainedCloneProgress{copied_items:1,copied_bytes:copied,..Default::default()}))})?;return Ok(EnergyRunGrant::Continue)}
        if self.admission_stage==1 && self.variation_cursor.pending(&self.variation) {
            let copied = 2 * size_of::<crate::variation::CaptureSettingCursor>() + 2 * size_of::<crate::variation::Setting>();
            let demand = RetirementDemand { copy_bytes:copied, depth:1, ..Default::default() };
            if cx.should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(EnergyRunGrant::Continue); }
            let model = self.admission_model.as_mut().ok_or_else(|| ValueError::invariant("captured Energy model is absent"))?;
            let applied = self.variation_cursor.step(model, &self.variation);
            cx.consume_retained(RetainedCloneProgress { copied_items:1, copied_bytes:copied, ..Default::default() })?;
            cx.consume_fuel(1);
            return Ok(if applied.is_ok() { EnergyRunGrant::Continue } else { self.refuse(EnergySimulationRunReason::AdmissionRejected, &[]) });
        }
        if self.admission_stage==1 && self.air_design_index<self.admission_model.as_ref().ok_or_else(||ValueError::invariant("captured Energy model is absent"))?.air_system_designs.len(){
            let model=self.admission_model.as_ref().unwrap();let design=&model.air_system_designs[self.air_design_index];let id=design.id.0;
            if self.air_design_prior<self.air_design_index {
                let demand=RetirementDemand{copy_bytes:2*size_of::<crate::model::EntityId>()+size_of::<usize>(),depth:1,..Default::default()};
                if !cx.retained_work_can_enter(demand)||cx.should_yield(){return Ok(EnergyRunGrant::Continue)}
                let prior=&model.air_system_designs[self.air_design_prior];let duplicate=prior.id==design.id||prior.air_loop_id==design.air_loop_id;self.air_design_prior+=1;
                cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})?;cx.consume_fuel(1);
                if duplicate{return Ok(self.refuse(EnergySimulationRunReason::AirDesignInvalid,&[ToolRunStepArg::Unsigned(u64::from(id))]));}
                return Ok(EnergyRunGrant::Continue)
            }
            let snapshot=self.snapshot.as_ref().ok_or_else(||ValueError::invariant("captured Energy snapshot is absent"))?;let view=snapshot.model.read();
            let mut demand=self.air_design_validation.demand(&view)?;demand.copy_bytes=demand.copy_bytes.checked_add(size_of::<AirDesignValidation>()+2*size_of::<usize>()).ok_or_else(||ValueError::invariant("air validation quote overflow"))?;
            let work=self.air_design_validation.work_demand(&view)?;if cx.should_yield()||!cx.retained_work_can_enter(demand)||cx.fuel_remaining()<work{return Ok(EnergyRunGrant::Continue)}
            let outcome=self.air_design_validation.step(design,&view,cx.retained_grant(),work);cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})?;cx.consume_fuel(work);
            match outcome{Ok((true,_))=>{self.air_design_index+=1;self.air_design_prior=0;self.air_design_validation=Default::default();},Ok((false,_))=>{},Err(_)=>return Ok(self.refuse(EnergySimulationRunReason::AirDesignInvalid,&[ToolRunStepArg::Unsigned(u64::from(id))]))}
            return Ok(EnergyRunGrant::Continue)
        }
        if self.admission_stage==1{let copied=size_of::<crate::schedule::ScheduleSet>()+2*size_of::<ControlledRetirement<crate::schedule::ScheduleSet>>();self.construction.run_flag(cx,construction_demand(copied),||{let original=std::mem::take(&mut self.template.as_mut().unwrap().schedules);self.schedules_close=Some(ControlledRetirement::new(original).map_err(|(error,original)|{self.template.as_mut().unwrap().schedules=original;error})?);self.admission_stage=2;Ok((true,RetainedCloneProgress{copied_items:1,copied_bytes:copied,..Default::default()}))})?;return Ok(EnergyRunGrant::Continue)}
        if self.admission_stage==2{
            if self.schedules_close.as_ref().ok_or_else(||ValueError::invariant("energy schedule close owner is absent"))?.terminal_is_empty(){let d=RetirementDemand{copy_bytes:size_of::<Option<ControlledRetirement<crate::schedule::ScheduleSet>>>(),depth:1,..Default::default()};crate::sim_retirement::energy_effect_step(cx,d,|effect|{self.schedules_close=None;self.admission_stage=3;crate::effect_move(effect,RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})})?;}
            else{let close=self.schedules_close.as_mut().ok_or_else(||ValueError::invariant("energy schedule close owner is absent"))?;let d=close.selected_demand(4096)?;crate::sim_retirement::energy_effect_step(cx,d,|effect|crate::settled_step(close.step(4096,effect)))?;}
            return Ok(EnergyRunGrant::Continue)
        }
        if self.admission_stage==3{let copied=2*size_of::<crate::schedule::ScheduleSet>()+std::mem::size_of_val(&self.admission_model.as_ref().ok_or_else(||ValueError::invariant("energy admission model is absent"))?.run_period);self.construction.run_flag(cx,construction_demand(copied),||{let model=self.admission_model.as_mut().ok_or_else(||ValueError::invariant("energy admission model is absent"))?;let config=self.template.as_mut().ok_or_else(||ValueError::invariant("energy run template is absent"))?;config.run_period_year=model.run_period.year;config.run_period_start_month=model.run_period.start_month;config.run_period_start_day=model.run_period.start_day;config.run_period_end_month=model.run_period.end_month;config.run_period_end_day=model.run_period.end_day;config.schedules=std::mem::take(&mut model.schedules);self.admission_stage=4;Ok((true,RetainedCloneProgress{copied_items:1,copied_bytes:copied,..Default::default()}))})?;return Ok(EnergyRunGrant::Continue)}
        let base=u64::from_be_bytes(self.identity.base_revision[..8].try_into().unwrap());let operation=semio_framework_job::Operation::new(cx.operation(),semio_framework_job::RevisionId(base),cx.generation(),self.identity.id.run^base);
        if self.admission_stage==4{if EnergyJobAdmission::begin(operation,EnergyNumericalBounds::default(),&mut self.admission_model,&mut self.template,&mut self.admission,cx)?{self.admission_stage=5;}return Ok(EnergyRunGrant::Continue)}
        if self.admission_stage==5{let admission=self.admission.as_mut().unwrap();if admission.step(cx)?{if admission.rejection().is_some(){return Ok(self.refuse(EnergySimulationRunReason::AdmissionRejected,&[]))}self.admission_stage=6;}return Ok(EnergyRunGrant::Continue)}
        if self.admission_stage==6{if self.admission.as_mut().unwrap().take(&mut self.numerical,cx)?{if let Some(job)=self.numerical.as_mut(){job.publishes_packets=false;}self.admission_stage=7;}return Ok(EnergyRunGrant::Continue)}
        let copied=size_of::<Option<EnergyJobAdmission>>();let d=RetirementDemand{copy_bytes:copied,depth:1,..Default::default()};crate::sim_retirement::energy_effect_step(cx,d,|effect|{assert!(self.admission.as_ref().unwrap().terminal_is_empty());self.admission=None;self.phase=EnergyRunPhase::Simulate;crate::effect_move(effect,RetainedCloneProgress{copied_items:1,copied_bytes:copied,..Default::default()})})?;Ok(EnergyRunGrant::Continue)
    }

    /// 🦶️ Lends the actual original work and retained stock to the numerical child until its next timestep.
    fn simulate(&mut self, cx: &mut StepContext<'_>, claim:&mut semio_framework_job::OriginalJobReturnClaim<'_>) -> Result<EnergyRunGrant, semio_framework_job::OriginalTurnFailure> {
        let Self { numerical, checkpoint, cursor, writer, phase, .. } = self;
        let Some(job) = numerical.as_mut() else { return Ok(EnergyRunGrant::Settled(EnergyRunSettled::Fault)) };
        if checkpoint.is_some() {
            acknowledge_checkpoint(job, checkpoint, cx)?;
            return Ok(EnergyRunGrant::Continue);
        }
        let writer=writer.as_mut().expect("original numerical tick writer");
        loop {
            if cx.should_yield()||cx.retained_grant().maximum_items==0 {
                return Ok(EnergyRunGrant::Continue);
            }
            let before = (cx.fuel_remaining(), cx.retained_progress());
            let grant = cx.retained_grant();
            let deadline = cx.deadline_us();
            let fuel = cx.fuel_remaining().min(semio_framework_job::INTERACTIVE_LANE_FUEL);
            let seen = cx.with_original_work_loan(fuel, deadline, |cx| cx.with_retained_loan(grant, |cx| {
                Ok(match InteractiveJob::step(job, cx, claim) {
                    semio_framework_job::InteractiveJobStep::Continuation(failure) => return Err(failure),
                    semio_framework_job::InteractiveJobStep::Outcome(outcome) => match outcome {
                        None | Some(JobOutcomeBorrow::Yield { .. }) => EnergyChildSeen::Yield,
                        Some(JobOutcomeBorrow::PreviewReady { .. }) => EnergyChildSeen::Preview,
                        Some(JobOutcomeBorrow::CheckpointReady { .. }) => EnergyChildSeen::Checkpoint,
                        Some(JobOutcomeBorrow::Complete { .. }) => EnergyChildSeen::Complete,
                        Some(JobOutcomeBorrow::Fault { .. }) => EnergyChildSeen::Fault,
                        Some(JobOutcomeBorrow::Cancelled { .. }) => EnergyChildSeen::Cancelled,
                    },
                })
            }))?;
            let settled = match seen {
                EnergyChildSeen::Yield | EnergyChildSeen::Preview => None,
                EnergyChildSeen::Checkpoint => { acknowledge_checkpoint(job, checkpoint, cx)?; None },
                EnergyChildSeen::Complete => {
                    cursor.observe(job.cursor(), writer);
                    cursor.publish_tier(writer);
                    Some(EnergyRunSettled::Complete)
                }
                EnergyChildSeen::Fault => {
                    let reason = match job.weather_fault {
                        Some(crate::sim::WeatherFault::ChronologyRejected) => EnergySimulationRunReason::WeatherChronology,
                        Some(crate::sim::WeatherFault::RunHourMissing) => EnergySimulationRunReason::WeatherRunHourMissing,
                        Some(crate::sim::WeatherFault::SlotRejected) | None => EnergySimulationRunReason::SimulationFaulted,
                    };
                    let (reason, args) = match job.refusal() {
                        Some(refusal) => (EnergySimulationRunReason::ModelRefused(refusal.rule), vec![ToolRunStepArg::Unsigned(u64::from(refusal.entity))]),
                        None if reason == EnergySimulationRunReason::SimulationFaulted => (reason, vec![ToolRunStepArg::Unsigned(cursor.completed())]),
                        None => (reason, Vec::new()),
                    };
                    let _ = writer.step(ToolRunStepKind::Danger, EnergySimulationRunStage::of(cursor.stage).index(), reason.code(), None, &args);
                    Some(EnergyRunSettled::Fault)
                }
                EnergyChildSeen::Cancelled => Some(EnergyRunSettled::Cancelled),
            };
            if let Some(outcome) = settled {
                *phase = EnergyRunPhase::Settled;
                return Ok(EnergyRunGrant::Settled(outcome));
            }
            let completed = cursor.completed();
            if cursor.observe(job.cursor(), writer) {
                return Ok(if cursor.completed() > completed { EnergyRunGrant::Timestep } else { EnergyRunGrant::Activity });
            }
            if before == (cx.fuel_remaining(), cx.retained_progress()) { return Ok(EnergyRunGrant::Continue); }
        }
    }

    /// 🧭️ Decides this call: pay back nothing, keep delivering a staged tick, lend a settled outcome, or compute and stage the next tick.
    fn next_action(&mut self, cx: &mut StepContext<'_>, claim:&mut semio_framework_job::OriginalJobReturnClaim<'_>) -> Result<EnergyRunAction, semio_framework_job::OriginalTurnFailure> {
        if self.closing || cx.is_cancelled() {
            return Ok(EnergyRunAction::Cancelled);
        }
        if self.publication.is_some() {
            return Ok(EnergyRunAction::Publish);
        }
        if self.tick_pending {
            if !self.read_meter_totals(cx)?{return Ok(EnergyRunAction::Yield);}
            let stage=self.stage();
            if let Some(publication)=EnergyTickPublication::admit(&mut self.writer,&self.cursor,self.identity,self.pending_state,stage,self.surface_requested,cx)?{self.publication=Some(publication);self.tick_pending=false;}
            return Ok(EnergyRunAction::Yield);
        }
        if let Some(settled) = self.settled {
            return Ok(EnergyRunAction::Settled(settled));
        }
        let mut computed = false;
        let mut activity = false;
        let entered = cx.now_us();
        let settled = loop {
            let spent = cx.now_us().zip(entered).map_or(0, |(now, entered)| now.saturating_sub(entered));
            if cx.should_yield() || cx.retained_grant().maximum_items==0 || self.phase == EnergyRunPhase::Settled || spent >= ENERGY_VISIT_US {
                break None;
            }
            let before = (cx.fuel_remaining(), cx.retained_progress());
            if self.record_due && self.phase != EnergyRunPhase::Weather { self.write_record(); }
            let grant = match self.phase {
                _ if self.held_back && self.phase != EnergyRunPhase::Settled => self.refuse(EnergySimulationRunReason::ParametricHold, &[]),
                EnergyRunPhase::Weather => {
                    if let Some(source)=self.portable_weather.as_mut() {
                        let captured=self.snapshot.as_ref().and_then(|snapshot|snapshot.selected_portable_weather()).ok_or_else(||ValueError::invariant("selected portable weather is absent"))?;
                        let before=(self.cursor.weather_source_bytes/4096,self.cursor.weather_records/64);
                        match source.step(cx,captured,&mut self.template.as_mut().expect("captured simulation template").weather) {
                            Ok(complete)=>{(self.cursor.weather_source_bytes,self.cursor.weather_records)=source.progress();if complete{self.phase=EnergyRunPhase::Census;self.record_due=true;EnergyRunGrant::Activity}else if before!=(self.cursor.weather_source_bytes/4096,self.cursor.weather_records/64){EnergyRunGrant::Activity}else{EnergyRunGrant::Continue}},
                            Err(failure) if failure.primary_value().is_some_and(|error|error.kind==ValueRefusalKind::InvalidValue) && failure.receipt_refusal.is_none() && failure.context_refusal.is_none() && failure.work_refusal.is_none()=>self.refuse(EnergySimulationRunReason::WeatherUnreadable,&[]),
                            Err(failure)=>return Err(failure),
                        }
                    } else {
                    let source=self.linked_weather.as_mut().ok_or_else(||ValueError::literal(ValueRefusalKind::InvalidValue,"a bound weather artifact requires its actual host resolver"))?;
                    let before=source.units/1024;
                    match source.step(cx,&mut self.template.as_mut().expect("captured simulation template").weather) {
                        Ok(complete) => {
                            (self.cursor.weather_source_bytes,self.cursor.weather_records)=source.progress();
                            if complete { self.phase=EnergyRunPhase::Census; self.record_due=self.weather_source.is_some(); EnergyRunGrant::Activity } else if source.units/1024>before { EnergyRunGrant::Activity } else { EnergyRunGrant::Continue }
                        }
                        Err(failure) => match source.diagnosis() {
                            Some(reason) => self.refuse(reason, &[]),
                            None => return Err(failure),
                        },
                    }}
                },
                EnergyRunPhase::Census => self.census_one(cx)?,
                EnergyRunPhase::Capture => self.capture_one(cx)?,
                EnergyRunPhase::Admit => self.admit(cx)?,
                EnergyRunPhase::Simulate => self.simulate(cx, claim)?,
                EnergyRunPhase::Settled => EnergyRunGrant::Continue,
            };
            match grant {
                EnergyRunGrant::Continue => { if before == (cx.fuel_remaining(), cx.retained_progress()) { break None; } }
                EnergyRunGrant::Activity => { activity = true; if self.tick_due(cx) { break None; } }
                EnergyRunGrant::Timestep => {
                    computed = true;
                }
                EnergyRunGrant::Settled(outcome) => break Some(outcome),
            }
        };
        if settled.is_none() && (!computed && !activity || !self.tick_due(cx)) {
            return Ok(EnergyRunAction::Yield);
        }
        self.tick_started_us = cx.now_us().unwrap_or(0);
        let state = if settled == Some(EnergyRunSettled::Complete) { ToolRunState::Complete } else { ToolRunState::Running };
        let complete = settled == Some(EnergyRunSettled::Complete);
        let interval_due = self.cursor.run_timesteps >= self.payload_published_at + ENERGY_PAYLOAD_TICK_INTERVAL.max(self.payload_published_at / 2);
        self.surface_requested=std::mem::take(&mut self.cursor.surface_payload_due)||interval_due||complete;
        self.pending_state=state;
        self.settled=settled;
        self.tick_pending=true;
        Ok(EnergyRunAction::Yield)
    }

    /// ⏱️ Whether the next progress tick may be published; a context without a clock publishes every one.
    fn tick_due(&self, cx: &StepContext<'_>) -> bool {
        cx.now_us().is_none_or(|now| now >= self.next_tick_us)
    }

    /// 🧮️ Reads the heating and cooling totals from the ledger in one funded turn while the numerical source
    /// stays paused for publication.
    fn read_meter_totals(&mut self,cx:&mut StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        let Some(image)=self.numerical.as_ref().and_then(|job|job.ledger_bytes())else{return Ok(true)};
        let bytes=2*LEDGER_TOTAL_BYTES;
        let grant=cx.retained_grant();
        if cx.should_yield()||grant.maximum_items==0||grant.maximum_copy_bytes<bytes||grant.maximum_depth==0{return Ok(false);}
        let watt_hours=|end_use|(end_use_kwh(image,end_use)*1_000.0).round().max(0.0)as u64;
        self.cursor.heating_wh=watt_hours(EndUse::Heating);
        self.cursor.cooling_wh=watt_hours(EndUse::Cooling);
        cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;
        cx.consume_fuel(1);
        Ok(true)
    }

    /// 🤝️ Pays back the delivered tick turn by turn from the next call's own wallet before the run resumes.
    fn retire_delivered<'a>(&'a mut self, cx: &mut StepContext<'_>) -> Result<Option<JobOutcomeBorrow<'a>>, semio_framework_job::OriginalTurnFailure> {
        let publication = self.publication.as_mut().expect("a delivered tick publication is staged");
        if !cx.is_cancelled()&&publication.published_surface()&&self.payload_published_at!=self.cursor.run_timesteps{let demand=RetirementDemand{copy_bytes:size_of::<u64>(),depth:1,..Default::default()};let grant=cx.retained_grant();if grant.maximum_items>0&&grant.maximum_copy_bytes>=demand.copy_bytes&&grant.maximum_depth>=demand.depth{self.payload_published_at=self.cursor.run_timesteps;cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})?;}return Ok(None);}
        if self.writer.is_none()&&!self.closing&&!cx.is_cancelled(){if let Some(writer)=publication.admit_successor(cx)?{self.writer=Some(writer);}return Ok(None);}
        if !self.closing&&!cx.is_cancelled()&&publication.has_more_ranges(result_sources(self.numerical.as_ref()))?{publication.advance_range(&mut self.writer,cx)?;return Ok(None);}
        let demand=publication.retirement_demands()?;
        crate::sim_retirement::energy_effect_step(cx,demand,|effect|{
            let progress=self.publication.as_mut().expect("original delivered Energy tick remains retained").close_step(effect)?;
            if self.publication.as_ref().is_some_and(|publication|publication.terminal_is_empty()){self.publication=None;}
            Ok(RetainedCloneStep::Progress(progress))
        })?;
        if let (None, Some(now)) = (&self.publication, cx.now_us()) {
            self.next_tick_us = now + (now.saturating_sub(self.tick_started_us) * ENERGY_COMPUTE_SHARE).clamp(ENERGY_TICK_PAUSE_US, ENERGY_LONGEST_TICK_PAUSE_US);
        }
        Ok(None)
    }

    #[cfg(test)]
    pub(crate) fn capturing_original_input(&self) -> bool {
        self.capture.is_some() && self.admission_model.is_none()
    }

    /// 📏️ Quotes the next close frontier of this run.
    fn close_demands(&self) -> Result<RetirementDemand, ValueError> {
        if let Some(source)=self.portable_weather.as_ref(){return if source.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:size_of::<Option<super::weather::portable::PortableWeather>>(),depth:1,..Default::default()})}else{source.close_demands()};}
        if let Some(source)=self.linked_weather.as_ref(){return if source.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:size_of::<Option<super::weather::LinkedWeather>>(),depth:1,..Default::default()})}else{source.close_demands()};}
        if self.checkpoint.is_some() { return checkpoint_demands(&self.checkpoint); }
        if let Some(publication) = self.publication.as_ref() {
            return publication.retirement_demands();
        }
        if let Some(close)=self.writer_close.as_ref(){if close.terminal_is_empty(){return Ok(RetirementDemand{copy_bytes:size_of::<Option<ControlledRetirement<ToolRunTickWriter>>>(),depth:1,..Default::default()})}return Ok(RetirementDemand{copy_bytes:close.next_copy_byte_demand()?,capacity_bytes:close.next_capacity_byte_demand(usize::MAX)?,release_bytes:close.next_release_byte_demand()?,depth:close.next_depth_demand()?+1})}
        if self.writer.is_some(){return Ok(RetirementDemand{copy_bytes:2*size_of::<ControlledRetirement<ToolRunTickWriter>>()+size_of::<Option<ToolRunTickWriter>>(),depth:1,..Default::default()})}
        if let Some(job) = self.numerical.as_ref() {
            if InteractiveJob::terminal_is_empty(job){return Ok(RetirementDemand{copy_bytes:size_of::<Option<EnergyJob>>(),depth:1,..Default::default()})}
            return Ok(RetirementDemand {
                copy_bytes: job.next_close_copy_byte_demand()?,
                capacity_bytes: job.next_close_capacity_byte_demand(usize::MAX)?,
                release_bytes: job.next_close_release_byte_demand()?,
                depth: job.next_close_depth_demand()?,
            });
        }
        if !self.construction.terminal_is_empty(){return Ok(self.construction.close_demand())}
        if let Some(admission)=self.admission.as_ref(){return if admission.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:size_of::<Option<EnergyJobAdmission>>(),depth:1,..Default::default()})}else{admission.close_demands()}}
        if self.admission_model.is_some(){return Ok(RetirementDemand{copy_bytes:size_of::<crate::model::Model>()+2*size_of::<ControlledRetirement<crate::model::Model>>(),depth:1,..Default::default()})}
        if let Some(close)=self.schedules_close.as_ref(){return if close.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:size_of::<Option<ControlledRetirement<crate::schedule::ScheduleSet>>>(),depth:1,..Default::default()})}else{close.selected_demand(4096)}}
        if let Some(capture) = self.capture.as_ref() {
            if !capture.construction_terminal_is_empty() {
                return Ok(capture.construction_close_demand());
            }
            return Ok(RetirementDemand { copy_bytes: size_of::<ModelCapture>() + 2 * size_of::<ControlledRetirement<crate::model::Model>>(), depth: 1, ..Default::default() });
        }
        if let Some(close) = self.capture_close.as_ref() {
            return if close.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:size_of::<Option<ControlledRetirement<crate::model::Model>>>(),depth:1,..Default::default()})}else{close.selected_demand(4096)};
        }
        if let Some(close)=self.snapshot_close.as_ref(){return if close.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:size_of::<Option<SnapshotClose>>(),depth:1,..Default::default()})}else{close.selected_demand(usize::MAX)}}
        if self.snapshot.is_some(){return Ok(RetirementDemand{copy_bytes:2*size_of::<SnapshotClose>()+size_of::<Option<Arc<EnergyModelSnapshot>>>(),depth:1,..Default::default()})}
        if let Some(close)=self.template_close.as_ref(){return if close.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:size_of::<Option<ControlledRetirement<SimulationConfig>>>(),depth:1,..Default::default()})}else{close.selected_demand(usize::MAX)}}
        if self.template.is_some(){return Ok(RetirementDemand{copy_bytes:2*size_of::<ControlledRetirement<SimulationConfig>>()+size_of::<Option<SimulationConfig>>(),depth:1,..Default::default()})}
        Ok(RetirementDemand { depth: usize::from(!self.terminal_is_empty()), ..Default::default() })
    }
}

/// 🧺️ The paused numerical owner's publishable results.
fn result_sources(job: Option<&EnergyJob>) -> ResultSources<'_> {
    ResultSources { table: job.and_then(|job| job.per_surface_energy()), ledger: job.and_then(|job| job.ledger_bytes()) }
}

/// 🧭️ How one numerical step ended, decided before the lent outcome borrow is released.
#[derive(Clone, Copy)]
enum EnergyChildSeen {
    Yield,
    Preview,
    Checkpoint,
    Complete,
    Fault,
    Cancelled,
}

/// 📮️ Retires the numerical job's retained restore checkpoint from the run's wallet: a run restarts rather than restores.
pub(super) fn acknowledge_checkpoint(job: &mut EnergyJob, checkpoint: &mut Option<sim_wire::EnergyWireLease>, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
    let demand = checkpoint_demands(checkpoint)?;
    let generation = cx.generation();
    crate::sim_retirement::energy_effect_step(cx, demand, |effect| {
        if checkpoint.as_ref().is_some_and(|lease| !lease.packet().terminal_is_empty()) {
            return checkpoint.as_mut().expect("original numerical checkpoint").packet_mut().close_step(effect);
        }
        if let Some(lease) = checkpoint.take() {
            if let Err(lease) = job.ack_checkpoint_packet(lease) {
                *checkpoint = Some(lease);
                return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "original Energy checkpoint acknowledgement refused its retained lease"));
            }
        } else {
            *checkpoint = job.take_checkpoint_packet(generation).map_err(|_| ValueError::literal(ValueRefusalKind::InvariantViolated, "original Energy checkpoint differs from its admitted generation"))?;
        }
        crate::effect_move(effect, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
    })?;
    Ok(checkpoint.is_none())
}

/// 📏️ Quotes the exact original checkpoint body or one lease transfer before mutation.
pub(super) fn checkpoint_demands(checkpoint: &Option<sim_wire::EnergyWireLease>) -> Result<RetirementDemand, ValueError> {
    if let Some(lease) = checkpoint.as_ref() { if !lease.packet().terminal_is_empty() { return lease.packet().retirement_demands(); } }
    Ok(RetirementDemand { copy_bytes: size_of::<Option<sim_wire::EnergyWireLease>>(), depth: 1, ..Default::default() })
}

impl EnergySimulationRunJob {
    /// 📮️ One unit of a staged tick's delivery or retirement; `true` while this turn has time for another.
    fn advance_publication(&mut self, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if self.closing || cx.is_cancelled() || cx.should_yield() || cx.retained_grant().maximum_items == 0 {
            return Ok(false);
        }
        let before = (cx.fuel_remaining(), cx.retained_progress());
        let Some(publication) = self.publication.as_mut() else { return Ok(false) };
        if publication.delivered {
            self.retire_delivered(cx)?;
        } else if publication.advance(cx, result_sources(self.numerical.as_ref()))? {
            return Ok(false);
        }
        cx.renew_payload_page_grant();
        Ok(before != (cx.fuel_remaining(), cx.retained_progress()))
    }

    fn step_value<'a>(&'a mut self, cx: &mut StepContext<'_>, claim:&mut semio_framework_job::OriginalJobReturnClaim<'_>) -> Result<Option<JobOutcomeBorrow<'a>>, semio_framework_job::OriginalTurnFailure> {
        while self.advance_publication(cx)? {}
        if self.publication.as_ref().is_some_and(|publication| publication.delivered) {
            return self.retire_delivered(cx);
        }
        match self.next_action(cx, claim)? {
            EnergyRunAction::Yield => Ok(None),
            EnergyRunAction::Cancelled => JobOutcomeBorrow::admit_cancelled(cx).map_err(Into::into),
            EnergyRunAction::Publish => {let sources=result_sources(self.numerical.as_ref());self.publication.as_mut().expect("a staged tick publication").poll(cx,sources).map_err(Into::into)},
            EnergyRunAction::Settled(EnergyRunSettled::Complete) => {
                let admitted = JobOutcomeBorrow::admit_complete(cx, Some(&self.markers.state), Some(&self.markers.output))?;
                if admitted.is_some() {
                    self.settled = None;
                }
                Ok(admitted)
            }
            EnergyRunAction::Settled(EnergyRunSettled::Fault) => {
                let admitted = JobOutcomeBorrow::admit_fault(cx, &self.markers.fault)?;
                if admitted.is_some() {
                    self.settled = None;
                }
                Ok(admitted)
            }
            EnergyRunAction::Settled(EnergyRunSettled::Cancelled) => {
                let admitted = JobOutcomeBorrow::admit_cancelled(cx)?;
                if admitted.is_some() {
                    self.settled = None;
                }
                Ok(admitted)
            }
        }
    }
}

impl InteractiveJob for EnergySimulationRunJob {
    fn step<'a>(&'a mut self,cx:&mut semio_framework_job::StepContext<'_>,claim:&mut semio_framework_job::OriginalJobReturnClaim<'_>)->semio_framework_job::InteractiveJobStep<'a>{semio_framework_job::InteractiveJobStep::from_callback(self.step_value(cx,claim).map_err(semio_framework_job::OriginalTurnFailure::from))}

    fn borrow_outcome<'a>(&'a self, descriptor: &'a JobOutcomeDescriptor) -> Result<JobOutcomeView<'a>, ValueError> {
        match descriptor.kind() {
            JobOutcomeKind::Yield => descriptor.yielded(),
            JobOutcomeKind::Cancelled => descriptor.cancelled(),
            JobOutcomeKind::Complete => descriptor.complete(Some(&self.markers.state), Some(&self.markers.output)),
            JobOutcomeKind::Fault => descriptor.fault(&self.markers.fault),
            JobOutcomeKind::PreviewReady | JobOutcomeKind::CheckpointReady { .. } => self
                .publication
                .as_ref()
                .ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "energy run outcome has no staged tick publication"))?
                .borrow_outcome(descriptor),
        }
    }

    fn begin_close(&mut self) {
        self.closing = true;
        if let Some(job) = self.numerical.as_mut() {
            InteractiveJob::begin_close(job);
        }
    }

    fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,semio_framework_job::OriginalTurnFailure>{
        let step = semio_framework_job::close_original_nested_step(cx, |cx, _grant| {
            self.begin_close();
            if let Some(source)=self.portable_weather.as_mut(){
                if !source.terminal_is_empty(){return source.close_step(cx).map(|progress|InteractiveJobCloseStep::Pending{progress});}
                let demand=self.close_demands()?;
                return crate::sim_retirement::energy_effect_step(cx,demand,|effect|{self.portable_weather=None;crate::effect_move(effect,RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})});
            }
            if let Some(source)=self.linked_weather.as_mut(){
                if !source.terminal_is_empty(){return source.close_step(cx).map(|progress|InteractiveJobCloseStep::Pending{progress});}
                let demand=self.close_demands()?;
                return crate::sim_retirement::energy_effect_step(cx,demand,|effect|{self.linked_weather=None;crate::effect_move(effect,RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})});
            }
            if self.terminal_is_empty(){return Ok(InteractiveJobCloseStep::Complete{progress:Default::default()})}
            if self.checkpoint.is_some() {
                let job = self.numerical.as_mut().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "original Energy checkpoint retains its numerical owner"))?;
                let before = cx.retained_progress();
                acknowledge_checkpoint(job, &mut self.checkpoint, cx)?;
                let after = cx.retained_progress();
                return Ok(InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress { copied_items: after.copied_items - before.copied_items, copied_bytes: after.copied_bytes - before.copied_bytes, retained_capacity_bytes: after.retained_capacity_bytes - before.retained_capacity_bytes, released_bytes: after.released_bytes - before.released_bytes } });
            }
            if self.publication.is_none()&&self.writer_close.is_none()&&self.writer.is_none(){
                if let Some(job)=self.numerical.as_mut(){
                    if !InteractiveJob::terminal_is_empty(job){let grant = cx.retained_grant(); return cx.with_retained_loan(grant, |same| InteractiveJob::close_step(job, same))}
                }
            }
            if self.publication.is_none()&&self.writer_close.is_none()&&self.writer.is_none()&&self.numerical.is_none()&&!self.construction.terminal_is_empty(){return self.construction.close_step(cx)}
            if self.publication.is_none() && self.writer_close.is_none() && self.writer.is_none() && self.numerical.is_none() {
                if let Some(admission) = self.admission.as_mut() {
                    if !admission.terminal_is_empty() {
                        return admission.close_step(cx);
                    }
                } else if self.admission_model.is_none() && self.schedules_close.is_none() {
                    if let Some(capture) = self.capture.as_mut().filter(|capture| !capture.construction_terminal_is_empty()) {
                        return capture.construction_close_step(cx);
                    }
                }
            }
            let demand=self.close_demands()?;
            let step=crate::sim_retirement::energy_effect_step(cx,demand,|effect|{
                let moved=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};
                let progress=if let Some(publication)=self.publication.as_mut(){
                    let progress=publication.close_step(effect)?;
                    if publication.terminal_is_empty(){self.publication=None;}
                    progress
                }else if let Some(close)=self.writer_close.as_mut(){
                    if close.terminal_is_empty(){self.writer_close=None;moved}
                    else{return crate::settled_step(close.step(usize::MAX,effect))}
                }else if let Some(writer)=self.writer.take(){
                    match ControlledRetirement::new(writer){Ok(close)=>self.writer_close=Some(close),Err((error,writer))=>{self.writer=Some(writer);return Err(error)}}
                    moved
                }else if self.numerical.is_some(){
                    self.numerical=None;
                    moved
                }else if self.admission.is_some(){assert!(self.admission.as_ref().unwrap().terminal_is_empty());self.admission=None;moved
                }else if let Some(model)=self.admission_model.take(){self.capture_close=Some(ControlledRetirement::new(model).map_err(|(error,model)|{self.admission_model=Some(model);error})?);moved
                }else if let Some(close)=self.schedules_close.as_mut(){if close.terminal_is_empty(){self.schedules_close=None;moved}else{return crate::settled_step(close.step(4096,effect))}
                }else if let Some(capture)=self.capture.take(){
                    self.capture_close=Some(ControlledRetirement::new(capture.finish()).map_err(|(error,model)|{self.admission_model=Some(model);error})?);moved
                }else if let Some(close)=self.capture_close.as_mut(){
                    if close.terminal_is_empty(){self.capture_close=None;moved}else{return crate::settled_step(close.step(4096,effect))}
                }else if let Some(close)=self.snapshot_close.as_mut(){
                    if close.terminal_is_empty(){self.snapshot_close=None;moved}
                    else{return crate::settled_step(close.step(usize::MAX,effect))}
                }else if let Some(snapshot)=self.snapshot.take(){
                    match ControlledRetirement::new(semio_framework_value::retirement::arc_custody::ArcLease::new(snapshot)){Ok(close)=>self.snapshot_close=Some(close),Err((error,lease))=>{self.snapshot=lease.0;return Err(error)}}
                    moved
                }else if let Some(close)=self.template_close.as_mut(){
                    if close.terminal_is_empty(){self.template_close=None;moved}
                    else{return crate::settled_step(close.step(usize::MAX,effect))}
                }else if let Some(template)=self.template.take(){
                    match ControlledRetirement::new(template){Ok(close)=>self.template_close=Some(close),Err((error,template))=>{self.template=Some(template);return Err(error)}}
                    moved
                }else{Default::default()};
                    crate::effect_move(effect,progress)
            })?;
            Ok(step)
        })?;
        Ok(match step {
            InteractiveJobCloseStep::Complete { progress } if !self.terminal_is_empty() => InteractiveJobCloseStep::Pending { progress },
            InteractiveJobCloseStep::Pending { progress } if self.terminal_is_empty() => InteractiveJobCloseStep::Complete { progress },
            step => step,
        })
    }

    fn next_close_copy_byte_demand(&self) -> Result<usize, ValueError> {
        Ok(self.close_demands()?.copy_bytes)
    }

    fn next_close_capacity_byte_demand(&self, _maximum_copy_bytes: usize) -> Result<usize, ValueError> {
        Ok(self.close_demands()?.capacity_bytes)
    }

    fn next_close_release_byte_demand(&self) -> Result<usize, ValueError> {
        Ok(self.close_demands()?.release_bytes)
    }

    fn next_close_depth_demand(&self) -> Result<usize, ValueError> {
        Ok(self.close_demands()?.depth)
    }

    fn register_close_wake(&self,wake:&std::task::Waker)->bool{self.linked_weather.as_ref().is_some_and(|source|source.register_close_wake(wake))}

    fn terminal_is_empty(&self) -> bool {
        self.closing && self.linked_weather.is_none() && self.portable_weather.is_none() && self.checkpoint.is_none() && self.writer.is_none() && self.writer_close.is_none() && self.publication.is_none() && self.numerical.is_none() && self.admission.is_none()&&self.admission_model.is_none()&&self.schedules_close.is_none() && self.capture.is_none() && self.capture_close.is_none() && self.snapshot.is_none() && self.snapshot_close.is_none() && self.construction.terminal_is_empty() && self.template.is_none() && self.template_close.is_none()
    }
}
//#endregion 🧵️RunJob
