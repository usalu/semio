//! 🔬️ Shared fixture laws for the logic registry, its catalogue metadata and its retained scans.

use super::*;
use flow_extension_sdk::evaluate_json;
use neural_engine::{ColdOwner, ColdRetire, OperatorJob, OperatorJobStep, OperatorPlanAdmission, OperatorPlanCursor, OperatorPlanStep};
use semio_framework_job::{close_original_source_effect_step, Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_pack_json::{self as json, Value as Json};
use semio_framework_value::{FromValue, RetainedCloneGrant as Grant, RetirementDemand, ToValue};
use std::collections::BTreeSet;

const STOCK: Grant = Grant { maximum_items: 32768, maximum_copy_bytes: 128 << 20, maximum_capacity_bytes: 256 << 20, maximum_release_bytes: 512 << 20, maximum_depth: 4096 };
const TURN: Grant = Grant { maximum_items: 1, maximum_copy_bytes: 4096, ..STOCK };
const LIMIT: usize = 65_536;
const FUEL: u64 = 4096;
const SCANS: [&str; 7] = ["logic.equal", "logic.notEqual", "logic.all", "logic.any", "logic.none", "logic.countTrue", "logic.firstTrue"];
const ANY_SCHEMA: [&str; 8] = ["a", "b", "value", "whenTrue", "whenFalse", "default", "fallback", "result"];

fn parse(source: &str) -> Json {
    json::parse(source, json::JsonMemberPolicy::Reject).unwrap()
}

fn fixture() -> Vec<Json> {
    parse(include_str!("../🧫️fixtures/🔣️.json")).as_array().unwrap().clone()
}

fn translations() -> Json {
    parse(include_str!("../../🌐️translations/🔣️.json"))
}

fn operators() -> Vec<Json> {
    parse(&extension_manifest_json()).get("contributes").unwrap().get("operators").unwrap().as_array().unwrap().clone()
}

fn string<'a>(value: &'a Json, key: &str) -> &'a str {
    value.get(key).and_then(Json::as_str).unwrap_or_else(|| panic!("{key} is missing"))
}

fn dictionary(row: &Json) -> Dictionary {
    Dictionary::from_value(json::to_dsl_value(row.get("input").unwrap())).unwrap()
}

fn assert_same(actual: &Json, expected: &Json, case: &str) {
    if let Some(expected) = expected.as_object() {
        let actual = actual.as_object().unwrap_or_else(|| panic!("{case}: expected an object"));
        assert_eq!(actual.len(), expected.len(), "{case}");
        for (key, value) in expected.iter() {
            assert_same(actual.get(key).unwrap_or_else(|| panic!("{case}: {key} is missing")), value, case);
        }
    } else if let Some(expected) = expected.as_f64() {
        assert_eq!(actual.as_f64(), Some(expected), "{case}");
    } else {
        assert_eq!(actual, expected, "{case}");
    }
}

#[test]
fn every_shared_case_matches_through_the_registry() {
    let registry = ColdOwner::new(module_registry());
    for row in fixture() {
        let (case, operator) = (string(&row, "id"), string(&row, "operator"));
        let info = &registry.operator(operator).unwrap_or_else(|| panic!("{case}: unknown operator")).info;
        let input = neural_engine::inject_channel_defaults(dictionary(&row), info);
        match registry.dispatch_cold(operator, input) {
            Ok(output) => assert_same(&json::from_dsl_value(&output.to_value()), row.get("output").unwrap_or_else(|| panic!("{case}: unexpected output")), case),
            Err(error) => assert_eq!(Some(error.to_string().as_str()), row.get("refusal").and_then(Json::as_str), "{case}"),
        }
    }
}

#[test]
fn every_operator_has_cases_translations_an_icon_value_types_and_unique_names() {
    let (rows, translations, operators) = (fixture(), translations(), operators());
    let registered: BTreeSet<&str> = operators.iter().map(|operator| string(operator, "id")).collect();
    assert_eq!(registered, rows.iter().map(|row| string(row, "operator")).collect());
    assert_eq!(registered, translations.as_object().unwrap().iter().map(|(id, _)| id).filter(|id| !id.contains(".template.")).collect());
    for template in templates() {
        assert!(["name", "summary"].iter().all(|key| translations.get(&template.id).and_then(|entry| entry.get(key)).is_some_and(|text| ["en", "de"].iter().all(|language| text.get(language).and_then(Json::as_str).is_some()))), "{}", template.id);
        assert!(template.tree.neurons.iter().all(|neuron| registered.contains(neuron.kind.as_str())), "{}", template.id);
        template.tree.retire_cold();
    }
    let mut icons = BTreeSet::new();
    for operator in &operators {
        let id = string(operator, "id");
        assert!(icons.insert(string(operator, "icon")), "{id}: icon is taken");
        assert!(string(operator, "icon").starts_with("emoji:"), "{id}");
        assert!(string(operator, "summary").chars().count() <= 80, "{id}");
        let entry = translations.get(id).unwrap();
        let mut texts = vec![entry.get("name").unwrap(), entry.get("summary").unwrap(), entry.get("group").unwrap()];
        let mut channels = BTreeSet::new();
        for side in ["inputs", "outputs"] {
            let specs = operator.get(side).unwrap().as_array().unwrap();
            for key in ["code", "abbreviation", "name", "fullName"] {
                assert_eq!(specs.iter().map(|spec| string(spec, key)).collect::<BTreeSet<_>>().len(), specs.len(), "{id}: {side} repeat a {key}");
            }
            for spec in specs {
                let name = string(spec, "name");
                assert!(channels.insert(name), "{id}: {name} is both input and output");
                assert!(string(spec, "code").chars().count() <= 2 && string(spec, "abbreviation").chars().count() <= 4, "{id}.{name}");
                assert!(ANY_SCHEMA.contains(&name) || !spec.get("valueTypes").unwrap().as_array().unwrap().is_empty(), "{id}.{name} has no value type");
            }
        }
        if operator.get("variadicInput").is_some_and(|variadic| variadic.as_object().is_some()) {
            channels.insert(SLOTS);
        }
        let translated = entry.get("channels").unwrap().as_object().unwrap();
        assert_eq!(translated.iter().map(|(name, _)| name).collect::<BTreeSet<_>>(), channels, "{id}");
        texts.extend(translated.iter().map(|(_, text)| text));
        for text in texts {
            for language in ["en", "de"] {
                let text = string(text, language);
                assert!(!text.is_empty() && text != id, "{id}: {language}");
            }
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn evaluate_json_greater() {
    let json_number = |value: f64| json::object([("$schema".to_string(), Json::from("number")), ("value".to_string(), Json::from(value))]);
    let input = json::to_string(&json::object([("a".to_string(), json_number(5.0)), ("b".to_string(), json_number(2.0))]));
    let out = parse(&evaluate_json(&ColdOwner::new(module_registry()), "logic.greater", &input));
    assert_eq!(out.get("boolean").and_then(|value| value.get("value")).and_then(Json::as_bool), Some(true));
}

fn caller() -> OriginalJobFixtureCaller {
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(71), Generation(3), STOCK, || Some(1000), 500_000, 8_000_000);
    caller.retain_dispatch().expect("Logic retains its initiating dispatch across original turns");
    caller
}

fn admit(registry: &Registry, row: &Json) -> Box<dyn OperatorJob> {
    let name = string(row, "operator");
    let info = &registry.operator(name).unwrap().info;
    let mut input = Some(neural_engine::inject_channel_defaults(dictionary(row), info));
    let mut plan = OperatorPlanCursor::new();
    for _ in 0..LIMIT {
        match registry.dispatch_job(name, &mut input, &mut plan, STOCK).unwrap() {
            OperatorPlanStep::Working => {}
            OperatorPlanStep::Admitted(OperatorPlanAdmission::Job(job)) => return job,
            _ => panic!("{name} must admit a retained job"),
        }
    }
    panic!("{name} never admitted its plan")
}

fn close(job: &mut dyn OperatorJob, caller: &mut OriginalJobFixtureCaller) {
    for _ in 0..LIMIT {
        if job.terminal_is_empty() {
            return;
        }
        let copy_bytes = job.next_close_copy_byte_demand().unwrap();
        let grant = Grant { maximum_copy_bytes: TURN.maximum_copy_bytes.max(copy_bytes), ..TURN };
        let demand = RetirementDemand { copy_bytes, capacity_bytes: job.next_close_capacity_byte_demand(grant.maximum_copy_bytes).unwrap(), release_bytes: job.next_close_release_byte_demand().unwrap(), depth: job.next_close_depth_demand().unwrap() };
        caller.refreshed_turn(grant, |cx| cx.with_original_retirement(|cx| close_original_source_effect_step(cx, demand, |effect| job.close_step(effect)).map(|_| ()))).unwrap();
    }
    panic!("logic job retained custody after cancellation or completion")
}

fn poll(job: &mut dyn OperatorJob, caller: &mut OriginalJobFixtureCaller) -> Result<OperatorJobStep, String> {
    let copy_bytes = job.next_step_copy_byte_demand().unwrap();
    let grant = Grant { maximum_copy_bytes: TURN.maximum_copy_bytes.max(copy_bytes), ..TURN };
    let mut polled = None;
    caller
        .refreshed_turn(grant, |cx| {
            cx.with_original_retirement(|cx| {
                cx.with_original_work_loan(FUEL, 1500, |cx| {
                    polled = Some(match job.step(cx) {
                        Ok((step, receipt)) => {
                            assert!(receipt.fits(grant));
                            Ok(step)
                        }
                        Err(neural_engine::OperatorWorkFailure::Evaluation { primary, .. }) => Err(primary.to_string()),
                        Err(_) => panic!("the original turn failed"),
                    });
                    Ok(())
                })
            })
        })
        .unwrap();
    polled.expect("the original work loan polled the logic job")
}

#[test]
fn retained_scans_match_the_shared_cases_one_entry_per_turn() {
    let registry = ColdOwner::new(module_registry());
    for row in fixture().iter().filter(|row| SCANS.contains(&string(row, "operator"))) {
        let case = string(row, "id");
        let mut caller = caller();
        let mut job = admit(&registry, row);
        let mut done = 0;
        let answer = (0..LIMIT)
            .find_map(|_| match poll(job.as_mut(), &mut caller) {
                Ok(OperatorJobStep::Working(progress)) => {
                    assert!(progress.units_done >= done && progress.units_total > progress.units_done, "{case}");
                    done = progress.units_done;
                    None
                }
                Ok(OperatorJobStep::Done(output)) => Some(Ok(ColdOwner::new(output))),
                Ok(OperatorJobStep::Cancelled(_)) => panic!("{case}: cancelled without a request"),
                Err(refusal) => Some(Err(refusal)),
            })
            .unwrap_or_else(|| panic!("{case}: never finished"));
        close(job.as_mut(), &mut caller);
        match answer {
            Ok(output) => assert_same(&json::from_dsl_value(&output.to_value()), row.get("output").unwrap(), case),
            Err(refusal) => assert_eq!(Some(refusal.as_str()), row.get("refusal").and_then(Json::as_str), "{case}"),
        }
        let stock = caller.stock();
        caller.retire(stock);
    }
}

#[test]
fn a_cancelled_scan_releases_everything() {
    let registry = ColdOwner::new(module_registry());
    let rows = fixture();
    let row = rows.iter().find(|row| string(row, "id") == "countTrueSome").unwrap();
    let mut caller = caller();
    let mut job = admit(&registry, row);
    for _ in 0..5 {
        assert!(matches!(poll(job.as_mut(), &mut caller), Ok(OperatorJobStep::Working(_))));
    }
    job.cancel();
    assert!(matches!(poll(job.as_mut(), &mut caller), Ok(OperatorJobStep::Cancelled(_))));
    close(job.as_mut(), &mut caller);
    drop(job);
    let stock = caller.stock();
    caller.retire(stock);
}

#[test]
fn no_operator_answers_inside_the_turn_that_asked() {
    let registry = neural_engine::ColdOwner::new(module_registry());
    assert_eq!(neural_engine::immediate_operators(&registry), Vec::<String>::new());
}
