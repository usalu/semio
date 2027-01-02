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

#[test]
fn the_surface_table_preserves_owned_names_and_authored_order() {
    let source = results();
    let mut names = Vec::new();
    let rows = source.per_surface.into_iter().map(|row| {
        let name = name_of(row.id.0);
        names.push(name.as_ptr());
        super::SurfaceRow { id: row.id.0, name, conduction_loss_kwh: row.conduction_loss_kwh,
            conduction_gain_kwh: row.conduction_gain_kwh, solar_transmitted_kwh: row.solar_transmitted_kwh,
            solar_absorbed_kwh: row.solar_absorbed_kwh }
    });
    let table = super::surface_table(rows);
    for ((row, source), address) in table.rows.iter().zip(fixture()["surfaces"].as_array().unwrap()).zip(names) {
        let super::Cell::Text(name) = &row[1] else { panic!("surface name is not text"); };
        assert_eq!(name, source["name"].as_str().unwrap());
        assert_eq!(name.as_ptr(), address);
        assert_eq!(row[0].text(), source["id"].as_u64().unwrap().to_string());
    }
    assert_eq!(table.rows.len(), fixture()["surfaces"].as_array().unwrap().len());
}
