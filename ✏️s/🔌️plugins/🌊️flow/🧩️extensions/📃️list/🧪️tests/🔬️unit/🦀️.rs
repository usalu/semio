use super::*;
use flow_extension_sdk::evaluate_json;
use neural_engine::retirement::cold_effect;
use neural_engine::{ColdDictionaryBuilder, ColdOwner, ColdRetire, EvalError, OperatorJob, OperatorJobStep, OperatorPlanAdmission, OperatorPlanCursor, OperatorPlanStep, OperatorWorkFailure};
use semio_framework_pack_json as json;
use semio_framework_value::{DslValue, Number, RetainedCloneGrant, RetainedWorkPoll};
use semio_plugin::app::OriginalFixtureCaller;
use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

const STOCK: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 1 << 24, maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 30, maximum_release_bytes: 1 << 30, maximum_depth: 4096 };
const LIMIT: usize = 1 << 24;

fn value_of(source: &DslValue) -> Value {
    let atom = |schema: &str, atom: Atom| Value::Dictionary(Dictionary::with_schema(schema).insert("value", Value::Atom(atom)));
    match source {
        DslValue::Null => Value::null(),
        DslValue::Bool(value) => atom("boolean", Atom::Boolean(*value)),
        DslValue::Number(Number::UInt(value)) => atom("number", Atom::Decimal(*value as f64)),
        DslValue::Number(Number::Int(value)) => atom("number", Atom::Decimal(*value as f64)),
        DslValue::Number(Number::Float(value)) => atom("number", Atom::Decimal(*value)),
        DslValue::String(value) => atom("text", Atom::String(value.clone())),
        DslValue::Array(items) => Value::Dictionary(list_of(items.iter().map(value_of))),
        DslValue::Object(entries) => {
            let mut dictionary = ColdDictionaryBuilder::from_dictionary(Dictionary::with_schema("dictionary"));
            for (key, value) in entries {
                dictionary.insert(key.clone(), value_of(value));
            }
            Value::Dictionary(dictionary.finish())
        }
        DslValue::Bytes(_) => panic!("fixtures hold no bytes"),
    }
}

fn list_of(items: impl IntoIterator<Item = Value>) -> Dictionary {
    let mut list = ColdDictionaryBuilder::from_dictionary(Dictionary::with_schema("list"));
    for (index, item) in items.into_iter().enumerate() {
        list.insert(index.to_string(), item);
    }
    list.finish()
}

fn input_of(source: &json::Value) -> Dictionary {
    let DslValue::Object(entries) = json::to_dsl_value(source) else { panic!("an input is an object") };
    let mut input = ColdDictionaryBuilder::new();
    for (key, value) in &entries {
        input.insert(key.clone(), value_of(value));
    }
    input.finish()
}

#[derive(Debug, PartialEq)]
enum Plain {
    Null,
    Boolean(bool),
    Number(f64),
    Text(String),
    List(Vec<Plain>),
    Object(BTreeMap<String, Plain>),
}

fn plain_value(value: &Value) -> Plain {
    match value {
        Value::Atom(Atom::Null) => Plain::Null,
        Value::Atom(Atom::Boolean(value)) => Plain::Boolean(*value),
        Value::Atom(Atom::Integer(value)) => Plain::Number(*value as f64),
        Value::Atom(Atom::Decimal(value)) => Plain::Number(*value),
        Value::Atom(Atom::String(value)) => Plain::Text(value.clone()),
        Value::Dictionary(dictionary) => plain_dictionary(dictionary),
    }
}

fn plain_dictionary(dictionary: &Dictionary) -> Plain {
    match dictionary.schema() {
        Some("number" | "text" | "boolean") => plain_value(dictionary.get("value").expect("a scalar has a value")),
        Some("list") => Plain::List((0..dictionary.len() - 1).map(|index| plain_value(dictionary.get(&index.to_string()).expect("lists are contiguous"))).collect()),
        _ => Plain::Object(dictionary.iter().filter(|(key, _)| key.as_str() != "$schema").map(|(key, value)| (key.clone(), plain_value(value))).collect()),
    }
}

fn plain_json(value: &json::Value) -> Plain {
    fn plain(value: DslValue) -> Plain {
        match value {
            DslValue::Null => Plain::Null,
            DslValue::Bool(value) => Plain::Boolean(value),
            DslValue::Number(Number::UInt(value)) => Plain::Number(value as f64),
            DslValue::Number(Number::Int(value)) => Plain::Number(value as f64),
            DslValue::Number(Number::Float(value)) => Plain::Number(value),
            DslValue::String(value) => Plain::Text(value),
            DslValue::Array(items) => Plain::List(items.into_iter().map(plain).collect()),
            DslValue::Object(entries) => Plain::Object(entries.into_iter().map(|(key, value)| (key, plain(value))).collect()),
            DslValue::Bytes(_) => panic!("fixtures hold no bytes"),
        }
    }
    plain(json::to_dsl_value(value))
}

fn parse(text: &str) -> json::Value {
    json::parse(text, json::JsonMemberPolicy::Reject).unwrap()
}

fn cases() -> Vec<json::Value> {
    parse(include_str!("../🧫️fixtures/🔣️.json")).as_array().unwrap().to_vec()
}

fn text_of<'a>(value: &'a json::Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(json::Value::as_str)
}

fn with_defaults(registry: &Registry, operator: &str, mut input: Dictionary) -> Dictionary {
    for channel in &registry.operator_info(operator).unwrap().inputs {
        if let Some(default) = channel.default.as_ref().filter(|_| input.get(&channel.name).is_none()) {
            input = input.insert(channel.name.clone(), default.clone());
        }
    }
    input
}

fn admit(registry: &Registry, operator: &str, input: Dictionary) -> Result<Option<Box<dyn OperatorJob>>, String> {
    let mut input = Some(input);
    let mut cursor = OperatorPlanCursor::new();
    for _ in 0..LIMIT {
        let step = registry.dispatch_job(operator, &mut input, &mut cursor, STOCK).map_err(|error| {
            drop(input.take().map(ColdOwner::new));
            error.to_string()
        })?;
        match step {
            OperatorPlanStep::Working => {}
            OperatorPlanStep::Admitted(OperatorPlanAdmission::Job(job)) => return Ok(Some(job)),
            OperatorPlanStep::Admitted(OperatorPlanAdmission::Immediate(input)) => {
                drop(ColdOwner::new(input));
                return Ok(None);
            }
            _ => panic!("{operator} is pending"),
        }
    }
    panic!("{operator} never admitted a plan")
}

fn step(job: &mut dyn OperatorJob, caller: &mut OriginalFixtureCaller) -> Result<OperatorJobStep, String> {
    caller
        .host_turn(|cx| {
            Ok(job.step(cx).map(|(step, _)| step).map_err(|failure| match failure {
                OperatorWorkFailure::Evaluation { primary, .. } => primary.to_string(),
                original => format!("{original:?}"),
            }))
        })
        .unwrap()
}

fn close(job: &mut dyn OperatorJob) {
    for _ in 0..LIMIT {
        if job.terminal_is_empty() {
            return;
        }
        let poll = cold_effect(STOCK, |effect| job.close_step(effect)).unwrap();
        assert!(matches!(poll, RetainedWorkPoll::Complete(ref turn) if turn.result.is_ok()), "close refused");
    }
    panic!("the job kept owners")
}

struct Driven {
    output: Result<ColdOwner<Dictionary>, String>,
    steps: usize,
    longest: Duration,
}

fn drive(job: &mut dyn OperatorJob, caller: &mut OriginalFixtureCaller) -> Driven {
    let (mut steps, mut longest, mut before) = (0, Duration::ZERO, 0);
    loop {
        let started = Instant::now();
        let result = step(job, caller);
        longest = longest.max(started.elapsed());
        steps += 1;
        assert!(steps < LIMIT, "the job never finished");
        match result {
            Ok(OperatorJobStep::Working(progress)) => {
                assert!(progress.units_done >= before && progress.units_total > progress.units_done);
                before = progress.units_done;
            }
            Ok(OperatorJobStep::Done(output)) => return Driven { output: Ok(ColdOwner::new(output)), steps, longest },
            Ok(OperatorJobStep::Cancelled(_)) => panic!("cancelled without a request"),
            Err(failure) => return Driven { output: Err(failure), steps, longest },
        }
    }
}

fn check(case: &json::Value, output: Result<&Dictionary, String>) {
    let operator = text_of(case, "operator").unwrap();
    let input = json::to_string(case.get("input").unwrap());
    match (output, text_of(case, "error")) {
        (Ok(output), None) => assert_eq!(plain_dictionary(output), plain_json(case.get("output").unwrap()), "{operator} {input}"),
        (Err(failure), Some(expected)) => assert!(failure.contains(expected), "{operator} {input}: {failure} lacks {expected}"),
        (Ok(_), Some(expected)) => panic!("{operator} {input} succeeded instead of refusing with {expected}"),
        (Err(failure), None) => panic!("{operator} {input} refused: {failure}"),
    }
}

#[test]
fn shared_cases_hold_through_cold_dispatch() {
    let registry = ColdOwner::new(module_registry());
    for case in cases() {
        let operator = text_of(&case, "operator").unwrap();
        let output = registry.dispatch_cold(operator, with_defaults(&registry, operator, input_of(case.get("input").unwrap())));
        check(&case, output.as_deref().map_err(EvalError::to_string));
    }
}

#[test]
fn shared_cases_hold_through_the_retained_job() {
    let registry = ColdOwner::new(module_registry());
    let mut caller = OriginalFixtureCaller::admit().unwrap();
    let mut jobs = 0;
    for case in cases() {
        let operator = text_of(&case, "operator").unwrap();
        let mut job = match admit(&registry, operator, with_defaults(&registry, operator, input_of(case.get("input").unwrap()))) {
            Ok(Some(job)) => job,
            Ok(None) => continue,
            Err(failure) => {
                assert!(text_of(&case, "error").is_some(), "{operator} refused its plan: {failure}");
                continue;
            }
        };
        jobs += 1;
        let driven = drive(job.as_mut(), &mut caller);
        check(&case, driven.output.as_deref().map_err(|failure| failure.clone()));
        close(job.as_mut());
    }
    assert!(jobs > 100);
    caller.retire_host().unwrap();
}

#[test]
fn a_cancelled_job_reports_progress_and_releases_everything_at_every_stage() {
    let registry = ColdOwner::new(module_registry());
    let mut caller = OriginalFixtureCaller::admit().unwrap();
    let input = ColdOwner::new(Dictionary::new().insert("list", Value::Dictionary(list_of((0..5000).map(|index| value_of(&DslValue::Number(Number::Int(index))))))));
    for cutoff in [0, 1, 2, 3, 4, 5] {
        let mut job = admit(&registry, "list.reverse", (*input).clone()).unwrap().unwrap();
        for _ in 0..cutoff {
            assert!(matches!(step(job.as_mut(), &mut caller).unwrap(), OperatorJobStep::Working(_)));
        }
        let done = job.progress().units_done;
        job.cancel();
        assert!(matches!(step(job.as_mut(), &mut caller).unwrap(), OperatorJobStep::Cancelled(progress) if progress.units_done == done));
        close(job.as_mut());
    }
    caller.retire_host().unwrap();
}

#[test]
fn every_operator_is_covered_translated_iconed_typed_and_uniquely_named() {
    let registry = ColdOwner::new(module_registry());
    let translations = parse(include_str!("../../🌐️translations/🔣️.json"));
    let cases = cases();
    let generic = ["*", "value", "replacement", "item"];
    let mut ids = BTreeSet::new();
    for info in registry.operator_infos() {
        ids.insert(info.id.clone());
        let of_operator = |refusal: bool| cases.iter().filter(|case| text_of(case, "operator") == Some(&info.id) && case.get("error").is_some() == refusal).count();
        assert!(of_operator(false) >= 2, "{} lacks a normal and an edge case", info.id);
        assert!(of_operator(true) >= 1 || ["list.empty", "list.pack"].contains(&info.id.as_str()), "{} lacks a refusal", info.id);
        assert!(info.icon.starts_with("emoji:") && !info.group.is_empty() && info.abbreviation.chars().count() <= 4, "{}", info.id);
        assert!(!info.summary.is_empty() && info.summary.chars().count() <= 80, "{}", info.id);
        let translation = translations.get(&info.id).unwrap_or_else(|| panic!("{} is not translated", info.id));
        let translated = |entry: Option<&json::Value>, what: &str| {
            for language in ["en", "de"] {
                let text = entry.and_then(|entry| text_of(entry, language)).unwrap_or_else(|| panic!("{} lacks {what} in {language}", info.id));
                assert!(!text.is_empty() && text != info.id, "{} {what}", info.id);
            }
        };
        translated(translation.get("name"), "name");
        translated(translation.get("summary"), "summary");
        for channels in [&info.inputs, &info.outputs] {
            let mut names = [BTreeSet::new(), BTreeSet::new(), BTreeSet::new(), BTreeSet::new()];
            for channel in channels {
                translated(translation.get("channels").and_then(|entry| entry.get(&channel.name)), &channel.name);
                assert!(!channel.value_types.is_empty() || generic.contains(&channel.name.as_str()) || channel.name.parse::<usize>().is_ok() || info.id == "list.get", "{} {} has no value type", info.id, channel.name);
                assert!(channel.code.chars().count() <= 2 && channel.abbreviation.chars().count() <= 4, "{} {}", info.id, channel.name);
                for (seen, name) in names.iter_mut().zip([&channel.code, &channel.abbreviation, &channel.name, &channel.full_name]) {
                    assert!(seen.insert(name.clone()), "{} repeats {name}", info.id);
                }
            }
        }
        assert!(info.outputs.iter().all(|output| info.inputs.iter().all(|input| input.name != output.name) || info.id == "list.get"), "{} reuses an input name", info.id);
    }
    assert_eq!(ids.len(), 46);
    assert_eq!(translations.as_object().unwrap().iter().count(), ids.len() + templates().len());
    for template in templates() {
        assert!(translations.get(&template.id).is_some_and(|translation| ["name", "summary"].iter().all(|key| translation.get(key).is_some_and(|text| ["en", "de"].iter().all(|language| text_of(text, language).is_some())))), "{}", template.id);
        assert!(template.tree.neurons.iter().all(|neuron| ids.contains(&neuron.kind)), "{}", template.id);
        template.tree.retire_cold();
    }
    assert!(displays().iter().all(|display| display.operator.as_ref().is_none_or(|operator| ids.contains(operator))));
    assert!(cases.iter().all(|case| ids.contains(text_of(case, "operator").unwrap())));
}

#[test]
fn heterogeneous_list_input_is_rejected() {
    let registry = ColdOwner::new(module_registry());
    let input = input_of(&parse(r#"{"list":[1,"x"]}"#));
    assert!(matches!(registry.dispatch_cold("list.size", input), Err(EvalError::HeterogeneousList(_))));
}

#[test]
fn manifest_and_json_evaluation_serve_the_catalogue() {
    let registry = ColdOwner::new(module_registry());
    let manifest = extension_manifest_json();
    assert!(manifest.contains("list.groupBy") && manifest.contains("list.get"));
    let out = evaluate_json(&registry, "list.size", r#"{"list":{"$schema":"list","0":{"$schema":"number","value":1}}}"#);
    assert!(out.contains("\"count\""));
}

fn scattered(size: usize) -> Dictionary {
    list_of((0..size).map(|index| value_of(&DslValue::Number(Number::Int((index * 7919 % 1009) as i64)))))
}

fn timed_input(operator: &str, size: usize) -> Dictionary {
    let generated = size.min(neural_engine::registry::MAXIMUM_MAPPED_ITEMS);
    let list = || Value::Dictionary(scattered(size));
    let mut input = ColdDictionaryBuilder::new();
    let number = |value: usize| value_of(&DslValue::Number(Number::Int(value as i64)));
    match operator {
        "list.range" | "list.series" | "list.repeat" => input.insert("count".into(), number(generated)),
        "list.create" => input.insert("items".into(), Value::Dictionary(scattered(size))),
        "list.concatenate" | "list.interleave" => input.insert("lists".into(), Value::Dictionary(list_of([Value::Dictionary(scattered(size / 2)), Value::Dictionary(scattered(size / 2))]))),
        "list.cross" => {
            input.insert("list".into(), Value::Dictionary(scattered(generated / 10)));
            input.insert("other".into(), Value::Dictionary(scattered(10)));
        }
        "list.flatten" | "list.transpose" => input.insert("list".into(), Value::Dictionary(list_of((0..size / 100).map(|_| Value::Dictionary(scattered(100)))))),
        "list.unzip" => input.insert("list".into(), Value::Dictionary(list_of((0..size).map(|index| Value::Dictionary(list_of([number(index), number(index)])))))),
        "list.pack" => input.insert("*".into(), list()),
        _ => {
            input.insert("list".into(), list());
            if ["list.union", "list.intersection", "list.difference", "list.zip", "list.weave"].contains(&operator) {
                input.insert("other".into(), list());
            }
            if ["list.sortBy", "list.groupBy"].contains(&operator) {
                input.insert("keys".into(), list());
            }
            if operator == "list.partition" {
                input.insert("mask".into(), Value::Dictionary(list_of((0..size).map(|index| value_of(&DslValue::Bool(index % 2 == 0))))));
            }
        }
    }
    input.finish()
}

#[test]
fn operators_stay_responsive_on_long_lists() {
    let registry = ColdOwner::new(module_registry());
    let mut ids: Vec<String> = registry.operator_infos().map(|info| info.id.clone()).collect();
    ids.sort();
    println!("TIMING operator | size | total ms | steps | longest step ms");
    for size in [1_000, 100_000] {
        for id in &ids {
            let input = ColdOwner::new(with_defaults(&registry, id, timed_input(id, size)));
            let operator = &registry.operator(id).unwrap().implementations[0].operator;
            let started = Instant::now();
            let output = operator.evaluate(&input).map(ColdOwner::new).unwrap_or_else(|error| panic!("{id} {size}: {error}"));
            let total = started.elapsed();
            drop(output);
            let mut caller = OriginalFixtureCaller::admit().unwrap();
            let (steps, longest) = match admit(&registry, id, (*input).clone()).unwrap() {
                Some(mut job) => {
                    let driven = drive(job.as_mut(), &mut caller);
                    driven.output.unwrap_or_else(|failure| panic!("{id} {size}: {failure}"));
                    close(job.as_mut());
                    (driven.steps, driven.longest)
                }
                None => (1, total),
            };
            caller.retire_host().unwrap();
            println!("TIMING {id} | {size} | {:.3} | {steps} | {:.3}", total.as_secs_f64() * 1e3, longest.as_secs_f64() * 1e3);
        }
    }
}
