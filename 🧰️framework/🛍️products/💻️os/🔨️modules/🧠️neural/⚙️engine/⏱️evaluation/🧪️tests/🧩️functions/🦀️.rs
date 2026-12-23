//! 🧪️ The shared function, loop and node-error cases, run by both evaluators.

use super::*;
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_framework_value::{RetirementDemand, retained_clone::RetainedCloneGrant};
use semio_framework_value_ordered::ordered::SharedOwner;
use semio_os_kernel_neural_engine_model::PendingOperatorMetadata;
use semio_os_kernel_neural_engine_model::testkit::EffectCaller;
use semio_os_kernel_neural_engine_registry::RegistryRetirement;
use serde_json::Value as Json;
use std::mem::ManuallyDrop;
use std::sync::atomic::{AtomicUsize, Ordering};

const WORK: u64 = 1 << 20;
static FAILING_CALLS: AtomicUsize = AtomicUsize::new(0);

enum Calculation { Add, Less, Fail, Keys, Try, IsError, Message }

fn integer(input: &Dictionary, key: &str) -> Result<i64, EvalError> {
    let found = input.get(key).and_then(evaluation::function::scalar);
    match found { Some(Atom::Integer(number)) => Ok(*number), _ => Err(EvalError::MissingInput(key.into())) }
}

fn caught(input: &Dictionary) -> Option<&Dictionary> {
    input.get("value").and_then(Value::as_dictionary).filter(|failure| failure.schema() == Some("error"))
}

impl Operator for Calculation {
    fn step_plan(&self, input: Dictionary, grant: RetainedCloneGrant) -> Result<(OperatorPlanAdmission, RetainedCloneProgress), (EvalError, Dictionary)> { OperatorPlanAdmission::immediate(input, grant) }
    fn next_plan_copy_byte_demand(&self, _: &Dictionary) -> Result<usize, ValueError> { Ok(0) }
    fn next_plan_capacity_byte_demand(&self, _: &Dictionary, _: usize) -> Result<usize, ValueError> { Ok(0) }
    fn next_plan_release_byte_demand(&self, _: &Dictionary) -> Result<usize, ValueError> { Ok(0) }
    fn next_plan_depth_demand(&self, _: &Dictionary) -> Result<usize, ValueError> { Ok(1) }
    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        Ok(match self {
            Self::Add => Dictionary::new().insert("sum", Value::Atom(Atom::Integer(integer(input, "a")? + integer(input, "b")?))),
            Self::Less => Dictionary::new().insert("less", Value::Atom(Atom::Boolean(integer(input, "a")? < integer(input, "b")?))),
            Self::Keys => Dictionary::new().insert("sum", Value::Atom(Atom::Integer(input.len() as i64))),
            Self::Try => Dictionary::new().insert("sum", input.get(if caught(input).is_some() { "fallback" } else { "value" }).cloned().ok_or_else(|| EvalError::MissingInput("fallback".into()))?),
            Self::IsError => Dictionary::new().insert("sum", Value::Atom(Atom::Boolean(caught(input).is_some()))),
            Self::Message => Dictionary::new().insert("sum", caught(input).and_then(|failure| failure.get("message")).cloned().unwrap_or_else(|| Value::Atom(Atom::String(String::new())))),
            Self::Fail => {
                FAILING_CALLS.fetch_add(1, Ordering::SeqCst);
                return Err(EvalError::InvalidInput("boom".into()));
            }
        })
    }
}

struct Contributed(ManuallyDrop<SharedOwner<PendingOperatorMetadata>>);

impl Operator for Contributed {
    fn receives_lists_whole(&self) -> bool { true }
    fn step_plan(&self, input: Dictionary, grant: RetainedCloneGrant) -> Result<(OperatorPlanAdmission, RetainedCloneProgress), (EvalError, Dictionary)> { OperatorPlanAdmission::pending(&self.0, input, grant) }
    fn next_plan_copy_byte_demand(&self, _: &Dictionary) -> Result<usize, ValueError> { Ok(0) }
    fn next_plan_capacity_byte_demand(&self, _: &Dictionary, _: usize) -> Result<usize, ValueError> { Ok(0) }
    fn next_plan_release_byte_demand(&self, _: &Dictionary) -> Result<usize, ValueError> { Ok(0) }
    fn next_plan_depth_demand(&self, _: &Dictionary) -> Result<usize, ValueError> { Ok(1) }
    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        Err(EvalError::PendingExtension { extension_id: self.0.extension_id.clone(), operator_id: self.0.operator_id.clone(), node_hash: node_hash(&self.0.operator_id, input) })
    }
}

fn register(registry: &mut Registry, id: &str, inputs: &[&str], output: &str, operator: Box<dyn Operator>) {
    let info = OperatorInfo { id: id.into(), extension: "test".into(), name: id.into(), inputs: inputs.iter().map(|name| ChannelSpec::any(*name)).collect(), outputs: vec![ChannelSpec::provides(output, Vec::new())], ..Default::default() };
    registry.register_operator(info, vec![OperatorImpl { schemas: vec![], operator }], &[]);
}

fn catching(registry: &mut Registry, id: &str, inputs: &[&str], operator: Box<dyn Operator>) {
    let inputs = inputs.iter().map(|name| if *name == "value" { ChannelSpec::any(*name).accepting_errors() } else { ChannelSpec::any(*name) }).collect();
    let info = OperatorInfo { id: id.into(), extension: "test".into(), name: id.into(), inputs, outputs: vec![ChannelSpec::provides("sum", Vec::new())], ..Default::default() };
    registry.register_operator(info, vec![OperatorImpl { schemas: vec![], operator }], &[]);
}

fn registry() -> (SharedRegistry, RegistryRetirement) {
    let mut registry = Registry::new();
    register(&mut registry, "math.add", &["a", "b"], "sum", Box::new(Calculation::Add));
    register(&mut registry, "math.less", &["a", "b"], "less", Box::new(Calculation::Less));
    register(&mut registry, "test.fail", &["a"], "sum", Box::new(Calculation::Fail));
    register(&mut registry, "test.keys", &["a"], "sum", Box::new(Calculation::Keys));
    catching(&mut registry, "test.try", &["value", "fallback"], Box::new(Calculation::Try));
    catching(&mut registry, "test.isError", &["value"], Box::new(Calculation::IsError));
    catching(&mut registry, "test.message", &["value"], Box::new(Calculation::Message));
    let metadata = SharedOwner::from_cold(PendingOperatorMetadata { extension_id: "test".into(), operator_id: "ext.double".into() });
    register(&mut registry, "ext.double", &["a"], "sum", Box::new(Contributed(ManuallyDrop::new(metadata))));
    SharedRegistry::new(registry)
}

fn value(json: &Json) -> Value {
    match json {
        Json::Array(items) => Value::Dictionary(items.iter().enumerate().fold(Dictionary::with_schema("list"), |list, (index, item)| list.insert(index.to_string(), value(item)))),
        Json::Object(entries) => Value::Dictionary(dictionary(entries)),
        Json::Bool(flag) => Value::Atom(Atom::Boolean(*flag)),
        Json::Number(number) => Value::Atom(Atom::Integer(number.as_i64().unwrap())),
        Json::String(text) => Value::Atom(Atom::String(text.clone())),
        Json::Null => Value::Atom(Atom::Null),
    }
}

fn dictionary(entries: &serde_json::Map<String, Json>) -> Dictionary {
    entries.iter().fold(Dictionary::new(), |built, (key, entry)| built.insert(key.clone(), value(entry)))
}

fn plain(dictionary: &Dictionary) -> Json {
    if dictionary.schema() == Some("list") {
        return Json::Array((0..dictionary.len() - 1).map(|index| shown(dictionary.get(&index.to_string()).unwrap())).collect());
    }
    Json::Object(dictionary.iter().filter(|(key, _)| key.as_str() != FAULT_KEY).map(|(key, entry)| (key.clone(), shown(entry))).collect())
}

fn shown(value: &Value) -> Json {
    match value {
        Value::Dictionary(dictionary) => plain(dictionary),
        Value::Atom(atom) => serde_json::to_value(atom).unwrap(),
    }
}

fn tree(json: &Json) -> Tree {
    let text = |entry: &Json| entry.as_str().unwrap().to_string();
    Tree {
        neurons: json["nodes"].as_array().unwrap().iter().map(|node| Neuron { id: text(&node["id"]), kind: text(&node["kind"]), params: dictionary(node["params"].as_object().unwrap()), tree: node.get("tree").map(|body| Box::new(tree(body))) }).collect(),
        synapses: json["edges"].as_array().unwrap().iter().enumerate().map(|(index, edge)| Synapse { id: index.to_string(), from: text(&edge[0]), to: text(&edge[1]), from_port: text(&edge[2]), to_port: text(&edge[3]) }).collect(),
    }
}

fn answer(cache: &NeuralCache, pending: &[PendingExtensionEval]) {
    for request in pending {
        let input: Json = serde_json::from_str(&request.input_json).unwrap_or(Json::Null);
        let number = input["a"].as_i64().or_else(|| input["a"]["value"].as_i64());
        let number = number.unwrap_or_else(|| panic!("unreadable request {}", request.input_json));
        cache.seed(request.node_hash, Dictionary::new().insert("sum", Value::Atom(Atom::Integer(number * 2)))).unwrap();
    }
}

fn check(row: &Json, runner: &str, channels: &EvalChannels) {
    for (id, expected) in row.get("faults").and_then(Json::as_object).into_iter().flatten() {
        let found = channels.outputs.get(id).and_then(|output| output.get(FAULT_KEY)).map(shown);
        assert_eq!(found.as_ref(), Some(expected), "{runner} {} fault of {id}", row["id"]);
    }
    for (id, expected) in row["expect"].as_object().unwrap() {
        let found = channels.outputs.get(id).map(plain);
        assert_eq!(found.as_ref(), Some(expected), "{runner} {} node {id}", row["id"]);
    }
}

fn close_cache(cache: SharedOwner<NeuralCache>) {
    let mut caller = EffectCaller::new();
    let mut owner = NeuralCacheRetirement::new(cache);
    while !owner.terminal_is_empty() {
        let copy = owner.next_demand(1 << 16).unwrap().copy_bytes.max(1 << 16);
        let grant = grant(copy, owner.next_demand(copy).unwrap());
        caller.poll(grant, WORK, |effect| owner.close_step(copy, effect)).unwrap();
    }
}

fn grant(copy: usize, demand: RetirementDemand) -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: copy.max(demand.copy_bytes), maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth }
}

#[derive(semio_framework_value::RetireOwned)]
struct Finished(EvalChannels);

fn drain(channels: EvalChannels) {
    let mut caller = EffectCaller::new();
    let mut owner = ControlledRetirement::new(Finished(channels)).unwrap_or_else(|_| unreachable!("channels declare retirement"));
    while !owner.terminal_is_empty() {
        let copy = owner.next_copy_byte_demand().unwrap().max(1 << 16);
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: copy, maximum_capacity_bytes: owner.next_capacity_byte_demand(copy).unwrap(), maximum_release_bytes: owner.next_release_byte_demand().unwrap(), maximum_depth: owner.next_depth_demand().unwrap() };
        caller.poll(grant, WORK, |effect| owner.step(copy, effect)).unwrap();
    }
}

/// 👣️ One step-wise run; `stop` cancels before that turn. Answers the turns taken and the result.
fn stepped(source: &Tree, registry: &SharedRegistry, cache: &SharedOwner<NeuralCache>, copy: usize, stop: Option<usize>) -> (usize, Option<Result<BudgetedEval, String>>) {
    let dirty = source.neurons.iter().map(|node| (node.id.clone(), ())).collect();
    let mut state = BudgetedEvalState::new(SharedOwner::from_cold(source.clone()), SharedOwner::from_cold(HistoryFoldIndex::new()), dirty, SharedOwner::from_cold(HistoryFoldIndex::new()), registry.clone(), None).with_cache(cache.clone());
    let mut caller = EffectCaller::new();
    let (mut turns, mut idle, mut result) = (0, 0, None);
    while stop != Some(turns) {
        let demand = match state.next_step_demands(copy) {
            Ok(demand) => demand,
            Err(error) => {
                result = Some(Err(error.message.to_string()));
                break;
            }
        };
        let grant = grant(copy, demand);
        let step = caller.turn(grant, WORK, |context| state.step(context));
        turns += 1;
        match step {
            Ok(BudgetedEvalStep::Complete(complete)) => {
                result = Some(Ok(complete));
                break;
            }
            Ok(BudgetedEvalStep::Working) => {
                let progress = state.normal_step_progress();
                assert!(progress.fits(grant), "grant {grant:?} progress {progress:?}");
                idle = if progress == RetainedCloneProgress::default() { idle + 1 } else { 0 };
                assert!(idle < 256, "stalled at turn {turns} demand {demand:?}");
            }
            Err(error) => {
                result = Some(Err(format!("{error:?}")));
                break;
            }
        }
    }
    state.begin_close();
    let mut idle = 0;
    while !state.terminal_is_empty() {
        let grant = grant(copy, state.next_close_demands(copy).unwrap());
        let step = caller.poll(grant, WORK, |effect| state.close_step(grant.maximum_copy_bytes, effect)).unwrap();
        idle = if step.progress() == RetainedCloneProgress::default() { idle + 1 } else { 0 };
        assert!(idle < 256, "close stalled after turn {turns}");
    }
    (turns, result)
}

#[test]
fn functions_loops_and_node_errors_agree_in_both_evaluators() {
    let fixture: Json = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let (reader, mut retirement) = registry();
    for row in fixture["cases"].as_array().unwrap() {
        let source = tree(row);
        let calls = FAILING_CALLS.load(Ordering::SeqCst);
        for budget in [EvalStepBudget::UNBOUNDED, EvalStepBudget::dispatches(1)] {
            let cache = ColdOwner::new(NeuralCache::new());
            let mut waves = Vec::new();
            loop {
                let walked = Evaluator::new(&reader).evaluate_channels_budgeted(&source, &HashMap::new(), &HistoryFoldIndex::new(), &mut |kind, input| reader.dispatch(kind, input), &cache, &HashSet::new(), None, budget, &|_| true);
                let walked = match walked {
                    Err(error) => {
                        let expected = row["refused"].as_str().unwrap_or_else(|| panic!("{} refused: {error}", row["id"]));
                        assert!(error.to_string().contains(expected), "plain {}: {error}", row["id"]);
                        break;
                    }
                    Ok(walked) => walked,
                };
                assert!(row.get("refused").is_none(), "plain {} must be refused", row["id"]);
                if !walked.pending_extensions.is_empty() {
                    waves.push(walked.pending_extensions.len());
                    answer(&cache, &walked.pending_extensions);
                }
                let again = !walked.remaining.is_empty();
                if !again {
                    check(row, "plain", &walked.channels);
                    if budget == EvalStepBudget::UNBOUNDED && row.get("waves").is_some() {
                        waves.push(0);
                        assert_eq!(serde_json::to_value(&waves).unwrap(), row["waves"], "plain {}", row["id"]);
                    }
                }
                walked.channels.retire_cold();
                if !again {
                    break;
                }
            }
        }
        for copy in [1, 1 << 16] {
            let cache = SharedOwner::from_cold(NeuralCache::new());
            let mut waves = Vec::new();
            loop {
                let (_, result) = stepped(&source, &reader, &cache, copy, None);
                let complete = match result.expect("the run was not cancelled") {
                    Err(error) => {
                        let expected = row["refused"].as_str().unwrap_or_else(|| panic!("{} refused: {error}", row["id"]));
                        assert!(error.contains(expected), "stepped {}: {error}", row["id"]);
                        break;
                    }
                    Ok(complete) => complete,
                };
                assert!(row.get("refused").is_none(), "stepped {} must be refused", row["id"]);
                let again = !complete.pending_extensions.is_empty();
                waves.push(complete.pending_extensions.len());
                if again {
                    answer(&cache, &complete.pending_extensions);
                } else {
                    check(row, "stepped", &complete.channels);
                    if let Some(expected) = row.get("waves") {
                        assert_eq!(&serde_json::to_value(&waves).unwrap(), expected, "stepped {}", row["id"]);
                    }
                }
                drain(complete.channels);
                if !again {
                    break;
                }
            }
            close_cache(cache);
        }
        if row["forbidFail"] == Json::Bool(true) {
            assert_eq!(FAILING_CALLS.load(Ordering::SeqCst), calls, "{} ran a body it must not run", row["id"]);
        }
    }
    retire(&mut retirement, reader);
}

fn retire(retirement: &mut RegistryRetirement, reader: SharedRegistry) {
    drop(reader);
    let mut caller = EffectCaller::new();
    while !retirement.terminal_is_empty() {
        let copy = retirement.next_copy_byte_demand().unwrap().max(1 << 16);
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: copy, maximum_capacity_bytes: retirement.next_capacity_byte_demand(copy).unwrap(), maximum_release_bytes: retirement.next_release_byte_demand().unwrap(), maximum_depth: retirement.next_depth_demand().unwrap() };
        caller.poll(grant, WORK, |effect| retirement.close_step(copy, effect)).unwrap();
    }
}

#[test]
fn every_step_of_every_case_can_be_cancelled_and_closed() {
    let fixture: Json = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let (reader, mut retirement) = registry();
    let mut cancellations = 0;
    for row in fixture["cases"].as_array().unwrap() {
        let source = tree(row);
        let cache = SharedOwner::from_cold(NeuralCache::new());
        let (turns, result) = stepped(&source, &reader, &cache, 1 << 16, None);
        if let Some(Ok(complete)) = result {
            drain(complete.channels);
        }
        for stop in (0..turns).step_by(1 + turns / 2_000) {
            let (_, result) = stepped(&source, &reader, &cache, 1 << 16, Some(stop));
            assert!(result.is_none(), "{} finished before turn {stop}", row["id"]);
            cancellations += 1;
        }
        close_cache(cache);
    }
    println!("cancelled and closed {cancellations} runs");
    retire(&mut retirement, reader);
}

#[test]
fn a_conversion_is_put_on_a_wire_whose_value_types_differ_once() {
    let typed = |id: &str, input: &str, output: &str| OperatorInfo { id: id.into(), inputs: vec![ChannelSpec::any("a").with_value_types(&[input])], outputs: vec![ChannelSpec::provides("out", Vec::new()).with_value_types(&[output])], ..Default::default() };
    let infos: HashMap<&str, OperatorInfo> = [("source", typed("source", "text", "text")), ("sink", typed("sink", "number", "number")), ("parse", typed("parse", "text", "number"))].into_iter().collect();
    let body = serde_json::json!({"nodes":[{"id":"s","kind":"source","params":{}},{"id":"k","kind":"sink","params":{}}],"edges":[["s","k","out","a"]]});
    let mut graph = tree(&serde_json::json!({"nodes":[{"id":"f","kind":"cluster","params":{},"tree":body}],"edges":[]}));
    let between = |output: &ChannelSpec, input: &ChannelSpec| (!Registry::channel_compatible(output, input)).then(|| "parse".to_string());
    for _ in 0..2 {
        insert_conversions(&mut graph, &|kind| infos.get(kind), &between);
        let body = graph.neurons[0].tree.as_deref().unwrap();
        let wires: Vec<_> = body.synapses.iter().map(|wire| (wire.from.as_str(), wire.from_port.as_str(), wire.to.as_str(), wire.to_port.as_str())).collect();
        assert_eq!(wires, [("k~a", "out", "k", "a"), ("s", "out", "k~a", "a")]);
        assert_eq!(body.neurons[2].kind, "parse");
    }
    for info in infos.into_values() {
        info.retire_cold();
    }
}

/// ⏲️ The times of a body of three arithmetic nodes over 10,000 items and 10,000 rounds; run with `--ignored`.
#[test]
#[ignore = "a measurement, not a check"]
fn measure_ten_thousand_items_and_rounds() {
    let body = serde_json::json!({"nodes":[{"id":"state","kind":"input","params":{}},{"id":"item","kind":"input","params":{}},{"id":"a","kind":"math.add","params":{"b":1}},{"id":"b","kind":"math.add","params":{}},{"id":"c","kind":"math.add","params":{"b":1}},{"id":"out","kind":"output","params":{"channel":"state"}}],
        "edges":[["item","a","out","a"],["a","b","sum","a"],["state","b","out","b"],["b","c","sum","a"],["c","out","sum","v"]]});
    let items: Vec<i64> = (0..10_000).collect();
    let (reader, mut retirement) = registry();
    for (name, mode, state) in [("each", "each", serde_json::json!(1)), ("fold", "fold", serde_json::json!(1))] {
        let row = serde_json::json!({"nodes":[{"id":"f","kind":"cluster","params":{"mode":mode,"state":state,"items":items,"item":items},"tree":body}],"edges":[]});
        let source = tree(&row);
        let cache = ColdOwner::new(NeuralCache::new());
        let started = std::time::Instant::now();
        let walked = Evaluator::new(&reader).evaluate_channels_budgeted(&source, &HashMap::new(), &HistoryFoldIndex::new(), &mut |kind, input| reader.dispatch(kind, input), &cache, &HashSet::new(), None, EvalStepBudget::UNBOUNDED, &|_| true).unwrap();
        println!("plain {name} 10000: {:?}", started.elapsed());
        walked.channels.retire_cold();
        let shared = SharedOwner::from_cold(NeuralCache::new());
        let started = std::time::Instant::now();
        let (turns, result) = stepped(&source, &reader, &shared, 1 << 16, None);
        println!("step-wise {name} 10000: {:?} in {turns} turns, close included", started.elapsed());
        drain(result.unwrap().unwrap().channels);
        close_cache(shared);
    }
    retire(&mut retirement, reader);
}
