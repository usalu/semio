//! 🧪️ Shared fixture laws of the dictionary operators, in one call and across job turns.

use super::*;
use neural_engine::{inject_channel_defaults, ColdOwner, OperatorJob, OperatorJobStep, OperatorPlanAdmission, OperatorPlanCursor, OperatorPlanStep};
use semio_framework_job::{close_original_source_effect_step, Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_pack_json::{self as json, JsonMemberPolicy, Value as Json};
use semio_framework_value::{FromValue, RetainedCloneGrant as Grant, RetirementDemand, ToValue};

const STOCK: Grant = Grant { maximum_items: 1 << 22, maximum_copy_bytes: 128 << 20, maximum_capacity_bytes: 256 << 20, maximum_release_bytes: 512 << 20, maximum_depth: 4096 };
const TURN: Grant = Grant { maximum_items: 1, maximum_copy_bytes: 4096, ..STOCK };
const LIMIT: usize = 1 << 20;

fn parse(text: &str) -> Json {
    json::parse(text, JsonMemberPolicy::Reject).expect("fixture JSON")
}

fn fixtures() -> Vec<Json> {
    parse(include_str!("../🧫️fixtures/🔣️.json")).as_array().expect("fixture rows").clone()
}

fn scalar(schema: &str, value: Json) -> Json {
    json::object([("$schema".to_string(), Json::from(schema)), ("value".to_string(), value)])
}

fn wire(plain: &Json) -> Json {
    match plain {
        Json::Null => Json::Null,
        Json::Bool(_) => scalar("boolean", plain.clone()),
        Json::Number(_) => scalar("number", plain.clone()),
        Json::String(_) => scalar("text", plain.clone()),
        Json::Array(items) => json::object(std::iter::once(("$schema".to_string(), Json::from("list"))).chain(items.iter().enumerate().map(|(index, item)| (index.to_string(), wire(item))))),
        Json::Object(entries) => {
            let schema = entries.get("$schema").and_then(Json::as_str).unwrap_or("dictionary");
            json::object(std::iter::once(("$schema".to_string(), Json::from(schema))).chain(entries.iter().filter(|(key, _)| *key != "$schema").map(|(key, value)| (key.to_string(), wire(value)))))
        }
    }
}

fn plain(wire: &Json) -> Json {
    let Some(entries) = wire.as_object() else { return wire.clone() };
    let schema = entries.get("$schema").and_then(Json::as_str).unwrap_or("");
    match schema {
        "number" | "text" | "boolean" => entries.get("value").expect("scalar value").clone(),
        "list" => Json::Array((0..entries.len() - 1).map(|index| plain(entries.get(&index.to_string()).expect("dense list"))).collect()),
        _ => json::object(entries.iter().filter(|(key, value)| *key != "$schema" || value.as_str() != Some("dictionary")).map(|(key, value)| (key.to_string(), if key == "$schema" { value.clone() } else { plain(value) }))),
    }
}

fn same(actual: &Json, expected: &Json) -> bool {
    match (actual, expected) {
        (Json::Number(actual), Json::Number(expected)) => actual.as_f64() == expected.as_f64(),
        (Json::Array(actual), Json::Array(expected)) => actual.len() == expected.len() && actual.iter().zip(expected).all(|(a, e)| same(a, e)),
        (Json::Object(actual), Json::Object(expected)) => actual.len() == expected.len() && expected.iter().all(|(key, value)| actual.get(key).is_some_and(|actual| same(actual, value))),
        _ => actual == expected,
    }
}

fn registry() -> ColdOwner<Registry> {
    ColdOwner::new(module_registry())
}

fn operator_id(row: &Json) -> String {
    format!("dictionary.{}", row.get("operator").and_then(Json::as_str).expect("operator"))
}

fn input_of(registry: &Registry, row: &Json) -> Dictionary {
    let info = registry.operator_info(&operator_id(row)).expect("registered operator");
    let channels = row.get("input").and_then(Json::as_object).expect("input channels");
    let entries = channels.iter().map(|(name, value)| {
        let value = match value {
            Json::Array(slots) if name == "items" && info.variadic_input.is_some() => json::object(slots.iter().enumerate().map(|(index, slot)| (index.to_string(), wire(slot)))),
            value => wire(value),
        };
        (name.to_string(), value)
    });
    let input = Dictionary::from_value(json::to_dsl_value(&json::object(entries))).expect("input dictionary");
    inject_channel_defaults(input, info)
}

fn check(row: &Json, outcome: Result<Dictionary, String>) {
    let label = json::to_string(row);
    match (row.get("output"), row.get("refusal").and_then(Json::as_str), outcome) {
        (Some(expected), None, Ok(output)) => {
            let output = ColdOwner::new(output);
            let wire = json::from_dsl_value(&output.to_value());
            let actual = json::object(wire.as_object().expect("channels").iter().map(|(channel, value)| (channel.to_string(), plain(value))));
            assert!(same(&actual, expected), "{label}\nactual: {}", json::to_string(&actual));
        }
        (None, Some(refusal), Err(error)) => assert!(error.contains(refusal), "{label}\nactual refusal: {error}"),
        (_, _, Ok(output)) => {
            let output = ColdOwner::new(output);
            panic!("{label}\nexpected a refusal, got {}", json::to_string(&json::from_dsl_value(&output.to_value())));
        }
        (_, _, Err(error)) => panic!("{label}\nunexpected refusal: {error}"),
    }
}

#[test]
fn every_fixture_row_matches_in_one_call() {
    let registry = registry();
    for row in fixtures() {
        let input = input_of(&registry, &row);
        let outcome = registry.dispatch_cold(&operator_id(&row), input).map(|output| output.clone()).map_err(|error| error.to_string());
        check(&row, outcome);
    }
}

fn caller() -> OriginalJobFixtureCaller {
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(72), Generation(1), STOCK, || Some(1000), 500_000, 8_000_000);
    caller.retain_dispatch().expect("the initiating dispatch is retained");
    caller
}

fn admit(registry: &Registry, name: &str, input: Dictionary) -> Option<Box<dyn OperatorJob>> {
    let mut input = Some(input);
    let mut plan = OperatorPlanCursor::new();
    for _ in 0..LIMIT {
        match registry.dispatch_job(name, &mut input, &mut plan, STOCK).expect("plan") {
            OperatorPlanStep::Working => {}
            OperatorPlanStep::Admitted(OperatorPlanAdmission::Job(job)) => return Some(job),
            OperatorPlanStep::Admitted(OperatorPlanAdmission::Immediate(input)) => {
                drop(ColdOwner::new(input));
                return None;
            }
            _ => panic!("{name} admits no job"),
        }
    }
    panic!("{name} never admitted its plan")
}

fn poll(job: &mut dyn OperatorJob, caller: &mut OriginalJobFixtureCaller) -> Result<OperatorJobStep, String> {
    let copy_bytes = job.next_step_copy_byte_demand().unwrap();
    let grant = Grant { maximum_copy_bytes: TURN.maximum_copy_bytes.max(copy_bytes), ..TURN };
    let mut polled = None;
    caller
        .refreshed_turn(grant, |cx| {
            cx.with_original_retirement(|cx| {
                cx.with_original_work_loan(64, 1500, |cx| {
                    polled = Some(job.step(cx).map(|(step, receipt)| {
                        assert!(receipt.fits(grant));
                        step
                    }));
                    Ok(())
                })
            })
        })
        .unwrap();
    polled.expect("polled").map_err(|failure| match failure {
        neural_engine::OperatorWorkFailure::Evaluation { primary, .. } => primary.to_string(),
        neural_engine::OperatorWorkFailure::Original(_) => "original turn failure".into(),
    })
}

fn close(job: &mut dyn OperatorJob, caller: &mut OriginalJobFixtureCaller) {
    for _ in 0..LIMIT {
        if job.terminal_is_empty() {
            return;
        }
        let copy_bytes = job.next_close_copy_byte_demand().unwrap();
        let grant = Grant { maximum_copy_bytes: TURN.maximum_copy_bytes.max(copy_bytes), ..TURN };
        let demand = RetirementDemand {
            copy_bytes,
            capacity_bytes: job.next_close_capacity_byte_demand(grant.maximum_copy_bytes).unwrap(),
            release_bytes: job.next_close_release_byte_demand().unwrap(),
            depth: job.next_close_depth_demand().unwrap(),
        };
        caller.refreshed_turn(grant, |cx| cx.with_original_retirement(|cx| close_original_source_effect_step(cx, demand, |effect| job.close_step(effect)).map(|_| ()))).unwrap();
    }
    panic!("the job kept custody after its end")
}

fn finish(job: &mut dyn OperatorJob, caller: &mut OriginalJobFixtureCaller) -> (Result<Dictionary, String>, usize) {
    let mut last = job.progress();
    for turns in 1..LIMIT {
        match poll(job, caller) {
            Ok(OperatorJobStep::Working(progress)) => {
                assert!(progress.units_done >= last.units_done && progress.units_total >= last.units_total && progress.units_total > progress.units_done);
                last = progress;
            }
            Ok(OperatorJobStep::Done(output)) => return (Ok(output), turns),
            Ok(OperatorJobStep::Cancelled(_)) => panic!("cancelled without a request"),
            Err(error) => return (Err(error), turns),
        }
    }
    panic!("the job did not finish")
}

#[test]
fn every_job_row_matches_across_turns() {
    let registry = registry();
    for row in fixtures() {
        let name = operator_id(&row);
        let input = input_of(&registry, &row);
        let Some(mut job) = admit(&registry, &name, input) else { continue };
        let mut caller = caller();
        let (outcome, _) = finish(job.as_mut(), &mut caller);
        check(&row, outcome);
        close(job.as_mut(), &mut caller);
        let stock = caller.stock();
        caller.retire(stock);
    }
}

fn large_input(registry: &Registry, rows: usize) -> Dictionary {
    let table = Json::Array((0..rows).map(|index| parse(&format!("{{\"id\":{index},\"name\":\"row {index}\"}}"))).collect());
    let row = json::object([("operator".to_string(), Json::from("toTable")), ("input".to_string(), json::object([("rows".to_string(), table)]))]);
    input_of(registry, &row)
}

#[test]
fn a_large_input_reports_progress_over_many_turns() {
    let registry = registry();
    let mut caller = caller();
    let mut job = admit(&registry, "dictionary.toTable", large_input(&registry, 2000)).expect("a job");
    let (outcome, turns) = finish(job.as_mut(), &mut caller);
    let output = ColdOwner::new(outcome.expect("table"));
    let columns = output.get("table").and_then(Value::as_dictionary).and_then(|table| table.get("id")).and_then(Value::as_dictionary).expect("id column");
    assert_eq!(columns.len(), 2001);
    assert!(turns > 50, "{turns} turns");
    close(job.as_mut(), &mut caller);
    let stock = caller.stock();
    caller.retire(stock);
}

#[test]
fn a_job_stops_at_any_point_when_cancelled() {
    let registry = registry();
    let mut caller = caller();
    for cutoff in [0, 1, 8, 40] {
        let mut job = admit(&registry, "dictionary.toTable", large_input(&registry, 500)).expect("a job");
        for _ in 0..cutoff {
            assert!(matches!(poll(job.as_mut(), &mut caller), Ok(OperatorJobStep::Working(_))));
        }
        job.cancel();
        assert!(matches!(poll(job.as_mut(), &mut caller), Ok(OperatorJobStep::Cancelled(_))));
        close(job.as_mut(), &mut caller);
    }
    let stock = caller.stock();
    caller.retire(stock);
}

#[test]
fn large_json_matches_the_one_shot_parser() {
    let registry = registry();
    let items: Vec<String> = (0..800).map(|index| format!("{{\"id\":{index},\"label\":\"a]}},\\\"b {index}\",\"v\":[1.5,null]}}")).collect();
    let text = format!("{{\"rooms\": [{}], \"n\": 800}}", items.join(",\n"));
    let input = |text: &str| input_of(&registry, &json::object([("operator".to_string(), Json::from("fromJson")), ("input".to_string(), json::object([("json".to_string(), Json::from(text.to_string()))]))]));
    let output = registry.dispatch_cold("dictionary.fromJson", input(&text)).expect("parsed");
    assert!(same(&plain(&json::from_dsl_value(&output.get("parsed").expect("parsed").to_value())), &parse(&text)));
    let broken = text.replacen("\"v\":[1.5,null]", "\"v\":[1.5,,null]", 1);
    let error = registry.dispatch_cold("dictionary.fromJson", input(&broken)).map(|_| ()).expect_err("broken");
    assert!(error.to_string().contains("invalid JSON at line 1"), "{error}");
}

#[test]
fn inputs_are_never_changed() {
    let registry = registry();
    for row in fixtures() {
        let input = ColdOwner::new(input_of(&registry, &row));
        let before = input.to_value();
        drop(registry.dispatch(&operator_id(&row), &input).map(ColdOwner::new));
        assert_eq!(input.to_value(), before, "{}", json::to_string(&row));
    }
}

#[test]
fn every_operator_is_cased_translated_and_named_apart() {
    let registry = registry();
    let rows = fixtures();
    let translations = parse(include_str!("../../🌐️translations/🔣️.json"));
    let translations = translations.as_object().expect("translations");
    assert_eq!(translations.len(), registry.operator_infos().count());
    let untyped = ["*", "value", "default", "query", "parsed"];
    for info in registry.operator_infos() {
        let short = info.id.strip_prefix("dictionary.").expect("own id");
        let cases: Vec<_> = rows.iter().filter(|row| row.get("operator").and_then(Json::as_str) == Some(short)).collect();
        assert!(cases.len() >= 2 && cases.iter().any(|row| row.get("output").is_some()), "{short} lacks cases");
        assert!(short == "pack" || cases.iter().any(|row| row.get("refusal").is_some()), "{short} lacks a refusal");
        assert!(info.icon.starts_with("emoji:") && info.icon != "emoji:📚️", "{short} icon");
        assert!(!info.summary.is_empty() && info.summary.chars().count() <= 80 && !info.group.is_empty(), "{short} summary and group");
        let entry = translations.get(&info.id).unwrap_or_else(|| panic!("{short} is not translated"));
        let mut channels = std::collections::BTreeSet::new();
        for side in [&info.inputs, &info.outputs] {
            for (select, limit) in [(0, 2), (1, 4), (2, usize::MAX), (3, usize::MAX)] {
                let names: Vec<&str> = side.iter().map(|channel| [&channel.code, &channel.abbreviation, &channel.name, &channel.full_name][select].as_str()).collect();
                assert!(names.iter().all(|name| !name.is_empty() && name.chars().count() <= limit), "{short}: {names:?}");
                assert_eq!(names.iter().collect::<std::collections::BTreeSet<_>>().len(), names.len(), "{short}: {names:?}");
            }
            for channel in side {
                assert!(!channel.value_types.is_empty() || untyped.contains(&channel.name.as_str()), "{short}.{} has no value type", channel.name);
                channels.insert(channel.name.as_str());
            }
        }
        assert!(info.inputs.iter().all(|input| info.outputs.iter().all(|output| output.name != input.name)), "{short} reuses an input name");
        let translated = entry.get("channels").and_then(Json::as_object).expect("channel translations");
        channels.remove("*");
        assert_eq!(translated.iter().map(|(name, _)| name).collect::<std::collections::BTreeSet<_>>(), channels, "{short} channels");
        for text in [entry.get("name"), entry.get("summary"), entry.get("group")].into_iter().chain(translated.iter().map(|(_, value)| Some(value))) {
            for language in ["en", "de"] {
                let word = text.and_then(|text| text.get(language)).and_then(Json::as_str).unwrap_or_else(|| panic!("{short} lacks {language}"));
                assert!(!word.is_empty() && word != info.id, "{short} {language}");
            }
        }
    }
}

#[test]
fn the_manifest_lists_every_operator() {
    let manifest = extension_manifest_json();
    let registry = registry();
    assert!(registry.operator_infos().all(|info| manifest.contains(&info.id)));
}

#[test]
fn no_operator_answers_inside_the_turn_that_asked() {
    let registry = neural_engine::ColdOwner::new(module_registry());
    assert_eq!(neural_engine::immediate_operators(&registry), Vec::<String>::new());
}
