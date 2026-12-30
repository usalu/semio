//! ⚡️ DIN EN 16798 — hand-rolled OpText/OpBinary for `Din16798Mutation`.

use crate::Din16798Mutation;
use crate::change_envelope_pressure_test::ChangeEnvelopePressureTest;
use crate::{change_site_wind::ChangeSiteWind, change_steady_pressure::ChangeSteadyPressure};

use semio_s_artifact_norm_din16798_mut_building::change_annex::ChangeAnnex;
use semio_s_artifact_norm_din16798_mut_building::change_theta_rm::ChangeThetaRm;
use semio_s_artifact_norm_din16798_mut_building::change_outdoor_co2::ChangeOutdoorCo2;
use semio_s_artifact_norm_din16798_mut_building::change_envelope_n50::ChangeEnvelopeN50;
use semio_s_artifact_norm_din16798_mut_building::change_envelope_volume::ChangeEnvelopeVolume;
use semio_s_artifact_norm_din16798_mut_building::change_cellar_area::ChangeCellarArea;
use semio_s_artifact_norm_din16798_mut_building::change_cellar_ventilation::ChangeCellarVentilation;
use semio_s_artifact_norm_din16798_mut_building::change_night_setback::ChangeNightSetback;
use semio_s_artifact_norm_din16798_mut_zones::insert_zone::InsertZone;
use semio_s_artifact_norm_din16798_mut_zones::remove_zone::RemoveZone;
use semio_s_artifact_norm_din16798_mut_zones::change_zone_usage_type::ChangeZoneUsageType;
use semio_s_artifact_norm_din16798_mut_zones::change_zone_floor_area::ChangeZoneFloorArea;
use semio_s_artifact_norm_din16798_mut_zones::change_zone_occupants::ChangeZoneOccupants;
use semio_s_artifact_norm_din16798_mut_zones::change_zone_comfort_category::ChangeZoneComfortCategory;
use semio_s_artifact_norm_din16798_mut_zones::change_zone_pollution_class::ChangeZonePollutionClass;
use semio_s_artifact_norm_din16798_mut_thermal::change_zone_comfort_model::ChangeZoneComfortModel;
use semio_s_artifact_norm_din16798_mut_thermal::change_zone_mechanical_cooling::ChangeZoneMechanicalCooling;
use semio_s_artifact_norm_din16798_mut_thermal::change_zone_t_op_winter::ChangeZoneTOpWinter;
use semio_s_artifact_norm_din16798_mut_thermal::change_zone_t_op_summer::ChangeZoneTOpSummer;
use semio_s_artifact_norm_din16798_mut_thermal::change_zone_air_speed::ChangeZoneAirSpeed;
use semio_s_artifact_norm_din16798_mut_thermal::change_zone_clothing::ChangeZoneClothing;
use semio_s_artifact_norm_din16798_mut_thermal::change_zone_metabolic_rate::ChangeZoneMetabolicRate;
use semio_s_artifact_norm_din16798_mut_thermal::change_zone_rh::ChangeZoneRh;
use semio_s_artifact_norm_din16798_mut_indoor::change_zone_outdoor_air::ChangeZoneOutdoorAir;
use semio_s_artifact_norm_din16798_mut_indoor::change_zone_co2::ChangeZoneCo2;
use semio_s_artifact_norm_din16798_mut_indoor::change_zone_illuminance::ChangeZoneIlluminance;
use semio_s_artifact_norm_din16798_mut_indoor::change_zone_noise::ChangeZoneNoise;
use semio_s_artifact_norm_din16798_mut_zones::change_zone_vent_system_id::ChangeZoneVentSystemId;
use semio_s_artifact_norm_din16798_mut_thermal::change_zone_turbulence::ChangeZoneTurbulence;
use semio_s_artifact_norm_din16798_mut_zones::change_zone_vent_method::ChangeZoneVentMethod;
use semio_s_artifact_norm_din16798_mut_ventilation::insert_vent_system::InsertVentSystem;
use semio_s_artifact_norm_din16798_mut_ventilation::remove_vent_system::RemoveVentSystem;
use semio_s_artifact_norm_din16798_mut_ventilation::change_vent_system_type::ChangeVentSystemType;
use semio_s_artifact_norm_din16798_mut_ventilation::change_vent_sfp::ChangeVentSfp;
use semio_s_artifact_norm_din16798_mut_ventilation::change_vent_sfp_class::ChangeVentSfpClass;
use semio_s_artifact_norm_din16798_mut_ventilation::change_vent_heat_recovery::ChangeVentHeatRecovery;
use semio_s_artifact_norm_din16798_mut_air_hygiene::change_vent_oda_class::ChangeVentOdaClass;
use semio_s_artifact_norm_din16798_mut_air_hygiene::change_vent_filter_sup::ChangeVentFilterSup;
use semio_s_artifact_norm_din16798_mut_air_hygiene::change_vent_inspection::ChangeVentInspection;
use semio_s_artifact_norm_din16798_mut_air_hygiene::change_vent_duct_class::ChangeVentDuctClass;
use semio_s_artifact_norm_din16798_mut_air_hygiene::change_vent_duct_leakage::ChangeVentDuctLeakage;
use semio_s_artifact_norm_din16798_mut_ventilation::change_vent_design_airflow::ChangeVentDesignAirflow;
use semio_s_artifact_norm_din16798_mut_zones::change_zone_name::ChangeZoneName;
use semio_s_artifact_norm_din16798_mut_zones::change_zone_id::ChangeZoneId;
use semio_s_artifact_norm_din16798_mut_ventilation::change_vent_name::ChangeVentName;
use semio_s_artifact_norm_din16798_mut_ventilation::change_vent_id::ChangeVentId;
use semio_s_artifact_norm_din16798_mut_ventilation::change_vent_fan_flow::ChangeVentFanFlow;
use semio_s_artifact_norm_din16798_mut_ventilation::change_vent_fan_run_hours::ChangeVentFanRunHours;
use semio_s_artifact_norm_din16798_mut_ventilation::change_vent_duct_test_pressure::ChangeVentDuctTestPressure;
use semio_s_artifact_norm_din16798_mut_ventilation::change_vent_humidification_required::ChangeVentHumidificationRequired;
use semio_s_artifact_norm_din16798_mut_ventilation::change_vent_humidification_provided::ChangeVentHumidificationProvided;
use semio_s_artifact_norm_din16798_mut_zones::change_zone_local_thermal_comfort::ChangeZoneLocalThermalComfort;
use semio_s_artifact_norm_din16798_mut_zones::change_zone_hourly_comfort::ChangeZoneHourlyComfort;
use semio_s_artifact_norm_din16798_mut_zones::{change_vent_monthly_fan_evidence::ChangeVentMonthlyFanEvidence, clear_vent_monthly_fan_evidence::ClearVentMonthlyFanEvidence};
use semio_s_artifact_norm_din16798_mut_zones::{change_vent_inspection_evidence::ChangeVentInspectionEvidence, clear_vent_inspection_evidence::ClearVentInspectionEvidence};
use semio_s_artifact_norm_din16798_mut_zones::change_zone_unoccupied_ventilation::ChangeZoneUnoccupiedVentilation;
use semio_s_artifact_norm_din16798_mut_zones::change_zone_ventilation_effectiveness::ChangeZoneVentilationEffectiveness;
use semio_s_artifact_norm_din16798_mut_zones::clear_zone_ventilation_effectiveness::ClearZoneVentilationEffectiveness;
use semio_s_artifact_norm_din16798_mut_zones::change_zone_ventilation_effectiveness_reference::ChangeZoneVentilationEffectivenessReference;
use semio_s_artifact_norm_din16798_mut_zones::clear_zone_ventilation_effectiveness_reference::ClearZoneVentilationEffectivenessReference;
use semio_s_artifact_norm_din16798_mut_zones::change_zone_local_air_temperature_c::ChangeZoneLocalAirTemperatureC;
use semio_s_artifact_norm_din16798_mut_zones::clear_zone_local_air_temperature_c::ClearZoneLocalAirTemperatureC;
use semio_s_artifact_norm_din16798_mut_zones::clear_zone_local_thermal_comfort::ClearZoneLocalThermalComfort;
use semio_s_artifact_norm_din16798_mut_zones::clear_zone_hourly_comfort::ClearZoneHourlyComfort;
use semio_s_artifact_norm_din16798_mut_zones::clear_zone_unoccupied_ventilation::ClearZoneUnoccupiedVentilation;

//#region 📖️SemioGrammar
pub const COMPONENT_GRAMMAR_SEMIO: &str = include_str!("📖️.grammar.semio");
pub const COMPONENT_GRAMMAR_PATH: &str = concat!(module_path!(), "::📖️.grammar.semio");
//#endregion 📖️SemioGrammar

//#region 🔖️ScalarCodec
fn enc_str(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}
fn dec_str(s: &str) -> Result<String, String> {
    let inner = s.strip_prefix('"').and_then(|s| s.strip_suffix('"')).ok_or_else(|| format!("expected quoted string, got {s:?}"))?;
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('\\') => out.push('\\'),
            Some('"') => out.push('"'),
            Some(other) => return Err(format!("bad escape \\{other}")),
            None => return Err("dangling escape".into()),
        }
    }
    Ok(out)
}
fn enc_json<T: semio_framework_value::ToValue>(value: &T) -> String {
    enc_str(&semio_framework_pack_json::to_json_string(value))
}
fn dec_json<T: semio_framework_value::FromValue>(s: &str) -> Result<T, String> {
    semio_framework_pack_json::from_json_str(&dec_str(s)?, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|e| e.to_string())
}
//#endregion 🔖️ScalarCodec

//#region 🔖️Tokenizer
/// 📍 An insert's optional `index=` argument: absent appends.
fn opt_index(args: &std::collections::BTreeMap<String, String>) -> Result<Option<usize>, String> {
    args.get("index").map_or(Ok(None), |raw| dec_json::<Option<usize>>(raw))
}
fn tokenize_args(rest: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                current.push(c);
                in_quotes = !in_quotes;
            }
            '\\' if in_quotes => {
                current.push(c);
                if let Some(next) = chars.next() {
                    current.push(next);
                }
            }
            ' ' if !in_quotes => {
                if !current.is_empty() {
                    tokens.push(std::mem::take(&mut current));
                }
            }
            _ => current.push(c),
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    tokens
}
fn parse_args(rest: &str) -> Result<std::collections::BTreeMap<String, String>, String> {
    tokenize_args(rest)
        .into_iter()
        .map(|token| token.split_once('=').map(|(k, v)| (k.to_string(), v.to_string())).ok_or_else(|| format!("bad arg token {token:?}")))
        .collect()
}
//#endregion 🔖️Tokenizer

//#region 🔖️OpText
fn print_din16798_mutation(mutation: &Din16798Mutation) -> String {
    match mutation {
        Din16798Mutation::ChangeAnnex(p) => format!("change-annex {}", [format!("new-annex={}", enc_json(&p.new_annex))].join(" ")),
        Din16798Mutation::ChangeThetaRm(p) => format!("change-theta-rm {}", [format!("new-theta-rm-c={}", enc_json(&p.new_theta_rm_c))].join(" ")),
        Din16798Mutation::ChangeOutdoorCo2(p) => format!("change-outdoor-co2 {}", [format!("new-outdoor-co2-ppm={}", enc_json(&p.new_outdoor_co2_ppm))].join(" ")),
        Din16798Mutation::ChangeEnvelopeN50(p) => format!("change-envelope-n50 {}", [format!("new-envelope-n50-h-inv={}", enc_json(&p.new_envelope_n50_h_inv))].join(" ")),
        Din16798Mutation::ChangeEnvelopeVolume(p) => format!("change-envelope-volume {}", [format!("new-envelope-volume-m3={}", enc_json(&p.new_envelope_volume_m3))].join(" ")),
        Din16798Mutation::ChangeCellarArea(p) => format!("change-cellar-area {}", [format!("new-cellar-area-m2={}", enc_json(&p.new_cellar_area_m2))].join(" ")),
        Din16798Mutation::ChangeCellarVentilation(p) => format!("change-cellar-ventilation {}", [format!("new-cellar-ventilation-m3-h={}", enc_json(&p.new_cellar_ventilation_m3_h))].join(" ")),
        Din16798Mutation::ChangeNightSetback(p) => format!("change-night-setback {}", [format!("new-night-setback-k={}", enc_json(&p.new_night_setback_k))].join(" ")),
        Din16798Mutation::InsertZone(p) => format!("insert-zone {}", [format!("index={}", enc_json(&p.index)), format!("zone={}", enc_json(&p.zone))].join(" ")),
        Din16798Mutation::RemoveZone(p) => format!("remove-zone {}", [format!("zone-id={}", enc_json(&p.zone_id))].join(" ")),
        Din16798Mutation::ChangeZoneUsageType(p) => format!("change-zone-usage-type {}", [format!("zone-id={}", enc_json(&p.zone_id)), format!("new-usage-type={}", enc_json(&p.new_usage_type))].join(" ")),
        Din16798Mutation::ChangeZoneFloorArea(p) => format!("change-zone-floor-area {}", [format!("zone-id={}", enc_json(&p.zone_id)), format!("new-floor-area-m2={}", enc_json(&p.new_floor_area_m2))].join(" ")),
        Din16798Mutation::ChangeZoneOccupants(p) => format!("change-zone-occupants {}", [format!("zone-id={}", enc_json(&p.zone_id)), format!("new-occupants={}", enc_json(&p.new_occupants))].join(" ")),
        Din16798Mutation::ChangeZoneComfortCategory(p) => format!("change-zone-comfort-category {}", [format!("zone-id={}", enc_json(&p.zone_id)), format!("new-comfort-category={}", enc_json(&p.new_comfort_category))].join(" ")),
        Din16798Mutation::ChangeZonePollutionClass(p) => format!("change-zone-pollution-class {}", [format!("zone-id={}", enc_json(&p.zone_id)), format!("new-pollution-class={}", enc_json(&p.new_pollution_class))].join(" ")),
        Din16798Mutation::ChangeZoneComfortModel(p) => format!("change-zone-comfort-model {}", [format!("zone-id={}", enc_json(&p.zone_id)), format!("new-comfort-model={}", enc_json(&p.new_comfort_model))].join(" ")),
        Din16798Mutation::ChangeZoneMechanicalCooling(p) => format!("change-zone-mechanical-cooling {}", [format!("zone-id={}", enc_json(&p.zone_id)), format!("new-mechanical-cooling={}", enc_json(&p.new_mechanical_cooling))].join(" ")),
        Din16798Mutation::ChangeZoneTOpWinter(p) => format!("change-zone-t-op-winter {}", [format!("zone-id={}", enc_json(&p.zone_id)), format!("new-t-op-winter-c={}", enc_json(&p.new_t_op_winter_c))].join(" ")),
        Din16798Mutation::ChangeZoneTOpSummer(p) => format!("change-zone-t-op-summer {}", [format!("zone-id={}", enc_json(&p.zone_id)), format!("new-t-op-summer-c={}", enc_json(&p.new_t_op_summer_c))].join(" ")),
        Din16798Mutation::ChangeZoneAirSpeed(p) => format!("change-zone-air-speed {}", [format!("zone-id={}", enc_json(&p.zone_id)), format!("new-air-speed-m-s={}", enc_json(&p.new_air_speed_m_s))].join(" ")),
        Din16798Mutation::ChangeZoneClothing(p) => format!("change-zone-clothing {}", [format!("zone-id={}", enc_json(&p.zone_id)), format!("new-clothing-clo={}", enc_json(&p.new_clothing_clo))].join(" ")),
        Din16798Mutation::ChangeZoneMetabolicRate(p) => format!("change-zone-metabolic-rate {}", [format!("zone-id={}", enc_json(&p.zone_id)), format!("new-metabolic-rate-met={}", enc_json(&p.new_metabolic_rate_met))].join(" ")),
        Din16798Mutation::ChangeZoneRh(p) => format!("change-zone-rh {}", [format!("zone-id={}", enc_json(&p.zone_id)), format!("new-rh-percent={}", enc_json(&p.new_rh_percent))].join(" ")),
        Din16798Mutation::ChangeZoneOutdoorAir(p) => format!("change-zone-outdoor-air {}", [format!("zone-id={}", enc_json(&p.zone_id)), format!("new-outdoor-air-supplied-m3-h={}", enc_json(&p.new_outdoor_air_supplied_m3_h))].join(" ")),
        Din16798Mutation::ChangeZoneCo2(p) => format!("change-zone-co2 {}", [format!("zone-id={}", enc_json(&p.zone_id)), format!("new-co2-ppm={}", enc_json(&p.new_co2_ppm))].join(" ")),
        Din16798Mutation::ChangeZoneIlluminance(p) => format!("change-zone-illuminance {}", [format!("zone-id={}", enc_json(&p.zone_id)), format!("new-illuminance-lx={}", enc_json(&p.new_illuminance_lx))].join(" ")),
        Din16798Mutation::ChangeZoneNoise(p) => format!("change-zone-noise {}", [format!("zone-id={}", enc_json(&p.zone_id)), format!("new-noise-db={}", enc_json(&p.new_noise_db))].join(" ")),
        Din16798Mutation::ChangeZoneVentSystemId(p) => format!("change-zone-vent-system-id {}", [format!("zone-id={}", enc_json(&p.zone_id)), format!("new-vent-system-id={}", enc_json(&p.new_vent_system_id))].join(" ")),
        Din16798Mutation::ChangeZoneTurbulence(p) => format!("change-zone-turbulence {}", [format!("zone-id={}", enc_json(&p.zone_id)), format!("new-turbulence-intensity-percent={}", enc_json(&p.new_turbulence_intensity_percent))].join(" ")),
        Din16798Mutation::ChangeZoneVentMethod(p) => format!("change-zone-vent-method {}", [format!("zone-id={}", enc_json(&p.zone_id)), format!("new-vent-method={}", enc_json(&p.new_vent_method))].join(" ")),
        Din16798Mutation::ChangeZoneName(p) => format!("change-zone-name {}", [format!("zone-id={}", enc_json(&p.zone_id)), format!("new-name={}", enc_json(&p.new_name))].join(" ")),
        Din16798Mutation::ChangeZoneId(p) => format!("change-zone-id {}", [format!("zone-id={}", enc_json(&p.zone_id)), format!("new-id={}", enc_json(&p.new_id))].join(" ")),
        Din16798Mutation::ChangeVentName(p) => format!("change-vent-name {}", [format!("vent-id={}", enc_json(&p.vent_id)), format!("new-name={}", enc_json(&p.new_name))].join(" ")),
        Din16798Mutation::ChangeVentId(p) => format!("change-vent-id {}", [format!("vent-id={}", enc_json(&p.vent_id)), format!("new-id={}", enc_json(&p.new_id))].join(" ")),
        Din16798Mutation::ChangeVentFanFlow(p) => format!("change-vent-fan-flow {}", [format!("vent-id={}", enc_json(&p.vent_id)), format!("new-fan-q-v-m3-s={}", enc_json(&p.new_fan_q_v_m3_s))].join(" ")),
        Din16798Mutation::ChangeVentFanRunHours(p) => format!("change-vent-fan-run-hours {}", [format!("vent-id={}", enc_json(&p.vent_id)), format!("new-fan-t-run-h={}", enc_json(&p.new_fan_t_run_h))].join(" ")),
        Din16798Mutation::ChangeVentDuctTestPressure(p) => format!("change-vent-duct-test-pressure {}", [format!("vent-id={}", enc_json(&p.vent_id)), format!("new-duct-test-pressure-pa={}", enc_json(&p.new_duct_test_pressure_pa))].join(" ")),
        Din16798Mutation::ChangeVentHumidificationRequired(p) => format!("change-vent-humidification-required {}", [format!("vent-id={}", enc_json(&p.vent_id)), format!("new-humidification-required-kg-h={}", enc_json(&p.new_humidification_required_kg_h))].join(" ")),
        Din16798Mutation::ChangeVentHumidificationProvided(p) => format!("change-vent-humidification-provided {}", [format!("vent-id={}", enc_json(&p.vent_id)), format!("new-humidification-provided-kg-h={}", enc_json(&p.new_humidification_provided_kg_h))].join(" ")),
        Din16798Mutation::ChangeZoneLocalThermalComfort(p) => format!("change-zone-local-thermal-comfort {}", [format!("zone-id={}", enc_json(&p.zone_id)), format!("new-local-thermal-comfort={}", enc_json(&p.new_local_thermal_comfort))].join(" ")),
        Din16798Mutation::ChangeVentMonthlyFanEvidence(p) => format!("change-vent-monthly-fan-evidence {}", [format!("vent-id={}", enc_json(&p.vent_id)), format!("new-monthly-fan-evidence={}", enc_json(&p.new_monthly_fan_evidence))].join(" ")),
        Din16798Mutation::ChangeVentInspectionEvidence(p) => format!("change-vent-inspection-evidence {}", [format!("vent-id={}", enc_json(&p.vent_id)), format!("new-inspection-evidence={}", enc_json(&p.new_inspection_evidence))].join(" ")),
        Din16798Mutation::ClearVentMonthlyFanEvidence(p) => format!("clear-vent-monthly-fan-evidence {}", [format!("vent-id={}", enc_json(&p.vent_id))].join(" ")),
        Din16798Mutation::ClearVentInspectionEvidence(p) => format!("clear-vent-inspection-evidence {}", [format!("vent-id={}", enc_json(&p.vent_id))].join(" ")),
        Din16798Mutation::ChangeZoneHourlyComfort(p) => format!("change-zone-hourly-comfort {}", [format!("zone-id={}", enc_json(&p.zone_id)), format!("new-hourly-comfort={}", enc_json(&p.new_hourly_comfort))].join(" ")),
        Din16798Mutation::ChangeZoneUnoccupiedVentilation(p) => format!("change-zone-unoccupied-ventilation {}", [format!("zone-id={}", enc_json(&p.zone_id)), format!("new-unoccupied-ventilation={}", enc_json(&p.new_unoccupied_ventilation))].join(" ")),
        Din16798Mutation::ChangeZoneVentilationEffectiveness(p) => format!("change-zone-ventilation-effectiveness {}", [format!("zone-id={}", enc_json(&p.zone_id)), format!("new-ventilation-effectiveness={}", enc_json(&p.new_ventilation_effectiveness))].join(" ")),
        Din16798Mutation::ClearZoneVentilationEffectiveness(p) => format!("clear-zone-ventilation-effectiveness {}", [format!("zone-id={}", enc_json(&p.zone_id))].join(" ")),
        Din16798Mutation::ChangeZoneVentilationEffectivenessReference(p) => format!("change-zone-ventilation-effectiveness-reference {}", [format!("zone-id={}", enc_json(&p.zone_id)), format!("new-ventilation-effectiveness-reference={}", enc_json(&p.new_ventilation_effectiveness_reference))].join(" ")),
        Din16798Mutation::ClearZoneVentilationEffectivenessReference(p) => format!("clear-zone-ventilation-effectiveness-reference {}", [format!("zone-id={}", enc_json(&p.zone_id))].join(" ")),
        Din16798Mutation::ChangeZoneLocalAirTemperatureC(p) => format!("change-zone-local-air-temperature-c {}", [format!("zone-id={}", enc_json(&p.zone_id)), format!("new-local-air-temperature-c={}", enc_json(&p.new_local_air_temperature_c))].join(" ")),
        Din16798Mutation::ClearZoneLocalAirTemperatureC(p) => format!("clear-zone-local-air-temperature-c {}", [format!("zone-id={}", enc_json(&p.zone_id))].join(" ")),
        Din16798Mutation::ChangeEnvelopePressureTest(p) => format!("change-envelope-pressure-test value={}", enc_json(&p.value)),
        Din16798Mutation::ChangeSiteWind(p) => format!("change-site-wind value={}", enc_json(&p.value)),
        Din16798Mutation::ChangeSteadyPressure(p) => format!("change-steady-pressure value={}", enc_json(&p.value)),
        Din16798Mutation::ClearZoneLocalThermalComfort(p) => format!("clear-zone-local-thermal-comfort {}", [format!("zone-id={}", enc_json(&p.zone_id))].join(" ")),
        Din16798Mutation::ClearZoneHourlyComfort(p) => format!("clear-zone-hourly-comfort {}", [format!("zone-id={}", enc_json(&p.zone_id))].join(" ")),
        Din16798Mutation::ClearZoneUnoccupiedVentilation(p) => format!("clear-zone-unoccupied-ventilation {}", [format!("zone-id={}", enc_json(&p.zone_id))].join(" ")),
        Din16798Mutation::InsertVentSystem(p) => format!("insert-vent-system {}", [format!("index={}", enc_json(&p.index)), format!("vent={}", enc_json(&p.vent))].join(" ")),
        Din16798Mutation::RemoveVentSystem(p) => format!("remove-vent-system {}", [format!("vent-id={}", enc_json(&p.vent_id))].join(" ")),
        Din16798Mutation::ChangeVentSystemType(p) => format!("change-vent-system-type {}", [format!("vent-id={}", enc_json(&p.vent_id)), format!("new-system-type={}", enc_json(&p.new_system_type))].join(" ")),
        Din16798Mutation::ChangeVentSfp(p) => format!("change-vent-sfp {}", [format!("vent-id={}", enc_json(&p.vent_id)), format!("new-sfp-w-m3-s={}", enc_json(&p.new_sfp_w_m3_s))].join(" ")),
        Din16798Mutation::ChangeVentSfpClass(p) => format!("change-vent-sfp-class {}", [format!("vent-id={}", enc_json(&p.vent_id)), format!("new-sfp-required-class={}", enc_json(&p.new_sfp_required_class))].join(" ")),
        Din16798Mutation::ChangeVentHeatRecovery(p) => format!("change-vent-heat-recovery {}", [format!("vent-id={}", enc_json(&p.vent_id)), format!("new-heat-recovery-eta={}", enc_json(&p.new_heat_recovery_eta))].join(" ")),
        Din16798Mutation::ChangeVentOdaClass(p) => format!("change-vent-oda-class {}", [format!("vent-id={}", enc_json(&p.vent_id)), format!("new-oda-class={}", enc_json(&p.new_oda_class))].join(" ")),
        Din16798Mutation::ChangeVentFilterSup(p) => format!("change-vent-filter-sup {}", [format!("vent-id={}", enc_json(&p.vent_id)), format!("new-filter-sup-class={}", enc_json(&p.new_filter_sup_class))].join(" ")),
        Din16798Mutation::ChangeVentInspection(p) => format!("change-vent-inspection {}", [format!("vent-id={}", enc_json(&p.vent_id)), format!("new-years-since-inspection={}", enc_json(&p.new_years_since_inspection))].join(" ")),
        Din16798Mutation::ChangeVentDuctClass(p) => format!("change-vent-duct-class {}", [format!("vent-id={}", enc_json(&p.vent_id)), format!("new-duct-class={}", enc_json(&p.new_duct_class))].join(" ")),
        Din16798Mutation::ChangeVentDuctLeakage(p) => format!("change-vent-duct-leakage {}", [format!("vent-id={}", enc_json(&p.vent_id)), format!("new-duct-leakage-m3-s-m2={}", enc_json(&p.new_duct_leakage_m3_s_m2))].join(" ")),
        Din16798Mutation::ChangeVentDesignAirflow(p) => format!("change-vent-design-airflow {}", [format!("vent-id={}", enc_json(&p.vent_id)), format!("new-design-airflow-m3-h={}", enc_json(&p.new_design_airflow_m3_h))].join(" ")),
    }
}

fn parse_din16798_mutation(line: &str) -> Result<Din16798Mutation, String> {
    let (keyword, rest) = line.split_once(' ').unwrap_or((line, ""));
    let args = parse_args(rest)?;
    let arg = |k: &str| args.get(k).cloned().ok_or_else(|| format!("din16798 mutation: missing arg '{k}' for '{keyword}'"));
    match keyword {
        "change-annex" => Ok(Din16798Mutation::ChangeAnnex(ChangeAnnex { new_annex: dec_json(&arg("new-annex")?)? })),
        "change-theta-rm" => Ok(Din16798Mutation::ChangeThetaRm(ChangeThetaRm { new_theta_rm_c: dec_json(&arg("new-theta-rm-c")?)? })),
        "change-outdoor-co2" => Ok(Din16798Mutation::ChangeOutdoorCo2(ChangeOutdoorCo2 { new_outdoor_co2_ppm: dec_json(&arg("new-outdoor-co2-ppm")?)? })),
        "change-envelope-n50" => Ok(Din16798Mutation::ChangeEnvelopeN50(ChangeEnvelopeN50 { new_envelope_n50_h_inv: dec_json(&arg("new-envelope-n50-h-inv")?)? })),
        "change-envelope-volume" => Ok(Din16798Mutation::ChangeEnvelopeVolume(ChangeEnvelopeVolume { new_envelope_volume_m3: dec_json(&arg("new-envelope-volume-m3")?)? })),
        "change-cellar-area" => Ok(Din16798Mutation::ChangeCellarArea(ChangeCellarArea { new_cellar_area_m2: dec_json(&arg("new-cellar-area-m2")?)? })),
        "change-cellar-ventilation" => Ok(Din16798Mutation::ChangeCellarVentilation(ChangeCellarVentilation { new_cellar_ventilation_m3_h: dec_json(&arg("new-cellar-ventilation-m3-h")?)? })),
        "change-night-setback" => Ok(Din16798Mutation::ChangeNightSetback(ChangeNightSetback { new_night_setback_k: dec_json(&arg("new-night-setback-k")?)? })),
        "insert-zone" => Ok(Din16798Mutation::InsertZone(InsertZone { index: opt_index(&args)?, zone: dec_json(&arg("zone")?)? })),
        "remove-zone" => Ok(Din16798Mutation::RemoveZone(RemoveZone { zone_id: dec_json(&arg("zone-id")?)? })),
        "change-zone-usage-type" => Ok(Din16798Mutation::ChangeZoneUsageType(ChangeZoneUsageType { zone_id: dec_json(&arg("zone-id")?)?, new_usage_type: dec_json(&arg("new-usage-type")?)? })),
        "change-zone-floor-area" => Ok(Din16798Mutation::ChangeZoneFloorArea(ChangeZoneFloorArea { zone_id: dec_json(&arg("zone-id")?)?, new_floor_area_m2: dec_json(&arg("new-floor-area-m2")?)? })),
        "change-zone-occupants" => Ok(Din16798Mutation::ChangeZoneOccupants(ChangeZoneOccupants { zone_id: dec_json(&arg("zone-id")?)?, new_occupants: dec_json(&arg("new-occupants")?)? })),
        "change-zone-comfort-category" => Ok(Din16798Mutation::ChangeZoneComfortCategory(ChangeZoneComfortCategory { zone_id: dec_json(&arg("zone-id")?)?, new_comfort_category: dec_json(&arg("new-comfort-category")?)? })),
        "change-zone-pollution-class" => Ok(Din16798Mutation::ChangeZonePollutionClass(ChangeZonePollutionClass { zone_id: dec_json(&arg("zone-id")?)?, new_pollution_class: dec_json(&arg("new-pollution-class")?)? })),
        "change-zone-comfort-model" => Ok(Din16798Mutation::ChangeZoneComfortModel(ChangeZoneComfortModel { zone_id: dec_json(&arg("zone-id")?)?, new_comfort_model: dec_json(&arg("new-comfort-model")?)? })),
        "change-zone-mechanical-cooling" => Ok(Din16798Mutation::ChangeZoneMechanicalCooling(ChangeZoneMechanicalCooling { zone_id: dec_json(&arg("zone-id")?)?, new_mechanical_cooling: dec_json(&arg("new-mechanical-cooling")?)? })),
        "change-zone-t-op-winter" => Ok(Din16798Mutation::ChangeZoneTOpWinter(ChangeZoneTOpWinter { zone_id: dec_json(&arg("zone-id")?)?, new_t_op_winter_c: dec_json(&arg("new-t-op-winter-c")?)? })),
        "change-zone-t-op-summer" => Ok(Din16798Mutation::ChangeZoneTOpSummer(ChangeZoneTOpSummer { zone_id: dec_json(&arg("zone-id")?)?, new_t_op_summer_c: dec_json(&arg("new-t-op-summer-c")?)? })),
        "change-zone-air-speed" => Ok(Din16798Mutation::ChangeZoneAirSpeed(ChangeZoneAirSpeed { zone_id: dec_json(&arg("zone-id")?)?, new_air_speed_m_s: dec_json(&arg("new-air-speed-m-s")?)? })),
        "change-zone-clothing" => Ok(Din16798Mutation::ChangeZoneClothing(ChangeZoneClothing { zone_id: dec_json(&arg("zone-id")?)?, new_clothing_clo: dec_json(&arg("new-clothing-clo")?)? })),
        "change-zone-metabolic-rate" => Ok(Din16798Mutation::ChangeZoneMetabolicRate(ChangeZoneMetabolicRate { zone_id: dec_json(&arg("zone-id")?)?, new_metabolic_rate_met: dec_json(&arg("new-metabolic-rate-met")?)? })),
        "change-zone-rh" => Ok(Din16798Mutation::ChangeZoneRh(ChangeZoneRh { zone_id: dec_json(&arg("zone-id")?)?, new_rh_percent: dec_json(&arg("new-rh-percent")?)? })),
        "change-zone-outdoor-air" => Ok(Din16798Mutation::ChangeZoneOutdoorAir(ChangeZoneOutdoorAir { zone_id: dec_json(&arg("zone-id")?)?, new_outdoor_air_supplied_m3_h: dec_json(&arg("new-outdoor-air-supplied-m3-h")?)? })),
        "change-zone-co2" => Ok(Din16798Mutation::ChangeZoneCo2(ChangeZoneCo2 { zone_id: dec_json(&arg("zone-id")?)?, new_co2_ppm: dec_json(&arg("new-co2-ppm")?)? })),
        "change-zone-illuminance" => Ok(Din16798Mutation::ChangeZoneIlluminance(ChangeZoneIlluminance { zone_id: dec_json(&arg("zone-id")?)?, new_illuminance_lx: dec_json(&arg("new-illuminance-lx")?)? })),
        "change-zone-noise" => Ok(Din16798Mutation::ChangeZoneNoise(ChangeZoneNoise { zone_id: dec_json(&arg("zone-id")?)?, new_noise_db: dec_json(&arg("new-noise-db")?)? })),
        "change-zone-vent-system-id" => Ok(Din16798Mutation::ChangeZoneVentSystemId(ChangeZoneVentSystemId { zone_id: dec_json(&arg("zone-id")?)?, new_vent_system_id: dec_json(&arg("new-vent-system-id")?)? })),
        "change-zone-turbulence" => Ok(Din16798Mutation::ChangeZoneTurbulence(ChangeZoneTurbulence { zone_id: dec_json(&arg("zone-id")?)?, new_turbulence_intensity_percent: dec_json(&arg("new-turbulence-intensity-percent")?)? })),
        "change-zone-vent-method" => Ok(Din16798Mutation::ChangeZoneVentMethod(ChangeZoneVentMethod { zone_id: dec_json(&arg("zone-id")?)?, new_vent_method: dec_json(&arg("new-vent-method")?)? })),
        "insert-vent-system" => Ok(Din16798Mutation::InsertVentSystem(InsertVentSystem { index: opt_index(&args)?, vent: dec_json(&arg("vent")?)? })),
        "remove-vent-system" => Ok(Din16798Mutation::RemoveVentSystem(RemoveVentSystem { vent_id: dec_json(&arg("vent-id")?)? })),
        "change-vent-system-type" => Ok(Din16798Mutation::ChangeVentSystemType(ChangeVentSystemType { vent_id: dec_json(&arg("vent-id")?)?, new_system_type: dec_json(&arg("new-system-type")?)? })),
        "change-vent-sfp" => Ok(Din16798Mutation::ChangeVentSfp(ChangeVentSfp { vent_id: dec_json(&arg("vent-id")?)?, new_sfp_w_m3_s: dec_json(&arg("new-sfp-w-m3-s")?)? })),
        "change-vent-sfp-class" => Ok(Din16798Mutation::ChangeVentSfpClass(ChangeVentSfpClass { vent_id: dec_json(&arg("vent-id")?)?, new_sfp_required_class: dec_json(&arg("new-sfp-required-class")?)? })),
        "change-vent-heat-recovery" => Ok(Din16798Mutation::ChangeVentHeatRecovery(ChangeVentHeatRecovery { vent_id: dec_json(&arg("vent-id")?)?, new_heat_recovery_eta: dec_json(&arg("new-heat-recovery-eta")?)? })),
        "change-vent-oda-class" => Ok(Din16798Mutation::ChangeVentOdaClass(ChangeVentOdaClass { vent_id: dec_json(&arg("vent-id")?)?, new_oda_class: dec_json(&arg("new-oda-class")?)? })),
        "change-vent-filter-sup" => Ok(Din16798Mutation::ChangeVentFilterSup(ChangeVentFilterSup { vent_id: dec_json(&arg("vent-id")?)?, new_filter_sup_class: dec_json(&arg("new-filter-sup-class")?)? })),
        "change-vent-inspection" => Ok(Din16798Mutation::ChangeVentInspection(ChangeVentInspection { vent_id: dec_json(&arg("vent-id")?)?, new_years_since_inspection: dec_json(&arg("new-years-since-inspection")?)? })),
        "change-vent-duct-class" => Ok(Din16798Mutation::ChangeVentDuctClass(ChangeVentDuctClass { vent_id: dec_json(&arg("vent-id")?)?, new_duct_class: dec_json(&arg("new-duct-class")?)? })),
        "change-zone-name" => Ok(Din16798Mutation::ChangeZoneName(ChangeZoneName { zone_id: dec_json(&arg("zone-id")?)?, new_name: dec_json(&arg("new-name")?)? })),
        "change-zone-id" => Ok(Din16798Mutation::ChangeZoneId(ChangeZoneId { zone_id: dec_json(&arg("zone-id")?)?, new_id: dec_json(&arg("new-id")?)? })),
        "change-vent-name" => Ok(Din16798Mutation::ChangeVentName(ChangeVentName { vent_id: dec_json(&arg("vent-id")?)?, new_name: dec_json(&arg("new-name")?)? })),
        "change-vent-id" => Ok(Din16798Mutation::ChangeVentId(ChangeVentId { vent_id: dec_json(&arg("vent-id")?)?, new_id: dec_json(&arg("new-id")?)? })),
        "change-vent-fan-flow" => Ok(Din16798Mutation::ChangeVentFanFlow(ChangeVentFanFlow { vent_id: dec_json(&arg("vent-id")?)?, new_fan_q_v_m3_s: dec_json(&arg("new-fan-q-v-m3-s")?)? })),
        "change-vent-fan-run-hours" => Ok(Din16798Mutation::ChangeVentFanRunHours(ChangeVentFanRunHours { vent_id: dec_json(&arg("vent-id")?)?, new_fan_t_run_h: dec_json(&arg("new-fan-t-run-h")?)? })),
        "change-vent-duct-test-pressure" => Ok(Din16798Mutation::ChangeVentDuctTestPressure(ChangeVentDuctTestPressure { vent_id: dec_json(&arg("vent-id")?)?, new_duct_test_pressure_pa: dec_json(&arg("new-duct-test-pressure-pa")?)? })),
        "change-vent-humidification-required" => Ok(Din16798Mutation::ChangeVentHumidificationRequired(ChangeVentHumidificationRequired { vent_id: dec_json(&arg("vent-id")?)?, new_humidification_required_kg_h: dec_json(&arg("new-humidification-required-kg-h")?)? })),
        "change-vent-humidification-provided" => Ok(Din16798Mutation::ChangeVentHumidificationProvided(ChangeVentHumidificationProvided { vent_id: dec_json(&arg("vent-id")?)?, new_humidification_provided_kg_h: dec_json(&arg("new-humidification-provided-kg-h")?)? })),
        "change-zone-local-thermal-comfort" => Ok(Din16798Mutation::ChangeZoneLocalThermalComfort(ChangeZoneLocalThermalComfort { zone_id: dec_json(&arg("zone-id")?)?, new_local_thermal_comfort: dec_json(&arg("new-local-thermal-comfort")?)? })),
        "change-vent-monthly-fan-evidence" => Ok(Din16798Mutation::ChangeVentMonthlyFanEvidence(ChangeVentMonthlyFanEvidence { vent_id: dec_json(&arg("vent-id")?)?, new_monthly_fan_evidence: dec_json(&arg("new-monthly-fan-evidence")?)? })),
        "change-vent-inspection-evidence" => Ok(Din16798Mutation::ChangeVentInspectionEvidence(ChangeVentInspectionEvidence { vent_id: dec_json(&arg("vent-id")?)?, new_inspection_evidence: dec_json(&arg("new-inspection-evidence")?)? })),
        "clear-vent-monthly-fan-evidence" => Ok(Din16798Mutation::ClearVentMonthlyFanEvidence(ClearVentMonthlyFanEvidence { vent_id: dec_json(&arg("vent-id")?)? })),
        "clear-vent-inspection-evidence" => Ok(Din16798Mutation::ClearVentInspectionEvidence(ClearVentInspectionEvidence { vent_id: dec_json(&arg("vent-id")?)? })),
        "change-zone-hourly-comfort" => Ok(Din16798Mutation::ChangeZoneHourlyComfort(ChangeZoneHourlyComfort { zone_id: dec_json(&arg("zone-id")?)?, new_hourly_comfort: dec_json(&arg("new-hourly-comfort")?)? })),
        "change-zone-unoccupied-ventilation" => Ok(Din16798Mutation::ChangeZoneUnoccupiedVentilation(ChangeZoneUnoccupiedVentilation { zone_id: dec_json(&arg("zone-id")?)?, new_unoccupied_ventilation: dec_json(&arg("new-unoccupied-ventilation")?)? })),
        "change-zone-ventilation-effectiveness" => Ok(Din16798Mutation::ChangeZoneVentilationEffectiveness(ChangeZoneVentilationEffectiveness { zone_id: dec_json(&arg("zone-id")?)?, new_ventilation_effectiveness: dec_json(&arg("new-ventilation-effectiveness")?)? })),
        "clear-zone-ventilation-effectiveness" => Ok(Din16798Mutation::ClearZoneVentilationEffectiveness(ClearZoneVentilationEffectiveness { zone_id: dec_json(&arg("zone-id")?)? })),
        "change-zone-ventilation-effectiveness-reference" => Ok(Din16798Mutation::ChangeZoneVentilationEffectivenessReference(ChangeZoneVentilationEffectivenessReference { zone_id: dec_json(&arg("zone-id")?)?, new_ventilation_effectiveness_reference: dec_json(&arg("new-ventilation-effectiveness-reference")?)? })),
        "clear-zone-ventilation-effectiveness-reference" => Ok(Din16798Mutation::ClearZoneVentilationEffectivenessReference(ClearZoneVentilationEffectivenessReference { zone_id: dec_json(&arg("zone-id")?)? })),
        "change-zone-local-air-temperature-c" => Ok(Din16798Mutation::ChangeZoneLocalAirTemperatureC(ChangeZoneLocalAirTemperatureC { zone_id: dec_json(&arg("zone-id")?)?, new_local_air_temperature_c: dec_json(&arg("new-local-air-temperature-c")?)? })),
        "clear-zone-local-air-temperature-c" => Ok(Din16798Mutation::ClearZoneLocalAirTemperatureC(ClearZoneLocalAirTemperatureC { zone_id: dec_json(&arg("zone-id")?)? })),
        "change-envelope-pressure-test" => Ok(Din16798Mutation::ChangeEnvelopePressureTest(ChangeEnvelopePressureTest { value: dec_json(&arg("value")?)? })),
        "change-site-wind" => Ok(Din16798Mutation::ChangeSiteWind(ChangeSiteWind { value: dec_json(&arg("value")?)? })),
        "change-steady-pressure" => Ok(Din16798Mutation::ChangeSteadyPressure(ChangeSteadyPressure { value: dec_json(&arg("value")?)? })),
        "clear-zone-local-thermal-comfort" => Ok(Din16798Mutation::ClearZoneLocalThermalComfort(ClearZoneLocalThermalComfort { zone_id: dec_json(&arg("zone-id")?)? })),
        "clear-zone-hourly-comfort" => Ok(Din16798Mutation::ClearZoneHourlyComfort(ClearZoneHourlyComfort { zone_id: dec_json(&arg("zone-id")?)? })),
        "clear-zone-unoccupied-ventilation" => Ok(Din16798Mutation::ClearZoneUnoccupiedVentilation(ClearZoneUnoccupiedVentilation { zone_id: dec_json(&arg("zone-id")?)? })),
        "change-vent-duct-leakage" => Ok(Din16798Mutation::ChangeVentDuctLeakage(ChangeVentDuctLeakage { vent_id: dec_json(&arg("vent-id")?)?, new_duct_leakage_m3_s_m2: dec_json(&arg("new-duct-leakage-m3-s-m2")?)? })),
        "change-vent-design-airflow" => Ok(Din16798Mutation::ChangeVentDesignAirflow(ChangeVentDesignAirflow { vent_id: dec_json(&arg("vent-id")?)?, new_design_airflow_m3_h: dec_json(&arg("new-design-airflow-m3-h")?)? })),
        other => Err(format!("unknown din16798 mutation keyword '{other}'")),
    }
}

impl protocol::OpText for Din16798Mutation {
    fn print_op(&self) -> String {
        print_din16798_mutation(self)
    }
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        parse_din16798_mutation(line).map_err(|e| semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, e, semio_framework_diagnostic::TextSpan::at(1, 1)))
    }
}
//#endregion 🔖️OpText

//#region 🔖️DemoCases
/// 🎲️ The one document every demo case applies to: the compliant office with every optional record of its zone and system filled in, so that clearing one changes it, and a second, local ventilation system as the target of the system reference case.
#[cfg(any(test, feature = "testkit"))]
pub fn demo_mutation_base() -> semio_s_artifact_norm_din16798_model::Din16798Snapshot {
    let mut snapshot = semio_s_artifact_norm_din16798_model::Din16798Snapshot::compliant_office();
    snapshot.zones[0].unoccupied_ventilation = Some(semio_s_artifact_norm_din16798_model::UnoccupiedVentilation { operation: semio_s_artifact_norm_din16798_model::UnoccupiedVentilationOperation::ResidentialReduced, assessed_area_m2: 200.0, zone_volume_m3: 0.0, minutes_before_occupancy: 0.0, residential_design_rate_l_per_s_m2: 0.12, outdoor_air_m3_h: 40.0 });
    snapshot.zones[0].local_thermal_comfort = Some(semio_s_artifact_norm_din16798_model::LocalThermalComfortEvidence { occupied_zone_basis: "previous".into(), ..demo_local_thermal_comfort() });
    snapshot.zones[0].hourly_comfort = Some(semio_s_artifact_norm_din16798_model::HourlyComfortEvidence { reference_point: "previous".into(), ..demo_hourly_comfort() });
    snapshot.zones[0].ventilation_effectiveness = Some(0.7);
    snapshot.zones[0].ventilation_effectiveness_reference = Some("previous".into());
    snapshot.zones[0].local_air_temperature_c = Some(22.5);
    snapshot.vent_systems[0].inspection_evidence = Some(demo_inspection_evidence());
    snapshot.vent_systems[0].monthly_fan_evidence = Some(semio_s_artifact_norm_din16798_model::MonthlyFanEvidence { reference: "previous".into(), ..Default::default() });
    snapshot.vent_systems.push(semio_s_artifact_norm_din16798_model::VentSystemDocument { id: "vent-local".into(), name: "Local unit".into(), system_type: "decentral_mech".into(), ..Default::default() });
    snapshot
}

/// 🎲️ One mutation of every variant, in a valid state of [`demo_mutation_base`].
#[cfg(any(test, feature = "testkit"))]
pub fn demo_mutation_cases() -> Vec<Din16798Mutation> {
    vec![
        Din16798Mutation::ChangeAnnex(ChangeAnnex { new_annex: semio_s_plugin_norm_compliance::AnnexChoice::En }),
        Din16798Mutation::ChangeThetaRm(ChangeThetaRm { new_theta_rm_c: 1.0 }),
        Din16798Mutation::ChangeOutdoorCo2(ChangeOutdoorCo2 { new_outdoor_co2_ppm: 1.0 }),
        Din16798Mutation::ChangeEnvelopeN50(ChangeEnvelopeN50 { new_envelope_n50_h_inv: 1.0 }),
        Din16798Mutation::ChangeEnvelopeVolume(ChangeEnvelopeVolume { new_envelope_volume_m3: 1.0 }),
        Din16798Mutation::ChangeCellarArea(ChangeCellarArea { new_cellar_area_m2: 1.0 }),
        Din16798Mutation::ChangeCellarVentilation(ChangeCellarVentilation { new_cellar_ventilation_m3_h: 1.0 }),
        Din16798Mutation::ChangeNightSetback(ChangeNightSetback { new_night_setback_k: 1.0 }),
        Din16798Mutation::InsertZone(InsertZone { index: Some(0), zone: semio_s_artifact_norm_din16798_model::ZoneDocument { id: "zone-meeting".into(), ..Default::default() } }),
        Din16798Mutation::RemoveZone(RemoveZone { zone_id: "zone-office".into() }),
        Din16798Mutation::ChangeZoneUsageType(ChangeZoneUsageType { zone_id: "zone-office".into(), new_usage_type: "residential".into() }),
        Din16798Mutation::ChangeZoneFloorArea(ChangeZoneFloorArea { zone_id: "zone-office".into(), new_floor_area_m2: 1.0 }),
        Din16798Mutation::ChangeZoneOccupants(ChangeZoneOccupants { zone_id: "zone-office".into(), new_occupants: 1 }),
        Din16798Mutation::ChangeZoneComfortCategory(ChangeZoneComfortCategory { zone_id: "zone-office".into(), new_comfort_category: "III".into() }),
        Din16798Mutation::ChangeZonePollutionClass(ChangeZonePollutionClass { zone_id: "zone-office".into(), new_pollution_class: "very_low".into() }),
        Din16798Mutation::ChangeZoneComfortModel(ChangeZoneComfortModel { zone_id: "zone-office".into(), new_comfort_model: "adaptive".into() }),
        Din16798Mutation::ChangeZoneMechanicalCooling(ChangeZoneMechanicalCooling { zone_id: "zone-office".into(), new_mechanical_cooling: semio_s_artifact_norm_din16798_model::MechanicalCooling::Present }),
        Din16798Mutation::ChangeZoneTOpWinter(ChangeZoneTOpWinter { zone_id: "zone-office".into(), new_t_op_winter_c: 1.0 }),
        Din16798Mutation::ChangeZoneTOpSummer(ChangeZoneTOpSummer { zone_id: "zone-office".into(), new_t_op_summer_c: 1.0 }),
        Din16798Mutation::ChangeZoneAirSpeed(ChangeZoneAirSpeed { zone_id: "zone-office".into(), new_air_speed_m_s: 1.0 }),
        Din16798Mutation::ChangeZoneClothing(ChangeZoneClothing { zone_id: "zone-office".into(), new_clothing_clo: 1.0 }),
        Din16798Mutation::ChangeZoneMetabolicRate(ChangeZoneMetabolicRate { zone_id: "zone-office".into(), new_metabolic_rate_met: 1.0 }),
        Din16798Mutation::ChangeZoneRh(ChangeZoneRh { zone_id: "zone-office".into(), new_rh_percent: 1.0 }),
        Din16798Mutation::ChangeZoneOutdoorAir(ChangeZoneOutdoorAir { zone_id: "zone-office".into(), new_outdoor_air_supplied_m3_h: 1.0 }),
        Din16798Mutation::ChangeZoneCo2(ChangeZoneCo2 { zone_id: "zone-office".into(), new_co2_ppm: 1.0 }),
        Din16798Mutation::ChangeZoneIlluminance(ChangeZoneIlluminance { zone_id: "zone-office".into(), new_illuminance_lx: 1.0 }),
        Din16798Mutation::ChangeZoneNoise(ChangeZoneNoise { zone_id: "zone-office".into(), new_noise_db: 1.0 }),
        Din16798Mutation::ChangeZoneVentSystemId(ChangeZoneVentSystemId { zone_id: "zone-office".into(), new_vent_system_id: "vent-local".into() }),
        Din16798Mutation::InsertVentSystem(InsertVentSystem { index: Some(0), vent: semio_s_artifact_norm_din16798_model::VentSystemDocument { id: "vent-decentral".into(), ..Default::default() } }),
        Din16798Mutation::RemoveVentSystem(RemoveVentSystem { vent_id: "vent-central".into() }),
        Din16798Mutation::ChangeVentSystemType(ChangeVentSystemType { vent_id: "vent-central".into(), new_system_type: "decentral_mech".into() }),
        Din16798Mutation::ChangeVentSfp(ChangeVentSfp { vent_id: "vent-central".into(), new_sfp_w_m3_s: 1.0 }),
        Din16798Mutation::ChangeVentSfpClass(ChangeVentSfpClass { vent_id: "vent-central".into(), new_sfp_required_class: 1 }),
        Din16798Mutation::ChangeVentHeatRecovery(ChangeVentHeatRecovery { vent_id: "vent-central".into(), new_heat_recovery_eta: 1.0 }),
        Din16798Mutation::ChangeVentOdaClass(ChangeVentOdaClass { vent_id: "vent-central".into(), new_oda_class: "ODA3".into() }),
        Din16798Mutation::ChangeVentFilterSup(ChangeVentFilterSup { vent_id: "vent-central".into(), new_filter_sup_class: "ePM1_80".into() }),
        Din16798Mutation::ChangeVentInspection(ChangeVentInspection { vent_id: "vent-central".into(), new_years_since_inspection: 2 }),
        Din16798Mutation::ChangeVentDuctClass(ChangeVentDuctClass { vent_id: "vent-central".into(), new_duct_class: "B".into() }),
        Din16798Mutation::ChangeVentDuctLeakage(ChangeVentDuctLeakage { vent_id: "vent-central".into(), new_duct_leakage_m3_s_m2: 1.0 }),
        Din16798Mutation::ChangeVentDesignAirflow(ChangeVentDesignAirflow { vent_id: "vent-central".into(), new_design_airflow_m3_h: 1.0 }),
        Din16798Mutation::ChangeZoneTurbulence(ChangeZoneTurbulence { zone_id: "zone-office".into(), new_turbulence_intensity_percent: 1.0 }),
        Din16798Mutation::ChangeZoneVentMethod(ChangeZoneVentMethod { zone_id: "zone-office".into(), new_vent_method: "method_3_predefined_rates".into() }),
        Din16798Mutation::ChangeZoneName(ChangeZoneName { zone_id: "zone-office".into(), new_name: "Meeting room".into() }),
        Din16798Mutation::ChangeZoneId(ChangeZoneId { zone_id: "zone-office".into(), new_id: "zone-meeting".into() }),
        Din16798Mutation::ChangeVentName(ChangeVentName { vent_id: "vent-central".into(), new_name: "Decentral unit".into() }),
        Din16798Mutation::ChangeVentId(ChangeVentId { vent_id: "vent-central".into(), new_id: "vent-central-2".into() }),
        Din16798Mutation::ChangeVentFanFlow(ChangeVentFanFlow { vent_id: "vent-central".into(), new_fan_q_v_m3_s: 1.0 }),
        Din16798Mutation::ChangeVentFanRunHours(ChangeVentFanRunHours { vent_id: "vent-central".into(), new_fan_t_run_h: 1.0 }),
        Din16798Mutation::ChangeVentDuctTestPressure(ChangeVentDuctTestPressure { vent_id: "vent-central".into(), new_duct_test_pressure_pa: 1.0 }),
        Din16798Mutation::ChangeVentHumidificationRequired(ChangeVentHumidificationRequired { vent_id: "vent-central".into(), new_humidification_required_kg_h: 1.0 }),
        Din16798Mutation::ChangeVentHumidificationProvided(ChangeVentHumidificationProvided { vent_id: "vent-central".into(), new_humidification_provided_kg_h: 1.0 }),
        Din16798Mutation::ChangeZoneLocalThermalComfort(ChangeZoneLocalThermalComfort { zone_id: "zone-office".into(), new_local_thermal_comfort: demo_local_thermal_comfort() }),
        Din16798Mutation::ClearZoneLocalThermalComfort(ClearZoneLocalThermalComfort { zone_id: "zone-office".into() }),
        semio_framework_pack_json::from_json_str(include_str!("../../../🧪️tests/🧫️fixtures/🧬️mutations/📅️change-vent-monthly-fan-evidence/✅apply/🔣️.mutation.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| error.to_string()).expect("monthly fan evidence fixture"),
        Din16798Mutation::ClearVentMonthlyFanEvidence(ClearVentMonthlyFanEvidence { vent_id: "vent-central".into() }),
        Din16798Mutation::ChangeVentInspectionEvidence(ChangeVentInspectionEvidence { vent_id: "vent-central".into(), new_inspection_evidence: semio_s_artifact_norm_din16798_model::VentilationInspectionEvidence { visual_survey: "changed survey".into(), ..demo_inspection_evidence() } }),
        Din16798Mutation::ClearVentInspectionEvidence(ClearVentInspectionEvidence { vent_id: "vent-central".into() }),
        Din16798Mutation::ChangeZoneHourlyComfort(ChangeZoneHourlyComfort { zone_id: "zone-office".into(), new_hourly_comfort: demo_hourly_comfort() }),
        Din16798Mutation::ClearZoneHourlyComfort(ClearZoneHourlyComfort { zone_id: "zone-office".into() }),
        Din16798Mutation::ChangeZoneUnoccupiedVentilation(ChangeZoneUnoccupiedVentilation { zone_id: "zone-office".into(), new_unoccupied_ventilation: semio_s_artifact_norm_din16798_model::UnoccupiedVentilation { operation: semio_s_artifact_norm_din16798_model::UnoccupiedVentilationOperation::NonResidentialPurge, assessed_area_m2: 1.0, zone_volume_m3: 1.0, minutes_before_occupancy: 1.0, residential_design_rate_l_per_s_m2: 0.0, outdoor_air_m3_h: 1.0 } }),
        Din16798Mutation::ClearZoneUnoccupiedVentilation(ClearZoneUnoccupiedVentilation { zone_id: "zone-office".into() }),
        Din16798Mutation::ChangeZoneVentilationEffectiveness(ChangeZoneVentilationEffectiveness { zone_id: "zone-office".into(), new_ventilation_effectiveness: 0.8 }),
        Din16798Mutation::ClearZoneVentilationEffectiveness(ClearZoneVentilationEffectiveness { zone_id: "zone-office".into() }),
        Din16798Mutation::ChangeZoneVentilationEffectivenessReference(ChangeZoneVentilationEffectivenessReference { zone_id: "zone-office".into(), new_ventilation_effectiveness_reference: "Project design report".into() }),
        Din16798Mutation::ClearZoneVentilationEffectivenessReference(ClearZoneVentilationEffectivenessReference { zone_id: "zone-office".into() }),
        Din16798Mutation::ChangeZoneLocalAirTemperatureC(ChangeZoneLocalAirTemperatureC { zone_id: "zone-office".into(), new_local_air_temperature_c: 23.5 }),
        Din16798Mutation::ClearZoneLocalAirTemperatureC(ClearZoneLocalAirTemperatureC { zone_id: "zone-office".into() }),
    ]
}
//#endregion 🔖️DemoCases

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

#[allow(unused_imports)]
mod mutations_codec {
use crate::text::*;
use crate::*;
use semio_s_artifact_norm_din16798_diff::Din16798Diff;
use semio_s_artifact_norm_din16798_model::Din16798Snapshot;
use semio_s_artifact_norm_din16798_mut_building::change_annex;
use semio_s_artifact_norm_din16798_mut_building::change_theta_rm;
use semio_s_artifact_norm_din16798_mut_building::change_outdoor_co2;
use semio_s_artifact_norm_din16798_mut_building::change_envelope_n50;
use semio_s_artifact_norm_din16798_mut_building::change_envelope_volume;
use semio_s_artifact_norm_din16798_mut_building::change_cellar_area;
use semio_s_artifact_norm_din16798_mut_building::change_cellar_ventilation;
use semio_s_artifact_norm_din16798_mut_building::change_night_setback;
use semio_s_artifact_norm_din16798_mut_zones::insert_zone;
use semio_s_artifact_norm_din16798_mut_zones::remove_zone;
use semio_s_artifact_norm_din16798_mut_zones::change_zone_usage_type;
use semio_s_artifact_norm_din16798_mut_zones::change_zone_floor_area;
use semio_s_artifact_norm_din16798_mut_zones::change_zone_occupants;
use semio_s_artifact_norm_din16798_mut_zones::change_zone_comfort_category;
use semio_s_artifact_norm_din16798_mut_zones::change_zone_pollution_class;
use semio_s_artifact_norm_din16798_mut_thermal::change_zone_comfort_model;
use semio_s_artifact_norm_din16798_mut_thermal::change_zone_mechanical_cooling;
use semio_s_artifact_norm_din16798_mut_thermal::change_zone_t_op_winter;
use semio_s_artifact_norm_din16798_mut_thermal::change_zone_t_op_summer;
use semio_s_artifact_norm_din16798_mut_thermal::change_zone_air_speed;
use semio_s_artifact_norm_din16798_mut_thermal::change_zone_clothing;
use semio_s_artifact_norm_din16798_mut_thermal::change_zone_metabolic_rate;
use semio_s_artifact_norm_din16798_mut_thermal::change_zone_rh;
use semio_s_artifact_norm_din16798_mut_indoor::change_zone_outdoor_air;
use semio_s_artifact_norm_din16798_mut_indoor::change_zone_co2;
use semio_s_artifact_norm_din16798_mut_indoor::change_zone_illuminance;
use semio_s_artifact_norm_din16798_mut_indoor::change_zone_noise;
use semio_s_artifact_norm_din16798_mut_zones::change_zone_vent_system_id;
use semio_s_artifact_norm_din16798_mut_thermal::change_zone_turbulence;
use semio_s_artifact_norm_din16798_mut_zones::change_zone_vent_method;
use semio_s_artifact_norm_din16798_mut_ventilation::insert_vent_system;
use semio_s_artifact_norm_din16798_mut_ventilation::remove_vent_system;
use semio_s_artifact_norm_din16798_mut_ventilation::change_vent_system_type;
use semio_s_artifact_norm_din16798_mut_ventilation::change_vent_sfp;
use semio_s_artifact_norm_din16798_mut_ventilation::change_vent_sfp_class;
use semio_s_artifact_norm_din16798_mut_ventilation::change_vent_heat_recovery;
use semio_s_artifact_norm_din16798_mut_air_hygiene::change_vent_oda_class;
use semio_s_artifact_norm_din16798_mut_air_hygiene::change_vent_filter_sup;
use semio_s_artifact_norm_din16798_mut_air_hygiene::change_vent_inspection;
use semio_s_artifact_norm_din16798_mut_air_hygiene::change_vent_duct_class;
use semio_s_artifact_norm_din16798_mut_air_hygiene::change_vent_duct_leakage;
use semio_s_artifact_norm_din16798_mut_ventilation::change_vent_design_airflow;
use semio_s_artifact_norm_din16798_mut_zones::change_zone_name;
use semio_s_artifact_norm_din16798_mut_zones::change_zone_id;
use semio_s_artifact_norm_din16798_mut_ventilation::change_vent_name;
use semio_s_artifact_norm_din16798_mut_ventilation::change_vent_id;
use semio_s_artifact_norm_din16798_mut_ventilation::change_vent_fan_flow;
use semio_s_artifact_norm_din16798_mut_ventilation::change_vent_fan_run_hours;
use semio_s_artifact_norm_din16798_mut_ventilation::change_vent_duct_test_pressure;
use semio_s_artifact_norm_din16798_mut_ventilation::change_vent_humidification_required;
use semio_s_artifact_norm_din16798_mut_ventilation::change_vent_humidification_provided;
use semio_s_artifact_norm_din16798_mut_zones::change_zone_local_thermal_comfort;
use semio_s_artifact_norm_din16798_mut_zones::change_zone_hourly_comfort;
use semio_s_artifact_norm_din16798_mut_zones::change_zone_unoccupied_ventilation;
use semio_s_artifact_norm_din16798_mut_zones::clear_zone_local_thermal_comfort;
use semio_s_artifact_norm_din16798_mut_zones::clear_zone_hourly_comfort;
use semio_s_artifact_norm_din16798_mut_zones::clear_zone_unoccupied_ventilation;

pub fn decode_din16798_mutation_json(text: &str) -> Result<Din16798Mutation, String> {
    semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|e| e.to_string())
}
}
pub use crate::text::mutations_codec::*;

/// 📜️ Describes the artifact mutation dialect.
pub const MUTATION_GRAMMAR_SEMIO: &str = include_str!("📖️mutations.grammar.semio");
/// 🧭️ Identifies the artifact mutation grammar.
pub const MUTATION_GRAMMAR_PATH: &str = concat!(module_path!(), "::📖️mutations.grammar.semio");

#[cfg(any(test, feature = "testkit"))]
fn demo_hourly_comfort() -> semio_s_artifact_norm_din16798_model::HourlyComfortEvidence {
    use semio_s_artifact_norm_din16798_model::{HourlyComfortEvidence, HourlyComfortSample};
    HourlyComfortEvidence { simulation_validation: "validated".into(), test_reference_year: "TRY".into(), reference_point: "centre".into(), temperature_stratified: false, reference_height_m: 1.1, reference_height_justification: "seated".into(), adjustable_clothing: true, samples: vec![HourlyComfortSample { outdoor_mean_c: 20.0, operative_c: 24.0, occupied_fraction: 1.0 }; 8760] }
}

#[cfg(any(test, feature = "testkit"))]
fn demo_local_thermal_comfort() -> semio_s_artifact_norm_din16798_model::LocalThermalComfortEvidence {
    semio_s_artifact_norm_din16798_model::LocalThermalComfortEvidence { occupied_zone_basis: "seated".into(), head_air_temperature_c: Some(23.0), ankle_air_temperature_c: Some(21.0), floor_surface_temperature_c: Some(22.0), warm_ceiling_asymmetry_k: Some(3.0), cool_wall_asymmetry_k: None, cool_ceiling_asymmetry_k: Some(2.0), warm_wall_asymmetry_k: None }
}

#[cfg(any(test, feature = "testkit"))]
fn demo_inspection_evidence() -> semio_s_artifact_norm_din16798_model::VentilationInspectionEvidence {
    semio_s_artifact_norm_din16798_model::VentilationInspectionEvidence { original_documents: semio_s_artifact_norm_din16798_model::OriginalDocumentsState::Reviewed, subsequent_alterations: semio_s_artifact_norm_din16798_model::SubsequentAlterationsState::NoneAvailable, original_documents_basis: "drawings".into(), subsequent_alterations_basis: "archive search".into(), design_documentation: "design".into(), system_characteristics: "system".into(), operations_and_maintenance: "log".into(), visual_survey: "survey".into(), inspection_report: "report".into(), recommendations: "recommendations".into(), ..Default::default() }
}
