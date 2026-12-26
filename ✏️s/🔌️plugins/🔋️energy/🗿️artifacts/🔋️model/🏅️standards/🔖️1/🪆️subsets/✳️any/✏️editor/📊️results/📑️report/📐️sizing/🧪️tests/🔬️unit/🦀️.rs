use super::super::{report_html, summary_csv, Assumptions, Measure};
use super::*;
use crate::editor_config::display_units::UnitSystem;
use crate::results::ledger::{DesignHumidity, Ledger, LedgerPlan, SizingBasis, ZoneSizing, ZoneSpec};

fn si(locale: Locale) -> Measure {
    Measure { system: UnitSystem::Si, locale }
}

fn law() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("sizing fixture")
}

fn real(value: &serde_json::Value) -> f64 {
    value.as_f64().expect("fixture number")
}

fn whole(value: &serde_json::Value) -> u32 {
    value.as_u64().expect("fixture integer") as u32
}

fn condition(value: &serde_json::Value) -> DesignCondition {
    DesignCondition { name: value["name"].as_str().expect("name").into(), month: whole(&value["month"]) as u8, day: whole(&value["day"]) as u8, dry_bulb_max_c: real(&value["dryBulbMaxC"]), daily_range_k: 0.0, humidity: DesignHumidity::Relative(0.5), wind_speed_m_s: 0.0, solar_model: false }
}

fn ledger(law: &serde_json::Value) -> Ledger {
    let zones = law["zones"].as_array().expect("zones").iter().enumerate().map(|(index, zone)| ZoneSpec { id: index as u32 + 1, name: zone["name"].as_str().expect("name").into(), floor_area_m2: 20.0, multiplier: 1, counts_floor_area: true, ideal: true }).collect();
    let plan = LedgerPlan { zones, series: Vec::new(), ignored_outputs: Vec::new(), approximations: Vec::new(), location: "Zürich".into(), synthetic_weather: false, start: (2026, 1, 1), hours: whole(&law["hours"]), sizing: None, faces: 0 };
    Ledger::admit(&plan).expect("admitted")
}

fn figures<S: crate::results::ledger::LedgerSource>(law: &serde_json::Value, source: &S) -> LedgerFigures {
    let mut figures = LedgerFigures::read(source).expect("ledger");
    let basis = &law["basis"];
    figures.sizing_basis = Some(SizingBasis { heating: condition(&basis["heating"]), cooling: condition(&basis["cooling"]), sizing_factor: real(&basis["sizingFactor"]), safety_factor: real(&basis["safetyFactor"]), default_conditions: basis["defaultConditions"].as_bool().expect("flag") });
    for (zone, stated) in figures.zones.iter_mut().zip(law["zones"].as_array().expect("zones")) {
        let load = |key: &str| SizedLoad { load_w: real(&stated["sizing"][key][0]), flow_m3_s: real(&stated["sizing"][key][1]) };
        let peak = |key: &str| Peak { watts: real(&stated[key][0]), hour: whole(&stated[key][1]) };
        zone.sizing = (!stated["sizing"].is_null()).then(|| ZoneSizing { heating: load("heating"), cooling: load("cooling") });
        zone.heating_peak = peak("heatingPeak");
        zone.cooling_peak = peak("coolingPeak");
    }
    figures
}

fn texts(value: &serde_json::Value) -> Vec<String> {
    value.as_array().expect("texts").iter().map(|text| text.as_str().expect("text").to_string()).collect()
}

#[test]
fn the_sizing_table_and_its_notes_match_the_fixture_in_both_languages() {
    let law = law();
    let ledger = ledger(&law);
    let source = ledger.bytes();
    let figures = figures(&law, &source);
    for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
        let expected = &law["expected"][key];
        let table = sizing_table(&figures, si(locale));
        assert_eq!(table.columns, texts(&expected["columns"]));
        assert_eq!(table.rows, expected["rows"].as_array().expect("rows").iter().map(texts).collect::<Vec<_>>());
        assert_eq!(sizing_notes(&figures, si(locale)), texts(&expected["notes"]));
    }
}

#[test]
fn both_exports_carry_the_sizing_table_and_its_notes() {
    let law = law();
    let ledger = ledger(&law);
    let source = ledger.bytes();
    let figures = figures(&law, &source);
    let csv = summary_csv(&figures, &source, &Assumptions::default(), &[], si(Locale::En));
    let records: Vec<Vec<String>> = csv::ReaderBuilder::new().has_headers(false).flexible(true).from_reader(csv.as_bytes()).records().map(|record| record.expect("record").iter().map(str::to_string).collect()).collect();
    let report = report_html(&figures, &source, &Assumptions::default(), &[], si(Locale::En));
    for table in sizing_tables(&figures, si(Locale::En)) {
        for row in &table.rows {
            assert!(records.contains(row), "CSV lacks {row:?}");
            assert!(row.iter().all(|cell| report.contains(&format!("<td>{cell}</td>"))), "report lacks {row:?}");
        }
    }
}

#[test]
fn a_run_without_sizing_says_so_and_exports_nothing_of_it() {
    let law = law();
    let ledger = ledger(&law);
    let figures = LedgerFigures::read(&ledger.bytes()).expect("ledger");
    assert!(sizing_tables(&figures, si(Locale::De)).is_empty());
    assert_eq!(sizing_notes(&figures, si(Locale::En)), ["This run published no sizing."]);
}

#[test]
fn inch_pound_converts_loads_flows_and_the_design_temperature() {
    let law = law();
    let ledger = ledger(&law);
    let source = ledger.bytes();
    let figures = figures(&law, &source);
    let measure = Measure { system: UnitSystem::Ip, locale: Locale::En };
    let table = sizing_table(&figures, measure);
    assert!(table.columns[1].ends_with("[Btu/h]") && table.columns[2].ends_with("[cfm]"), "{:?}", table.columns);
    let load = law["zones"][0]["sizing"]["heating"][0].as_f64().expect("load");
    assert_eq!(table.rows[0][1], format!("{:.0}", load / 0.2930710701722222));
    assert!(sizing_notes(&figures, measure).iter().any(|note| note.ends_with("°F")));
}
