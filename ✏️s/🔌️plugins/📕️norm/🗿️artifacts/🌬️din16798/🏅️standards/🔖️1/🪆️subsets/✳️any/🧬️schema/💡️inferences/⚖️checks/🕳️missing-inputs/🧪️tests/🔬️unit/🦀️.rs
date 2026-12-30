//! 🧪️ Every missing or impossible input of the shared cases is named instead of passing.

use super::*;
use semio_s_artifact_norm_din16798_model::Din16798Snapshot;
use serde_json::Value;

fn set(document: &mut Din16798Snapshot, field: &str, value: &Value) {
    let number = || value.as_f64().unwrap();
    let text = || value.as_str().unwrap().to_owned();
    if field == "annex" {
        document.annex = if text() == "en" { AnnexChoice::En } else { AnnexChoice::De };
        return;
    }
    let (zone, vent) = (&mut document.zones[0], &mut document.vent_systems[0]);
    match field {
        "usageType" => zone.usage_type = text(),
        "comfortModel" => zone.comfort_model = text(),
        "mechanicalCooling" => zone.mechanical_cooling = semio_s_artifact_norm_din16798_model::MechanicalCooling::parse(&text()).unwrap(),
        "metabolicRateMet" => zone.metabolic_rate_met = number(),
        "tOpWinterC" => zone.t_op_winter_c = number(),
        "unoccupiedVentilation" => zone.unoccupied_ventilation = Some(semio_s_artifact_norm_din16798_model::UnoccupiedVentilation {
            operation: semio_s_artifact_norm_din16798_model::UnoccupiedVentilationOperation::NonResidentialReduced,
            assessed_area_m2: value["assessedAreaM2"].as_f64().unwrap(),
            zone_volume_m3: 0.0,
            minutes_before_occupancy: 0.0,
            residential_design_rate_l_per_s_m2: 0.0,
            outdoor_air_m3_h: value["outdoorAirM3H"].as_f64().unwrap(),
        }),
        "co2Ppm" => zone.co2_ppm = number(),
        "noiseDb" => zone.noise_db = number(),
        "floorAreaM2" => zone.floor_area_m2 = number(),
        "outdoorAirSuppliedM3H" => zone.outdoor_air_supplied_m3_h = number(),
        "occupants" => zone.occupants = u32::try_from(value.as_u64().unwrap()).unwrap(),
        "tOpSummerC" => zone.t_op_summer_c = number(),
        "rhPercent" => zone.rh_percent = number(),
        "airSpeedMS" => zone.air_speed_m_s = number(),
        "clothingClo" => zone.clothing_clo = number(),
        "ventilationEffectiveness" => zone.ventilation_effectiveness = Some(number()),
        "ventilationEffectivenessReference" => zone.ventilation_effectiveness_reference = Some(text()),
        "localAirTemperatureC" => zone.local_air_temperature_c = Some(number()),
        "ventMethod" => zone.vent_method = text(),
        "systemType" => vent.system_type = text(),
        "sfpWM3S" => vent.sfp_w_m3_s = number(),
        "fanQVM3S" => vent.fan_q_v_m3_s = number(),
        "fanTRunH" => vent.fan_t_run_h = number(),
        "ductLeakageM3SM2" => vent.duct_leakage_m3_s_m2 = number(),
        "humidificationRequiredKgH" => vent.humidification_required_kg_h = number(),
        "humidificationProvidedKgH" => vent.humidification_provided_kg_h = number(),
        other => panic!("unsupported field {other}"),
    }
}

fn holds(name: &str) {
    let law: Value = serde_json::from_str(include_str!("../../cases.json")).unwrap();
    let case = law["cases"].as_array().unwrap().iter().find(|case| case["name"] == name).unwrap_or_else(|| panic!("no case {name}"));
    let mut document = Din16798Snapshot::compliant_office();
    for (field, value) in case["set"].as_object().unwrap() {
        set(&mut document, field, value);
    }
    let report = check_full_environment(&document);
    let rows: Vec<_> = report.checks.iter().filter(|row| row.id == case["check"].as_str().unwrap()).collect();
    assert_eq!(rows.len(), 1, "{name}: the check is reported exactly once");
    let expected = match case["status"].as_str().unwrap() {
        "pass" => CheckStatus::Pass,
        "fail" => CheckStatus::Fail,
        "notApplicable" => CheckStatus::NotApplicable,
        "unverifiedBasis" => CheckStatus::UnverifiedBasis,
        other => panic!("unsupported status {other}"),
    };
    assert_eq!(rows[0].status, expected, "{name}: {}", rows[0].explanation.en);
    assert!(!rows[0].explanation.en.is_empty() && !rows[0].explanation.de.is_empty(), "{name}");
    match case["field"].as_str() {
        Some(field) => assert!(rows[0].remedies.iter().any(|remedy| remedy.target.path == field && !remedy.action.en.is_empty() && !remedy.action.de.is_empty()), "{name}: no remedy names {field}"),
        None => assert!(rows[0].remedies.is_empty(), "{name}"),
    }
}

macro_rules! cases {
    ($($test:ident => $name:literal,)*) => {
        $(#[test] fn $test() { holds($name); })*

        #[test]
        fn every_shared_case_has_its_test() {
            let law: Value = serde_json::from_str(include_str!("../../cases.json")).unwrap();
            let names: Vec<_> = law["cases"].as_array().unwrap().iter().map(|case| case["name"].as_str().unwrap().to_owned()).collect();
            assert_eq!(names, [$($name),*]);
        }
    };
}

cases! {
    co2_zero => "co2-zero",
    co2_below_outdoor => "co2-below-outdoor",
    co2_equal_outdoor => "co2-equal-outdoor",
    noise_zero => "noise-zero",
    area_zero_airflow => "area-zero-airflow",
    area_zero_occupancy => "area-zero-occupancy",
    area_zero_still_fails => "area-zero-still-fails",
    persons_zero_method_1 => "persons-zero-method-1",
    persons_zero_method_2 => "persons-zero-method-2",
    fan_power_zero => "fan-power-zero",
    fan_power_zero_natural => "fan-power-zero-natural",
    fan_flow_zero => "fan-flow-zero",
    fan_flow_zero_natural => "fan-flow-zero-natural",
    duct_leakage_zero => "duct-leakage-zero",
    duct_leakage_zero_natural => "duct-leakage-zero-natural",
    humidification_demand_negative => "humidification-demand-negative",
    humidification_demand_zero => "humidification-demand-zero",
    humidification_demand_natural => "humidification-demand-natural",
    capacity_without_demand => "capacity-without-demand",
    unoccupied_regime_missing => "unoccupied-regime-missing",
    summer_temperature_zero => "summer-temperature-zero",
    summer_temperature_zero_vote_still_fails => "summer-temperature-zero-vote-still-fails",
    humidity_zero_summer_vote => "humidity-zero-summer-vote",
    humidity_zero_winter_share => "humidity-zero-winter-share",
    humidity_zero_design => "humidity-zero-design",
    air_speed_zero_vote => "air-speed-zero-vote",
    air_speed_zero_draught => "air-speed-zero-draught",
    air_speed_still_air => "air-speed-still-air",
    local_air_temperature_missing => "local-air-temperature-missing",
    local_air_temperature_missing_high_estimate => "local-air-temperature-missing-high-estimate",
    local_air_temperature_recorded_fails => "local-air-temperature-recorded-fails",
    clothing_zero => "clothing-zero",
    clothing_zero_still_fails => "clothing-zero-still-fails",
    fan_hours_zero => "fan-hours-zero",
    fan_record_zero_natural => "fan-record-zero-natural",
    area_zero_corrected_capacity => "area-zero-corrected-capacity",
    air_speed_beyond_the_vote => "air-speed-beyond-the-vote",
    air_speed_at_the_end_of_the_vote => "air-speed-at-the-end-of-the-vote",
    air_speed_beyond_the_vote_still_fails => "air-speed-beyond-the-vote-still-fails",
    vapour_pressure_beyond_the_vote => "vapour-pressure-beyond-the-vote",
    humidity_above_saturation => "humidity-above-saturation",
    activity_below_the_vote => "activity-below-the-vote",
    clothing_beyond_the_vote => "clothing-beyond-the-vote",
    winter_temperature_below_the_vote => "winter-temperature-below-the-vote",
    adaptive_activity_not_sedentary => "adaptive-activity-not-sedentary",
    adaptive_activity_at_the_end => "adaptive-activity-at-the-end",
    adaptive_activity_still_fails => "adaptive-activity-still-fails",
    bedroom_noise_below_living_room_value => "bedroom-noise-below-living-room-value",
    bedroom_noise_at_its_own_value => "bedroom-noise-at-its-own-value",
    unnamed_dwelling_noise => "unnamed-dwelling-noise",
    living_room_noise => "living-room-noise",
    draught_met_in_summer_only => "draught-met-in-summer-only",
    setback_area_below_the_zone => "setback-area-below-the-zone",
    setback_area_below_the_zone_still_fails => "setback-area-below-the-zone-still-fails",
    body_movement_cools_below_the_winter_vote => "body-movement-cools-below-the-winter-vote",
    body_movement_cools_below_the_summer_share => "body-movement-cools-below-the-summer-share",
}
