//! ➖️ Extreme numbers: no entry gives a row with a negative or endless utilisation, which would count as met. See [`super`].

use super::*;
use semio_s_artifact_norm_din18599_model::subjects;

fn numbers(at: &str, value: &serde_json::Value, out: &mut Vec<(String, f64)>) {
    match value {
        serde_json::Value::Object(map) => map.iter().for_each(|(key, child)| numbers(&format!("{at}/{key}"), child, out)),
        serde_json::Value::Array(items) => items.iter().enumerate().for_each(|(index, child)| numbers(&format!("{at}/{index}"), child, out)),
        serde_json::Value::Number(number) => out.push((at.to_owned(), number.as_f64().expect("a number"))),
        _ => {}
    }
}

/// 📐️ The values a number is tried with; a zero becomes one above and one below.
fn trials(value: f64) -> Vec<f64> {
    if value == 0.0 { vec![-1.0, 1.0] } else { [-10.0, -1.0, 0.0, 1e4, 0.1, 1e-4].iter().map(|factor| value * factor).collect() }
}

/// 📚️ A house that records every kind of optional evidence.
fn with_every_evidence() -> Din18599Snapshot {
    use semio_s_artifact_norm_din18599_model::{AirTreatmentEvidence, AirTreatmentPeriod, AirTreatmentProcess, AirTreatmentScope, FacadeDaylightEvidence, HeatLedCogenerationEvidence, LightingRoomIndexEvidence, PvMonthlyEvidence, PvOperatingMode, ThermalBridgeCategory, ThermalBridgeCorrectionEvidence, ThermalBridgeEvidence, WindPowerClass, WindProductionEvidence};
    let bridge = |id: &str, actual_psi_w_mk, reference_psi_w_mk| ThermalBridgeEvidence { id: id.into(), source: "detail".into(), length_m: 40.0, actual_psi_w_mk, reference_psi_w_mk };
    let mut doc = with_transparent_ratio(subjects::cooled_office_building());
    doc.thermal_bridge_correction = Some(ThermalBridgeCorrectionEvidence { category: ThermalBridgeCategory::B, coverage_confirmed: true, bridges: vec![bridge("listed", 0.18, Some(0.07)), bridge("corner", -0.05, None)] });
    doc.air_treatment_evidence = Some(AirTreatmentEvidence { period: AirTreatmentPeriod::July, process: AirTreatmentProcess::Cooling, indicator_kwh_per_m3_h: 0.15, airflow_m3_h: 500.0, indicator_reference: "indicator".into(), airflow_reference: "airflow".into(), scope: AirTreatmentScope::NonResidentialMechanicalOutsideAir });
    doc.renewables.pv_monthly = Some(PvMonthlyEvidence { mean_peak_power_kw: 9.0, performance_factor: 0.75, plane_irradiation_kwh_m2: [80.0; 12], operating_mode: PvOperatingMode::SiteUse });
    doc.renewables.heat_led_cogeneration = Some(HeatLedCogenerationEvidence { heat_led: true, annual_delivered_heat_kwh: 9000.0, network_efficiency: 0.9, cogeneration_heat_share: 0.6, electricity_to_heat_ratio: 0.4, cogeneration_total_efficiency: 0.85, peak_heat_efficiency: 0.92, reference: "design".into() });
    doc.renewables.wind_production = Some(WindProductionEvidence { near_building: true, hub_height_m: 15.0, height_exponent: 0.2, rated_power_kw: 5.0, wind_speed_at_10m_mps: [4.0; 12], wind_source: "survey".into(), power_source: "curve".into(), power_classes: vec![WindPowerClass { upper_mps: Some(3.0), net_power_kw: 0.0 }, WindPowerClass { upper_mps: None, net_power_kw: 4.0 }] });
    doc.zones[0].facade_daylight = Some(FacadeDaylightEvidence { room_depth_m: 6.0, room_width_m: 5.0, opening_width_m: 3.0, lintel_height_m: 2.6, work_plane_height_m: 0.8, allow_extended_depth: true, reference: "survey".into() });
    doc.zones[0].lighting_room_index = Some(LightingRoomIndexEvidence { room_length_m: 6.0, room_width_m: 5.0, luminaire_height_m: 2.8, work_plane_height_m: 0.8, reference: "survey".into() });
    doc
}

/// 🧮️ Edits one number at a time and reads the whole report, because the balance connects most entries.
#[test]
fn no_extreme_number_makes_a_utilisation_negative_or_endless() {
    let (mut tried, mut found) = (0, Vec::new());
    let bridged = Din18599Snapshot { building_category: BuildingCategory::Residential, ..with_every_evidence() };
    for document in [subjects::compliant_two_zone_house(), subjects::noncompliant_detached_house(), with_every_evidence(), bridged] {
        let tree = serde_json::to_value(&document).expect("JSON");
        let mut leaves = Vec::new();
        numbers("", &tree, &mut leaves);
        for (at, value) in leaves {
            for trial in trials(value) {
                let mut changed = tree.clone();
                let leaf = changed.pointer_mut(&at).expect("the number");
                *leaf = if leaf.is_u64() && trial >= 0.0 { serde_json::json!(trial.round() as u64) } else { serde_json::json!(trial) };
                let Ok(changed) = serde_json::from_value::<Din18599Snapshot>(changed) else { continue };
                tried += 1;
                found.extend(evaluate_document(&changed).checks.iter().filter(|check| !check.utilization.is_finite() || check.utilization < 0.0 || check.stations.iter().any(|station| !station.is_well_formed())).map(|check| format!("{at} = {trial}: {} {} {:?}", check.id, check.utilization, check.status)));
            }
        }
    }
    assert!(tried > 1500, "{tried} documents");
    assert!(found.is_empty(), "{} rows in {tried} documents:\n{}", found.len(), found.iter().take(60).cloned().collect::<Vec<_>>().join("\n"));
}
