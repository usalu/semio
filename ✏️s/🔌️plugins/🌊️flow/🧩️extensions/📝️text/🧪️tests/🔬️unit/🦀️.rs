use super::*;
use neural_engine::{ColdOwner, ColdRetire, OperatorJob, OperatorJobStep, OperatorPlanAdmission, OperatorPlanCursor, OperatorPlanStep};
use semio_framework_job::{close_original_source_effect_step, Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_pack_json::{self as json, Value as Json};
use semio_framework_value::{FromValue, RetainedCloneGrant as Grant, RetirementDemand, ToValue};

const STOCK: Grant = Grant { maximum_items: 1 << 20, maximum_copy_bytes: 128 << 20, maximum_capacity_bytes: 256 << 20, maximum_release_bytes: 512 << 20, maximum_depth: 4096 };
const TURN: Grant = Grant { maximum_items: 1, maximum_copy_bytes: 4096, ..STOCK };
const TURNS: usize = 1 << 20;

fn parsed(source: &str) -> Json {
    json::parse(source, json::JsonMemberPolicy::Reject).unwrap()
}

fn cases() -> Vec<Json> {
    parsed(include_str!("../🧫️fixtures/🔣️.json")).get("cases").unwrap().as_array().unwrap().to_vec()
}

fn field<'a>(value: &'a Json, key: &str) -> &'a str {
    value.get(key).and_then(Json::as_str).unwrap_or_else(|| panic!("case lacks {key}"))
}

/// 📥️ Writes the plain arrays and objects of a case as the lists and dictionaries of the value schemas.
fn typed(value: &Json, nested: bool) -> Json {
    if let Some(items) = value.as_array() {
        let entries = items.iter().enumerate().map(|(index, item)| (index.to_string(), typed(item, true)));
        json::object(std::iter::once(("$schema".to_string(), Json::from("list"))).chain(entries))
    } else if let Some(map) = value.as_object() {
        let schema = nested.then(|| ("$schema".to_string(), Json::from("dictionary"))).filter(|_| value.get("$schema").is_none());
        json::object(schema.into_iter().chain(map.iter().map(|(key, item)| (key.to_string(), typed(item, true)))))
    } else {
        value.clone()
    }
}

/// 📤️ Strips the schema wrappers of an output so it reads like the case.
fn plain(value: &Json) -> Json {
    let Some(map) = value.as_object() else { return value.clone() };
    match value.get("$schema").and_then(Json::as_str) {
        Some("text" | "number" | "boolean") => value.get("value").unwrap().clone(),
        Some("list") => {
            let length = map.len() - 1;
            Json::Array((0..length).map(|index| plain(value.get(&index.to_string()).expect("list index"))).collect())
        }
        _ => json::object(map.iter().filter(|(key, _)| *key != "$schema").map(|(key, item)| (key.to_string(), plain(item)))),
    }
}

fn same(actual: &Json, expected: &Json) -> bool {
    if let Some(expected) = expected.as_f64() {
        actual.as_f64() == Some(expected)
    } else if let Some(expected) = expected.as_array() {
        actual.as_array().is_some_and(|actual| actual.len() == expected.len() && actual.iter().zip(expected).all(|(actual, expected)| same(actual, expected)))
    } else if let Some(expected) = expected.as_object() {
        actual.as_object().is_some_and(|map| map.len() == expected.len()) && expected.iter().all(|(key, expected)| actual.get(key).is_some_and(|actual| same(actual, expected)))
    } else {
        actual == expected
    }
}

fn dictionary(input: &Json) -> Dictionary {
    Dictionary::from_value(json::to_dsl_value(&typed(input, false))).unwrap()
}

#[test]
fn every_shared_case_holds() {
    let registry = ColdOwner::new(module_registry());
    for case in cases() {
        let operator = field(&case, "operator");
        let input = case.get("input").unwrap();
        let shown = json::to_string(input);
        match (registry.dispatch_cold(operator, dictionary(input)), case.get("output")) {
            (Ok(output), Some(expected)) => {
                let actual = plain(&json::from_dsl_value(&output.to_value()));
                assert!(same(&actual, expected), "{operator} {shown}: {} differs from {}", json::to_string(&actual), json::to_string(expected));
            }
            (Err(error), None) => assert!(error.to_string().contains(field(&case, "refusal")), "{operator} {shown}: {error}"),
            (Ok(output), None) => panic!("{operator} {shown} answered {}", json::to_string(&json::from_dsl_value(&output.to_value()))),
            (Err(error), Some(_)) => panic!("{operator} {shown} refused: {error}"),
        }
    }
}

#[test]
fn every_operator_has_cases_translations_icon_types_and_unique_names() {
    let registry = ColdOwner::new(module_registry());
    let translations = parsed(include_str!("../../🌐️translations/🔣️.json"));
    let cases = cases();
    let operators: Vec<&OperatorInfo> = registry.operator_infos().collect();
    assert_eq!(operators.len(), 39);
    assert_eq!(translations.as_object().unwrap().len(), operators.len() + templates().len());
    for template in templates() {
        assert!(["name", "summary"].iter().all(|key| translations.get(&template.id).and_then(|entry| entry.get(key)).is_some_and(|text| ["en", "de"].iter().all(|language| text.get(language).and_then(Json::as_str).is_some()))), "{}", template.id);
        assert!(template.tree.neurons.iter().all(|neuron| registry.operator(&neuron.kind).is_some()), "{}", template.id);
        template.tree.retire_cold();
    }
    for info in operators {
        let id = info.id.as_str();
        for answered in [true, false] {
            assert!(cases.iter().any(|case| field(case, "operator") == id && case.get("output").is_some() == answered), "{id} lacks a case with output {answered}");
        }
        assert!(info.icon.starts_with("emoji:") && !info.summary.is_empty() && info.summary.len() <= 80 && !info.group.is_empty() && info.abbreviation.chars().count() <= 4, "{id}");
        let translated = translations.get(id).unwrap_or_else(|| panic!("{id} is not translated"));
        let channels = translated.get("channels").unwrap();
        assert_eq!(channels.as_object().unwrap().len(), info.inputs.len() + info.outputs.len(), "{id}");
        for language in ["en", "de"] {
            for entry in [translated.get("name").unwrap(), translated.get("summary").unwrap()].into_iter().chain(info.inputs.iter().chain(&info.outputs).map(|channel| channels.get(&channel.name).unwrap_or_else(|| panic!("{id} {} is not translated", channel.name)))) {
                let text = field(entry, language);
                assert!(!text.is_empty() && text != id, "{id}");
            }
        }
        for side in [&info.inputs, &info.outputs] {
            for channel in side {
                assert!(!channel.value_types.is_empty() && channel.code.chars().count() <= 2 && channel.abbreviation.chars().count() <= 4, "{id} {}", channel.name);
            }
            let names: [fn(&ChannelSpec) -> String; 4] = [|channel| channel.code.clone(), |channel| channel.abbreviation.clone(), |channel| channel.name.clone(), |channel| channel.full_name.clone()];
            for name in names {
                let unique: std::collections::BTreeSet<String> = side.iter().map(name).collect();
                assert_eq!(unique.len(), side.len(), "{id} repeats a channel name");
            }
        }
        assert!(info.outputs.iter().all(|output| info.inputs.iter().all(|input| input.name != output.name)), "{id} names an output like an input");
    }
}

#[test]
fn patterns_stay_linear_where_backtracking_would_explode() {
    let registry = ColdOwner::new(module_registry());
    let input = Dictionary::new().insert("text", Value::Atom(Atom::String("a".repeat(20_000)))).insert("pattern", Value::Atom(Atom::String("(a|a?)+(a*)*b".into())));
    let output = registry.dispatch_cold("text.matchPattern", input).unwrap();
    assert_eq!(output.get("matched").and_then(Value::as_dictionary).and_then(|value| value.get("value")).and_then(Value::as_atom).and_then(Atom::as_bool), Some(false));
}

fn caller() -> OriginalJobFixtureCaller {
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(71), Generation(3), STOCK, || Some(1000), 8_000_000, 64_000_000);
    caller.retain_dispatch().expect("the dispatch is retained across turns");
    caller
}

fn admit(registry: &Registry, operator: &str, input: Dictionary) -> Box<dyn OperatorJob> {
    let mut input = Some(input);
    let mut plan = OperatorPlanCursor::new();
    for _ in 0..TURNS {
        match registry.dispatch_job(operator, &mut input, &mut plan, STOCK).unwrap() {
            OperatorPlanStep::Working => {}
            OperatorPlanStep::Admitted(OperatorPlanAdmission::Job(job)) => return job,
            _ => panic!("{operator} must admit a job for a long input"),
        }
    }
    panic!("{operator} never admitted its plan")
}

fn poll(job: &mut dyn OperatorJob, caller: &mut OriginalJobFixtureCaller) -> OperatorJobStep {
    let copy_bytes = job.next_step_copy_byte_demand().unwrap();
    let grant = Grant { maximum_copy_bytes: TURN.maximum_copy_bytes.max(copy_bytes), ..TURN };
    let mut polled = None;
    caller
        .refreshed_turn(grant, |cx| {
            cx.with_original_retirement(|cx| {
                cx.with_original_work_loan(1_000, 1500, |cx| {
                    let (step, receipt) = job.step(cx).unwrap();
                    assert!(receipt.fits(grant));
                    polled = Some(step);
                    Ok(())
                })
            })
        })
        .unwrap();
    polled.expect("the job was polled")
}

fn close(job: &mut dyn OperatorJob, caller: &mut OriginalJobFixtureCaller) {
    for _ in 0..TURNS {
        if job.terminal_is_empty() {
            return;
        }
        let copy_bytes = job.next_close_copy_byte_demand().unwrap();
        let grant = Grant { maximum_copy_bytes: TURN.maximum_copy_bytes.max(copy_bytes), ..TURN };
        let demand = RetirementDemand { copy_bytes, capacity_bytes: job.next_close_capacity_byte_demand(grant.maximum_copy_bytes).unwrap(), release_bytes: job.next_close_release_byte_demand().unwrap(), depth: job.next_close_depth_demand().unwrap() };
        caller.refreshed_turn(grant, |cx| cx.with_original_retirement(|cx| close_original_source_effect_step(cx, demand, |effect| job.close_step(effect)).map(|_| ()))).unwrap();
    }
    panic!("the job kept custody")
}

fn long_input() -> Dictionary {
    Dictionary::new().insert("text", Value::Atom(Atom::String("Grüße 👨‍👩‍👧 שלום,".repeat(600))))
}

#[test]
fn a_long_input_runs_as_a_job_with_progress_and_the_same_answer() {
    let registry = ColdOwner::new(module_registry());
    let expected = registry.dispatch_cold("text.split", long_input()).unwrap();
    let mut caller = caller();
    let mut job = admit(&registry, "text.split", long_input());
    let (mut last, mut working) = (job.progress(), 0);
    let output = (0..TURNS).find_map(|_| match poll(job.as_mut(), &mut caller) {
        OperatorJobStep::Working(progress) => {
            assert!(progress.units_done >= last.units_done && progress.units_total >= last.units_total && progress.units_total > progress.units_done);
            last = progress;
            working += 1;
            None
        }
        OperatorJobStep::Done(output) => Some(ColdOwner::new(output)),
        OperatorJobStep::Cancelled(_) => panic!("cancelled without a request"),
    });
    close(job.as_mut(), &mut caller);
    assert!(working > 10, "the job answered after {working} turns");
    assert_eq!(json::to_string(&json::from_dsl_value(&output.expect("the job finishes").to_value())), json::to_string(&json::from_dsl_value(&expected.to_value())));
    let stock = caller.stock();
    caller.retire(stock);
}

#[test]
fn a_cancelled_job_stops_and_releases_everything() {
    let registry = ColdOwner::new(module_registry());
    let mut caller = caller();
    for cutoff in [0, 3, 40] {
        let mut job = admit(&registry, "text.split", long_input());
        for _ in 0..cutoff {
            assert!(matches!(poll(job.as_mut(), &mut caller), OperatorJobStep::Working(_)));
        }
        job.cancel();
        assert!(matches!(poll(job.as_mut(), &mut caller), OperatorJobStep::Cancelled(_)));
        close(job.as_mut(), &mut caller);
    }
    let stock = caller.stock();
    caller.retire(stock);
}

#[test]
fn no_operator_answers_inside_the_turn_that_asked() {
    let registry = neural_engine::ColdOwner::new(module_registry());
    assert_eq!(neural_engine::immediate_operators(&registry), Vec::<String>::new());
}
