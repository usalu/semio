use super::*;
use std::collections::BTreeSet;

#[derive(Deserialize)]
struct Fixture {
    model: serde_json::Value,
    findings: Vec<CoverageFinding>,
    probes: Vec<Probe>,
    without_effect: Vec<WithoutEffect>,
}

#[derive(Deserialize)]
struct Probe {
    field: String,
    code: String,
    #[serde(default, deserialize_with = "present")]
    neutral: Option<serde_json::Value>,
}

#[derive(Deserialize)]
struct WithoutEffect {
    field: String,
    reason: String,
}

fn present<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Option<serde_json::Value>, D::Error> {
    serde_json::Value::deserialize(deserializer).map(Some)
}

fn set(model: &mut serde_json::Value, field: &str, values: impl Fn(usize) -> serde_json::Value) {
    let (collection, key) = field.split_once('.').expect("collection.field");
    for (index, entity) in model[collection].as_array_mut().expect("collection").iter_mut().enumerate() {
        entity[key] = values(index);
    }
}

fn reports(model: serde_json::Value, code: &str) -> bool {
    coverage_findings(&serde_json::from_value(model).expect("probed model")).iter().any(|finding| finding.code == code)
}

fn fixture() -> Fixture {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("coverage fixture")
}

fn model() -> Model {
    serde_json::from_value(fixture().model).expect("coverage fixture model")
}

#[test]
fn every_modelled_item_that_is_not_honoured_is_reported_with_its_entities() {
    assert_eq!(coverage_findings(&model()), fixture().findings);
}

#[test]
fn diagnostics_carry_the_code_and_the_entity_names() {
    let diagnostics = coverage_diagnostics(&model());
    assert_eq!(diagnostics.messages.len(), fixture().findings.len());
    assert_eq!(diagnostics.messages[0].message, "zone-multiplier");
    assert_eq!(diagnostics.messages[0].context.as_deref(), Some("Office"));
}

#[test]
fn every_finding_code_has_english_and_german_text() {
    for finding in fixture().findings {
        assert!(coverage_text(&finding.code, "en").is_some() && coverage_text(&finding.code, "de").is_some(), "{}", finding.code);
    }
    assert_eq!(coverage_text("space", "fr"), None);
}

#[test]
fn the_declaration_classifies_every_model_field_that_serde_writes() {
    let mut written = serde_json::to_value(model()).expect("serialized model");
    let air:serde_json::Value=serde_json::from_str(include_str!("../../../🌬️air-loop/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    written["air_system_designs"]=serde_json::json!([air["designs"][0]]);
    let unlisted = ["name", "version", "site", "ground_temperature", "run_period", "schedules"];
    let collections: BTreeSet<&str> = written.as_object().expect("model object").keys().map(String::as_str).filter(|key| !unlisted.contains(key)).collect();
    assert_eq!(collections, DECLARATION.iter().map(|row| row.collection).collect());
    assert_eq!(collections.len(), DECLARATION.len());
    for row in DECLARATION {
        let value = &written[row.collection];
        let entity = value.as_array().map_or(value, |entities| &entities[0]);
        let fields: BTreeSet<&str> = entity.as_object().expect("entity object").keys().map(String::as_str).filter(|key| !["id", "name"].contains(key)).collect();
        let listed: Vec<&str> = row.honoured.iter().chain(row.approximated).chain(row.ignored).copied().collect();
        assert_eq!(fields, listed.iter().copied().collect(), "{}", row.collection);
        assert_eq!(fields.len(), listed.len(), "{}", row.collection);
    }
}

#[test]
fn an_ignored_collection_honours_nothing_and_every_finding_names_a_declared_collection() {
    for row in DECLARATION.iter().filter(|row| row.level == CoverageLevel::Ignored) {
        assert!(row.honoured.is_empty() && row.approximated.is_empty(), "{}", row.collection);
    }
    for finding in fixture().findings {
        assert!(DECLARATION.iter().any(|row| row.collection == finding.collection), "{}", finding.collection);
    }
}

#[test]
fn a_model_without_unhonoured_content_has_no_findings() {
    let mut model = Model { zones: model().zones, ..Model::default() };
    model.zones.iter_mut().for_each(|zone| {
        zone.multiplier = 1;
        zone.part_of_total_floor_area = true;
    });
    assert_eq!(coverage_findings(&model), Vec::new());
}

#[test]
fn every_field_a_run_does_not_honour_is_reported_or_justified() {
    let fixture = fixture();
    let declared: BTreeSet<String> = DECLARATION.iter().flat_map(|row| row.approximated.iter().chain(row.ignored).map(move |field| format!("{}.{field}", row.collection))).collect();
    let probed: Vec<String> = fixture.probes.iter().map(|probe| probe.field.clone()).chain(fixture.without_effect.iter().map(|entry| entry.field.clone())).collect();
    assert_eq!(declared, probed.iter().cloned().collect());
    assert_eq!(declared.len(), probed.len());
    assert!(fixture.without_effect.iter().all(|entry| !entry.reason.is_empty()));
}

#[test]
fn each_probed_field_alone_raises_its_finding() {
    let fixture = fixture();
    let mut neutral = fixture.model.clone();
    for probe in &fixture.probes {
        if let Some(value) = &probe.neutral {
            set(&mut neutral, &probe.field, |_| value.clone());
        }
    }
    for probe in &fixture.probes {
        let (collection, key) = probe.field.split_once('.').expect("collection.field");
        if probe.neutral.is_some() {
            assert!(!reports(neutral.clone(), &probe.code), "{} is neutral", probe.field);
            let mut changed = neutral.clone();
            set(&mut changed, &probe.field, |index| fixture.model[collection][index][key].clone());
            assert!(reports(changed, &probe.code), "{}", probe.field);
        } else {
            let mut emptied = fixture.model.clone();
            emptied[collection] = if emptied[collection].is_array() { serde_json::Value::Array(Vec::new()) } else { serde_json::Value::Null };
            assert!(reports(fixture.model.clone(), &probe.code), "{}", probe.field);
            assert!(!reports(emptied, &probe.code), "{} without {collection}", probe.field);
        }
    }
}
