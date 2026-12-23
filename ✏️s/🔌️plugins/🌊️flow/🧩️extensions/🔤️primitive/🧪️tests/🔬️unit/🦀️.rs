//! 🔬️ Runs the shared cases through the registry and checks that every operator is complete.
//! @see ../🧫️fixtures/🔣️.json

use super::*;
use flow_extension_sdk::evaluate_json;
use neural_engine::{inject_channel_defaults, ColdOwner, Dictionary, OperatorInfo};
use semio_framework_pack_json::{JsonMemberPolicy, Value as Json};
use std::collections::HashSet;

const CASES: &str = include_str!("../🧫️fixtures/🔣️.json");
const TRANSLATIONS: &str = include_str!("../../🌐️translations/🔣️.json");

fn registry() -> ColdOwner<Registry> {
    ColdOwner::new(module_registry())
}

fn parse(json: &str) -> Json {
    semio_framework_pack_json::parse(json, JsonMemberPolicy::Reject).unwrap()
}

fn cases() -> Vec<Json> {
    parse(CASES).as_array().unwrap().to_vec()
}

fn close(actual: &Json, expected: &Json) -> bool {
    match (actual.as_f64(), expected.as_f64()) {
        (Some(actual), Some(expected)) => (actual - expected).abs() <= 1e-9 * expected.abs().max(1.0),
        _ => match (actual.as_object(), expected.as_object()) {
            (Some(actual_fields), Some(expected_fields)) => actual_fields.len() == expected_fields.len() && expected_fields.iter().all(|(key, value)| actual.get(key).is_some_and(|found| close(found, value))),
            _ => actual == expected,
        },
    }
}

#[test]
fn every_shared_case_is_met() {
    let registry = registry();
    let mut failures = Vec::new();
    for case in cases() {
        let operator = case.get("operator").and_then(Json::as_str).unwrap();
        let input: Dictionary = semio_framework_pack_json::from_json_str(&semio_framework_pack_json::to_string(case.get("input").unwrap()), JsonMemberPolicy::Reject).unwrap();
        let input = ColdOwner::new(inject_channel_defaults(input, registry.operator_info(operator).unwrap()));
        let written = semio_framework_pack_json::to_string(case.get("input").unwrap());
        match (registry.dispatch_cold(operator, input.into_inner()), case.get("refusal").and_then(Json::as_str)) {
            (Ok(output), None) => {
                let actual = parse(&semio_framework_pack_json::to_json_string(&*output));
                if !close(&actual, case.get("output").unwrap()) { failures.push(format!("{operator} {written}: got {}", semio_framework_pack_json::to_string(&actual))); }
            }
            (Err(refusal), Some(expected)) if refusal.to_string() == expected => {}
            (Err(refusal), _) => failures.push(format!("{operator} {written}: refused with {refusal}")),
            (Ok(_), Some(expected)) => failures.push(format!("{operator} {written}: expected refusal {expected}")),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

fn operators(registry: &Registry) -> Vec<OperatorInfo> {
    registry.operator_infos().cloned().collect()
}

#[test]
fn every_operator_has_cases_and_a_refusal() {
    let cases = cases();
    for info in operators(&registry()) {
        let of_operator: Vec<&Json> = cases.iter().filter(|case| case.get("operator").and_then(Json::as_str) == Some(info.id.as_str())).collect();
        assert!(!of_operator.is_empty(), "{} has no case", info.id);
        if info.id != "primitive.empty" && info.id != "primitive.typeOf" {
            assert!(of_operator.len() >= 3 && of_operator.iter().any(|case| case.get("refusal").is_some()), "{} lacks cases", info.id);
        }
    }
}

#[test]
fn every_operator_is_described() {
    let mut names = HashSet::new();
    let mut icons = HashSet::new();
    for info in operators(&registry()) {
        assert!(names.insert(info.name.clone()), "{} repeats a name", info.id);
        assert!(icons.insert(info.icon.clone()), "{} repeats an icon", info.id);
        assert!(info.icon.starts_with("emoji:") && !info.group.is_empty() && info.summary.chars().count() <= 80, "{}", info.id);
        assert!(info.abbreviation.chars().count() <= 4, "{} abbreviation", info.id);
        for channels in [&info.inputs, &info.outputs] {
            let mut seen = HashSet::new();
            for channel in channels.iter() {
                assert!(channel.code.chars().count() <= 2 && channel.abbreviation.chars().count() <= 4, "{} {}", info.id, channel.name);
                for (kind, label) in [("code", &channel.code), ("abbreviation", &channel.abbreviation), ("name", &channel.name), ("fullName", &channel.full_name)] {
                    assert!(seen.insert((kind, label.clone())), "{} repeats {kind} {label}", info.id);
                }
                assert!(channel.name == "*" || channel.name == "input" || !channel.value_types.is_empty(), "{} {} has no value type", info.id, channel.name);
            }
        }
        for input in &info.inputs {
            assert!(input.name == "*" || input.default.is_some(), "{} {} has no default", info.id, input.name);
            assert!(info.outputs.iter().all(|output| output.name != input.name || input.name == "*"), "{} {}", info.id, input.name);
        }
    }
}

#[test]
fn every_text_is_translated() {
    let translations = parse(TRANSLATIONS);
    let infos = operators(&registry());
    assert_eq!(translations.as_object().unwrap().len(), infos.len());
    for info in infos {
        let entry = translations.get(&info.id).unwrap_or_else(|| panic!("{} is not translated", info.id));
        let channels = entry.get("channels").and_then(Json::as_object).unwrap();
        let declared: HashSet<&str> = info.inputs.iter().chain(&info.outputs).map(|channel| channel.name.as_str()).collect();
        assert_eq!(channels.len(), declared.len(), "{}", info.id);
        let texts = [entry.get("name"), entry.get("summary")].into_iter().chain(declared.iter().map(|name| entry.get("channels").and_then(|channels| channels.get(name))));
        for text in texts {
            for language in ["en", "de"] {
                let written = text.and_then(|text| text.get(language)).and_then(Json::as_str).unwrap_or_default();
                assert!(!written.is_empty() && written != info.id, "{} lacks {language}", info.id);
            }
        }
        assert_eq!(entry.get("summary").and_then(|summary| summary.get("en")).and_then(Json::as_str), Some(info.summary.as_str()), "{}", info.id);
    }
}

#[test]
fn a_fresh_node_evaluates_from_its_defaults() {
    let registry = registry();
    for info in operators(&registry) {
        if info.id == "primitive.variable" { continue; }
        let input = ColdOwner::new(inject_channel_defaults(Dictionary::new(), &info));
        let output = registry.dispatch_cold(&info.id, input.into_inner());
        assert!(output.is_ok(), "{}: {:?}", info.id, output.err());
    }
}

#[test]
fn the_shared_value_schemas_are_registered() {
    let registry = registry();
    for schema in ["number", "text", "boolean", "image", "list", "dictionary", "empty", "color", "date", "dateTime", "duration", "quantity"] {
        assert!(registry.schema(schema).is_some(), "{schema}");
    }
}

#[test]
fn the_manifest_and_json_evaluation_carry_the_operators() {
    let manifest = extension_manifest_json();
    assert!(manifest.contains("\"schemas\"") && manifest.contains("primitive.number") && manifest.contains("primitive.convertUnit"));
    let output = parse(&evaluate_json(&registry(), "primitive.text", "{\"value\":\"hi\"}"));
    assert_eq!(output.get("text").and_then(|text| text.get("value")).and_then(Json::as_str), Some("hi"));
}

#[test]
fn no_operator_answers_inside_the_turn_that_asked() {
    let registry = neural_engine::ColdOwner::new(module_registry());
    assert_eq!(neural_engine::immediate_operators(&registry), Vec::<String>::new());
}

#[path = "../../../🧪️tests/🚚️job-driver/🦀️.rs"]
mod job_driver;

#[test]
fn every_shared_case_is_the_same_direct_and_retained() {
    let registry = registry();
    let mut caller = semio_plugin::app::OriginalFixtureCaller::admit().unwrap();
    for case in cases() {
        let operator = case.get("operator").and_then(Json::as_str).unwrap();
        let written = semio_framework_pack_json::to_string(case.get("input").unwrap());
        job_driver::assert_direct_equals_retained(&registry, &mut caller, operator, || {
            let input: Dictionary = semio_framework_pack_json::from_json_str(&written, JsonMemberPolicy::Reject).unwrap();
            let input = ColdOwner::new(inject_channel_defaults(input, registry.operator_info(operator).unwrap()));
            input.into_inner()
        });
    }
    caller.retire_host().unwrap();
}
