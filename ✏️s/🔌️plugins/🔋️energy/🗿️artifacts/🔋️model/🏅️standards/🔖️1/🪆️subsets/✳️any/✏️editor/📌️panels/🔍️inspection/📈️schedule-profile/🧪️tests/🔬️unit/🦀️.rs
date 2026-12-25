use super::*;
use serde_json::Value;

fn law() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("the schedule profile fixture is JSON")
}

fn fixture_set(law: &Value) -> ScheduleSet {
    serde_json::from_value(law["schedules"].clone()).expect("the fixture schedules are an engine schedule set")
}

fn close(actual: f64, expected: &Value) -> bool {
    (actual - expected.as_f64().expect("a number")).abs() < 1e-6
}

fn id_of(case: &Value) -> ScheduleId {
    ScheduleId(case["id"].as_u64().expect("case id") as u32)
}

#[test]
fn every_fixture_case_yields_the_expected_profile() {
    let law = law();
    let set = fixture_set(&law);
    for case in law["cases"].as_array().expect("cases") {
        let (family, expected) = (case["family"].as_str().expect("family"), &case["expected"]);
        for (locale, language) in [(Locale::En, "en"), (Locale::De, "de")] {
            let found = profile(&set, family, id_of(case), locale).expect("a profile for every case");
            let name = format!("{family} {language}");
            assert_eq!(found.name, expected[language]["name"].as_str().unwrap(), "{name}");
            let rows: Vec<Value> = found.rows.iter().map(|(label, value)| serde_json::json!([label, value])).collect();
            assert_eq!(Value::Array(rows), expected[language]["rows"], "{name}");
            let missing: Vec<Value> = found.missing.iter().map(|id| Value::from(*id)).collect();
            assert_eq!(Value::Array(missing), expected["missing"], "{name}");
            for (actual, wanted) in found.range.expect("values").iter().zip(expected["range"].as_array().unwrap()) {
                assert!(close(*actual, wanted), "{name}: {actual} {wanted}");
            }
            let chart = found.chart.expect("a chart");
            assert_eq!(found.at.len(), chart.series[0].values.len(), "{name}");
            for probe in expected[language]["at"].as_array().expect("sample labels") {
                assert_eq!(found.at[probe[0].as_u64().unwrap() as usize], probe[1].as_str().unwrap(), "{name}");
            }
            let kind = if chart.kind == ChartKind::StackedColumns { "columns" } else { "lines" };
            assert_eq!(kind, expected["kind"].as_str().unwrap(), "{name}");
            let series = expected["series"].as_array().unwrap();
            assert_eq!(chart.series.len(), series.len(), "{name}");
            for (row, wanted) in chart.series.iter().zip(series) {
                assert_eq!(row.values.len() as u64, wanted["count"].as_u64().unwrap(), "{name}");
                assert!(close(row.values.iter().sum(), &wanted["sum"]), "{name}");
                for probe in wanted["probes"].as_array().unwrap() {
                    let at = probe[0].as_u64().unwrap() as usize;
                    assert!(close(row.values[at], &probe[1]), "{name} sample {at}: {}", row.values[at]);
                }
            }
        }
    }
}

#[test]
fn an_unknown_id_or_family_has_no_profile() {
    let set = fixture_set(&law());
    assert!(profile(&set, "daily", ScheduleId(1), Locale::En).is_none());
    assert!(profile(&set, "zones", ScheduleId(900), Locale::En).is_none());
}

#[semio_framework_async_macros::async_test]
async fn the_inspector_section_carries_a_chart_surface_and_its_values() {
    let mut model = crate::examples::demo::model();
    model.schedules.constants.push(crate::schedule::ConstantSchedule { id: ScheduleId(990), value: 0.3 });
    let snapshot = EnergyModelSnapshot::from_model(&model).expect("admissible fixture model");
    let view = snapshot.model.read();
    let index = view.schedules.constants.iter().position(|entry| entry.id == ScheduleId(990)).expect("the pushed schedule");
    for (locale, name, table) in [(Locale::En, "Constant value profile", "00:00–24:00"), (Locale::De, "Profil des konstanten Werts", "0,3")] {
        let builder = PanelTreeBuilder::new(ROOT).expect("builder");
        let built = profile_section(builder, &TreeWindows::unhosted(), &view, "constants", index, locale).expect("section").build().expect("tree");
        let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(built)).expect("projection");
        assert!(json.contains("energy-model-inspection.profile.surface"), "{json}");
        assert!(json.contains("\"surface\""), "{json}");
        assert!(json.contains(name), "{json}");
        assert!(json.contains(table), "{json}");
        assert!(json.contains("chartReadout"), "{json}");
    }
}
