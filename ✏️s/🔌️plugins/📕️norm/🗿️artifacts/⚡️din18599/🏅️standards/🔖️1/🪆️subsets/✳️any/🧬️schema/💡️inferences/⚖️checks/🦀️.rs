//! ⚖️ DIN V 18599 compliance checks: the clause-by-clause verification behind the compliance report.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

use semio_s_artifact_norm_din18599_model::{Adjacency, AutomationClass, BuildingCategory, CalculationMethod, ConstructionState, EnvelopeElement, FanOperatingSchedule, MonthlyClimate, ThermalMassClass, ThermalZone, UsageProfile, UseClass};

//#region 🔖️ComplianceHelpers
use semio_s_plugin_norm_compliance::incremental_evaluation::Scope;
use semio_s_plugin_norm_compliance::{fault_copy, rests_on_zeros, statement_faults, within_limit, zero_basis, ZeroBasis, AnnexChoice, CheckBuilder, CheckReport, CheckResult, CheckStatus, ClauseId, LocalizedCopy, Quantity, QuantityKind, Remedy, SubjectRef};
use semio_s_artifact_norm_din18599_model::{Din18599Snapshot, ElementKind};

#[path = "☀️facade-daylight/🦀️.rs"]
mod facade_daylight;
#[path = "💡️lighting-room-index/🦀️.rs"]
mod lighting_room_index;
#[path = "⚡️cogeneration/🦀️.rs"]
mod cogeneration;
pub use cogeneration::AnnualCogenerationEnergy;

/// ⚡️ Calculates annual plant energy from project cogeneration evidence.
pub fn documented_annual_cogeneration(e: &semio_s_artifact_norm_din18599_model::HeatLedCogenerationEvidence) -> Option<AnnualCogenerationEnergy> {
    cogeneration::annual_energy(cogeneration::HeatLedCogenerationEvidence {
        heat_led: e.heat_led,
        annual_delivered_heat_kwh: e.annual_delivered_heat_kwh,
        network_efficiency: e.network_efficiency,
        cogeneration_heat_share: e.cogeneration_heat_share,
        electricity_to_heat_ratio: e.electricity_to_heat_ratio,
        cogeneration_total_efficiency: e.cogeneration_total_efficiency,
        peak_heat_efficiency: e.peak_heat_efficiency,
        reference: &e.reference,
    })
}
#[path = "🕰️occupancy-profile/🦀️.rs"]
mod occupancy_profile;
pub use occupancy_profile::{occupancy_hours, occupancy_schedule, OccupancySchedule, OCCUPANCY_SCHEDULES};
pub use facade_daylight::FacadeDaylightAreas;

/// ☀️ Validates the documented single-façade geometry against its zone.
pub fn documented_facade_daylight(e: &semio_s_artifact_norm_din18599_model::FacadeDaylightEvidence, area_m2: f64) -> Option<FacadeDaylightAreas> {
    let area = e.room_depth_m * e.room_width_m;
    if e.reference.trim().is_empty() || !area_m2.is_finite() || area_m2 <= 0.0 || !area.is_finite() || area > area_m2 { return None; }
    facade_daylight::facade_daylight_areas(e.room_depth_m,e.room_width_m,e.opening_width_m,e.lintel_height_m,e.work_plane_height_m,e.allow_extended_depth)
}

/// 💡️ Validates the documented artificial-light calculation area against its zone.
pub fn documented_lighting_room_index(e: &semio_s_artifact_norm_din18599_model::LightingRoomIndexEvidence, area_m2: f64) -> Option<f64> {
    let area = e.room_length_m * e.room_width_m;
    if e.reference.trim().is_empty() || !area_m2.is_finite() || area_m2 <= 0.0 || !area.is_finite() || area > area_m2 { return None; }
    lighting_room_index::lighting_room_index(e.room_length_m,e.room_width_m,e.luminaire_height_m,e.work_plane_height_m)
}

#[path = "💨️wind-production/🦀️.rs"]
mod wind_production;
pub use wind_production::WindProduction;

/// 🌬️ Computes production from documented project wind and turbine evidence.
pub fn documented_wind_production(evidence: &semio_s_artifact_norm_din18599_model::WindProductionEvidence) -> Option<WindProduction> {
    if !evidence.near_building || evidence.wind_source.trim().is_empty() || evidence.power_source.trim().is_empty() { return None; }
    wind_production::wind_production(&evidence.wind_speed_at_10m_mps, &[31.0,28.0,31.0,30.0,31.0,30.0,31.0,31.0,30.0,31.0,30.0,31.0], evidence.hub_height_m, evidence.height_exponent, evidence.rated_power_kw, evidence.power_classes.iter().map(|class| (class.upper_mps, class.net_power_kw)))
}

#[path = "🧮️balance-model/🦀️.rs"]
mod balance_model;
pub use balance_model::*;

#[path = "🏘️residential-gains/🦀️.rs"]
mod residential_gains;
pub use residential_gains::*;

#[path = "📜️norm-tables/🦀️.rs"]
mod norm_tables;
pub use norm_tables::*;

#[path = "☀️potsdam-irradiance/🦀️.rs"]
mod potsdam_irradiance;
pub use potsdam_irradiance::{potsdam_irradiance_w_m2, potsdam_pv_irradiation_kwh_m2};

#[path = "☀️photovoltaic/🦀️.rs"]
mod photovoltaic;
pub use photovoltaic::{standard_photovoltaic_mean_peak_kw, PvCrystallineCell};

#[path = "🌬️fan-specific-power/🦀️.rs"]
mod fan_specific_power;
pub use fan_specific_power::specific_fan_power;

#[path = "🌦️reference-climate/🦀️.rs"]
mod reference_climate;

#[path = "🏢annex-2-reference/🦀️.rs"]
mod annex_2_reference;
pub use annex_2_reference::*;

#[path = "🏢annex-3-envelope/🦀️.rs"]
mod annex_3_envelope;
pub use annex_3_envelope::*;

#[path = "🔥️derived-balance/🦀️.rs"]
mod derived_balance;
pub use derived_balance::*;

//#endregion 🔖️ComplianceHelpers

#[path = "🩺️document-evaluation/🦀️.rs"]
mod document_evaluation;
pub use document_evaluation::*;

//#region 🧪️ComplianceTests
#[cfg(test)]
#[path = "../../🧪️tests/⚖️compliance/🦀️.rs"]
mod compliance_tests;

//#endregion 🧪️ComplianceTests

/// ☀️ Monthly PV net electricity from module-plane irradiation and mean peak power, DIN V 18599-9:2018-09 §7.2.1 equation 64.
pub fn monthly_photovoltaic_yield_kwh(irradiation_kwh_m2: f64, peak_kw: f64, performance: f64) -> Option<f64> {
    let mut factors = [irradiation_kwh_m2, peak_kw, performance];
    if !factors.into_iter().all(|v| v.is_finite() && v >= 0.0) { return None; }
    factors.sort_by(f64::total_cmp);
    let result = factors[0] * factors[2] * factors[1];
    result.is_finite().then_some(result)
}
