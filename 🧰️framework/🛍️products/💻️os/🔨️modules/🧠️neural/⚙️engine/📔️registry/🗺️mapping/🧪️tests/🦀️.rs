//! 🧪️ Lists over single inputs: one-call, tight-grant and generous-grant runs of the shared cases agree.

use super::*;
use crate::{Cardinality, ChannelSpec, ColdOwner, ColdRetire, Dictionary, EvalError, FieldSpec, Operator, OperatorImpl, OperatorInfo, OperatorPlanAdmission, Registry, RetainedCloneGrant, RetainedCloneProgress, Schema, SharedRegistry, Value};
use crate::{OperatorFinishCursor, OperatorPlanCursor, OperatorPlanStep, RegistryRetirement};
use semio_os_kernel_neural_engine_model::{Atom, ColdDictionaryBuilder, OperatorJob, OperatorJobStep, OperatorWorkFailure, broadcast_item, broadcast_rows, testkit::EffectCaller};
use semio_framework_value::{RetirementDemand, ValueError};
use serde_json::{Value as Json, json};

const WORK: u64 = 1 << 16;
const TURNS: usize = 2_000_000;

fn fixture() -> Json {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap()
}

//#region 🔣️Notation
fn scalar(schema: &str, atom: Atom) -> Value {
    Value::Dictionary(Dictionary::with_schema(schema).insert("value", Value::Atom(atom)))
}

fn list(items: impl IntoIterator<Item = Value>) -> Value {
    let mut list = ColdDictionaryBuilder::from_dictionary(Dictionary::with_schema("list"));
    for (index, item) in items.into_iter().enumerate() {
        list.insert(index.to_string(), item);
    }
    Value::Dictionary(list.finish())
}

fn decode(json: &Json) -> Value {
    match json {
        Json::Number(number) => scalar("number", Atom::Decimal(number.as_f64().unwrap())),
        Json::Array(items) => list(items.iter().map(decode)),
        Json::Object(fields) => match fields.get("$range") {
            Some(length) => list((0..length.as_u64().unwrap()).map(|index| scalar("number", Atom::Decimal(index as f64)))),
            None => {
                let mut dictionary = ColdDictionaryBuilder::new();
                for (key, value) in fields {
                    dictionary.insert(key.clone(), match value.as_str() { Some(text) => Value::Atom(Atom::String(text.into())), None => decode(value) });
                }
                Value::Dictionary(dictionary.finish())
            }
        },
        other => panic!("fixture notation has no {other}"),
    }
}

fn decode_input(json: &Json) -> Dictionary {
    let mut input = ColdDictionaryBuilder::new();
    for (key, value) in json.as_object().unwrap() {
        input.insert(key.clone(), decode(value));
    }
    input.finish()
}

fn number(value: f64) -> Json {
    if value.fract() == 0.0 { json!(value as i64) } else { json!(value) }
}

fn encode(value: &Value) -> Json {
    match value {
        Value::Atom(atom) => match atom {
            Atom::Null => Json::Null,
            Atom::Boolean(value) => json!(value),
            Atom::Integer(value) => json!(value),
            Atom::Decimal(value) => number(*value),
            Atom::String(value) => json!(value),
        },
        Value::Dictionary(dictionary) => match dictionary.schema() {
            Some("number") => encode(dictionary.get("value").unwrap()),
            Some("list") => Json::Array((0..dictionary.len() - 1).map(|index| encode(dictionary.get(&index.to_string()).unwrap())).collect()),
            _ => encode_entries(dictionary),
        },
    }
}

fn encode_entries(dictionary: &Dictionary) -> Json {
    Json::Object(dictionary.iter().map(|(key, value)| (key.clone(), encode(value))).collect())
}
//#endregion 🔣️Notation

//#region 🧮️Operators
#[derive(Clone, Copy)]
enum Law {
    Add,
    Split,
    Sum,
    Check,
    Kind,
    Forward,
}

struct Lawful(Law);

fn read(value: &Value) -> f64 {
    value.as_dictionary().unwrap().get("value").and_then(Value::as_atom).and_then(Atom::as_f64).unwrap()
}

impl Operator for Lawful {
    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        let value = |name: &str| input.get(name).unwrap();
        let answer = |name: &str, value: Value| Ok(Dictionary::new().insert(name, value));
        let decimal = |value: f64| scalar("number", Atom::Decimal(value));
        match self.0 {
            Law::Add => answer("sum", decimal(read(value("a")) + input.get("b").map_or(10.0, read))),
            Law::Split => answer("parts", list([decimal(read(value("value"))), decimal(read(value("value")) + 1.0)])),
            Law::Sum => {
                let items = value("items").as_dictionary().unwrap();
                let total: f64 = (0..items.len() - 1).map(|index| read(items.get(&index.to_string()).unwrap())).sum();
                answer("total", decimal(total * read(value("weight"))))
            }
            Law::Check if read(value("value")) < 0.0 => Err(EvalError::InvalidInput("negative value".into())),
            Law::Check => answer("checked", value("value").clone()),
            Law::Kind => answer("kind", scalar("text", Atom::String(value("value").as_dictionary().and_then(Dictionary::schema).unwrap().into()))),
            Law::Forward => answer("echo", value("a").clone()),
        }
    }
    fn receives_lists_whole(&self) -> bool {
        matches!(self.0, Law::Forward)
    }
    fn step_plan(&self, input: Dictionary, grant: RetainedCloneGrant) -> Result<(OperatorPlanAdmission, RetainedCloneProgress), (EvalError, Dictionary)> {
        OperatorPlanAdmission::immediate(input, grant)
    }
    fn next_plan_copy_byte_demand(&self, _: &Dictionary) -> Result<usize, ValueError> { Ok(0) }
    fn next_plan_capacity_byte_demand(&self, _: &Dictionary, _: usize) -> Result<usize, ValueError> { Ok(0) }
    fn next_plan_release_byte_demand(&self, _: &Dictionary) -> Result<usize, ValueError> { Ok(0) }
    fn next_plan_depth_demand(&self, _: &Dictionary) -> Result<usize, ValueError> { Ok(1) }
}

fn channel(spec: &Json) -> ChannelSpec {
    let types: Vec<String> = spec["types"].as_array().unwrap().iter().map(|entry| entry.as_str().unwrap().into()).collect();
    let channel = ChannelSpec::requires(spec["name"].as_str().unwrap_or("channel"), &[] as &[&str]).with_value_types(&types);
    if spec["collection"].as_bool().unwrap_or(false) { channel.with_cardinality(Cardinality::ZeroOrMore) } else { channel }
}

fn registry() -> Registry {
    let fixture = fixture();
    let mut registry = Registry::new();
    for (id, law) in [("test.add", Law::Add), ("test.split", Law::Split), ("test.sum", Law::Sum), ("test.check", Law::Check), ("test.kind", Law::Kind), ("test.forward", Law::Forward)] {
        let declared = &fixture["operators"][id];
        let channels = |key: &str| declared[key].as_array().unwrap().iter().map(channel).collect();
        registry.register_operator(OperatorInfo { id: id.into(), inputs: channels("inputs"), outputs: channels("outputs"), ..Default::default() }, vec![OperatorImpl { schemas: vec![], operator: Box::new(Lawful(law)) }], &[]);
    }
    registry.register_schema(Schema { id: "vector".into(), module: "math".into(), name: "Vector".into(), icon: String::new(), summary: String::new(), fields: vec![FieldSpec::decimal_default("x", 0.0), FieldSpec::decimal_default("y", 0.0), FieldSpec::decimal_default("z", 0.0)] });
    registry.finalize();
    registry
}
//#endregion 🧮️Operators

//#region ⏱️StepWise
fn generous() -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 }
}

fn granted(tight: bool, demand: RetirementDemand) -> RetainedCloneGrant {
    if tight { RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes.max(1), maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth.max(1) } } else { generous() }
}

fn step_demand(job: &dyn OperatorJob) -> RetirementDemand {
    let copy_bytes = job.next_step_copy_byte_demand().unwrap();
    RetirementDemand { copy_bytes, capacity_bytes: job.next_step_capacity_byte_demand(copy_bytes.max(1)).unwrap(), release_bytes: job.next_step_release_byte_demand().unwrap(), depth: job.next_step_depth_demand().unwrap() }
}

fn close(job: &mut Box<dyn OperatorJob>, caller: &mut EffectCaller, tight: bool) {
    for _ in 0..TURNS {
        if job.terminal_is_empty() {
            return;
        }
        let copy_bytes = job.next_close_copy_byte_demand().unwrap();
        let demand = RetirementDemand { copy_bytes, capacity_bytes: job.next_close_capacity_byte_demand(copy_bytes.max(1)).unwrap(), release_bytes: job.next_close_release_byte_demand().unwrap(), depth: job.next_close_depth_demand().unwrap() };
        let grant = granted(tight, demand);
        let step = caller.poll(grant, WORK, |effect| job.close_step(effect)).unwrap();
        assert!(step.progress().fits(grant));
    }
    panic!("mapped run did not close under its own quotes");
}

fn admit(registry: &SharedRegistry, id: &str, input: &mut Option<Dictionary>, caller: &mut EffectCaller, tight: bool) -> Result<OperatorPlanAdmission, EvalError> {
    let mut cursor = OperatorPlanCursor::new();
    for _ in 0..TURNS {
        let copy = registry.next_dispatch_job_demands(id, input, &cursor, 1).unwrap().copy_bytes.max(1);
        let grant = granted(tight, registry.next_dispatch_job_demands(id, input, &cursor, copy).unwrap());
        if let OperatorPlanStep::Admitted(admission) = caller.turn(grant, WORK, |_| registry.dispatch_job(id, input, &mut cursor, grant))? {
            return Ok(admission);
        }
    }
    panic!("plan did not admit under its own quotes");
}

fn finish(registry: &SharedRegistry, id: &str, output: Dictionary, tight: bool) -> Result<Dictionary, EvalError> {
    let mut output = Some(output);
    let mut cursor = OperatorFinishCursor::new();
    for _ in 0..TURNS {
        let grant = granted(tight, registry.next_finish_job_demands(id, &output, &cursor, 1).unwrap());
        match registry.finish_job(id, &mut output, &mut cursor, grant) {
            Ok(Some(output)) => return Ok(output),
            Ok(None) => {}
            Err(error) => {
                output.take().unwrap().retire_cold();
                return Err(error);
            }
        }
    }
    panic!("output did not finish");
}

/// 🚶️ Drives one node the way the retained drivers do; answers the output and the progress of a mapped run.
fn step_wise(registry: &SharedRegistry, id: &str, input: Dictionary, tight: bool) -> Result<(ColdOwner<Dictionary>, usize), String> {
    let mut caller = EffectCaller::new();
    let mut input = Some(input);
    let admission = admit(registry, id, &mut input, &mut caller, tight);
    input.take().into_iter().for_each(ColdRetire::retire_cold);
    match admission.map_err(|error| error.to_string())? {
        OperatorPlanAdmission::Immediate(input) => {
            let input = ColdOwner::new(input);
            registry.dispatch(id, &input).map(|output| (ColdOwner::new(output), 0)).map_err(|error| error.to_string())
        }
        OperatorPlanAdmission::Job(mut job) => {
            let mut done = 0;
            let mut outcome = None;
            for _ in 0..TURNS {
                let grant = granted(tight, step_demand(job.as_ref()));
                let (step, normal) = caller.turn(grant, WORK, |cx| { let step = job.step(cx); (step, job.normal_step_progress()) });
                match step {
                    Ok((step, receipt)) => {
                        assert_eq!(receipt, normal);
                        assert!(receipt.fits(grant), "{receipt:?} exceeds {grant:?}");
                        assert!(job.progress().units_done >= done);
                        done = job.progress().units_done;
                        match step {
                            OperatorJobStep::Working(_) => {}
                            OperatorJobStep::Done(output) => {
                                assert_eq!(job.progress().units_done, job.progress().units_total);
                                outcome = Some(Ok(output));
                                break;
                            }
                            OperatorJobStep::Cancelled(_) => panic!("unexpected cancellation"),
                        }
                    }
                    Err(OperatorWorkFailure::Evaluation { primary, .. }) => {
                        outcome = Some(Err(primary.to_string()));
                        break;
                    }
                    Err(failure) => panic!("unexpected turn failure {failure:?}"),
                }
            }
            let outcome = outcome.expect("mapped run finishes");
            close(&mut job, &mut caller, tight);
            drop(job);
            let output = finish(registry, id, outcome?, tight).map_err(|error| error.to_string())?;
            Ok((ColdOwner::new(output), done))
        }
        OperatorPlanAdmission::Pending(_) => panic!("no pending operator in these laws"),
    }
}

fn retire(mut retirement: RegistryRetirement) {
    let mut caller = EffectCaller::new();
    drain_registry(&mut caller, &mut retirement, 4096, TURNS);
}
//#endregion ⏱️StepWise

#[test]
fn every_case_agrees_in_one_call_and_step_by_step() {
    let fixture = fixture();
    let (registry, retirement) = SharedRegistry::new(registry());
    for case in fixture["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let id = case["operator"].as_str().unwrap();
        let input = ColdOwner::new(decode_input(&case["input"]));
        let cold = registry.dispatch(id, &input).map(|output| encode_entries(&ColdOwner::new(output))).map_err(|error| error.to_string());
        match case.get("refusal") {
            Some(refusal) => assert_eq!(cold.as_ref().err().map(String::as_str), refusal.as_str(), "{name}: one call"),
            None => assert_eq!(cold.as_ref(), Ok(&case["expected"]), "{name}: one call"),
        }
        for tight in [true, false] {
            let stepped = step_wise(&registry, id, decode_input(&case["input"]), tight);
            if let Some(runs) = case["runs"].as_u64() {
                assert_eq!(stepped.as_ref().map(|(_, done)| *done as u64), Ok(runs), "{name}: runs, tight {tight}");
            }
            assert_eq!(stepped.map(|(output, _)| encode_entries(&output)), cold, "{name}: tight {tight}");
        }
    }
    drop(registry);
    retire(retirement);
}

#[test]
fn a_cancelled_run_stops_at_the_next_boundary_and_releases_everything() {
    let (registry, retirement) = SharedRegistry::new(registry());
    for (id, input) in [("test.add", json!({"a": {"$range": 40}})), ("math.vector", json!({"x": {"$range": 40}})), ("test.add", json!({"a": [[1, 2], [3, 4], [5, 6], [7, 8]]}))] {
        for stop in [0, 1, 7, 40, 90, 400] {
            let mut caller = EffectCaller::new();
            let mut input = Some(decode_input(&input));
            let OperatorPlanAdmission::Job(mut job) = admit(&registry, id, &mut input, &mut caller, true).unwrap() else { panic!("a list admits a mapped run") };
            let mut finished = false;
            for _ in 0..stop {
                let grant = granted(true, step_demand(job.as_ref()));
                if let OperatorJobStep::Done(output) = caller.turn(grant, WORK, |cx| job.step(cx).unwrap().0) {
                    output.retire_cold();
                    finished = true;
                    break;
                }
            }
            job.cancel();
            if !finished {
                assert!(matches!(caller.turn(generous(), WORK, |cx| job.step(cx).unwrap().0), OperatorJobStep::Cancelled(_)), "{id} after {stop} turns");
            }
            close(&mut job, &mut caller, true);
        }
    }
    drop(registry);
    retire(retirement);
}

#[test]
fn a_mapped_run_needs_the_shared_registry() {
    let registry = registry();
    let mut input = Some(decode_input(&json!({"a": [1]})));
    let mut cursor = OperatorPlanCursor::new();
    let refusal = (0..TURNS).find_map(|_| registry.dispatch_job("test.add", &mut input, &mut cursor, generous()).err()).expect("a plain registry refuses");
    assert!(refusal.to_string().contains("shared registry"), "{refusal}");
    input.take().unwrap().retire_cold();
    registry.retire_cold();
}

#[test]
fn a_list_fills_a_single_input_on_the_wire() {
    for wire in fixture()["wires"].as_array().unwrap() {
        let items: Vec<String> = wire["output"]["items"].as_array().unwrap().iter().map(|entry| entry.as_str().unwrap().into()).collect();
        let output = channel(&wire["output"]).with_item_types(&items);
        assert_eq!(Registry::channel_compatible(&output, &channel(&wire["input"])), wire["compatible"].as_bool().unwrap(), "{}", wire["name"]);
    }
}

#[test]
fn lists_run_in_step_by_the_longest_one() {
    let fixture = fixture();
    let size = |value: &Json| value.as_u64().unwrap() as usize;
    for case in fixture["broadcast"]["rows"].as_array().unwrap() {
        assert_eq!(broadcast_rows(case["lengths"].as_array().unwrap().iter().map(size)), size(&case["rows"]), "{case}");
    }
    for case in fixture["broadcast"]["items"].as_array().unwrap() {
        assert_eq!(broadcast_item(size(&case["length"]), size(&case["row"])), size(&case["item"]), "{case}");
    }
}
