//! ➖️ Extreme numbers: no entry gives a row with a negative or endless utilisation. See [`super`].

use super::*;
use semio_s_artifact_norm_din16798_checks::Din16798Units;
use semio_s_artifact_norm_din16798_model::{MechanicalCooling, UnoccupiedVentilation, UnoccupiedVentilationOperation};
use semio_s_plugin_norm_compliance::incremental_evaluation::UnitSource;

fn numbers(at: &str, value: &serde_json::Value, out: &mut Vec<(String, f64)>) {
    match value {
        serde_json::Value::Object(map) => map.iter().for_each(|(key, child)| numbers(&format!("{at}/{key}"), child, out)),
        serde_json::Value::Array(items) => items.iter().enumerate().for_each(|(index, child)| numbers(&format!("{at}/{index}"), child, out)),
        serde_json::Value::Number(number) => out.push((at.to_owned(), number.as_f64().expect("a number"))),
        _ => {}
    }
}

/// 📐️ The values a number is tried with; a zero becomes one below and one above.
fn trials(value: f64) -> Vec<f64> {
    if value == 0.0 { vec![-1.0, 1.0] } else { [-1.0, 0.0, 1e4, 10.0, 0.1, 1e-4].map(|factor| value * factor).to_vec() }
}

/// 🗂️ The example rooms with every optional record that carries numbers, apart from the 8,760 hours.
fn recorded(annex: AnnexChoice, model: ComfortModel) -> Din16798Snapshot {
    let mut document = Din16798Snapshot { annex, ..Din16798Snapshot::compliant_office() };
    let flat = Din16798Snapshot::residential_method3();
    document.zones.extend(flat.zones);
    document.vent_systems.extend(flat.vent_systems);
    let read = |text: &str| serde_json::from_str::<serde_json::Value>(text).expect("a fixture");
    let airflow = read(include_str!("../../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/envelope-wind.json"));
    document.envelope_pressure_test = serde_json::from_value(airflow["envelopePressureTest"].clone()).expect("the pressure test");
    document.site_wind = serde_json::from_value(airflow["siteWind"].clone()).expect("the site wind");
    document.steady_pressure = serde_json::from_value(read(include_str!("../../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/steady-pressure.json"))).expect("the steady condition");
    let zone = &mut document.zones[0];
    zone.comfort_model = model.as_str().into();
    zone.mechanical_cooling = MechanicalCooling::Absent;
    zone.local_air_temperature_c = Some(24.0);
    zone.ventilation_effectiveness = Some(0.8);
    zone.ventilation_effectiveness_reference = Some("commissioning record".into());
    zone.local_thermal_comfort = serde_json::from_value(read(include_str!("../../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🌡️local.json"))).expect("the local measurements");
    zone.unoccupied_ventilation = Some(UnoccupiedVentilation { operation: UnoccupiedVentilationOperation::NonResidentialPurge, assessed_area_m2: 200.0, zone_volume_m3: 600.0, minutes_before_occupancy: 120.0, residential_design_rate_l_per_s_m2: 0.1, outdoor_air_m3_h: 300.0 });
    document.vent_systems[0].humidification_required_kg_h = 2.0;
    document.vent_systems[0].humidification_provided_kg_h = 3.0;
    document
}

#[test]
fn no_extreme_number_makes_a_utilisation_negative_or_endless() {
    let (mut tried, mut found) = (0, Vec::new());
    let documents = [
        recorded(AnnexChoice::De, ComfortModel::FixedHvac),
        recorded(AnnexChoice::En, ComfortModel::FixedHvac),
        recorded(AnnexChoice::De, ComfortModel::Adaptive),
        recorded(AnnexChoice::En, ComfortModel::Adaptive),
        Din16798Snapshot::noncompliant_office(),
        Din16798Snapshot::residential_method3(),
    ];
    for document in documents {
        let tree = serde_json::to_value(&document).expect("JSON");
        let units = Din16798Units::units(&document);
        let mut leaves = Vec::new();
        numbers("", &tree, &mut leaves);
        for (at, value) in leaves {
            let path = at[1..].replace('/', ".");
            for trial in trials(value) {
                let mut changed = tree.clone();
                let leaf = changed.pointer_mut(&at).expect("the number");
                *leaf = if leaf.is_u64() && trial >= 0.0 { serde_json::json!(trial.round() as u64) } else { serde_json::json!(trial) };
                let Ok(changed) = serde_json::from_value::<Din16798Snapshot>(changed) else { continue };
                tried += 1;
                let rows = units.iter().filter(|unit| unit.reads.covers(&path)).flat_map(|unit| unit.execute(&changed));
                found.extend(rows.filter(|check| !check.utilization.is_finite() || check.utilization < 0.0).map(|check| format!("{path} = {trial}: {} {} {:?}", check.id, check.utilization, check.status)));
            }
        }
    }
    assert!(tried > 1500, "{tried} documents");
    assert!(found.is_empty(), "{} rows in {tried} documents:\n{}", found.len(), found.iter().take(60).cloned().collect::<Vec<_>>().join("\n"));
}
