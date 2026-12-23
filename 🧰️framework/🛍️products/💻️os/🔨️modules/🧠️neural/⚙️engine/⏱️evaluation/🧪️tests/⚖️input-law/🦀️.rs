//! ⚖️ The shared node input cases, run through the whole-graph walk and the step-wise evaluator, which must answer alike.

use super::*;
use semio_framework_value::retirement::controlled::ControlledRetirement;
use semio_framework_value::{RetirementDemand, retained_clone::RetainedCloneGrant};
use semio_framework_value_ordered::ordered::SharedOwner;
use semio_os_kernel_neural_engine_model::PendingOperatorMetadata;
use semio_os_kernel_neural_engine_model::testkit::EffectCaller;
use semio_os_kernel_neural_engine_registry::RegistryRetirement;
use serde_json::Value as Json;
use std::mem::ManuallyDrop;

pub(super) const WORK: u64 = 1 << 20;

pub(super) enum Behaviour { Echo, Constant, Fail }

impl Operator for Behaviour {
    fn step_plan(&self, input: Dictionary, grant: RetainedCloneGrant) -> Result<(OperatorPlanAdmission, RetainedCloneProgress), (EvalError, Dictionary)> { OperatorPlanAdmission::immediate(input, grant) }
    fn next_plan_copy_byte_demand(&self, _: &Dictionary) -> Result<usize, ValueError> { Ok(0) }
    fn next_plan_capacity_byte_demand(&self, _: &Dictionary, _: usize) -> Result<usize, ValueError> { Ok(0) }
    fn next_plan_release_byte_demand(&self, _: &Dictionary) -> Result<usize, ValueError> { Ok(0) }
    fn next_plan_depth_demand(&self, _: &Dictionary) -> Result<usize, ValueError> { Ok(1) }
    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        match self {
            Self::Echo => Ok(Dictionary::new().insert("seen", Value::Dictionary(input.clone()))),
            Self::Constant => Ok(Dictionary::new().insert("seen", Value::Dictionary(Dictionary::new()))),
            Self::Fail => Err(EvalError::InvalidInput("boom".into())),
        }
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

pub(super) fn plain(dictionary: &Dictionary) -> Json {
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

pub(super) fn registry(fixture: &Json) -> (SharedRegistry, RegistryRetirement, HistoryFoldIndex<String, OperatorInfo>) {
    let mut registry = Registry::new();
    let mut infos = HistoryFoldIndex::new();
    for row in fixture["operators"].as_array().unwrap() {
        let id = row["id"].as_str().unwrap();
        let inputs = row["inputs"].as_array().unwrap().iter().map(|channel| {
            let mut spec = ChannelSpec::any(channel["name"].as_str().unwrap());
            spec.default = channel.get("default").map(value);
            if let Some(symbol) = channel.get("cardinality") {
                spec.cardinality = Cardinality::from_symbol(symbol.as_str().unwrap()).unwrap();
            }
            spec
        }).collect();
        let variadic_input = row.get("variadic").map(|variadic| VariadicSpec { slot_key: variadic["slot"].as_str().unwrap().into(), min: variadic["min"].as_u64().unwrap() as usize, max: None });
        let info = OperatorInfo { id: id.into(), extension: "test".into(), name: id.into(), inputs, variadic_input, outputs: vec![ChannelSpec::provides("seen", Vec::new())], ..Default::default() };
        infos.insert(id.to_string(), info.clone()).map(ColdRetire::retire_cold);
        let operator: Box<dyn Operator> = match row["behaviour"].as_str().unwrap() {
            "echo" => Box::new(Behaviour::Echo),
            "constant" => Box::new(Behaviour::Constant),
            "fail" => Box::new(Behaviour::Fail),
            _ => Box::new(Contributed(ManuallyDrop::new(SharedOwner::from_cold(PendingOperatorMetadata { extension_id: "test".into(), operator_id: id.into() })))),
        };
        let schemas = row.get("schemas").map_or_else(Vec::new, |schemas| schemas.as_array().unwrap().iter().map(|schema| schema.as_str().unwrap().to_string()).collect());
        registry.register_operator(info, vec![OperatorImpl { schemas, operator }], &[]);
    }
    let (reader, retirement) = SharedRegistry::new(registry);
    (reader, retirement, infos)
}

pub(super) fn tree(json: &Json) -> Tree {
    let text = |entry: &Json| entry.as_str().unwrap().to_string();
    Tree {
        neurons: json["nodes"].as_array().unwrap().iter().map(|node| Neuron { id: text(&node["id"]), kind: text(&node["kind"]), params: dictionary(node["params"].as_object().unwrap()), tree: node.get("tree").map(|body| Box::new(tree(body))) }).collect(),
        synapses: json["edges"].as_array().unwrap().iter().enumerate().map(|(index, edge)| Synapse { id: index.to_string(), from: text(&edge[0]), to: text(&edge[1]), from_port: text(&edge[2]), to_port: text(&edge[3]) }).collect(),
    }
}

fn answer(cache: &NeuralCache, pending: &[PendingExtensionEval]) {
    for request in pending {
        let input: Json = serde_json::from_str(&request.input_json).unwrap();
        cache.seed(request.node_hash, Dictionary::new().insert("seen", value(&input))).unwrap();
    }
}

fn requests(pending: &[PendingExtensionEval]) -> Vec<(String, u64, Json)> {
    pending.iter().map(|request| (request.operator_id.clone(), request.node_hash, serde_json::from_str(&request.input_json).unwrap())).collect()
}

fn check(row: &Json, runner: &str, channels: &EvalChannels) {
    for (id, expected) in row["expect"].as_object().unwrap() {
        assert_eq!(channels.inputs.get(id).map(plain).as_ref(), Some(&expected["inputs"]), "{runner} {} inputs of {id}", row["id"]);
        assert_eq!(channels.outputs.get(id).map(plain).as_ref(), Some(&expected["outputs"]), "{runner} {} outputs of {id}", row["id"]);
    }
}

pub(super) fn grant(copy: usize, demand: RetirementDemand) -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: copy.max(demand.copy_bytes), maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth }
}

#[derive(semio_framework_value::RetireOwned)]
pub(super) struct Finished(EvalChannels);

pub(super) fn drain(channels: EvalChannels) {
    let mut caller = EffectCaller::new();
    let mut owner = ControlledRetirement::new(Finished(channels)).unwrap_or_else(|_| unreachable!("channels declare retirement"));
    while !owner.terminal_is_empty() {
        let copy = owner.next_copy_byte_demand().unwrap().max(1 << 16);
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: copy, maximum_capacity_bytes: owner.next_capacity_byte_demand(copy).unwrap(), maximum_release_bytes: owner.next_release_byte_demand().unwrap(), maximum_depth: owner.next_depth_demand().unwrap() };
        caller.poll(grant, WORK, |effect| owner.step(copy, effect)).unwrap();
    }
}

fn stepped(row: &Json, source: &Tree, infos: &HistoryFoldIndex<String, OperatorInfo>, registry: &SharedRegistry, cache: &SharedOwner<NeuralCache>, copy: usize) -> BudgetedEval {
    let mut state = BudgetedEvalState::new(SharedOwner::from_cold(source.clone()), SharedOwner::from_cold(HistoryFoldIndex::new()), HistoryFoldIndex::new(), SharedOwner::from_cold(infos.clone()), registry.clone(), None).with_cache(cache.clone());
    let mut caller = EffectCaller::new();
    let mut idle = 0;
    let complete = loop {
        let demand = state.next_step_demands(copy).unwrap();
        let grant = grant(copy, demand);
        match caller.turn(grant, WORK, |context| state.step(context)).unwrap_or_else(|error| panic!("stepped {}: {error:?}", row["id"])) {
            BudgetedEvalStep::Complete(complete) => break complete,
            BudgetedEvalStep::Working => {
                let progress = state.normal_step_progress();
                assert!(progress.fits(grant), "stepped {}: grant {grant:?} progress {progress:?}", row["id"]);
                idle = if progress == RetainedCloneProgress::default() { idle + 1 } else { 0 };
                assert!(idle < 256, "stepped {} stalled with demand {demand:?}", row["id"]);
            }
        }
    };
    state.begin_close();
    while !state.terminal_is_empty() {
        let grant = grant(copy, state.next_close_demands(copy).unwrap());
        caller.poll(grant, WORK, |effect| state.close_step(grant.maximum_copy_bytes, effect)).unwrap();
    }
    complete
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

#[test]
fn both_evaluators_assemble_every_node_input_alike() {
    let fixture: Json = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let (reader, mut retirement, infos) = registry(&fixture);
    let undeclared = HistoryFoldIndex::new();
    for row in fixture["cases"].as_array().unwrap() {
        let source = tree(row);
        for infos in [&infos, &undeclared] {
            let cache = ColdOwner::new(NeuralCache::new());
            let mut walked_requests = Vec::new();
            loop {
                let walked = Evaluator::new(&reader).evaluate_channels_budgeted(&source, &HashMap::new(), infos, &mut |kind, input| reader.dispatch(kind, input), &cache, &HashSet::new(), None, EvalStepBudget::UNBOUNDED, &|_| true).unwrap();
                let again = !walked.pending_extensions.is_empty();
                if again {
                    walked_requests.extend(requests(&walked.pending_extensions));
                    answer(&cache, &walked.pending_extensions);
                } else {
                    check(row, "plain", &walked.channels);
                }
                walked.channels.retire_cold();
                if !again {
                    break;
                }
            }
            for copy in [1, 1 << 16] {
                let cache = SharedOwner::from_cold(NeuralCache::new());
                let mut stepped_requests = Vec::new();
                loop {
                    let complete = stepped(row, &source, infos, &reader, &cache, copy);
                    let again = !complete.pending_extensions.is_empty();
                    if again {
                        stepped_requests.extend(requests(&complete.pending_extensions));
                        answer(&cache, &complete.pending_extensions);
                    } else {
                        check(row, "stepped", &complete.channels);
                    }
                    drain(complete.channels);
                    if !again {
                        break;
                    }
                }
                assert_eq!(stepped_requests, walked_requests, "{} extension requests", row["id"]);
                close_cache(cache);
            }
        }
    }
    drop(reader);
    let mut caller = EffectCaller::new();
    while !retirement.terminal_is_empty() {
        let copy = retirement.next_copy_byte_demand().unwrap().max(1 << 16);
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: copy, maximum_capacity_bytes: retirement.next_capacity_byte_demand(copy).unwrap(), maximum_release_bytes: retirement.next_release_byte_demand().unwrap(), maximum_depth: retirement.next_depth_demand().unwrap() };
        caller.poll(grant, WORK, |effect| retirement.close_step(copy, effect)).unwrap();
    }
}
