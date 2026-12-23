//! 🧭️ The shared operator cases: every registered operator evaluates its case to the expected values or refusal, is fully
//! described in both languages, and a staged computation reports progress and leaves nothing behind when cancelled.

use super::*;
use neural_engine::{ColdOwner, OperatorJob, OperatorJobStep, OperatorPlanAdmission, OperatorPlanCursor, OperatorPlanStep, Value};
use semio_framework_job::{close_original_source_effect_step, Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_test_fixtures::fixture_text;
use semio_framework_value::{RetainedCloneGrant as Grant, RetirementDemand};
use std::collections::{BTreeMap, BTreeSet};

const STOCK: Grant = Grant { maximum_items: 32768, maximum_copy_bytes: 128 << 20, maximum_capacity_bytes: 256 << 20, maximum_release_bytes: 512 << 20, maximum_depth: 4096 };
const TURN: Grant = Grant { maximum_items: 1, maximum_copy_bytes: 4096, ..STOCK };
const LIMIT: usize = 65_536;

fn fixture() -> serde_json::Value {
    serde_json::from_str(fixture_text!("../../../🧫️fixtures/🧭️modelling/🔣️.json")).unwrap()
}

fn session() -> &'static Session {
    static SESSION: std::sync::OnceLock<Session> = std::sync::OnceLock::new();
    SESSION.get_or_init(Session::new)
}

fn xyz(value: &serde_json::Value) -> [f64; 3] {
    [value[0].as_f64().unwrap(), value[1].as_f64().unwrap(), value[2].as_f64().unwrap()]
}

fn listed(items: impl IntoIterator<Item = Value>) -> Value {
    Value::Dictionary(items.into_iter().enumerate().fold(Dictionary::with_schema("list"), |list, (index, item)| list.insert(index.to_string(), item)))
}

struct World {
    registry: ColdOwner<Registry>,
    shapes: serde_json::Value,
    built: BTreeMap<String, ColdOwner<Dictionary>>,
}

impl World {
    fn new() -> Self {
        Self { registry: ColdOwner::new(module_registry(session())), shapes: fixture()["shapes"].clone(), built: BTreeMap::new() }
    }

    fn value(&mut self, value: &serde_json::Value) -> Value {
        match value {
            serde_json::Value::Number(number) => Value::Dictionary(number_dictionary(number.as_f64().unwrap())),
            serde_json::Value::String(text) => Value::Dictionary(text_dictionary(text.clone())),
            serde_json::Value::Bool(flag) => Value::Dictionary(Dictionary::with_schema("boolean").insert("value", Value::Atom(neural_engine::Atom::Boolean(*flag)))),
            serde_json::Value::Array(_) => Value::Dictionary(point_dictionary(xyz(value))),
            object if object.get("ref").is_some() => self.reference(object["ref"].as_str().unwrap()),
            object if object.get("list").is_some() => {
                let items: Vec<Value> = object["list"].as_array().unwrap().iter().map(|item| self.value(item)).collect();
                listed(items)
            }
            object => {
                let frame = &object["plane"];
                let (normal, x) = (xyz(&frame[2]), xyz(&frame[1]));
                let y = [normal[1] * x[2] - normal[2] * x[1], normal[2] * x[0] - normal[0] * x[2], normal[0] * x[1] - normal[1] * x[0]];
                Value::Dictionary(
                    Dictionary::with_schema("plane")
                        .insert("origin", Value::Dictionary(point_dictionary(xyz(&frame[0]))))
                        .insert("xAxis", Value::Dictionary(vector_dictionary(x)))
                        .insert("yAxis", Value::Dictionary(vector_dictionary(y)))
                        .insert("normal", Value::Dictionary(vector_dictionary(normal))),
                )
            }
        }
    }

    fn reference(&mut self, path: &str) -> Value {
        let (shape, rest) = path.split_once('.').unwrap();
        if !self.built.contains_key(shape) {
            let row = self.shapes[shape].clone();
            let output = self.run(row["operator"].as_str().unwrap(), &row["input"]).unwrap_or_else(|error| panic!("shape {shape}: {error}"));
            self.built.insert(shape.to_string(), output);
        }
        member(&self.built[shape], rest).unwrap_or_else(|| panic!("shape {shape} has no {rest}"))
    }

    fn run(&mut self, operator: &str, given: &serde_json::Value) -> Result<ColdOwner<Dictionary>, String> {
        let mut entries: BTreeMap<String, Value> = self.registry.operator_info(operator).unwrap_or_else(|| panic!("{operator} is not registered")).inputs.iter().filter_map(|channel| Some((channel.name.clone(), channel.default.as_ref()?.clone()))).collect();
        for (name, value) in given.as_object().unwrap() {
            let value = self.value(value);
            entries.insert(name.clone(), value);
        }
        let input = entries.into_iter().fold(Dictionary::new(), |input, (name, value)| input.insert(name, value));
        self.registry.dispatch_cold(operator, input).map_err(|error| format!("{error:?}"))
    }

    fn measured(&mut self, operator: &str, channel: &str, geometry: &Value) -> Result<Value, String> {
        let input = Dictionary::new().insert("geometry", geometry.clone());
        let output = self.registry.dispatch_cold(operator, input).map_err(|error| format!("{error:?}"))?;
        Ok(output.get(channel).cloned().expect("measure output"))
    }
}

fn member(output: &Dictionary, path: &str) -> Option<Value> {
    let mut parts = path.split('.');
    let mut value = output.get(parts.next()?)?.clone();
    for part in parts {
        value = value.as_dictionary()?.get(part)?.clone();
    }
    Some(value)
}

fn items(value: &Value) -> Vec<Value> {
    let dictionary = value.as_dictionary().expect("a list");
    if dictionary.schema() != Some("list") {
        return vec![value.clone()];
    }
    list_indices(dictionary).into_iter().map(|index| dictionary.get(&index.to_string()).unwrap().clone()).collect()
}

fn scalar(value: &Value) -> Option<f64> {
    value.as_dictionary()?.get("value")?.as_atom()?.as_f64()
}

fn triple(value: &Value) -> Option<[f64; 3]> {
    let dictionary = value.as_dictionary()?;
    let axis = |name: &str| dictionary.get(name)?.as_atom()?.as_f64();
    Some([axis("x")?, axis("y")?, axis("z")?])
}

fn text_of(value: &Value) -> Option<String> {
    Some(value.as_dictionary()?.get("value")?.as_atom()?.as_str()?.to_string())
}

fn close_to(actual: f64, expected: f64, tolerance: f64) -> bool {
    (actual - expected).abs() <= tolerance * expected.abs().max(1.0)
}

fn check(world: &mut World, output: &Dictionary, expected: &serde_json::Value, tolerance: f64) -> Result<(), String> {
    let channel = expected["channel"].as_str().unwrap();
    let value = member(output, channel).ok_or_else(|| format!("no output {channel}"))?;
    for (kind, wanted) in expected.as_object().unwrap() {
        let matches = |actual: Option<[f64; 3]>| actual.is_some_and(|actual| actual.iter().zip(xyz(wanted)).all(|(a, b)| close_to(*a, b, tolerance)));
        let (ok, actual) = match kind.as_str() {
            "channel" => continue,
            "number" => (scalar(&value).is_some_and(|actual| close_to(actual, wanted.as_f64().unwrap(), tolerance)), format!("{:?}", scalar(&value))),
            "point" => (matches(triple(&value)), format!("{:?}", triple(&value))),
            "origin" | "xAxis" | "normal" => {
                let actual = value.as_dictionary().and_then(|plane| plane.get(kind)).and_then(triple);
                (matches(actual), format!("{actual:?}"))
            }
            "count" => {
                let count = items(&value).len();
                (count as u64 == wanted.as_u64().unwrap(), count.to_string())
            }
            "prefix" => (text_of(&value).is_some_and(|actual| actual.starts_with(wanted.as_str().unwrap())), format!("{:.16?}", text_of(&value))),
            "text" => (text_of(&value).as_deref() == wanted.as_str(), format!("{:?}", text_of(&value))),
            "texts" => {
                let actual: Vec<String> = items(&value).iter().filter_map(text_of).collect();
                (actual.iter().map(String::as_str).eq(wanted.as_array().unwrap().iter().map(|text| text.as_str().unwrap())), format!("{actual:?}"))
            }
            "volume" | "area" | "length" => {
                let mut sum = 0.0;
                for item in items(&value) {
                    sum += scalar(&world.measured(&format!("brep.measure.{kind}"), kind, &item)?).ok_or("a measure without a value")?;
                }
                (close_to(sum, wanted.as_f64().unwrap(), tolerance), sum.to_string())
            }
            "onEllipse" => {
                let input = Dictionary::new().insert("curve", value.clone()).insert("count", Value::Dictionary(number_dictionary(32.0)));
                let output = world.registry.dispatch_cold("brep.curve.divide", input).map_err(|error| format!("{error:?}"))?;
                let points: Vec<[f64; 3]> = items(output.get("points").ok_or("no points")?).iter().filter_map(triple).collect();
                let (a, b) = (wanted[0].as_f64().unwrap(), wanted[1].as_f64().unwrap());
                let [x, y] = [points[0][0] / a, points[0][1] / a];
                let off = points.iter().map(|point| (((point[0] * x + point[1] * y) / a).powi(2) + ((point[1] * x - point[0] * y) / b).powi(2) - 1.0).abs()).fold(0.0, f64::max);
                (points.len() > 32 && off <= tolerance, off.to_string())
            }
            "joints" => {
                let count = scalar(&world.measured("brep.topology.vertices", "count", &value)?);
                (count == wanted.as_f64(), format!("{count:?}"))
            }
            "centroid" => {
                let center = world.measured("brep.measure.centerOfMass", "center", &value)?;
                (matches(triple(&center)), format!("{:?}", triple(&center)))
            }
            other => panic!("unknown expectation {other}"),
        };
        if !ok {
            return Err(format!("{channel} {kind}: expected {wanted}, got {actual}"));
        }
    }
    Ok(())
}

#[semio_framework_async_macros::async_test]
async fn every_case_answers_its_expected_values_or_refusal() {
    let _serial = super::tests::test_serial().await;
    let fixture = fixture();
    let tolerance = fixture["tolerance"].as_f64().unwrap();
    let mut world = World::new();
    let mut failures = Vec::new();
    for case in fixture["cases"].as_array().unwrap() {
        let (name, operator) = (case["name"].as_str().unwrap(), case["operator"].as_str().unwrap());
        eprintln!("case: {name}");
        match (world.run(operator, &case["input"]), case["refusal"].as_str()) {
            (Ok(output), None) => {
                if let Some(wanted) = case["notices"].as_array() {
                    let codes: Vec<String> = neural_engine::output_notices(&output).iter().map(|found| found.notice.code.to_string()).collect();
                    if !codes.iter().map(String::as_str).eq(wanted.iter().filter_map(serde_json::Value::as_str)) {
                        failures.push(format!("{name} [{operator}]: expected the notices {wanted:?}, got {codes:?}"));
                    }
                }
                for expected in case["expect"].as_array().into_iter().flatten() {
                    if let Err(failure) = check(&mut world, &output, expected, tolerance) {
                        failures.push(format!("{name} [{operator}]: {failure}"));
                    }
                }
            }
            (Ok(_), Some(refusal)) => failures.push(format!("{name} [{operator}]: expected the refusal {refusal:?}, got an answer")),
            (Err(error), Some(refusal)) if error.contains(refusal) => {}
            (Err(error), _) => failures.push(format!("{name} [{operator}]: {error}")),
        }
    }
    assert!(failures.is_empty(), "{} failing cases:\n{}", failures.len(), failures.join("\n"));
}

#[semio_framework_async_macros::async_test]
async fn every_operator_has_a_case_and_is_described_in_both_languages() {
    let _serial = super::tests::test_serial().await;
    let fixture = fixture();
    let covered: BTreeSet<&str> = fixture["cases"].as_array().unwrap().iter().map(|case| case["operator"].as_str().unwrap()).collect();
    let translations: serde_json::Value = serde_json::from_str(semio_s_plugin_flow_brep_mesh::TRANSLATIONS).unwrap();
    let registry = ColdOwner::new(module_registry(session()));
    let mut failures = Vec::new();
    let mut described = BTreeSet::new();
    for info in registry.operator_infos() {
        let id = info.id.as_str();
        if !covered.contains(id) {
            failures.push(format!("{id}: no case"));
        }
        described.insert(id.to_string());
        let row = &translations[id];
        for language in ["en", "de"] {
            for field in ["name", "summary"] {
                if row[field][language].as_str().is_none_or(|text| text.is_empty() || text == id) {
                    failures.push(format!("{id}: no {language} {field}"));
                }
            }
            for channel in info.inputs.iter().chain(info.outputs.iter()) {
                if row["channels"][&channel.name][language].as_str().is_none_or(|text| text.is_empty() || text == channel.name) {
                    failures.push(format!("{id}: no {language} text for channel {}", channel.name));
                }
            }
        }
        if !info.icon.starts_with("emoji:") || info.name.is_empty() || info.summary.is_empty() || info.summary.chars().count() > 80 {
            failures.push(format!("{id}: icon {:?}, name {:?}, summary {:?}", info.icon, info.name, info.summary));
        }
        if info.abbreviation.is_empty() || info.abbreviation.chars().count() > 4 {
            failures.push(format!("{id}: abbreviation {:?}", info.abbreviation));
        }
        for channel in info.inputs.iter().chain(info.outputs.iter()) {
            if !(1..=2).contains(&channel.code.chars().count()) || channel.full_name.is_empty() {
                failures.push(format!("{id}: channel {} has code {:?} and full name {:?}", channel.name, channel.code, channel.full_name));
            }
        }
    }
    for id in translations.as_object().unwrap().keys().filter(|id| !described.contains(*id)) {
        failures.push(format!("{id}: translated but not registered"));
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

fn caller() -> OriginalJobFixtureCaller {
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(81), Generation(1), STOCK, || Some(1000), 500_000, 8_000_000);
    caller.retain_dispatch().expect("the job retains its dispatch across turns");
    caller
}

fn admit(world: &mut World, operator: &str, given: &serde_json::Value) -> Box<dyn OperatorJob> {
    let mut input = Dictionary::new();
    for channel in &world.registry.operator_info(operator).unwrap().inputs {
        if let Some(default) = channel.default.as_ref() {
            input = input.insert(channel.name.clone(), default.clone());
        }
    }
    for (name, value) in given.as_object().unwrap() {
        let value = world.value(value);
        input = input.insert(name.clone(), value);
    }
    let mut input = Some(input);
    let mut plan = OperatorPlanCursor::new();
    for _ in 0..LIMIT {
        match world.registry.dispatch_job(operator, &mut input, &mut plan, STOCK).unwrap() {
            OperatorPlanStep::Working => {}
            OperatorPlanStep::Admitted(OperatorPlanAdmission::Job(job)) => return job,
            _ => panic!("{operator} must admit a job"),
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
                    assert_eq!(receipt, job.normal_step_progress());
                    polled = Some(step);
                    Ok(())
                })
            })
        })
        .unwrap();
    polled.expect("the job was polled")
}

fn close(job: &mut dyn OperatorJob, caller: &mut OriginalJobFixtureCaller) {
    for _ in 0..LIMIT {
        if job.terminal_is_empty() {
            return;
        }
        let body = TURN.maximum_copy_bytes.max(job.next_close_copy_byte_demand().unwrap());
        let grant = Grant { maximum_copy_bytes: body, ..TURN };
        let demand = RetirementDemand { copy_bytes: job.next_close_copy_byte_demand().unwrap(), capacity_bytes: job.next_close_capacity_byte_demand(body).unwrap(), release_bytes: job.next_close_release_byte_demand().unwrap(), depth: job.next_close_depth_demand().unwrap() };
        let work = job.next_close_work_demand(body).unwrap();
        caller.refreshed_turn(grant, |cx| cx.with_original_retirement(|cx| cx.with_original_work_loan(work, 1500, |cx| close_original_source_effect_step(cx, demand, |effect| job.close_step(effect)).map(|_| ())))).unwrap();
    }
    panic!("the job kept custody")
}

fn live_handles() -> usize {
    session().with_kernel_read(|kernel| Ok(kernel.live_handles().len())).unwrap()
}

#[semio_framework_async_macros::async_test]
async fn a_staged_computation_reports_progress_and_cancellation_leaves_nothing_behind() {
    let _serial = super::tests::test_serial().await;
    let mut world = World::new();
    let given = serde_json::json!({"geometry": {"ref": "box.solid"}, "curve": {"ref": "line.curve"}, "count": 5});
    for reference in ["box.solid", "line.curve"] {
        world.reference(reference);
    }
    let before = live_handles();
    let mut cancelling = caller();

    let mut job = admit(&mut world, "brep.xform.curveArray", &given);
    for _ in 0..3 {
        assert!(matches!(poll(job.as_mut(), &mut cancelling), OperatorJobStep::Working(_)));
    }
    let halfway = job.progress();
    assert!(halfway.units_done > 0 && halfway.units_total > halfway.units_done, "{halfway:?}");
    assert!(live_handles() > before, "copies exist while the job runs");
    job.cancel();
    assert!(matches!(poll(job.as_mut(), &mut cancelling), OperatorJobStep::Cancelled(_)));
    close(job.as_mut(), &mut cancelling);
    assert_eq!(live_handles(), before);
    drop(job);
    let stock = cancelling.stock();
    cancelling.retire(stock);

    let mut caller = caller();
    let mut job = admit(&mut world, "brep.xform.curveArray", &given);
    let mut last = 0;
    let output = (0..LIMIT)
        .find_map(|_| match poll(job.as_mut(), &mut caller) {
            OperatorJobStep::Working(progress) => {
                assert!(progress.units_done >= last && progress.units_total > progress.units_done);
                last = progress.units_done;
                None
            }
            OperatorJobStep::Done(output) => Some(ColdOwner::new(output)),
            OperatorJobStep::Cancelled(_) => panic!("cancelled without a request"),
        })
        .expect("the job finishes");
    close(job.as_mut(), &mut caller);
    assert_eq!(items(output.get("copies").unwrap()).len(), 5);
    assert_eq!(live_handles(), before + 5);
    drop(job);
    let stock = caller.stock();
    caller.retire(stock);
}
