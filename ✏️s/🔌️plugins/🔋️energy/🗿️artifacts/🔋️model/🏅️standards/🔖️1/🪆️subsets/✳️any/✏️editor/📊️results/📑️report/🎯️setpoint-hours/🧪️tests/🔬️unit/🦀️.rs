use super::super::{report_html, summary_csv, Assumptions, Measure};
use super::*;
use crate::editor_config::display_units::UnitSystem;
use crate::results::ledger::{Ledger, LedgerPlan, ZoneSpec};

fn si(locale: Locale) -> Measure {
    Measure { system: UnitSystem::Si, locale }
}

fn law() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("comfort fixture")
}

fn texts(value: &serde_json::Value) -> Vec<String> {
    value.as_array().expect("texts").iter().map(|text| text.as_str().expect("text").to_string()).collect()
}

fn ledger(law: &serde_json::Value) -> Ledger {
    let zones = law["zones"].as_array().expect("zones").iter().enumerate().map(|(index, zone)| ZoneSpec { id: index as u32 + 1, name: zone["name"].as_str().expect("name").into(), floor_area_m2: 20.0, multiplier: 1, counts_floor_area: true, ideal: true }).collect();
    let plan = LedgerPlan { zones, series: Vec::new(), ignored_outputs: Vec::new(), approximations: Vec::new(), location: "Zürich".into(), synthetic_weather: false, start: (2026, 1, 1), hours: 48, sizing: None, faces: 0 };
    Ledger::admit(&plan).expect("admitted")
}

fn figures<S: crate::results::ledger::LedgerSource>(law: &serde_json::Value, source: &S) -> LedgerFigures {
    let mut figures = LedgerFigures::read(source).expect("ledger");
    for (zone, stated) in figures.zones.iter_mut().zip(law["zones"].as_array().expect("zones")) {
        let hours = |key: &str| stated[key].as_u64().expect("hours") as u32;
        zone.comfort_hours = hours("comfort");
        zone.warm_hours = hours("warm");
        zone.cold_hours = hours("cold");
        zone.below_heating_setpoint_hours = hours("belowHeating");
        zone.unmet_heating_hours = hours("undeliveredHeating");
        zone.above_cooling_setpoint_hours = hours("aboveCooling");
        zone.unmet_cooling_hours = hours("undeliveredCooling");
        zone.hours_above_32c = hours("above32");
        zone.hours_below_10c = hours("below10");
        zone.minimum_temperature_c = stated["minimumC"].as_f64().expect("minimum");
        zone.maximum_temperature_c = stated["maximumC"].as_f64().expect("maximum");
    }
    figures
}

#[test]
fn the_comfort_table_matches_the_fixture_and_names_both_kinds_of_hours() {
    let law = law();
    let ledger = ledger(&law);
    let source = ledger.bytes();
    let figures = figures(&law, &source);
    for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
        let expected = &law["expected"][key];
        let table = comfort_table(&figures, si(locale));
        assert_eq!(table.columns, texts(&expected["columns"]));
        assert_eq!(table.rows, expected["rows"].as_array().expect("rows").iter().map(texts).collect::<Vec<_>>());
        let notes = comfort_notes(si(locale)).join(" ");
        assert!(table.columns[4..8].iter().all(|column| notes.contains(column.as_str())), "{notes}");
    }
}

#[test]
fn both_exports_carry_the_hours_and_their_explanation() {
    let law = law();
    let ledger = ledger(&law);
    let source = ledger.bytes();
    let figures = figures(&law, &source);
    let csv = summary_csv(&figures, &source, &Assumptions::default(), &[], si(Locale::En));
    let records: Vec<Vec<String>> = csv::ReaderBuilder::new().has_headers(false).flexible(true).from_reader(csv.as_bytes()).records().map(|record| record.expect("record").iter().map(str::to_string).collect()).collect();
    let report = report_html(&figures, &source, &Assumptions::default(), &[], si(Locale::En));
    for row in comfort_table(&figures, si(Locale::En)).rows.iter().chain(&comfort_notes_table(si(Locale::En)).rows) {
        assert!(records.contains(row), "CSV lacks {row:?}");
        assert!(row.iter().all(|cell| report.contains(&format!("<td>{cell}</td>"))), "report lacks {row:?}");
    }
}

#[test]
fn inch_pound_restates_temperatures_and_tolerances_and_keeps_hours() {
    let law = law();
    let ledger = ledger(&law);
    let source = ledger.bytes();
    let figures = figures(&law, &source);
    let measure = Measure { system: UnitSystem::Ip, locale: Locale::En };
    let (si_table, table) = (comfort_table(&figures, si(Locale::En)), comfort_table(&figures, measure));
    assert!(table.columns[8].contains("89.6 °F") && table.columns[10].ends_with("[°F]"), "{:?}", table.columns);
    assert_eq!(table.rows[0][..10], si_table.rows[0][..10]);
    let notes = comfort_notes(measure).join(" ");
    assert!(notes.contains("0.36 °F") && notes.contains("3.41 Btu/h"), "{notes}");
}
