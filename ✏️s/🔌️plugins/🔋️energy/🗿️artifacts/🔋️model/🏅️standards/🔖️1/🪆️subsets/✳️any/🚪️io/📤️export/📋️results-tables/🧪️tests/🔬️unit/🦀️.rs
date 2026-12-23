use semio_s_plugin_energy_engine_model::EntityId;
use semio_s_plugin_energy_engine_results::{Results, SurfaceEnergySummary};

pub fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../../🧫️fixtures/🔣️.json")).expect("the fixture is JSON")
}

pub fn name_of(id: u32) -> String {
    fixture()["surfaces"].as_array().unwrap().iter().find(|row| row["id"].as_u64() == Some(u64::from(id))).unwrap()["name"].as_str().unwrap().to_string()
}

pub fn results() -> Results {
    let fixture = fixture();
    let mut results = Results::default();
    for row in fixture["surfaces"].as_array().unwrap() {
        let number = |key: &str| row[key].as_f64().unwrap();
        results.per_surface.push(SurfaceEnergySummary { id: EntityId(u32::try_from(row["id"].as_u64().unwrap()).unwrap()), conduction_loss_kwh: number("conductionLossKwh"), conduction_gain_kwh: number("conductionGainKwh"), solar_transmitted_kwh: number("solarTransmittedKwh"), solar_absorbed_kwh: number("solarAbsorbedKwh") });
    }
    for row in fixture["annualEnergy"].as_array().unwrap() {
        results.summaries.add_annual(row["key"].as_str().unwrap(), row["value"].as_f64().unwrap(), row["unit"].as_str().unwrap());
    }
    results
}

#[test]
fn every_results_table_is_produced() {
    let tables = super::results_tables(&results(), &name_of);
    let names: Vec<&str> = tables.iter().map(|table| table.name.as_str()).collect();
    let expected: Vec<String> = serde_json::from_value(fixture()["sheets"].clone()).unwrap();
    assert_eq!(names, expected);
    assert_eq!(tables[0].rows.len(), 2);
    assert_eq!(tables[1].rows.len(), 1);
}
