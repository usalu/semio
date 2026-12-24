use super::*;
use flow_extension_sdk::{evaluate_json, flow_extension_topic};
use neural_engine::{Atom, ColdOwner, Dictionary, Value};
use semio_framework_pack_json::{JsonMemberPolicy, Value as Json};
use std::collections::{BTreeSet, HashMap};

type Outputs = HashMap<String, ColdOwner<Dictionary>>;

fn parse(text: &str) -> Json {
    semio_framework_pack_json::parse(text, JsonMemberPolicy::Reject).unwrap()
}

fn fixtures() -> Vec<Json> {
    parse(include_str!("../🧫️fixtures/🔣️.json")).get("cases").and_then(Json::as_array).unwrap().clone()
}

fn text_at<'a>(value: &'a Json, key: &str) -> &'a str {
    value.get(key).and_then(Json::as_str).unwrap_or_else(|| panic!("missing text {key}"))
}

fn entries(value: Option<&Json>) -> Vec<(&str, &Json)> {
    value.and_then(Json::as_object).map(|object| object.iter().collect()).unwrap_or_default()
}

fn typed(schema: &str, value: Atom) -> Value {
    Value::Dictionary(Dictionary::with_schema(schema).insert("value", Value::Atom(value)))
}

fn listed(items: impl Iterator<Item = Value>) -> Value {
    Value::Dictionary(items.enumerate().fold(Dictionary::with_schema("list"), |list, (index, item)| list.insert(index.to_string(), item)))
}

/// 🧱️ A fixture value written as a record: atoms stay bare.
fn raw(value: &Json) -> Value {
    match value {
        Json::Null => Value::Atom(Atom::Null),
        Json::Bool(value) => Value::Atom(Atom::Boolean(*value)),
        Json::Number(value) => Value::Atom(Atom::Decimal(value.as_f64())),
        Json::String(value) => Value::Atom(Atom::String(value.clone())),
        Json::Array(items) => listed(items.iter().map(raw)),
        Json::Object(object) => Value::Dictionary(object.iter().fold(Dictionary::new(), |dictionary, (key, value)| dictionary.insert(key, raw(value)))),
    }
}

/// 🔌️ A fixture value as it arrives on a wire: scalars are wrapped, references take an earlier output.
fn wired(value: &Json, outputs: &Outputs) -> Value {
    match value {
        Json::Bool(value) => typed("boolean", Atom::Boolean(*value)),
        Json::Number(value) => typed("number", Atom::Decimal(value.as_f64())),
        Json::String(value) => typed("text", Atom::String(value.clone())),
        Json::Array(items) => listed(items.iter().map(|item| wired(item, outputs))),
        Json::Object(_) => match value.get("$ref").and_then(Json::as_str) {
            Some(reference) => {
                let (alias, channel) = reference.split_once('.').unwrap();
                outputs[alias].get(channel).unwrap_or_else(|| panic!("no output {reference}")).clone()
            }
            None => raw(value),
        },
        Json::Null => Value::Atom(Atom::Null),
    }
}

fn input_of(case: &Json, outputs: &Outputs) -> Dictionary {
    entries(case.get("input")).into_iter().fold(Dictionary::new(), |input, (key, value)| input.insert(key, wired(value, outputs)))
}

/// 💉️ The declared defaults of the unconnected inputs, filled in as the evaluator does before it asks an operator.
fn with_defaults(registry: &Registry, operator: &str, input: Dictionary) -> Dictionary {
    registry.operator_info(operator).unwrap().inputs.iter().fold(input, |input, channel| match channel.default.as_ref().filter(|_| input.get(&channel.name).is_none()) {
        Some(default) => input.insert(channel.name.clone(), default.clone()),
        None => input,
    })
}

fn lookup<'a>(output: &'a Dictionary, path: &str) -> Option<&'a Value> {
    let mut segments = path.split('.');
    let first = output.get(segments.next()?)?;
    segments.try_fold(first, |value, segment| value.as_dictionary()?.get(segment))
}

fn assert_expected(name: &str, output: &Dictionary, path: &str, expected: &Json) {
    let actual = lookup(output, path).filter(|value| !value.is_null()).map(|value| value.as_atom().unwrap_or_else(|| panic!("{name}: {path} is not an atom")));
    match expected {
        Json::Null => assert!(lookup(output, path).is_none_or(Value::is_null), "{name}: {path} should be absent"),
        Json::Bool(expected) => assert_eq!(actual.and_then(Atom::as_bool), Some(*expected), "{name}: {path}"),
        Json::String(expected) => assert_eq!(actual.and_then(Atom::as_str), Some(expected.as_str()), "{name}: {path}"),
        Json::Number(expected) => {
            let actual = actual.and_then(Atom::as_f64).unwrap_or_else(|| panic!("{name}: {path} is missing"));
            assert!((actual - expected.as_f64()).abs() <= 1e-6 * expected.as_f64().abs().max(1.0), "{name}: {path} is {actual}");
        }
        _ => panic!("{name}: unsupported expectation"),
    }
}

#[semio_framework_async_macros::async_test]
async fn shared_cases_hold() {
    let registry = ColdOwner::new(module_registry());
    for case in fixtures() {
        let name = text_at(&case, "name");
        let mut outputs = Outputs::new();
        for step in case.get("steps").and_then(Json::as_array).into_iter().flatten() {
            let operator = text_at(step, "operator");
            let output = registry.dispatch_cold(operator, with_defaults(&registry, operator, input_of(step, &outputs))).unwrap_or_else(|error| panic!("{name}: {error}"));
            outputs.insert(text_at(step, "as").to_string(), output);
        }
        let operator = text_at(&case, "operator");
        let result = registry.dispatch_cold(operator, with_defaults(&registry, operator, input_of(&case, &outputs)));
        match case.get("refusal").and_then(Json::as_str) {
            Some(refusal) => assert_eq!(result.map(|_| ()).map_err(|error| error.to_string()), Err(format!("invalid input: {refusal}")), "{name}"),
            None => {
                let output = result.unwrap_or_else(|error| panic!("{name}: {error}"));
                for (path, expected) in entries(case.get("expect")) {
                    assert_expected(name, &output, path, expected);
                }
            }
        }
    }
}

fn assert_unique<'a>(operator: &str, what: &str, values: impl Iterator<Item = &'a str>) {
    let values: Vec<&str> = values.collect();
    assert_eq!(values.iter().collect::<BTreeSet<_>>().len(), values.len(), "{operator}: {what} repeat in {values:?}");
}

fn assert_translated(entry: Option<&Json>, id: &str) {
    for language in ["en", "de"] {
        let text = entry.and_then(|entry| entry.get(language)).and_then(Json::as_str).unwrap_or("");
        assert!(!text.is_empty() && text != id, "{id}: {language} is missing");
    }
}

#[semio_framework_async_macros::async_test]
async fn every_operator_is_complete() {
    let registry = ColdOwner::new(module_registry());
    let translations = parse(include_str!("../../🌐️translations/🔣️.json"));
    let cases = fixtures();
    for info in registry.operator_infos() {
        let id = info.id.as_str();
        let own: Vec<&Json> = cases.iter().filter(|case| text_at(case, "operator") == id).collect();
        assert!(own.len() >= 3, "{id}: needs a normal, an edge and a refusal case");
        assert!(info.group == ["Schemas"] || own.iter().any(|case| case.get("refusal").is_some()), "{id}: no refusal case");
        assert!(info.icon.starts_with("emoji:"), "{id}: icon");
        let entry = translations.get(id);
        assert_translated(entry.and_then(|entry| entry.get("name")), id);
        assert_translated(entry.and_then(|entry| entry.get("summary")), id);
        for side in [&info.inputs, &info.outputs] {
            for channel in side {
                assert_translated(entry.and_then(|entry| entry.get("channels")).and_then(|channels| channels.get(&channel.name)), &format!("{id}.{}", channel.name));
                assert!(!channel.value_types.is_empty(), "{id}.{}: value types", channel.name);
            }
            if info.group != ["Schemas"] {
                assert_unique(id, "codes", side.iter().map(|channel| channel.code.as_str()));
                assert_unique(id, "abbreviations", side.iter().map(|channel| channel.abbreviation.as_str()));
                assert_unique(id, "names", side.iter().map(|channel| channel.full_name.as_str()));
                assert!(side.iter().all(|channel| channel.code.len() <= 2 && channel.abbreviation.len() <= 4 && channel.code != "?"), "{id}: short names");
                assert!(info.abbreviation.len() <= 4 && info.summary.chars().count() <= 80, "{id}: abbreviation or summary too long");
            }
        }
        if let Some(variadic) = &info.variadic_input {
            assert_translated(entry.and_then(|entry| entry.get("channels")).and_then(|channels| channels.get(&variadic.slot_key)), &format!("{id}.{}", variadic.slot_key));
        }
        assert!(info.inputs.iter().all(|input| info.group == ["Schemas"] || info.outputs.iter().all(|output| output.name != input.name)), "{id}: an output repeats an input");
    }
}

#[semio_framework_async_macros::async_test]
async fn manifest_lists_bim_operators() {
    let json = extension_manifest_json();
    for id in ["flow.extension", "bim.element.wall", "bim.assemble.building", "bim.measure.floorArea", "bim.structure.place", "bim.check.model"] {
        assert!(json.contains(id), "{id}");
    }
}

#[semio_framework_async_macros::async_test]
async fn evaluate_json_wall() {
    let registry = ColdOwner::new(module_registry());
    let output = parse(&evaluate_json(&registry, "bim.element.wall", r#"{"length":{"$schema":"number","value":4}}"#));
    assert_eq!(output.get("wall").and_then(|value| value.get("$schema")).and_then(Json::as_str), Some("wall"));
}

#[semio_framework_async_macros::async_test]
async fn extension_bundle_extends_flow_and_evaluates() {
    use semio_plugin::{extension_activate, extension_invoke, extension_manifest, install_extension_bundle, ExtensionBundle};

    let mut original_caller = semio_plugin::app::OriginalFixtureCaller::admit().expect("original extension fixture caller");

    let topic = flow_extension_topic(&extension_manifest_json());
    let bundle = ExtensionBundle::new("flow-extension-bim", semio_plugin::LocalizedLabel::native("Bim", "BIM"), "0.1.0")
        .extends("flow")
        .contributes_topic(topic.topic, topic.payload)
        .resource_owner(flow_extension_sdk::ExtensionEvaluationResources::new(module_registry())).owned_handler("evaluate");
    assert!(install_extension_bundle(&mut Some(bundle)).await.unwrap());
    extension_activate().await.unwrap();
    let installed = extension_manifest().await;
    assert_eq!(installed.extension_id, "flow-extension-bim");
    assert_eq!(installed.extends, "flow");
    assert_eq!(installed.topic_contributions.len(), 1);
    assert_eq!(installed.topic_contributions[0].topic, "flow.extension");
    let input_json = r#"{"length":{"$schema":"number","value":4}}"#.to_string();
    let req =
        semio_framework_pack_json::to_string(&semio_framework_pack_json::object([("neuronId".to_string(), semio_framework_pack_json::Value::from("wall")), ("operatorId".to_string(), semio_framework_pack_json::Value::from("bim.element.wall")), ("inputJson".to_string(), semio_framework_pack_json::Value::from(input_json)), ("nodeHash".to_string(), semio_framework_pack_json::Value::from(1_i64))]));
    let out_bytes = (0..65_536).find_map(|_| {
        let step = original_caller.host_turn(|cx| semio_framework_async::poll::resolve_ready(extension_invoke("evaluate", req.as_bytes(), cx)).map_err(Into::into)).unwrap();
        assert!(step.refusal.is_none(), "evaluate refused: {:?}", step.refusal);
        step.payload
    }).expect("evaluate publishes its envelope");
    let envelope = semio_framework_pack_json::from_dsl_value(&pack::record::decode_value_record_body_exact(&out_bytes, 1, &pack::record::DecodeOptions::default().limits).unwrap());
    assert_eq!(envelope.get("done").and_then(semio_framework_pack_json::Value::as_bool), Some(true));
    let out = semio_framework_pack_json::parse(envelope.get("outputJson").and_then(semio_framework_pack_json::Value::as_str).unwrap(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    assert_eq!(out.get("wall").and_then(|value| value.get("$schema")).and_then(semio_framework_pack_json::Value::as_str), Some("wall"));
    original_caller.host_turn(|cx| semio_plugin::plugin_runtime::extension_dispose_cold(cx)).unwrap();
    original_caller.retire_host().expect("original extension fixture source close");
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
    let registry = ColdOwner::new(module_registry());
    let mut caller = semio_plugin::app::OriginalFixtureCaller::admit().unwrap();
    for case in fixtures() {
        let mut outputs = Outputs::new();
        for step in case.get("steps").and_then(Json::as_array).into_iter().flatten() {
            let operator = text_at(step, "operator");
            job_driver::assert_direct_equals_retained(&registry, &mut caller, operator, || with_defaults(&registry, operator, input_of(step, &outputs)));
            let output = registry.dispatch_cold(operator, with_defaults(&registry, operator, input_of(step, &outputs))).unwrap();
            outputs.insert(text_at(step, "as").to_string(), output);
        }
        let operator = text_at(&case, "operator");
        job_driver::assert_direct_equals_retained(&registry, &mut caller, operator, || with_defaults(&registry, operator, input_of(&case, &outputs)));
    }
    caller.retire_host().unwrap();
}

/// 🏙️ A grid of fifty by fifty axes: far more than one slice of work.
fn large_grid() -> Dictionary {
    let spacings = || listed((0..49).map(|_| typed("number", Atom::Decimal(3.0))));
    Dictionary::new().insert("xSpacings", spacings()).insert("ySpacings", spacings())
}

#[test]
fn a_growing_operator_reports_progress_over_many_steps() {
    let registry = ColdOwner::new(module_registry());
    let mut caller = semio_plugin::app::OriginalFixtureCaller::admit().unwrap();
    let mut job = job_driver::admit(&registry, "bim.structure.grid", large_grid()).unwrap().expect("a job");
    let driven = job_driver::drive(job.as_mut(), &mut caller);
    let reached = job.progress();
    let remaining = caller.host_turn(|cx| Ok(cx.retained_grant())).unwrap();
    job_driver::close(job.as_mut());
    assert!(driven.steps > 20, "only {} steps", driven.steps);
    let output = driven.output.unwrap_or_else(|failure| panic!("{failure} in {} after {} units, remaining {remaining:?}", reached.phase, reached.units_done));
    assert!(lookup(&output, "labels.2499.value").is_some());
    caller.retire_host().unwrap();
}

#[test]
fn a_growing_operator_stops_when_cancelled() {
    let registry = ColdOwner::new(module_registry());
    let mut caller = semio_plugin::app::OriginalFixtureCaller::admit().unwrap();
    for turns in [0, 3, 40] {
        let mut job = job_driver::admit(&registry, "bim.structure.grid", large_grid()).unwrap().expect("a job");
        for _ in 0..turns {
            job_driver::step(job.as_mut(), &mut caller).unwrap();
        }
        job.cancel();
        assert!(matches!(job_driver::step(job.as_mut(), &mut caller), Ok(neural_engine::OperatorJobStep::Cancelled(_))), "after {turns} turns");
        job_driver::close(job.as_mut());
    }
    caller.retire_host().unwrap();
}
