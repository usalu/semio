//! 🧾️ What a run states about its own inputs, and whether its results still describe the current document and settings. The record
//! is read from the framework ledger's step log, so every window reads the same plain values.

use crate::weather_sources::EnergyWeatherSource;
use crate::EnergySimulationRunReason;
use semio_framework_tool_run::{ToolRunProgress, ToolRunState, ToolRunStepArg, ToolRunStepKind, ToolRunTickWriter};

/// 🌦️ The weather a run actually used. The values are absent for choices without a weather file.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EnergyRunWeather {
    pub source: EnergyWeatherSource,
    pub hours: Option<u64>,
    pub latitude_deg: Option<f64>,
    pub longitude_deg: Option<f64>,
    pub elevation_m: Option<f64>,
    pub mean_dry_bulb_c: Option<f64>,
    pub minimum_dry_bulb_c: Option<f64>,
    pub maximum_dry_bulb_c: Option<f64>,
    pub direct_normal_kwh_m2: Option<f64>,
}

/// 🎚️ The editor settings a run was started with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnergyRunSettings {
    pub zone_timestep_minutes: u32,
    pub system_timestep_minutes: u32,
    pub warmup_days: u32,
}

/// 🧾️ The inputs recorded with a run.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EnergyRunRecord {
    pub weather: Option<EnergyRunWeather>,
    pub settings: Option<EnergyRunSettings>,
    /// 🏷️ The queue entry a parametric run states it computes; a normal run states none.
    pub variant: Option<crate::run_queue::VariantTag>,
    /// ⏸️ Whether the run was refused because parametric runs were in progress.
    pub held_back: bool,
}

/// ⏳️ Which inputs of accepted or final results have changed since the run was started.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EnergyResultsStaleness {
    pub document: bool,
    pub settings: bool,
}

impl EnergyResultsStaleness {
    pub fn outdated(self) -> bool {
        self.document || self.settings
    }
}

fn source_reason(source: EnergyWeatherSource) -> EnergySimulationRunReason {
    match source {
        EnergyWeatherSource::Linked => EnergySimulationRunReason::WeatherLinked,
        EnergyWeatherSource::DenverTmy3 => EnergySimulationRunReason::WeatherDenver,
        EnergyWeatherSource::SyntheticTestClimate => EnergySimulationRunReason::WeatherSynthetic,
        EnergyWeatherSource::HeatingDesignDay => EnergySimulationRunReason::WeatherHeatingDesign,
        EnergyWeatherSource::CoolingDesignDay => EnergySimulationRunReason::WeatherCoolingDesign,
    }
}

fn rounded(value: f64) -> ToolRunStepArg {
    ToolRunStepArg::Float((value * 100.0).round() / 100.0)
}

/// ✍️ Writes the run's inputs into its step log.
pub(crate) fn write_run_record(writer: &mut ToolRunTickWriter, stage: u16, source: EnergyWeatherSource, weather: Option<&semio_s_plugin_energy_engine_site::WeatherData>, settings: EnergyRunSettings) {
    let mut step = |reason: EnergySimulationRunReason, args: &[ToolRunStepArg]| {
        let _ = writer.step(ToolRunStepKind::Info, stage, reason.code(), None, args);
    };
    match weather.and_then(semio_s_plugin_energy_epw::summarize) {
        Some(summary) => {
            step(source_reason(source), &[ToolRunStepArg::Unsigned(summary.hours as u64), rounded(summary.latitude_deg), rounded(summary.longitude_deg), rounded(summary.elevation_m)]);
            step(EnergySimulationRunReason::WeatherStatistics, &[rounded(summary.mean_dry_bulb_c), rounded(summary.minimum_dry_bulb_c), rounded(summary.maximum_dry_bulb_c), rounded(summary.direct_normal_kwh_m2)]);
        }
        None => step(source_reason(source), &[]),
    }
    step(EnergySimulationRunReason::RunSettings, &[ToolRunStepArg::Unsigned(u64::from(settings.zone_timestep_minutes)), ToolRunStepArg::Unsigned(u64::from(settings.system_timestep_minutes)), ToolRunStepArg::Unsigned(u64::from(settings.warmup_days))]);
}

fn number(arg: Option<&ToolRunStepArg>) -> Option<f64> {
    arg.map(|arg| match arg {
        ToolRunStepArg::Unsigned(value) => *value as f64,
        ToolRunStepArg::Float(value) => *value,
    })
}

/// 📖️ Reads the recorded inputs back from a run's progress.
pub fn run_record(progress: &ToolRunProgress) -> EnergyRunRecord {
    let mut record = EnergyRunRecord::default();
    for step in progress.steps.original_steps() {
        let Some(reason) = EnergySimulationRunReason::from_code(step.reason) else { continue };
        let args = &step.args;
        if let Some(source) = [EnergyWeatherSource::Linked].into_iter().chain(EnergyWeatherSource::BUILT_IN).find(|source| source_reason(*source) == reason) {
            record.weather = Some(EnergyRunWeather { source, hours: number(args.first()).map(|value| value as u64), latitude_deg: number(args.get(1)), longitude_deg: number(args.get(2)), elevation_m: number(args.get(3)), mean_dry_bulb_c: None, minimum_dry_bulb_c: None, maximum_dry_bulb_c: None, direct_normal_kwh_m2: None });
        } else if let (EnergySimulationRunReason::WeatherStatistics, Some(weather)) = (reason, record.weather.as_mut()) {
            weather.mean_dry_bulb_c = number(args.first());
            weather.minimum_dry_bulb_c = number(args.get(1));
            weather.maximum_dry_bulb_c = number(args.get(2));
            weather.direct_normal_kwh_m2 = number(args.get(3));
        } else if reason == EnergySimulationRunReason::RunSettings {
            if let (Some(zone), Some(system), Some(warmup)) = (number(args.first()), number(args.get(1)), number(args.get(2))) {
                record.settings = Some(EnergyRunSettings { zone_timestep_minutes: zone as u32, system_timestep_minutes: system as u32, warmup_days: warmup as u32 });
            }
        } else if reason == EnergySimulationRunReason::Variant {
            if let (Some(queue), Some(round), Some(entry)) = (number(args.first()), number(args.get(1)), number(args.get(2))) {
                record.variant = Some(crate::run_queue::VariantTag { queue: queue as u64, round: round as u32, entry: entry as u32 });
            }
        } else if reason == EnergySimulationRunReason::ParametricHold {
            record.held_back = true;
        }
    }
    record
}

/// ⏳️ A live run restarts on its own when the document or settings change, so only a run that has its final result can be outdated.
pub fn results_staleness(state: ToolRunState, base_revision: [u8; 32], current_revision: Option<[u8; 32]>, record: &EnergyRunRecord, current: EnergyRunSettings) -> EnergyResultsStaleness {
    if !matches!(state, ToolRunState::Complete | ToolRunState::Finalizing | ToolRunState::Finalized) {
        return EnergyResultsStaleness::default();
    }
    EnergyResultsStaleness { document: current_revision.is_some_and(|revision| revision != base_revision), settings: record.settings.is_some_and(|used| used != current) }
}
