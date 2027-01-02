//! ⚡️ Energy simulation tool run (`📋️tool-run-contract.md` §2.4, §3.7): the `ToolRunDefinition` vocabulary
//! (stages of the tier/timestep pipeline, counters, reasons) and the run job that captures the base model
//! in bounded grants, drives the numerical `EnergyJob` inline and publishes progress ticks. One unit of
//! semantic progress is one computed timestep (warmup or run); physical work remains charged to the original caller.
//! The run is read-only: it holds no provisional document ops, so finalize publishes nothing.
//! Source of record: `✏️editor/🧵️simulation-session/🔣️.json`.

#![allow(async_fn_in_trait)]
#![allow(clippy::too_many_arguments)]

extern crate semio_os_kernel as store;
extern crate semio_s_plugin_energy_engine_kernel as kernel;
extern crate semio_s_plugin_energy_engine_model as model;
extern crate semio_s_plugin_energy_engine_results as results;
extern crate semio_s_plugin_energy_engine_schedule as schedule;
extern crate semio_s_plugin_energy_engine_sim as sim;
extern crate semio_s_plugin_energy_engine_sim_retirement as sim_retirement;
extern crate semio_s_plugin_energy_engine_sim_wire as sim_wire;
extern crate semio_s_artifact_energy_model_snapshot as snapshot;
#[cfg(test)]
extern crate semio_s_artifact_energy_model_examples as examples;

use crate::kernel::{SimulationConfig};
use crate::model::{Model};
use crate::model::ModelRule;
use crate::sim_wire::{EnergyJobCursor, EnergyJobStage, EnergyNumericalBounds, EnergyQualityTier};
use crate::snapshot::original::EnergyModelSnapshot;
use semio_framework_job_payload::RetainedPayloadBuilder;
use semio_framework_job_payload::JobPayloadStagedSource;
use semio_framework_job_payload::JobPayloadAdmissionFault;
use semio_framework_job::InteractiveJob;
use semio_framework_job::InteractiveJobCloseStep;
use semio_framework_job::JobOutcomeBorrow;
use semio_framework_job::JobOutcomeDescriptor;
use semio_framework_job::JobOutcomeKind;
use semio_framework_job::JobOutcomeView;
use semio_framework_job_payload::JobPayloadStream;
use semio_framework_job::RetainedCloneGrant;
use semio_framework_job::RetainedCloneProgress;
use semio_framework_job::RetainedCloneStep;
use semio_framework_job_payload::RetainedJobPayload;
use semio_framework_job::StepContext;
use semio_framework_value::{RetirementDemand, ValueError, ValueRefusalKind};
use semio_ui_locale::LocalizedLabel;
use semio_framework_tool_run::{JobKindId, ToolRunCounter, ToolRunCounterDefinition, ToolRunDefinition, ToolRunIdentity, ToolRunProgress, ToolRunReasonDefinition, ToolRunRebasePolicy, ToolRunReconfigurePolicy, ToolRunStageDefinition, ToolRunState, ToolRunStepArg, ToolRunStepKind, ToolRunSettingsReads, ToolRunStepRing, ToolRunTickWriter, ToolRunTraceKind, ToolRunVerdict};
use semio_framework_tool_run_tick_wire::{ToolRunTickWireCursor, ToolRunTickPayloadSource};
use std::sync::Arc;
use std::mem::{size_of,MaybeUninit};
use semio_framework_value::retirement::controlled::ControlledRetirement;

//#region 🔖️Contract
pub const ENERGY_SIMULATION_RUN_JOB_KIND: &str = "energy.simulation.run";
pub const ENERGY_SIMULATION_RUN_SCHEMA: &str = "energy.simulation.run.v1";
/// 🎚️ The editor config fields a run reads; a publication changing one of them reconfigures a live run.
pub const ENERGY_SIMULATION_RUN_SETTINGS: [&str; 3] = ["/zoneTimestepMinutes", "/systemTimestepMinutes", "/warmupDays"];

/// 🪟️ Window kind ids whose bodies every tick of this run marks dirty (`ToolRunDefinition::windows`
/// → `ToolRunLedger::dirty_scope`). Spelled as literals here rather than imported from
/// `semio_s_artifact_energy_model_editor_edit::windows::*`: this crate is the run contract and
/// the editor builds ON it (the simulation window reads `ENERGY_SIMULATION_RUN_SCHEMA`), so an
/// import the other way would make the layering circular for a pair of string constants. The two
/// `semio_s_artifact_energy_model_editor_edit` simulation window laws assert the simulation literal still equals the
/// window's own kind id and body key.
pub const ENERGY_MODEL_3D_WINDOW_KIND_ID: &str = "energy.model.3d";
/// ⚡️ The edit mode's simulation tool id.
pub const ENERGY_SIMULATION_TOOL_ID: &str = "energySimulation";
pub const ENERGY_SIMULATION_WINDOW_KIND_ID: &str = "energy.simulation";
pub const ENERGY_RESULTS_WINDOW_KIND_ID: &str = "energy.results";

/// 🧭️ Stages of the run as the panel names them: the plugin capture, then the numerical pipeline grouped by tier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnergySimulationRunStage {
    Capture,
    Prepare,
    Warmup,
    Run,
    Finalize,
    Encode,
}

impl EnergySimulationRunStage {
    pub const ALL: [Self; 6] = [Self::Capture, Self::Prepare, Self::Warmup, Self::Run, Self::Finalize, Self::Encode];

    pub fn index(self) -> u16 {
        self as u16
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Capture => "capture",
            Self::Prepare => "prepare",
            Self::Warmup => "warmup",
            Self::Run => "run",
            Self::Finalize => "finalize",
            Self::Encode => "encode",
        }
    }

    pub fn label(self) -> LocalizedLabel {
        match self {
            Self::Capture => LocalizedLabel::native("Capturing the model", "Modell wird erfasst"),
            Self::Prepare => LocalizedLabel::native("Preparing weather, geometry and zones", "Wetter, Geometrie und Zonen werden vorbereitet"),
            Self::Warmup => LocalizedLabel::native("Warming up", "Einschwingen"),
            Self::Run => LocalizedLabel::native("Solving timesteps", "Zeitschritte werden gelöst"),
            Self::Finalize => LocalizedLabel::native("Sizing and summarizing", "Auslegung und Zusammenfassung"),
            Self::Encode => LocalizedLabel::native("Encoding the final result", "Endergebnis wird kodiert"),
        }
    }

    /// 🧭️ The run stage a numerical pipeline stage belongs to.
    pub fn of(stage: EnergyJobStage) -> Self {
        match stage {
            EnergyJobStage::Validate | EnergyJobStage::ResolveWeather | EnergyJobStage::Precompute | EnergyJobStage::InitializeZones | EnergyJobStage::InitializeSurfaces | EnergyJobStage::InitializeWarmupHistory => Self::Prepare,
            EnergyJobStage::WarmupTimestep | EnergyJobStage::WarmupConvergence => Self::Warmup,
            EnergyJobStage::StartRun | EnergyJobStage::RunZoneTimestep | EnergyJobStage::AggregateZone | EnergyJobStage::AggregateFacility | EnergyJobStage::PublishTimestep => Self::Run,
            EnergyJobStage::Finalize | EnergyJobStage::Size | EnergyJobStage::FinalizeSummaries | EnergyJobStage::FinalizeMetrics | EnergyJobStage::FinalizeEconomics | EnergyJobStage::BuildResults | EnergyJobStage::PublishFinal => Self::Finalize,
            EnergyJobStage::EncodeOutput | EnergyJobStage::Complete => Self::Encode,
        }
    }
}

/// 🔢️ Counters every progress snapshot carries, in this order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnergySimulationRunCounter {
    WarmupTimesteps,
    RunTimesteps,
    TiersPublished,
    FacilityElectricityWh,
    InputIdentityBytes,
    HeatingWh,
    CoolingWh,
    WeatherSourceBytes,
    WeatherRecords,
}

impl EnergySimulationRunCounter {
    pub const ALL: [Self; 9] = [Self::WarmupTimesteps, Self::RunTimesteps, Self::TiersPublished, Self::FacilityElectricityWh, Self::InputIdentityBytes, Self::HeatingWh, Self::CoolingWh, Self::WeatherSourceBytes, Self::WeatherRecords];

    pub fn index(self) -> u16 {
        self as u16
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::WarmupTimesteps => "warmupTimesteps",
            Self::RunTimesteps => "runTimesteps",
            Self::TiersPublished => "tiersPublished",
            Self::FacilityElectricityWh => "facilityElectricityWh",
            Self::InputIdentityBytes => "energy.input-identity-bytes",
            Self::HeatingWh => "heatingWh",
            Self::CoolingWh => "coolingWh",
            Self::WeatherSourceBytes => "weatherSourceBytes",
            Self::WeatherRecords => "weatherRecords",
        }
    }

    pub fn label(self) -> LocalizedLabel {
        match self {
            Self::WarmupTimesteps => LocalizedLabel::native("Warmup timesteps", "Einschwing-Zeitschritte"),
            Self::RunTimesteps => LocalizedLabel::native("Run timesteps", "Lauf-Zeitschritte"),
            Self::TiersPublished => LocalizedLabel::native("Quality tiers published", "Veröffentlichte Qualitätsstufen"),
            Self::FacilityElectricityWh => LocalizedLabel::native("Facility electricity (Wh)", "Anlagenelektrizität (Wh)"),
            Self::InputIdentityBytes => LocalizedLabel::native("Input bytes verified", "Geprüfte Eingabebytes"),
            Self::HeatingWh => LocalizedLabel::native("Heating energy (Wh)", "Heizenergie (Wh)"),
            Self::CoolingWh => LocalizedLabel::native("Cooling energy (Wh)", "Kühlenergie (Wh)"),
            Self::WeatherSourceBytes => LocalizedLabel::native("Weather source bytes verified", "Geprüfte Wetterquellbytes"),
            Self::WeatherRecords => LocalizedLabel::native("Weather hours prepared", "Vorbereitete Wetterstunden"),
        }
    }
}

/// 🗒️ Step reasons. The four tier reasons carry `[kWh, run timesteps, total run timesteps]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnergySimulationRunReason {
    SteadyStateEstimate,
    DesignDay,
    CoarseTimestep,
    Final,
    WarmupConverged,
    CaptureRejected,
    AdmissionRejected,
    SimulationFaulted,
    WeatherLinked,
    WeatherDenver,
    WeatherSynthetic,
    WeatherHeatingDesign,
    WeatherCoolingDesign,
    WeatherStatistics,
    RunSettings,
    WeatherUnresolved,
    WeatherUnreadable,
    WeatherChronology,
    WeatherRunHourMissing,
    /// 🚫️ The model was refused before precompute; carries the id of the object that broke the rule.
    ModelRefused(ModelRule),
    /// 🔒️ The linked weather artifact is not open, so the host cannot read it.
    WeatherNotOpen,
    /// 🎛️ A parametric run states which queue, continuation and entry it computes.
    Variant,
    /// ⏸️ A normal run is refused while parametric runs are in progress.
    ParametricHold,
    AirDesignInvalid,
}

impl EnergySimulationRunReason {
    pub const ALL: [Self; 60] = [Self::SteadyStateEstimate, Self::DesignDay, Self::CoarseTimestep, Self::Final, Self::WarmupConverged, Self::CaptureRejected, Self::AdmissionRejected, Self::SimulationFaulted, Self::WeatherLinked, Self::WeatherDenver, Self::WeatherSynthetic, Self::WeatherHeatingDesign, Self::WeatherCoolingDesign, Self::WeatherStatistics, Self::RunSettings, Self::WeatherUnresolved, Self::WeatherUnreadable, Self::WeatherChronology, Self::WeatherRunHourMissing, Self::ModelRefused(ModelRule::CapacityExceeded), Self::ModelRefused(ModelRule::DuplicateZone), Self::ModelRefused(ModelRule::NoZones), Self::ModelRefused(ModelRule::DuplicateMaterial), Self::ModelRefused(ModelRule::DuplicateConstruction), Self::ModelRefused(ModelRule::DuplicateSurface), Self::ModelRefused(ModelRule::ZoneVolume), Self::ModelRefused(ModelRule::MaterialProperties), Self::ModelRefused(ModelRule::ConstructionEmpty), Self::ModelRefused(ModelRule::ConstructionUnknownLayer), Self::ModelRefused(ModelRule::SurfaceInvalid), Self::ModelRefused(ModelRule::InterzoneMissing), Self::ModelRefused(ModelRule::FenestrationHost), Self::ModelRefused(ModelRule::ZoneReference), Self::ModelRefused(ModelRule::PvThermal), Self::ModelRefused(ModelRule::GlazingProperties), Self::ModelRefused(ModelRule::GasProperties), Self::ModelRefused(ModelRule::FenestrationProperties), Self::ModelRefused(ModelRule::FenestrationGlazing), Self::ModelRefused(ModelRule::ScheduleReference), Self::ModelRefused(ModelRule::GlazingStack), Self::ModelRefused(ModelRule::DuplicateZoneName), Self::ModelRefused(ModelRule::FenestrationPolygon), Self::WeatherNotOpen, Self::Variant, Self::ParametricHold, Self::AirDesignInvalid, Self::ModelRefused(ModelRule::FenestrationAreaExceedsHost), Self::ModelRefused(ModelRule::UnsupportedFenestrationProjection), Self::ModelRefused(ModelRule::SolarGeometry), Self::ModelRefused(ModelRule::FenestrationOutsideHost), Self::ModelRefused(ModelRule::DuplicateDoor), Self::ModelRefused(ModelRule::DoorHost), Self::ModelRefused(ModelRule::DoorProperties), Self::ModelRefused(ModelRule::DoorConstruction), Self::ModelRefused(ModelRule::DoorPolygon), Self::ModelRefused(ModelRule::OpeningArea), Self::ModelRefused(ModelRule::OpeningPair), Self::ModelRefused(ModelRule::DoorThermalUnsupported), Self::ModelRefused(ModelRule::OpeningOverlap), Self::ModelRefused(ModelRule::PlantFluid)]; 

    pub fn code(self) -> u16 {
        Self::ALL.iter().position(|reason| *reason == self).unwrap_or_default() as u16
    }

    pub fn from_code(code: u16) -> Option<Self> {
        Self::ALL.get(usize::from(code)).copied()
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::SteadyStateEstimate => "steadyStateEstimate",
            Self::DesignDay => "designDay",
            Self::CoarseTimestep => "coarseTimestep",
            Self::Final => "final",
            Self::WarmupConverged => "warmupConverged",
            Self::CaptureRejected => "captureRejected",
            Self::AdmissionRejected => "admissionRejected",
            Self::SimulationFaulted => "simulationFaulted",
            Self::WeatherLinked => "weatherLinked",
            Self::WeatherDenver => "weatherDenver",
            Self::WeatherSynthetic => "weatherSynthetic",
            Self::WeatherHeatingDesign => "weatherHeatingDesign",
            Self::WeatherCoolingDesign => "weatherCoolingDesign",
            Self::WeatherStatistics => "weatherStatistics",
            Self::RunSettings => "runSettings",
            Self::WeatherUnresolved => "weatherUnresolved",
            Self::WeatherUnreadable => "weatherUnreadable",
            Self::WeatherChronology => "weatherChronology",
            Self::WeatherRunHourMissing => "weatherRunHourMissing",
            Self::WeatherNotOpen => "weatherNotOpen",
            Self::Variant => "variant",
            Self::ParametricHold => "parametricHold",
            Self::AirDesignInvalid => "airDesignInvalid",
            Self::ModelRefused(rule) => match rule {
                ModelRule::CapacityExceeded => "modelCapacityExceeded",
                ModelRule::DuplicateZone => "modelDuplicateZone",
                ModelRule::NoZones => "modelNoZones",
                ModelRule::DuplicateMaterial => "modelDuplicateMaterial",
                ModelRule::DuplicateConstruction => "modelDuplicateConstruction",
                ModelRule::DuplicateSurface => "modelDuplicateSurface",
                ModelRule::ZoneVolume => "modelZoneVolume",
                ModelRule::MaterialProperties => "modelMaterialProperties",
                ModelRule::ConstructionEmpty => "modelConstructionEmpty",
                ModelRule::ConstructionUnknownLayer => "modelConstructionUnknownLayer",
                ModelRule::SurfaceInvalid => "modelSurfaceInvalid",
                ModelRule::InterzoneMissing => "modelInterzoneMissing",
                ModelRule::FenestrationHost => "modelFenestrationHost",
                ModelRule::ZoneReference => "modelZoneReference",
                ModelRule::PvThermal => "modelPvThermal",
                ModelRule::GlazingProperties => "modelGlazingProperties",
                ModelRule::GasProperties => "modelGasProperties",
                ModelRule::FenestrationProperties => "modelFenestrationProperties",
                ModelRule::FenestrationGlazing => "modelFenestrationGlazing",
                ModelRule::ScheduleReference => "modelScheduleReference",
                ModelRule::GlazingStack => "modelGlazingStack",
                ModelRule::DuplicateZoneName => "modelDuplicateZoneName",
                ModelRule::FenestrationPolygon => "modelFenestrationPolygon",
                ModelRule::FenestrationAreaExceedsHost => "modelFenestrationAreaExceedsHost",
                ModelRule::UnsupportedFenestrationProjection => "modelUnsupportedFenestrationProjection",
                ModelRule::SolarGeometry => "modelSolarGeometry",
                ModelRule::FenestrationOutsideHost => "modelFenestrationOutsideHost",
                ModelRule::DuplicateDoor => "modelDuplicateDoor",
                ModelRule::DoorHost => "modelDoorHost",
                ModelRule::DoorProperties => "modelDoorProperties",
                ModelRule::DoorConstruction => "modelDoorConstruction",
                ModelRule::DoorPolygon => "modelDoorPolygon",
                ModelRule::OpeningArea => "modelOpeningArea",
                ModelRule::OpeningPair => "modelOpeningPair",
                ModelRule::DoorThermalUnsupported => "modelDoorThermalUnsupported",
                ModelRule::OpeningOverlap => "modelOpeningOverlap",
                ModelRule::PlantFluid => "modelPlantFluid",
            },
        }
    }

    pub fn verdict(self) -> ToolRunVerdict {
        match self {
            Self::SteadyStateEstimate | Self::DesignDay | Self::CoarseTimestep | Self::Final | Self::WarmupConverged | Self::WeatherLinked | Self::WeatherDenver | Self::WeatherSynthetic | Self::WeatherHeatingDesign | Self::WeatherCoolingDesign | Self::WeatherStatistics | Self::RunSettings | Self::Variant => ToolRunVerdict::Success,
            Self::CaptureRejected | Self::AdmissionRejected | Self::SimulationFaulted | Self::WeatherUnresolved | Self::WeatherUnreadable | Self::WeatherChronology | Self::WeatherRunHourMissing | Self::WeatherNotOpen | Self::ParametricHold | Self::AirDesignInvalid | Self::ModelRefused(_) => ToolRunVerdict::Danger,
        }
    }

    pub fn template(self) -> LocalizedLabel {
        match self {
            Self::SteadyStateEstimate => LocalizedLabel::native("Steady-state estimate (provisional): {0} kWh facility electricity", "Stationäre Schätzung (vorläufig): {0} kWh Anlagenelektrizität"),
            Self::DesignDay => LocalizedLabel::native("Design day (provisional): {0} kWh after {1} of {2} timesteps", "Auslegungstag (vorläufig): {0} kWh nach {1} von {2} Zeitschritten"),
            Self::CoarseTimestep => LocalizedLabel::native("Coarse timestep (provisional): {0} kWh after {1} of {2} timesteps", "Grober Zeitschritt (vorläufig): {0} kWh nach {1} von {2} Zeitschritten"),
            Self::Final => LocalizedLabel::native("Final: {0} kWh after {1} of {2} timesteps", "Endgültig: {0} kWh nach {1} von {2} Zeitschritten"),
            Self::WarmupConverged => LocalizedLabel::native("Warmup converged after {0} timesteps", "Einschwingen nach {0} Zeitschritten konvergiert"),
            Self::CaptureRejected => LocalizedLabel::native("The model exceeds the capture capacity", "Das Modell überschreitet die Erfassungskapazität"),
            Self::AdmissionRejected => LocalizedLabel::native("The model exceeds the simulation capacity", "Das Modell überschreitet die Simulationskapazität"),
            Self::SimulationFaulted => LocalizedLabel::native("The simulation failed after {0} timesteps", "Die Simulation ist nach {0} Zeitschritten fehlgeschlagen"),
            Self::WeatherLinked => LocalizedLabel::native("Weather from the linked EPW artifact: {0} hours, latitude {1}°, longitude {2}°, elevation {3} m", "Wetter aus dem verknüpften EPW-Artefakt: {0} Stunden, Breite {1}°, Länge {2}°, Höhe {3} m"),
            Self::WeatherDenver => LocalizedLabel::native("Weather from Denver TMY3 (built in): {0} hours, latitude {1}°, longitude {2}°, elevation {3} m", "Wetter aus Denver TMY3 (mitgeliefert): {0} Stunden, Breite {1}°, Länge {2}°, Höhe {3} m"),
            Self::WeatherSynthetic => LocalizedLabel::native("Synthetic test climate, not real weather", "Synthetisches Testklima, kein echtes Wetter"),
            Self::WeatherHeatingDesign => LocalizedLabel::native("Heating design condition: constant -10 °C outdoor air without sun, not real weather", "Heizauslegung: konstant -10 °C Außenluft ohne Sonne, kein echtes Wetter"),
            Self::WeatherCoolingDesign => LocalizedLabel::native("Cooling design condition: constant 35 °C outdoor air with sun from 08 to 17 h, not real weather", "Kühlauslegung: konstant 35 °C Außenluft mit Sonne von 08 bis 17 Uhr, kein echtes Wetter"),
            Self::WeatherStatistics => LocalizedLabel::native("Outdoor air mean {0} °C, minimum {1} °C, maximum {2} °C; direct normal radiation {3} kWh/m²", "Außenluft Mittel {0} °C, Minimum {1} °C, Maximum {2} °C; direkte Normalstrahlung {3} kWh/m²"),
            Self::RunSettings => LocalizedLabel::native("Run settings: zone step {0} min, system step {1} min, {2} warmup days", "Laufeinstellungen: Zonenschritt {0} min, Anlagenschritt {1} min, {2} Einschwingtage"),
            Self::WeatherNotOpen => LocalizedLabel::native("The weather file is not open: open the linked EPW weather file, then run the simulation again", "Die Wetterdatei ist nicht geöffnet: die verknüpfte EPW-Wetterdatei öffnen und die Simulation erneut ausführen"),
            Self::Variant => LocalizedLabel::native("Parametric run: queue {0}, continuation {1}, entry {2}", "Parameterlauf: Folge {0}, Fortsetzung {1}, Eintrag {2}"),
            Self::ParametricHold => LocalizedLabel::native("Parametric runs are in progress: wait for them or cancel them in the results window", "Parameterläufe sind unterwegs: warten oder im Ergebnisfenster abbrechen"),
            Self::AirDesignInvalid => LocalizedLabel::native("Air system design {0} is invalid; check its loop, schedules, terminals and equipment", "Lüftungsanlagenauslegung {0} ist ungültig; Luftkreis, Zeitpläne, Auslässe und Geräte prüfen"),
            Self::WeatherUnresolved => LocalizedLabel::native("The linked weather artifact could not be resolved", "Das verknüpfte Wetterartefakt konnte nicht aufgelöst werden"),
            Self::WeatherUnreadable => LocalizedLabel::native("The linked EPW file is not readable simulation weather: check its location, calendar and hourly values", "Die verknüpfte EPW-Datei ist kein lesbares Simulationswetter: Standort, Kalender und Stundenwerte prüfen"),
            Self::WeatherChronology => LocalizedLabel::native("The hourly records of the weather file are not in chronological order", "Die Stundenwerte der Wetterdatei sind nicht chronologisch geordnet"),
            Self::WeatherRunHourMissing => LocalizedLabel::native("The weather file does not cover every hour of the run period", "Die Wetterdatei deckt nicht jede Stunde des Simulationszeitraums ab"),
            Self::ModelRefused(rule) => match rule {
                ModelRule::CapacityExceeded => LocalizedLabel::native("The model is too large to validate", "Das Modell ist zu groß für die Prüfung"),
                ModelRule::DuplicateZone => LocalizedLabel::native("Two zones share the id {0}", "Zwei Zonen haben dieselbe Kennung {0}"),
                ModelRule::NoZones => LocalizedLabel::native("The model has no zone", "Das Modell hat keine Zone"),
                ModelRule::DuplicateMaterial => LocalizedLabel::native("Two materials share the id {0}", "Zwei Materialien haben dieselbe Kennung {0}"),
                ModelRule::DuplicateConstruction => LocalizedLabel::native("Two constructions share the id {0}", "Zwei Konstruktionen haben dieselbe Kennung {0}"),
                ModelRule::DuplicateSurface => LocalizedLabel::native("Two surfaces share the id {0}", "Zwei Flächen haben dieselbe Kennung {0}"),
                ModelRule::ZoneVolume => LocalizedLabel::native("Zone {0} needs a positive volume", "Zone {0} braucht ein positives Volumen"),
                ModelRule::MaterialProperties => LocalizedLabel::native("Material {0} needs a positive thickness and conductivity and no negative density or specific heat", "Material {0} braucht eine positive Dicke und Wärmeleitfähigkeit und keine negative Dichte oder Wärmekapazität"),
                ModelRule::ConstructionEmpty => LocalizedLabel::native("Construction {0} has no layers", "Konstruktion {0} hat keine Schichten"),
                ModelRule::ConstructionUnknownLayer => LocalizedLabel::native("Construction {0} uses a material the model does not have", "Konstruktion {0} verwendet ein Material, das das Modell nicht enthält"),
                ModelRule::SurfaceInvalid => LocalizedLabel::native("Surface {0} needs a known zone and construction and an outline that encloses an area", "Fläche {0} braucht eine bekannte Zone und Konstruktion und einen Umriss mit Flächeninhalt"),
                ModelRule::InterzoneMissing => LocalizedLabel::native("Surface {0} adjoins a surface the model does not have", "Fläche {0} grenzt an eine Fläche, die das Modell nicht enthält"),
                ModelRule::FenestrationHost => LocalizedLabel::native("Window {0} sits in a surface the model does not have", "Fenster {0} liegt in einer Fläche, die das Modell nicht enthält"),
                ModelRule::ZoneReference => LocalizedLabel::native("Object {0} refers to a zone the model does not have", "Objekt {0} verweist auf eine Zone, die das Modell nicht enthält"),
                ModelRule::PvThermal => LocalizedLabel::native("Photovoltaic system {0} has invalid thermal parameters", "Photovoltaikanlage {0} hat ungültige thermische Kennwerte"),
                ModelRule::GlazingProperties => LocalizedLabel::native("Glazing material {0} has invalid thermal or optical properties", "Verglasungsmaterial {0} hat ungültige thermische oder optische Kennwerte"),
                ModelRule::GasProperties => LocalizedLabel::native("Gas gap {0} needs a positive thickness", "Gasschicht {0} braucht eine positive Dicke"),
                ModelRule::FenestrationProperties => LocalizedLabel::native("Window {0} needs a positive area, height and U-value and an SHGC from 0 to 1", "Fenster {0} braucht eine positive Fläche, Höhe und einen positiven U-Wert sowie einen g-Wert von 0 bis 1"),
                ModelRule::FenestrationGlazing => LocalizedLabel::native("Window {0} uses a glazing construction the model does not have", "Fenster {0} verwendet einen Verglasungsaufbau, den das Modell nicht enthält"),
                ModelRule::ScheduleReference => LocalizedLabel::native("Object {0} uses a schedule the model does not define", "Objekt {0} verwendet einen Zeitplan, den das Modell nicht definiert"),
                ModelRule::GlazingStack => LocalizedLabel::native("Glazing construction {0} must alternate one to four panes with gas gaps", "Verglasungsaufbau {0} muss ein bis vier Scheiben mit Gasschichten abwechseln"),
                ModelRule::DuplicateZoneName => LocalizedLabel::native("Zone {0} has the same name as another zone", "Zone {0} heißt wie eine andere Zone"),
                ModelRule::FenestrationPolygon => LocalizedLabel::native("The outline of window {0} must be a simple polygon in the plane of its host surface", "Der Umriss von Fenster {0} muss ein einfaches Vieleck in der Ebene seiner Trägerfläche sein"),
                ModelRule::FenestrationAreaExceedsHost => LocalizedLabel::native("Window {0} makes the total opening area exceed its host surface area", "Mit Fenster {0} überschreitet die gesamte Öffnungsfläche die Fläche seiner Trägerfläche"),
                ModelRule::UnsupportedFenestrationProjection => LocalizedLabel::native("Check the shape of window {0} and the dimensions of its overhang or fins", "Prüfen Sie die Form von Fenster {0} sowie die Maße seines Überstands oder seiner Seitenblenden"),
                ModelRule::SolarGeometry => LocalizedLabel::native("Solar geometry for object {0} is invalid or exceeds capacity", "Solargeometrie für Objekt {0} ist ungültig oder überschreitet die Kapazität"),
                ModelRule::FenestrationOutsideHost => LocalizedLabel::native("Window {0} extends outside its host surface", "Fenster {0} ragt über seine Trägerfläche hinaus"),
                ModelRule::DuplicateDoor => LocalizedLabel::native("Door {0} shares an opening or surface ID", "Tür {0} hat dieselbe Kennung wie eine Öffnung oder Fläche"),
                ModelRule::DoorHost => LocalizedLabel::native("Door {0} has no host surface", "Tür {0} hat keine Trägerfläche"),
                ModelRule::DoorProperties => LocalizedLabel::native("Door {0} needs a positive area and height and a nonnegative sill height", "Tür {0} braucht eine positive Fläche und Höhe sowie eine nichtnegative Schwellenhöhe"),
                ModelRule::DoorConstruction => LocalizedLabel::native("Door {0} needs a valid construction", "Tür {0} braucht einen gültigen Aufbau"),
                ModelRule::DoorPolygon => LocalizedLabel::native("The outline of door {0} must lie in the plane of its host surface", "Der Umriss von Tür {0} muss in der Ebene ihrer Trägerfläche liegen"),
                ModelRule::OpeningArea => LocalizedLabel::native("The openings on surface {0} exceed its area", "Die Öffnungen auf Fläche {0} überschreiten deren Fläche"),
                ModelRule::OpeningPair => LocalizedLabel::native("Paired surface {0} can carry openings on one side only", "Flächenpaar {0} darf nur auf einer Seite Öffnungen tragen"),
                ModelRule::DoorThermalUnsupported => LocalizedLabel::native("Door {0} cannot yet be simulated thermally", "Tür {0} kann thermisch noch nicht simuliert werden"),
                ModelRule::OpeningOverlap => LocalizedLabel::native("Openings overlap on surface {0}", "Öffnungen auf Fläche {0} überschneiden sich"),
                ModelRule::PlantFluid => LocalizedLabel::native("Plant loop {0} has a pump fluid temperature outside the supported range", "Im Anlagenkreis {0} liegt die Pumpenfluidtemperatur außerhalb des unterstützten Bereichs"),
            },
        }
    }

    /// 🏅️ The reason a published quality tier reports under.
    pub fn of_tier(tier: EnergyQualityTier) -> Self {
        match tier {
            EnergyQualityTier::SteadyStateEstimate => Self::SteadyStateEstimate,
            EnergyQualityTier::DesignDay => Self::DesignDay,
            EnergyQualityTier::CoarseTimestep => Self::CoarseTimestep,
            EnergyQualityTier::Final => Self::Final,
        }
    }
}

/// ⏯️ The simulation run declaration: read-only, restarted on any base or settings change, no trace subjects,
/// reading the three run settings of the editor config.
pub fn energy_simulation_run_definition() -> ToolRunDefinition {
    ToolRunDefinition { receiving: semio_framework_tool_run::ToolRunReceivingLimits::REPORTS,
        mutating: false,
        rebase: ToolRunRebasePolicy::Restart,
        reconfigure: ToolRunReconfigurePolicy::Restart,
        unit: LocalizedLabel::native("timesteps", "Zeitschritte"),
        stages: EnergySimulationRunStage::ALL.iter().map(|stage| ToolRunStageDefinition { id: stage.id().into(), label: stage.label() }).collect(),
        counters: EnergySimulationRunCounter::ALL.iter().map(|counter| ToolRunCounterDefinition { id: counter.id().into(), label: counter.label() }).collect(),
        reasons: EnergySimulationRunReason::ALL.iter().map(|reason| ToolRunReasonDefinition { code: reason.code(), id: reason.id().into(), verdict: reason.verdict(), template: reason.template() }).collect(),
        trace: ToolRunTraceKind::None,
        run_job: JobKindId::new(ENERGY_SIMULATION_RUN_JOB_KIND),
        revalidate_job: None,
        settings: ToolRunSettingsReads { config: ENERGY_SIMULATION_RUN_SETTINGS.iter().map(|pointer| pointer.to_string()).collect(), window_config: Default::default() },
        windows: vec![ENERGY_MODEL_3D_WINDOW_KIND_ID.into(), ENERGY_SIMULATION_WINDOW_KIND_ID.into(), ENERGY_RESULTS_WINDOW_KIND_ID.into()],
        member: None,
    }
}
//#endregion 🔖️Contract

//#region 🧱️ResultPayload
/// 🧱️ The fewest computed timesteps between two result publications of a run, beside its tier boundaries and
/// completion. The gap then grows with the hours done, so a long run republishes its ledger a bounded number
/// of times.
///
/// 🔗️ The payload is the `ESF2` surface index followed by the result ledger, the only channel numerical
/// results reach a window on: the framework tool-run driver closes the settled candidate's payload unread.
pub const ENERGY_PAYLOAD_TICK_INTERVAL: u64 = 24;
//#endregion 🧱️ResultPayload

//#region 🔖️ContractHelpers

/// ⚙️ Folds the captured model's persisted run period and schedule tables into the settings template.
#[cfg(test)]
fn simulation_config_for(template: &SimulationConfig, model: &Model) -> SimulationConfig {
    SimulationConfig {
        run_period_year: model.run_period.year,
        run_period_start_month: model.run_period.start_month,
        run_period_start_day: model.run_period.start_day,
        run_period_end_month: model.run_period.end_month,
        run_period_end_day: model.run_period.end_day,
        schedules: model.schedules.clone(),
        ..template.clone()
    }
}
//#endregion 🔖️ContractHelpers

/// 🧱️ Charges one local frontier move to the calling turn's effect and reports its fixed receipt; an unfunded move is a typed refusal.
pub(crate) fn effect_move(effect:&mut semio_framework_value::RetainedAllocationEffect<'_>,progress:RetainedCloneProgress)->Result<RetainedCloneStep,ValueError>{
    if progress==RetainedCloneProgress::default(){return Ok(RetainedCloneStep::Progress(progress))}
    if !effect.performed(1)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"energy close move exceeded its original work"))}
    Ok(RetainedCloneStep::Progress(progress))
}

/// ⏳️ A suspended retirement keeps its state and retries next turn as zero progress; only a settled failure is an error.
pub(crate) fn settled_step(poll:semio_framework_value::OriginalRetirementPoll)->Result<RetainedCloneStep,ValueError>{
    sim_retirement::energy_poll(poll).map(|step|step.unwrap_or(RetainedCloneStep::Progress(RetainedCloneProgress::default())))
}

use semio_s_artifact_energy_model_session_capture::{CaptureCensus, Construction, ModelCapture};

#[path="📮️publication/🦀️.rs"]
mod publication;
use publication::{EnergyTickPublication, ResultSources};

#[path = "🌦️weather/🦀️.rs"]
mod weather;
pub use weather::portable::{PortableEpwAdmission, StationScan, portable_station_name};

#[path = "🌦️weather/📚️sources/🦀️.rs"]
pub mod weather_sources;
#[path = "🌦️weather/🛰️station/🦀️.rs"]
pub mod station;
pub use station::station_summary;
pub use weather_sources::{denver_summary, EnergyWeatherSource};
pub use semio_s_plugin_energy_epw::{summarize, WeatherSummary};

#[path = "🧾️record/🦀️.rs"]
mod record;
pub(crate) use record::write_run_record;
pub use record::{results_staleness, run_record, EnergyResultsStaleness, EnergyRunRecord, EnergyRunSettings, EnergyRunWeather};

#[path = "🧵️run-job/🦀️.rs"]
mod run_job;
use run_job::EnergyRunCursor;
pub use run_job::EnergySimulationRunJob;
pub use run_job::variant::{VariantTicket, VariantTicketRefusal};

pub use semio_s_artifact_energy_model_simulation_plan::{run_queue, variation};

//#region 🧪️Laws
#[cfg(test)]
#[path = "🧪️tests/🎟️effect/🦀️.rs"]
mod test_support;
#[cfg(test)]
pub(crate) use test_support::test_effect;

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Laws

