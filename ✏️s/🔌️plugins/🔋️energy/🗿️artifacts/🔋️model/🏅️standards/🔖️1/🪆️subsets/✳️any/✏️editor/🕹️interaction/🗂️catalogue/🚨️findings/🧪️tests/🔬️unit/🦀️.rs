//! 🧪️ Findings laws: entity texts resolve to targets, every row is listed in both languages and every selection
//! argument fits its bound. The fixture is reproduced independently by the ticket's Python oracle.

use super::*;
use crate::model::{EntityId, Model, OutputReportFrequency, OutputVariableSpec, Surface, Zone};

fn law() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("the findings fixture is JSON")
}

fn text(value: &serde_json::Value) -> String {
    value.as_str().expect("fixture text").to_string()
}

fn number(value: &serde_json::Value) -> EntityId {
    EntityId(value.as_u64().expect("fixture id") as u32)
}

fn texts(value: &serde_json::Value) -> Vec<String> {
    value.as_array().expect("fixture list").iter().map(text).collect()
}

fn snapshot(model: &serde_json::Value) -> EnergyModelSnapshot {
    let template = crate::examples::demo::model().surfaces[0].clone();
    let list = |key: &str| model[key].as_array().expect("fixture rows").clone();
    let built = Model {
        zones: list("zones").iter().map(|zone| Zone { id: number(&zone["id"]), name: text(&zone["name"]), volume_m3: 30.0, multiplier: 1, conditioned: true, part_of_total_floor_area: true }).collect(),
        surfaces: list("surfaces").iter().map(|surface| Surface { id: number(&surface["id"]), name: text(&surface["name"]), zone_id: number(&surface["zoneId"]), ..template.clone() }).collect(),
        output_variables: list("outputVariables").iter().map(|variable| OutputVariableSpec { name: text(&variable["name"]), key: text(&variable["key"]), reporting_frequency: OutputReportFrequency::Hourly }).collect(),
        ..Model::default()
    };
    EnergyModelSnapshot::from_model(&built).expect("admissible fixture model")
}

fn actual(found: &[Finding], max_bytes: usize, locale: Locale) -> serde_json::Value {
    rows(found, max_bytes, locale)
        .into_iter()
        .map(|row| {
            let targets = row.selection.as_ref().map(|selection| serde_json::from_str::<Vec<serde_json::Value>>(&selection.targets).expect("targets are JSON").iter().map(|target| text(&target["id"])).collect::<Vec<_>>());
            if let Some(selection) = &row.selection {
                assert!(selection.targets.len() <= max_bytes, "{}", selection.targets);
            }
            serde_json::json!({ "label": row.label, "description": row.description, "targets": targets, "additive": row.selection.is_some_and(|selection| selection.additive) })
        })
        .collect()
}

#[test]
fn entity_texts_resolve_to_the_targets_of_the_fixture() {
    let law = law();
    let snapshot = snapshot(&law["model"]);
    let view = snapshot.model.read();
    for case in law["targets"].as_array().expect("cases") {
        let picks = Resolver::new(&view).picks(case["collection"].as_str(), &text(&case["text"]));
        assert_eq!(picks.into_iter().map(|pick| pick.id).collect::<Vec<_>>(), texts(&case["expected"]), "{case}");
        if case["collection"].is_null() {
            assert_eq!(finding_targets(&view, &text(&case["text"])), texts(&case["expected"]), "{case}");
        }
    }
}

#[test]
fn every_list_of_the_fixture_has_its_rows_in_both_languages() {
    let law = law();
    let snapshot = snapshot(&law["model"]);
    let view = snapshot.model.read();
    for list in law["lists"].as_array().expect("lists") {
        let entities: Vec<Vec<String>> = list["notes"].as_array().expect("notes").iter().map(|note| texts(&note["entities"])).collect();
        let notes: Vec<Note<'_>> = list["notes"].as_array().expect("notes").iter().zip(&entities).map(|(note, entities)| Note { code: note["code"].as_str().expect("code"), ignored: note["ignored"].as_bool().expect("treatment"), entities }).collect();
        let hints = notes.iter().zip(list["notes"].as_array().expect("notes")).filter_map(|(note, stated)| Some((note.code.to_string(), stated["collection"].as_str()?.to_string()))).collect();
        let max_bytes = list["maxBytes"].as_u64().expect("bound") as usize;
        for (locale, key) in [(Locale::En, "en"), (Locale::De, "de")] {
            let found = findings(&view, &notes, &hints, &texts(&list["ignoredOutputs"]), list["syntheticWeather"].as_bool().expect("weather"), locale);
            assert_eq!(actual(&found, max_bytes, locale), list[key], "{} {key}", list["name"]);
        }
    }
}

#[test]
fn the_engine_findings_of_a_model_select_the_collection_they_concern() {
    let mut model = crate::examples::demo::model();
    model.surfaces[0].multiplier = 2;
    model.surfaces[0].name = model.zones[0].name.clone();
    let surface = model.surfaces[0].id.0.to_string();
    let snapshot = EnergyModelSnapshot::from_model(&model).expect("admissible fixture model");
    let text = coverage::coverage_text("surface-multiplier", "en").expect("engine text");
    let found = model_findings(&snapshot, &engine_findings(&snapshot), Locale::En);
    let finding = found.iter().find(|finding| finding.text == text).expect("the multiplier is reported");
    assert_eq!(finding.entities.iter().flat_map(|entity| entity.picks.iter().map(|pick| pick.id.clone())).collect::<Vec<_>>(), vec![surface]);
}
