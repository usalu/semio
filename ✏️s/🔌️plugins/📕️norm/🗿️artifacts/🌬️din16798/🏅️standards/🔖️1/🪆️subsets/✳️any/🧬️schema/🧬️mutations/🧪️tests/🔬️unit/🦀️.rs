//! 🧪 Every DIN EN 16798 mutation changes its intended leaf; inverse restores the fixture.

use crate::*;
use crate::Din16798Mutation;
use semio_s_artifact_norm_din16798_model::Din16798Snapshot;

fn apply(mutation: &Din16798Mutation, base: &Din16798Snapshot) -> Din16798Snapshot {
    let outcome = <Din16798Mutation as protocol::ColdMutation<Din16798Snapshot>>::diff(mutation, base);
    assert_eq!(outcome.worst_level(), None, "mutation should apply cleanly: {mutation:?}");
    protocol::apply_diff_cold(outcome.diff(), base).expect("applies")
}

fn assert_mutates_and_restores(label: &str, base: &Din16798Snapshot, mutation: Din16798Mutation) {
    let after = apply(&mutation, base);
    assert_ne!(&after, base, "{label} must change the snapshot");
    let inverse = <Din16798Mutation as protocol::ColdMutation<Din16798Snapshot>>::inverse(&mutation, base).expect("valid retained mutation inverse fixture");
    let mut restored = after;
    for step in &inverse {
        restored = apply(step, &restored);
    }
    assert_eq!(&restored, base, "{label} inverse must restore the base snapshot");
}

fn unoccupied_purge() -> semio_s_artifact_norm_din16798_model::UnoccupiedVentilation {
    semio_s_artifact_norm_din16798_model::UnoccupiedVentilation {
        operation: semio_s_artifact_norm_din16798_model::UnoccupiedVentilationOperation::NonResidentialPurge,
        assessed_area_m2: 200.0,
        zone_volume_m3: 600.0,
        minutes_before_occupancy: 60.0,
        residential_design_rate_l_per_s_m2: 0.0,
        outdoor_air_m3_h: 700.0,
    }
}

fn pressure_test(reference: &str) -> semio_s_artifact_norm_din16798_model::EnvelopePressureTestEvidence {
    semio_s_artifact_norm_din16798_model::EnvelopePressureTestEvidence { permeability_m3_h_m2: 3.0, reference_area_m2: 400.0, reference_pressure_pa: 50.0, pressure_exponent: 0.67, test_reference: reference.into() }
}

fn site_wind(reference: &str) -> semio_s_artifact_norm_din16798_model::SiteWindEvidence {
    semio_s_artifact_norm_din16798_model::SiteWindEvidence { reference_wind_speed_mps: 4.0, site_roughness_factor: 1.0, site_topography_factor: 1.0, meteorological_roughness_factor: 1.0, meteorological_topography_factor: 1.0, weather_reference: "weather".into(), exposure_reference: reference.into() }
}

fn steady_pressure(reference: &str) -> semio_s_artifact_norm_din16798_model::SteadyPressureEvidence {
    use semio_s_artifact_norm_din16798_model::{SteadyPressureEvidence, SteadyPressurePath, SteadyPressurePathKind};
    SteadyPressureEvidence {
        zone_id: "zone-office".into(), reference_temperature_k: 293.15, reference_density_kg_m3: 1.2, outside_temperature_k: 278.15, inside_temperature_k: 293.15, supply_kg_h: 120.0, extract_kg_h: 110.0,
        paths: vec![SteadyPressurePath { id: "windward".into(), kind: SteadyPressurePathKind::EnvelopeLeakage, height_m: 1.0, wind_pressure_coefficient: 0.5, flow_coefficient_m3_h_pa_n: 30.0, pressure_exponent: 0.67, reference: "test".into() }],
        condition_reference: reference.into(), site_wind_weather_reference: "weather".into(),
    }
}

/// 🗂️ The default document with every optional record filled in, so that every kind, the clearing ones included, changes something.
fn documented() -> Din16798Snapshot {
    let mut base = Din16798Snapshot::default();
    base.zones[0].unoccupied_ventilation = Some(semio_s_artifact_norm_din16798_model::UnoccupiedVentilation { outdoor_air_m3_h: 500.0, ..unoccupied_purge() });
    base.zones[0].hourly_comfort = Some(semio_s_artifact_norm_din16798_model::HourlyComfortEvidence { reference_point: "previous".into(), ..hourly_comfort() });
    base.zones[0].local_thermal_comfort = Some(semio_s_artifact_norm_din16798_model::LocalThermalComfortEvidence { occupied_zone_basis: "previous".into(), ..local_thermal_comfort() });
    base.zones[0].ventilation_effectiveness = Some(0.7);
    base.zones[0].ventilation_effectiveness_reference = Some("previous".into());
    base.zones[0].local_air_temperature_c = Some(22.5);
    base.envelope_pressure_test = Some(pressure_test("previous"));
    base.site_wind = Some(site_wind("previous"));
    base.steady_pressure = Some(steady_pressure("previous"));
    base.vent_systems[0].monthly_fan_evidence = Some(semio_s_artifact_norm_din16798_model::MonthlyFanEvidence { reference: "previous".into(), ..Default::default() });
    base.vent_systems[0].inspection_evidence = Some(semio_s_artifact_norm_din16798_model::VentilationInspectionEvidence { visual_survey: "previous".into(), ..Default::default() });
    base
}

fn all_sample_mutations(base: &Din16798Snapshot) -> Vec<(&'static str, Din16798Mutation)> {
    vec![
        ("change-annex", Din16798Mutation::ChangeAnnex(change_annex::ChangeAnnex { new_annex: if base.annex == semio_s_plugin_norm_compliance::AnnexChoice::De { semio_s_plugin_norm_compliance::AnnexChoice::En } else { semio_s_plugin_norm_compliance::AnnexChoice::De } })),
        ("change-theta-rm", Din16798Mutation::ChangeThetaRm(change_theta_rm::ChangeThetaRm { new_theta_rm_c: base.theta_rm_c + 1.0 })),
        ("change-outdoor-co2", Din16798Mutation::ChangeOutdoorCo2(change_outdoor_co2::ChangeOutdoorCo2 { new_outdoor_co2_ppm: base.outdoor_co2_ppm + 10.0 })),
        ("change-envelope-n50", Din16798Mutation::ChangeEnvelopeN50(change_envelope_n50::ChangeEnvelopeN50 { new_envelope_n50_h_inv: base.envelope_n50_h_inv + 0.1 })),
        ("change-envelope-volume", Din16798Mutation::ChangeEnvelopeVolume(change_envelope_volume::ChangeEnvelopeVolume { new_envelope_volume_m3: base.envelope_volume_m3 + 1.0 })),
        ("change-cellar-area", Din16798Mutation::ChangeCellarArea(change_cellar_area::ChangeCellarArea { new_cellar_area_m2: base.cellar_area_m2 + 1.0 })),
        ("change-cellar-ventilation", Din16798Mutation::ChangeCellarVentilation(change_cellar_ventilation::ChangeCellarVentilation { new_cellar_ventilation_m3_h: base.cellar_ventilation_m3_h + 1.0 })),
        ("change-night-setback", Din16798Mutation::ChangeNightSetback(change_night_setback::ChangeNightSetback { new_night_setback_k: base.night_setback_k + 0.5 })),
        ("insert-zone", Din16798Mutation::InsertZone(insert_zone::InsertZone { index: Some(base.zones.len()), zone: { let mut z = semio_s_artifact_norm_din16798_model::ZoneDocument::default(); z.id = "zone-inserted".into(); z } })),
        ("remove-zone", Din16798Mutation::RemoveZone(remove_zone::RemoveZone { zone_id: base.zones[0].id.clone() })),
        ("change-zone-usage-type", Din16798Mutation::ChangeZoneUsageType(change_zone_usage_type::ChangeZoneUsageType { zone_id: base.zones[0].id.clone(), new_usage_type: "classroom".into() })),
        ("change-zone-floor-area", Din16798Mutation::ChangeZoneFloorArea(change_zone_floor_area::ChangeZoneFloorArea { zone_id: base.zones[0].id.clone(), new_floor_area_m2: base.zones[0].floor_area_m2 + 1.0 })),
        ("change-zone-occupants", Din16798Mutation::ChangeZoneOccupants(change_zone_occupants::ChangeZoneOccupants { zone_id: base.zones[0].id.clone(), new_occupants: base.zones[0].occupants + 1 })),
        ("change-zone-comfort-category", Din16798Mutation::ChangeZoneComfortCategory(change_zone_comfort_category::ChangeZoneComfortCategory { zone_id: base.zones[0].id.clone(), new_comfort_category: "III".into() })),
        ("change-zone-pollution-class", Din16798Mutation::ChangeZonePollutionClass(change_zone_pollution_class::ChangeZonePollutionClass { zone_id: base.zones[0].id.clone(), new_pollution_class: "non_low".into() })),
        ("change-zone-comfort-model", Din16798Mutation::ChangeZoneComfortModel(change_zone_comfort_model::ChangeZoneComfortModel { zone_id: base.zones[0].id.clone(), new_comfort_model: "adaptive".into() })),
        ("change-zone-mechanical-cooling", Din16798Mutation::ChangeZoneMechanicalCooling(change_zone_mechanical_cooling::ChangeZoneMechanicalCooling { zone_id: base.zones[0].id.clone(), new_mechanical_cooling: semio_s_artifact_norm_din16798_model::MechanicalCooling::Present })),
        ("change-zone-t-op-winter", Din16798Mutation::ChangeZoneTOpWinter(change_zone_t_op_winter::ChangeZoneTOpWinter { zone_id: base.zones[0].id.clone(), new_t_op_winter_c: base.zones[0].t_op_winter_c + 0.5 })),
        ("change-zone-t-op-summer", Din16798Mutation::ChangeZoneTOpSummer(change_zone_t_op_summer::ChangeZoneTOpSummer { zone_id: base.zones[0].id.clone(), new_t_op_summer_c: base.zones[0].t_op_summer_c + 0.5 })),
        ("change-zone-air-speed", Din16798Mutation::ChangeZoneAirSpeed(change_zone_air_speed::ChangeZoneAirSpeed { zone_id: base.zones[0].id.clone(), new_air_speed_m_s: base.zones[0].air_speed_m_s + 0.05 })),
        ("change-zone-clothing", Din16798Mutation::ChangeZoneClothing(change_zone_clothing::ChangeZoneClothing { zone_id: base.zones[0].id.clone(), new_clothing_clo: base.zones[0].clothing_clo + 0.1 })),
        ("change-zone-metabolic-rate", Din16798Mutation::ChangeZoneMetabolicRate(change_zone_metabolic_rate::ChangeZoneMetabolicRate { zone_id: base.zones[0].id.clone(), new_metabolic_rate_met: base.zones[0].metabolic_rate_met + 0.1 })),
        ("change-zone-rh", Din16798Mutation::ChangeZoneRh(change_zone_rh::ChangeZoneRh { zone_id: base.zones[0].id.clone(), new_rh_percent: base.zones[0].rh_percent + 1.0 })),
        ("change-zone-outdoor-air", Din16798Mutation::ChangeZoneOutdoorAir(change_zone_outdoor_air::ChangeZoneOutdoorAir { zone_id: base.zones[0].id.clone(), new_outdoor_air_supplied_m3_h: base.zones[0].outdoor_air_supplied_m3_h + 10.0 })),
        ("change-zone-co2", Din16798Mutation::ChangeZoneCo2(change_zone_co2::ChangeZoneCo2 { zone_id: base.zones[0].id.clone(), new_co2_ppm: base.zones[0].co2_ppm + 10.0 })),
        ("change-zone-illuminance", Din16798Mutation::ChangeZoneIlluminance(change_zone_illuminance::ChangeZoneIlluminance { zone_id: base.zones[0].id.clone(), new_illuminance_lx: base.zones[0].illuminance_lx + 10.0 })),
        ("change-zone-noise", Din16798Mutation::ChangeZoneNoise(change_zone_noise::ChangeZoneNoise { zone_id: base.zones[0].id.clone(), new_noise_db: base.zones[0].noise_db + 1.0 })),
        ("change-zone-vent-system-id", Din16798Mutation::ChangeZoneVentSystemId(change_zone_vent_system_id::ChangeZoneVentSystemId { zone_id: base.zones[0].id.clone(), new_vent_system_id: "vent-other".into() })),
        ("insert-vent-system", Din16798Mutation::InsertVentSystem(insert_vent_system::InsertVentSystem { index: Some(base.vent_systems.len()), vent: { let mut v = semio_s_artifact_norm_din16798_model::VentSystemDocument::default(); v.id = "vent-inserted".into(); v } })),
        ("remove-vent-system", Din16798Mutation::RemoveVentSystem(remove_vent_system::RemoveVentSystem { vent_id: base.vent_systems[0].id.clone() })),
        ("change-vent-system-type", Din16798Mutation::ChangeVentSystemType(change_vent_system_type::ChangeVentSystemType { vent_id: base.vent_systems[0].id.clone(), new_system_type: "decentral_mech".into() })),
        ("change-vent-sfp", Din16798Mutation::ChangeVentSfp(change_vent_sfp::ChangeVentSfp { vent_id: base.vent_systems[0].id.clone(), new_sfp_w_m3_s: base.vent_systems[0].sfp_w_m3_s + 50.0 })),
        ("change-vent-sfp-class", Din16798Mutation::ChangeVentSfpClass(change_vent_sfp_class::ChangeVentSfpClass { vent_id: base.vent_systems[0].id.clone(), new_sfp_required_class: 4 })),
        ("change-vent-heat-recovery", Din16798Mutation::ChangeVentHeatRecovery(change_vent_heat_recovery::ChangeVentHeatRecovery { vent_id: base.vent_systems[0].id.clone(), new_heat_recovery_eta: (base.vent_systems[0].heat_recovery_eta - 0.05_f64).max(0.1) })),
        ("change-vent-oda-class", Din16798Mutation::ChangeVentOdaClass(change_vent_oda_class::ChangeVentOdaClass { vent_id: base.vent_systems[0].id.clone(), new_oda_class: "ODA1".into() })),
        ("change-vent-filter-sup", Din16798Mutation::ChangeVentFilterSup(change_vent_filter_sup::ChangeVentFilterSup { vent_id: base.vent_systems[0].id.clone(), new_filter_sup_class: "ePM1_80".into() })),
        ("change-vent-inspection", Din16798Mutation::ChangeVentInspection(change_vent_inspection::ChangeVentInspection { vent_id: base.vent_systems[0].id.clone(), new_years_since_inspection: base.vent_systems[0].years_since_inspection + 1 })),
        ("change-vent-duct-class", Din16798Mutation::ChangeVentDuctClass(change_vent_duct_class::ChangeVentDuctClass { vent_id: base.vent_systems[0].id.clone(), new_duct_class: "B".into() })),
        ("change-vent-duct-leakage", Din16798Mutation::ChangeVentDuctLeakage(change_vent_duct_leakage::ChangeVentDuctLeakage { vent_id: base.vent_systems[0].id.clone(), new_duct_leakage_m3_s_m2: base.vent_systems[0].duct_leakage_m3_s_m2 + 0.01 })),
        ("change-vent-design-airflow", Din16798Mutation::ChangeVentDesignAirflow(change_vent_design_airflow::ChangeVentDesignAirflow { vent_id: base.vent_systems[0].id.clone(), new_design_airflow_m3_h: base.vent_systems[0].design_airflow_m3_h + 50.0 })),
        ("change-zone-turbulence", Din16798Mutation::ChangeZoneTurbulence(change_zone_turbulence::ChangeZoneTurbulence { zone_id: base.zones[0].id.clone(), new_turbulence_intensity_percent: base.zones[0].turbulence_intensity_percent + 5.0 })),
        ("change-zone-vent-method", Din16798Mutation::ChangeZoneVentMethod(change_zone_vent_method::ChangeZoneVentMethod { zone_id: base.zones[0].id.clone(), new_vent_method: "method_3_predefined_rates".into() })),
        ("change-zone-name", Din16798Mutation::ChangeZoneName(change_zone_name::ChangeZoneName { zone_id: base.zones[0].id.clone(), new_name: format!("{} B", base.zones[0].name) })),
        ("change-zone-id", Din16798Mutation::ChangeZoneId(change_zone_id::ChangeZoneId { zone_id: base.zones[0].id.clone(), new_id: "zone-office-1".into() })),
        ("change-vent-name", Din16798Mutation::ChangeVentName(change_vent_name::ChangeVentName { vent_id: base.vent_systems[0].id.clone(), new_name: format!("{} B", base.vent_systems[0].name) })),
        ("change-vent-id", Din16798Mutation::ChangeVentId(change_vent_id::ChangeVentId { vent_id: base.vent_systems[0].id.clone(), new_id: "vent-main".into() })),
        ("change-vent-fan-flow", Din16798Mutation::ChangeVentFanFlow(change_vent_fan_flow::ChangeVentFanFlow { vent_id: base.vent_systems[0].id.clone(), new_fan_q_v_m3_s: base.vent_systems[0].fan_q_v_m3_s + 1.0 })),
        ("change-vent-fan-run-hours", Din16798Mutation::ChangeVentFanRunHours(change_vent_fan_run_hours::ChangeVentFanRunHours { vent_id: base.vent_systems[0].id.clone(), new_fan_t_run_h: base.vent_systems[0].fan_t_run_h + 1.0 })),
        ("change-vent-duct-test-pressure", Din16798Mutation::ChangeVentDuctTestPressure(change_vent_duct_test_pressure::ChangeVentDuctTestPressure { vent_id: base.vent_systems[0].id.clone(), new_duct_test_pressure_pa: base.vent_systems[0].duct_test_pressure_pa + 1.0 })),
        ("change-vent-humidification-required", Din16798Mutation::ChangeVentHumidificationRequired(change_vent_humidification_required::ChangeVentHumidificationRequired { vent_id: base.vent_systems[0].id.clone(), new_humidification_required_kg_h: base.vent_systems[0].humidification_required_kg_h + 1.0 })),
        ("change-vent-humidification-provided", Din16798Mutation::ChangeVentHumidificationProvided(change_vent_humidification_provided::ChangeVentHumidificationProvided { vent_id: base.vent_systems[0].id.clone(), new_humidification_provided_kg_h: base.vent_systems[0].humidification_provided_kg_h + 1.0 })),
        ("change-zone-local-thermal-comfort", Din16798Mutation::ChangeZoneLocalThermalComfort(change_zone_local_thermal_comfort::ChangeZoneLocalThermalComfort { zone_id: base.zones[0].id.clone(), new_local_thermal_comfort: local_thermal_comfort() })),
        ("clear-zone-local-thermal-comfort", Din16798Mutation::ClearZoneLocalThermalComfort(clear_zone_local_thermal_comfort::ClearZoneLocalThermalComfort { zone_id: base.zones[0].id.clone() })),
        ("change-zone-hourly-comfort", Din16798Mutation::ChangeZoneHourlyComfort(change_zone_hourly_comfort::ChangeZoneHourlyComfort { zone_id: base.zones[0].id.clone(), new_hourly_comfort: hourly_comfort() })),
        ("clear-zone-hourly-comfort", Din16798Mutation::ClearZoneHourlyComfort(clear_zone_hourly_comfort::ClearZoneHourlyComfort { zone_id: base.zones[0].id.clone() })),
        ("change-zone-unoccupied-ventilation", Din16798Mutation::ChangeZoneUnoccupiedVentilation(change_zone_unoccupied_ventilation::ChangeZoneUnoccupiedVentilation { zone_id: base.zones[0].id.clone(), new_unoccupied_ventilation: unoccupied_purge() })),
        ("clear-zone-unoccupied-ventilation", Din16798Mutation::ClearZoneUnoccupiedVentilation(clear_zone_unoccupied_ventilation::ClearZoneUnoccupiedVentilation { zone_id: base.zones[0].id.clone() })),
        ("change-zone-ventilation-effectiveness", Din16798Mutation::ChangeZoneVentilationEffectiveness(change_zone_ventilation_effectiveness::ChangeZoneVentilationEffectiveness { zone_id: base.zones[0].id.clone(), new_ventilation_effectiveness: 0.8 })),
        ("clear-zone-ventilation-effectiveness", Din16798Mutation::ClearZoneVentilationEffectiveness(clear_zone_ventilation_effectiveness::ClearZoneVentilationEffectiveness { zone_id: base.zones[0].id.clone() })),
        ("change-zone-ventilation-effectiveness-reference", Din16798Mutation::ChangeZoneVentilationEffectivenessReference(change_zone_ventilation_effectiveness_reference::ChangeZoneVentilationEffectivenessReference { zone_id: base.zones[0].id.clone(), new_ventilation_effectiveness_reference: "Project design report".into() })),
        ("clear-zone-ventilation-effectiveness-reference", Din16798Mutation::ClearZoneVentilationEffectivenessReference(clear_zone_ventilation_effectiveness_reference::ClearZoneVentilationEffectivenessReference { zone_id: base.zones[0].id.clone() })),
        ("change-zone-local-air-temperature-c", Din16798Mutation::ChangeZoneLocalAirTemperatureC(change_zone_local_air_temperature_c::ChangeZoneLocalAirTemperatureC { zone_id: base.zones[0].id.clone(), new_local_air_temperature_c: 23.5 })),
        ("clear-zone-local-air-temperature-c", Din16798Mutation::ClearZoneLocalAirTemperatureC(clear_zone_local_air_temperature_c::ClearZoneLocalAirTemperatureC { zone_id: base.zones[0].id.clone() })),
        ("change-envelope-pressure-test", Din16798Mutation::ChangeEnvelopePressureTest(change_envelope_pressure_test::ChangeEnvelopePressureTest { value: Some(pressure_test("repeated")) })),
        ("change-site-wind", Din16798Mutation::ChangeSiteWind(change_site_wind::ChangeSiteWind { value: Some(site_wind("repeated")) })),
        ("change-steady-pressure", Din16798Mutation::ChangeSteadyPressure(change_steady_pressure::ChangeSteadyPressure { value: Some(steady_pressure("repeated")) })),
        ("change-vent-monthly-fan-evidence", Din16798Mutation::ChangeVentMonthlyFanEvidence(change_vent_monthly_fan_evidence::ChangeVentMonthlyFanEvidence { vent_id: base.vent_systems[0].id.clone(), new_monthly_fan_evidence: semio_s_artifact_norm_din16798_model::MonthlyFanEvidence { reference: "repeated".into(), ..Default::default() } })),
        ("clear-vent-monthly-fan-evidence", Din16798Mutation::ClearVentMonthlyFanEvidence(clear_vent_monthly_fan_evidence::ClearVentMonthlyFanEvidence { vent_id: base.vent_systems[0].id.clone() })),
        ("change-vent-inspection-evidence", Din16798Mutation::ChangeVentInspectionEvidence(change_vent_inspection_evidence::ChangeVentInspectionEvidence { vent_id: base.vent_systems[0].id.clone(), new_inspection_evidence: semio_s_artifact_norm_din16798_model::VentilationInspectionEvidence { visual_survey: "repeated".into(), ..Default::default() } })),
        ("clear-vent-inspection-evidence", Din16798Mutation::ClearVentInspectionEvidence(clear_vent_inspection_evidence::ClearVentInspectionEvidence { vent_id: base.vent_systems[0].id.clone() })),
    ]
}

#[semio_framework_async_macros::async_test]
async fn kinds_nonempty() {
    assert!(crate::KINDS.len() >= 41);
}

#[semio_framework_async_macros::async_test]
async fn every_mutation_kind_changes_intended_leaf_and_inverse_restores() {
    let base = documented();
    let cases = all_sample_mutations(&base);
    let sampled: std::collections::BTreeSet<&str> = cases.iter().map(|(label, _)| *label).collect();
    assert_eq!(cases.len(), sampled.len(), "one sample per mutation kind");
    assert_eq!(sampled, crate::KINDS.iter().copied().collect(), "every mutation kind has a sample");
    for (label, mutation) in cases {
        assert_mutates_and_restores(label, &base, mutation);
    }
}

#[semio_framework_async_macros::async_test]
async fn every_mutation_kind_inverse_diffs_sum_to_the_negative_diff() {
    let base = documented();
    for (_, mutation) in all_sample_mutations(&base) {
        protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(&mutation, &base).await;
    }
}

#[semio_framework_async_macros::async_test]
async fn renaming_a_ventilation_system_points_its_zones_at_the_new_id_and_the_inverse_restores_them() {
    let base = Din16798Snapshot::default();
    let rename = Din16798Mutation::ChangeVentId(change_vent_id::ChangeVentId { vent_id: base.vent_systems[0].id.clone(), new_id: "vent-main".into() });
    let after = apply(&rename, &base);
    assert_eq!(after.vent_systems[0].id, "vent-main");
    assert!(after.zones.iter().all(|zone| zone.vent_system_id == "vent-main"), "every zone served by the system follows");
    assert_mutates_and_restores("change-vent-id", &base, rename);
}

#[semio_framework_async_macros::async_test]
async fn an_identifier_that_is_taken_is_refused() {
    let mut base = Din16798Snapshot::default();
    let mut second = base.zones[0].clone();
    second.id = "zone-second".into();
    base.zones.push(second);
    let refused = Din16798Mutation::ChangeZoneId(change_zone_id::ChangeZoneId { zone_id: "zone-office".into(), new_id: "zone-second".into() });
    assert!(<Din16798Mutation as protocol::ColdMutation<Din16798Snapshot>>::diff(&refused, &base).worst_level().is_some(), "a taken identifier is refused");
    let vent = Din16798Mutation::ChangeVentId(change_vent_id::ChangeVentId { vent_id: "vent-central".into(), new_id: "vent-central".into() });
    assert_eq!(apply(&vent, &base), base, "renaming to the same id changes nothing");
}

#[semio_framework_async_macros::async_test]
async fn documenting_and_withdrawing_the_unoccupied_airflow_round_trips_through_the_explicit_clear_flag() {
    let base = Din16798Snapshot::default();
    assert!(base.zones[0].unoccupied_ventilation.is_none());
    let document = Din16798Mutation::ChangeZoneUnoccupiedVentilation(change_zone_unoccupied_ventilation::ChangeZoneUnoccupiedVentilation { zone_id: base.zones[0].id.clone(), new_unoccupied_ventilation: unoccupied_purge() });
    let documented = apply(&document, &base);
    assert_eq!(documented.zones[0].unoccupied_ventilation, Some(unoccupied_purge()));
    assert_mutates_and_restores("change-zone-unoccupied-ventilation from none", &base, document);
    let withdraw = Din16798Mutation::ClearZoneUnoccupiedVentilation(clear_zone_unoccupied_ventilation::ClearZoneUnoccupiedVentilation { zone_id: base.zones[0].id.clone() });
    assert_eq!(apply(&withdraw, &base), base, "withdrawing an undocumented zone changes nothing");
    assert_mutates_and_restores("clear-zone-unoccupied-ventilation", &documented, withdraw);
}

fn hourly_comfort() -> semio_s_artifact_norm_din16798_model::HourlyComfortEvidence {
    use semio_s_artifact_norm_din16798_model::{HourlyComfortEvidence, HourlyComfortSample};
    HourlyComfortEvidence { simulation_validation: "validated".into(), test_reference_year: "TRY".into(), reference_point: "centre".into(), temperature_stratified: false, reference_height_m: 1.1, reference_height_justification: "seated".into(), adjustable_clothing: true, samples: vec![HourlyComfortSample { outdoor_mean_c: 20.0, operative_c: 24.0, occupied_fraction: 1.0 }; 8760] }
}

#[semio_framework_async_macros::async_test]
async fn hourly_comfort_replace_clear_and_undo_are_atomic() {
    let base = Din16798Snapshot::default();
    let zone_id = base.zones[0].id.clone();
    let change = Din16798Mutation::ChangeZoneHourlyComfort(change_zone_hourly_comfort::ChangeZoneHourlyComfort { zone_id: zone_id.clone(), new_hourly_comfort: hourly_comfort() });
    let changed = apply(&change, &base);
    assert_eq!(changed.zones[0].hourly_comfort, Some(hourly_comfort()));
    assert_mutates_and_restores("hourly comfort from none", &base, change);
    let clear = Din16798Mutation::ClearZoneHourlyComfort(clear_zone_hourly_comfort::ClearZoneHourlyComfort { zone_id: zone_id.clone() });
    assert_mutates_and_restores("clear hourly comfort", &changed, clear);
    let mut invalid = hourly_comfort();
    invalid.samples.pop();
    let rejected = Din16798Mutation::ChangeZoneHourlyComfort(change_zone_hourly_comfort::ChangeZoneHourlyComfort { zone_id, new_hourly_comfort: invalid });
    let result = <Din16798Mutation as protocol::ColdMutation<Din16798Snapshot>>::diff(&rejected, &base);
    assert!(result.worst_level().is_some());
}

#[test]
fn hourly_comfort_mutation_obeys_shared_evidence_boundaries() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️hourly-comfort/🔣️.json")).unwrap();
    let base = Din16798Snapshot::default();
    for case in fixture["cases"].as_array().unwrap() {
        let mut evidence = hourly_comfort();
        evidence.samples.resize(case["hours"].as_u64().unwrap() as usize, evidence.samples[0].clone());
        if let Some(value) = case["occupiedFraction"].as_f64() { evidence.samples[0].occupied_fraction = value; }
        if let Some(value) = case["referenceHeightM"].as_f64() { evidence.reference_height_m = value; }
        let op = Din16798Mutation::ChangeZoneHourlyComfort(change_zone_hourly_comfort::ChangeZoneHourlyComfort { zone_id: base.zones[0].id.clone(), new_hourly_comfort: evidence });
        let outcome = <Din16798Mutation as protocol::ColdMutation<Din16798Snapshot>>::diff(&op, &base);
        assert_eq!(outcome.worst_level().is_none(), case["accepted"].as_bool().unwrap(), "{}", case["id"]);
    }
}

fn local_thermal_comfort() -> semio_s_artifact_norm_din16798_model::LocalThermalComfortEvidence {
    semio_s_artifact_norm_din16798_model::LocalThermalComfortEvidence { occupied_zone_basis: "seated".into(), head_air_temperature_c: Some(23.0), ankle_air_temperature_c: Some(21.0), floor_surface_temperature_c: Some(22.0), warm_ceiling_asymmetry_k: Some(3.0), cool_wall_asymmetry_k: None, cool_ceiling_asymmetry_k: Some(2.0), warm_wall_asymmetry_k: None }
}

#[semio_framework_async_macros::async_test]
async fn local_thermal_comfort_replace_and_clear_restore_prior_evidence() {
    let base = Din16798Snapshot::default();
    let zone_id = base.zones[0].id.clone();
    let change = Din16798Mutation::ChangeZoneLocalThermalComfort(change_zone_local_thermal_comfort::ChangeZoneLocalThermalComfort { zone_id: zone_id.clone(), new_local_thermal_comfort: local_thermal_comfort() });
    let changed = apply(&change, &base);
    assert_eq!(changed.zones[0].local_thermal_comfort, Some(local_thermal_comfort()));
    assert_mutates_and_restores("local comfort from none", &base, change);
    let clear = Din16798Mutation::ClearZoneLocalThermalComfort(clear_zone_local_thermal_comfort::ClearZoneLocalThermalComfort { zone_id: zone_id.clone() });
    assert_mutates_and_restores("clear local comfort", &changed, clear);
    let mut invalid = local_thermal_comfort(); invalid.warm_ceiling_asymmetry_k = Some(-0.1);
    let op = Din16798Mutation::ChangeZoneLocalThermalComfort(change_zone_local_thermal_comfort::ChangeZoneLocalThermalComfort { zone_id, new_local_thermal_comfort: invalid });
    assert!(<Din16798Mutation as protocol::ColdMutation<Din16798Snapshot>>::diff(&op, &base).worst_level().is_some());
}

#[test]
fn documentary_evidence_mutations_and_editor_paths_restore_snapshot() {
    use semio_s_artifact_norm_din16798_model::VentilationInspectionEvidence;
    use semio_s_plugin_norm_app_surface::NormEdit;
    use semio_framework_value::DslValue;
    let base = Din16798Snapshot::default();
    let id = base.vent_systems[0].id.clone();
    let evidence = VentilationInspectionEvidence { original_documents: semio_s_artifact_norm_din16798_model::OriginalDocumentsState::Reviewed, subsequent_alterations: semio_s_artifact_norm_din16798_model::SubsequentAlterationsState::NoneAvailable, original_documents_basis: "drawings".into(), subsequent_alterations_basis: "archive search".into(), design_documentation: "design".into(), system_characteristics: "system".into(), operations_and_maintenance: "log".into(), visual_survey: "survey".into(), inspection_report: "report".into(), recommendations: "recommendations".into(), ..Default::default() };
    let change = Din16798Mutation::ChangeVentInspectionEvidence(change_vent_inspection_evidence::ChangeVentInspectionEvidence { vent_id: id.clone(), new_inspection_evidence: evidence.clone() });
    assert_mutates_and_restores("documentary evidence", &base, change.clone());
    let changed = apply(&change, &base);
    let edit = NormEdit::SetField { path: format!("ventSystems[id={id}].inspectionEvidence.subsequentAlterations"), value: DslValue::String("unknown".into()) };
    let resolved = resolve_edit(&changed, &edit).unwrap();
    let edited = apply(&resolved[0], &changed);
    assert_eq!(edited.vent_systems[0].inspection_evidence.as_ref().unwrap().subsequent_alterations, semio_s_artifact_norm_din16798_model::SubsequentAlterationsState::Unknown);
    assert_mutates_and_restores("clear documentary evidence", &changed, Din16798Mutation::ClearVentInspectionEvidence(clear_vent_inspection_evidence::ClearVentInspectionEvidence { vent_id: id.clone() }));
    for field in ["originalDocuments", "subsequentAlterations"] {
        let refused = NormEdit::SetField { path: format!("ventSystems[id={id}].inspectionEvidence.{field}"), value: DslValue::String("missing".into()) };
        assert!(resolve_edit(&changed, &refused).is_err(), "{field}");
    }
    let mut invalid = evidence; invalid.supply_airflow_m3_h = Some(-1.0);
    let invalid = Din16798Mutation::ChangeVentInspectionEvidence(change_vent_inspection_evidence::ChangeVentInspectionEvidence { vent_id: id, new_inspection_evidence: invalid });
    assert!(<Din16798Mutation as protocol::ColdMutation<Din16798Snapshot>>::diff(&invalid, &base).worst_level().is_some());
}

#[test]
fn method2_level1_edits_are_typed_and_undoable() {
    use semio_s_artifact_norm_din16798_model::VentilationInspectionEvidence;
    use semio_s_plugin_norm_app_surface::NormEdit;
    use semio_framework_value::ToValue;
    let mut doc=Din16798Snapshot::default();doc.vent_systems[0].inspection_evidence=Some(VentilationInspectionEvidence::default());
    for (field,value) in [("method2Level1Agreement","agreed"),("method2OnSiteVisit","completed"),("method2SystemParameters","airflow"),("method2EfficiencyValues","COP"),("method2Level1Reference","survey")] {
        let path=format!("ventSystems[id={}].inspectionEvidence.{field}",doc.vent_systems[0].id);let edit=NormEdit::SetField{path,value:value.to_owned().to_value()};let mutation=resolve_edit(&doc,&edit).unwrap().remove(0);assert_mutates_and_restores(field,&doc,mutation);
    }
    for field in ["method2Level1Agreement","method2OnSiteVisit"] {let path=format!("ventSystems[id={}].inspectionEvidence.{field}",doc.vent_systems[0].id);assert!(resolve_edit(&doc,&NormEdit::SetField{path,value:"invalid".to_owned().to_value()}).is_err());}
}
