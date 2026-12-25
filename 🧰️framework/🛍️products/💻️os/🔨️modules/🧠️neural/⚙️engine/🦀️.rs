//! 🧠️ Headless neural engine: dictionary in, dictionary out.

use std::collections::{HashMap, HashSet, VecDeque};
use std::rc::Rc;
use semio_framework_value_ordered::ordered::SharedOwner;
use protocol::causal::transition::HistoryFoldIndex;
/// 🔮️ Test-only: production moved to `ToValue`/`FromValue` below (RUNTIME-DEPENDENCY-ELIMINATION-FOR-S-PLUGINS-AND-ARTIFACTS, 26/09/01, tenth-seam pass — see `📓️orderedmap-tenth-seam.md`).
#[cfg(test)]
use serde::Deserialize;
#[cfg(test)]
use protocol::value::{DslValue, FromValue, ToValue, ValueError};
#[cfg(test)]
use semio_framework_value::ValueType;

pub use semio_os_kernel_neural_engine_model::{accepts_errors, boundary_label, function_operator_info, Atom, CLUSTER_KIND, Cardinality, ChannelSpec, ColdDictionaryBuilder, ColdOwner, ColdRetire, ColdValueOwner, Dictionary, EvalChannels, EvalError, FieldSpec, INPUT_KIND, Key, NeuralEngineError, Neuron, OUTPUT_KIND, Operator, OperatorInfo, OperatorJob, OperatorJobStep, OperatorPendingPlan, OperatorPlanAdmission, OperatorProgress, OperatorWorkFailure, running_announcement, RUNNING_PHASE, OriginalDictionaryLookup, PendingOperatorMetadata, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, SCHEMA_KEY, Schema, SchemaRef, Synapse, Tree, TreeSnapshot, VALUE_TYPE_BOOLEAN, VALUE_TYPE_GEOMETRY, VALUE_TYPE_LIST, VALUE_TYPE_NUMBER, VALUE_TYPE_POINT, VALUE_TYPE_TEXT, VALUE_TYPE_VECTOR, Value, ValueRetirement, VariadicSpec, broadcast_item, broadcast_rows, channel_output, cluster_operator_info, cold, compute_dirty_set, contract_channel, declared_operator_info, derive_channel_names, missing_default, node_hash, operator_signature, retirement, validate_neuron_inputs, validate_operator_outputs, variadic_port_id, InputValidation, ItemNotice, NOTICES_KEY, Notice, NoticeText, Noticed, output_notice_line, output_notices, with_notices, without_notices};
pub use semio_os_kernel_neural_engine_registry::{DirectRoute, admit_direct, admit_route, admit_with_direct_route, direct_route_bytes, immediate_operators, OperatorFinishCursor, OperatorImpl, OperatorPlanCursor, OperatorPlanStep, OperatorRecord, Registry, RegistryIdentity, RegistryLeaseRetirement, RegistryRetirement, SchemaComponent, SharedRegistry, SharedRegistryAdmissionStep, SharedRegistryIssuer, produced_channel_id, schema_component_info};
pub use semio_os_kernel_neural_engine_budgeted::{BudgetedEval, BudgetedEvalState, BudgetedEvalStep, BudgetedInputMerge, BudgetedOwnedEntry, BudgetedTreeCopy, EvalStepBudget, EvalStepDeadline, NeuralCache, NeuralCacheInsert, NeuralCacheRetirement, PendingExtensionEval, LevelPick, LevelRecord, LevelRecorder, budgeted_remaining, cache_insert, eval_error_dictionary, evaluate_cached_output, input, topology, tree_copy, waits_on_parked};
pub use semio_os_kernel_neural_engine_registry as registry;
pub use semio_os_kernel_neural_engine_budgeted as evaluation;
pub use evaluation::function::{CALL_KIND, DEFAULT_REPEAT_ROUNDS, MAXIMUM_RECURSION_DEPTH, MAXIMUM_REPEAT_ROUNDS, Mode, DISABLED_FAULT, DISABLED_KEY, FAULT_CODES, FAULT_KEY, FAULT_LEVELS_KEPT, MESSAGE_BYTES_KEPT, bounded_fault, bounded_message, channel_name, error_fault, failure_of, fault, function_tree, disables, is_disabled_answer, is_function, is_metadata, mode_of};
use evaluation::function::{Invocation, Item, Next, accepts_literal, caught_failure};

// #region 🔖️Evaluator

/// 🔄️ Topological evaluation over a neural tree.
pub struct Evaluator<'a> {
    registry: &'a Registry,
    levels: Option<&'a std::sync::Mutex<LevelRecorder>>,
}

impl<'a> Evaluator<'a> {
    pub fn new(registry: &'a Registry) -> Self {
        Self { registry, levels: None }
    }

    /// 📼️ Records the values inside the open levels of `recorder` while walking, as the step-wise evaluator does.
    pub fn observing(mut self, recorder: &'a std::sync::Mutex<LevelRecorder>) -> Self {
        self.levels = Some(recorder);
        self
    }

    pub fn evaluate(&self, tree: &Tree, seeds: &HashMap<String, Dictionary>) -> Result<HistoryFoldIndex<String, Dictionary>, EvalError> {
        let EvalChannels { outputs, inputs } = self.evaluate_channels(tree, seeds, &HistoryFoldIndex::new())?;
        inputs.retire_cold(); Ok(outputs)
    }

    pub fn evaluate_with(
        &self,
        tree: &Tree,
        seeds: &HashMap<String, Dictionary>,
        operator_infos: &HistoryFoldIndex<String, OperatorInfo>,
        dispatch: &(dyn Fn(&str, &Dictionary) -> Result<Dictionary, EvalError> + Sync),
    ) -> Result<HistoryFoldIndex<String, Dictionary>, EvalError> {
        let EvalChannels { outputs, inputs } = self.evaluate_channels_with(tree, seeds, operator_infos, dispatch)?;
        inputs.retire_cold(); Ok(outputs)
    }

    pub fn evaluate_channels(&self, tree: &Tree, seeds: &HashMap<String, Dictionary>, operator_infos: &HistoryFoldIndex<String, OperatorInfo>) -> Result<EvalChannels, EvalError> {
        self.evaluate_channels_with(tree, seeds, operator_infos, &|kind, input| self.registry.dispatch(kind, input))
    }

    pub fn evaluate_channels_sequential_with(
        &self,
        tree: &Tree,
        seeds: &HashMap<String, Dictionary>,
        operator_infos: &HistoryFoldIndex<String, OperatorInfo>,
        dispatch: &mut dyn FnMut(&str, &Dictionary) -> Result<Dictionary, EvalError>,
    ) -> Result<EvalChannels, EvalError> {
        let cache = ColdOwner::new(NeuralCache::new());
        cache.begin_epoch();
        let result = self.evaluate_channels_sequential_cached(tree, seeds, operator_infos, dispatch, &cache, &HashSet::new(), None);
        cache.sweep();
        result
    }

    #[allow(clippy::too_many_arguments, reason = "incremental cache eval needs tree+seeds+infos+dispatch+cache+dirty+previous together; splitting into a params struct would ripple into flow/core/rs call sites outside this ticket's scope")]
    pub fn evaluate_channels_sequential_cached(
        &self,
        tree: &Tree,
        seeds: &HashMap<String, Dictionary>,
        operator_infos: &HistoryFoldIndex<String, OperatorInfo>,
        dispatch: &mut dyn FnMut(&str, &Dictionary) -> Result<Dictionary, EvalError>,
        cache: &NeuralCache,
        dirty: &HashSet<String>,
        previous: Option<&EvalChannels>,
    ) -> Result<EvalChannels, EvalError> {
        self.evaluate_channels_budgeted(tree, seeds, operator_infos, dispatch, cache, dirty, previous, EvalStepBudget::UNBOUNDED,&|_|true).map(|budgeted| budgeted.channels)
    }

    /// ⏳️ Sequential topo walk that stops after computing `budget.dispatches` cache-missed (i.e.
    /// actually dispatched) neurons OR once `budget.deadline` has passed, returning the
    /// not-yet-computed neuron ids as `remaining` so a caller can resume with another budgeted call
    /// — used to spread a heavy evaluation across many cheap ticks instead of blocking a thread for
    /// the whole graph. [`EvalStepBudget::PROBE`] is a pure probe: nothing is dispatched,
    /// `remaining` reports every neuron that would still need work.
    ///
    /// 🧯️ A dispatch that FAILS is the node's answer for that input exactly like a success, so it is
    /// seeded into `cache` too — the same rule a contributed extension's error answer already follows
    /// (`seed_node_cache`). Left uncached, a failing node costing more than one tick's deadline was
    /// re-dispatched first on every resumed tick, the walk never reached the nodes behind it, and the
    /// run ticked forever: `sphere-cut-with-torus` at the tangent radius 2.5 re-ran its refused
    /// `brep.bool.cut` for 900 s while `brep.measure.volume` stayed `computing`.
    #[allow(clippy::too_many_arguments, reason = "mirrors evaluate_channels_sequential_cached's params plus a budget; see that method's reason")]
    pub fn evaluate_channels_budgeted(
        &self,
        tree: &Tree,
        seeds: &HashMap<String, Dictionary>,
        operator_infos: &HistoryFoldIndex<String, OperatorInfo>,
        dispatch: &mut dyn FnMut(&str, &Dictionary) -> Result<Dictionary, EvalError>,
        cache: &NeuralCache,
        dirty: &HashSet<String>,
        previous: Option<&EvalChannels>,
        budget: EvalStepBudget,
        source_required: &dyn Fn(u64)->bool,
    ) -> Result<BudgetedEval, EvalError> {
        self.walk(tree, seeds, operator_infos, dispatch, cache, dirty, previous, budget, source_required, true)
    }

    /// 🚶️ The one topological walk: function bodies run on an explicit stack, never on the native one.
    #[allow(clippy::too_many_arguments, reason = "the walk needs every source of evaluate_channels_budgeted")]
    fn walk(
        &self,
        root: &Tree,
        seeds: &HashMap<String, Dictionary>,
        operator_infos: &HistoryFoldIndex<String, OperatorInfo>,
        dispatch: &mut dyn FnMut(&str, &Dictionary) -> Result<Dictionary, EvalError>,
        cache: &NeuralCache,
        dirty: &HashSet<String>,
        previous: Option<&EvalChannels>,
        budget: EvalStepBudget,
        source_required: &dyn Fn(u64)->bool,
        keep_answers: bool,
    ) -> Result<BudgetedEval, EvalError> {
        let mut orders: HashMap<*const Tree, Rc<Vec<usize>>> = HashMap::new();
        let mut stale: HashSet<&str> = HashSet::new();
        let mut spent = 0usize;
        let mut pending_extensions: Vec<PendingExtensionEval> = Vec::new();
        let mut waves: HashSet<u64> = HashSet::new();
        let order = order_of(&mut orders, root)?;
        let root_order: Vec<String> = order.iter().map(|&index| root.neurons[index].id.clone()).collect();
        let mut stack = vec![Walk::new(root, order)];
        for (key, value) in seeds {
            stack[0].outputs.insert(key.clone(), value.clone()).retire_cold();
        }
        let mut stopped_at = root_order.len();
        loop {
            let depth = stack.len() - 1;
            let walk = &mut stack[depth];
            if let Some(mut invocation) = walk.invocation.take() {
                while let Some((slot, base, key, item)) = invocation.next_write() {
                    let value = match item {
                        Item::Owned(value) => value,
                        Item::Shared(value) => (*value).clone(),
                        Item::Built(_) => unreachable!("queued dictionaries are resolved by the invocation"),
                    };
                    let mut builder = ColdDictionaryBuilder::from_dictionary(base);
                    builder.insert(key, value);
                    invocation.written(slot, builder.finish());
                }
                while let Some(dictionary) = invocation.next_trash() {
                    dictionary.retire_cold();
                }
                if let Some(channels) = invocation.take_child() {
                    record_level(self.levels, &stack[..depth], stack[depth].neuron(), channels, invocation.instance(), invocation.rounds());
                }
                let walk = &mut stack[depth];
                match invocation.advance() {
                    Next::Continue => walk.invocation = Some(invocation),
                    Next::Run => {
                        let body = invocation.tree().get();
                        walk.invocation = Some(invocation);
                        stack.push(Walk::new(body, order_of(&mut orders, body)?));
                    }
                    Next::Done => {
                        finish_level(self.levels, &stack[..depth], stack[depth].neuron(), invocation.instance() + 1);
                        let walk = &mut stack[depth];
                        let id = walk.neuron().id.clone();
                        walk.outputs.insert(id, invocation.take_result()).retire_cold();
                        invocation.retire_cold();
                        walk.position += 1;
                    }
                    Next::Parked => {
                        walk.parked.insert(walk.neuron().id.clone());
                        invocation.retire_cold();
                        walk.position += 1;
                    }
                }
                continue;
            }
            if walk.position == walk.order.len() {
                if depth == 0 {
                    break;
                }
                let child = stack.pop().expect("a body walk sits above its caller");
                let parked = !child.parked.is_empty();
                let channels = EvalChannels { outputs: child.outputs.into_inner(), inputs: child.inputs.into_inner() };
                stack[depth - 1].invocation.as_mut().expect("the caller waits for this body").collect(channels, parked);
                continue;
            }
            let tree = walk.tree;
            let neuron = walk.neuron();
            let neuron_id = neuron.id.as_str();
            if depth == 0 {
                let called = neuron.kind == CALL_KIND || tree.synapses.iter().any(|synapse| synapse.to == neuron_id && stale.contains(synapse.from.as_str()));
                if called {
                    stale.insert(neuron_id);
                }
                let kept = previous.filter(|_| !called && !dirty.contains(neuron_id)).and_then(|previous| previous.outputs.get(neuron_id).zip(previous.inputs.get(neuron_id)));
                if let Some((out, inp)) = kept {
                    walk.outputs.insert(neuron.id.clone(), out.clone()).retire_cold();
                    walk.inputs.insert(neuron.id.clone(), inp.clone()).retire_cold();
                    walk.position += 1;
                    continue;
                }
            }
            if disables(&neuron.params) {
                walk.inputs.insert(neuron.id.clone(), Dictionary::new()).retire_cold();
                walk.invocation = Some(Invocation::disabled(neuron_id));
                continue;
            }
            let catches = |port: &str| accepts_errors(neuron, operator_infos, self.registry.operator_info(&neuron.kind), port);
            if waits_on_park(tree, &walk.parked, &walk.outputs, neuron_id, &catches) {
                walk.parked.insert(neuron.id.clone());
                walk.position += 1;
                continue;
            }
            let operator_info = declared_operator_info(neuron, operator_infos, self.registry.operator_info(&neuron.kind));
            let collected = collect_neuron_input(tree, &walk.outputs, neuron_id, operator_info, &catches);
            let seed = if depth == 0 { seeds.get(neuron_id).map(Clone::clone) } else { None };
            let (input, refused) = match collected {
                Ok(input) => (input, None),
                Err(refused) => (Dictionary::new(), Some(refused)),
            };
            walk.inputs.insert(neuron.id.clone(), input.clone()).retire_cold();
            let input = ColdOwner::new(input);
            if let Some(seed) = seed {
                walk.outputs.insert(neuron.id.clone(), seed).retire_cold();
                walk.position += 1;
                if let Some(refused) = refused {
                    refused.retire_cold();
                }
                continue;
            }
            if depth > 0 && neuron.kind == INPUT_KIND {
                let (below, above) = stack.split_at_mut(depth);
                let walk = &mut above[0];
                let body = below[depth - 1].invocation.as_ref().expect("the caller waits for this body").body();
                let name = channel_name(neuron);
                match body.get(name) {
                    Some(value) => walk.invocation = Some(Invocation::seed(value)),
                    None => walk.invocation = Some(Invocation::failure(format!("missing input `{name}`"), Some(fault("missingInput", &[("port", name)])), None)),
                }
                continue;
            }
            if let Some(refused) = refused {
                walk.invocation = Some(refused);
                continue;
            }
            let literal = ColdOwner::new(unwired_params(tree, neuron));
            if neuron.kind == INPUT_KIND || neuron.kind == OUTPUT_KIND {
                walk.outputs.insert(neuron.id.clone(), input.merge(&literal)).retire_cold();
                walk.position += 1;
                continue;
            }
            if is_function(neuron) {
                let literal = ColdOwner::new(function_literals(root, neuron, &literal));
                walk.invocation = Some(Invocation::function(root, neuron, input.merge(&literal), depth));
                continue;
            }
            let merged = ColdOwner::new(input.merge(&literal));
            let key = node_hash(&neuron.kind, &merged);
            let is_miss = !cache.contains(key);
            if is_miss && budget.exhausted(spent) {
                stopped_at = stack[0].position;
                break;
            }
            let out = if let Some(cached) = cache.get(key) {
                cached
            } else {
                match dispatch(&neuron.kind, &merged) {
                    Err(EvalError::PendingExtension { extension_id, operator_id, node_hash }) if keep_answers => {
                        if waves.insert(node_hash) {
                            let owner = stack[0].neuron().id.clone();
                            pending_extensions.push(PendingExtensionEval { neuron_id: owner, extension_id, operator_id, node_hash, input_json: if source_required(node_hash) {semio_framework_pack_json::to_json_string(&*merged)}else{String::new()} });
                        }
                        stack[depth].parked.insert(neuron.id.clone());
                        stack[depth].position += 1;
                        spent += 1;
                        continue;
                    }
                    Err(err) => {
                        let fault = eval_error_dictionary(&err);
                        if keep_answers {
                            cache.seed(key, fault.clone()).unwrap_or_else(ColdRetire::retire_cold);
                        }
                        fault
                    }
                    Ok(dict) => {
                        cache.seed(key, dict.clone()).unwrap_or_else(ColdRetire::retire_cold);
                        dict
                    }
                }
            };
            stack[depth].outputs.insert(neuron.id.clone(), out).retire_cold();
            stack[depth].position += 1;
            if is_miss {
                spent += 1;
            }
        }
        if let Some(mut recorder) = self.levels.and_then(|levels| levels.lock().ok()) {
            recorder.former.drain(..).for_each(LevelRecord::retire_cold);
        }
        let mut walks = stack.into_iter();
        let root_walk = walks.next().expect("the root walk stays");
        for walk in walks {
            walk.retire_cold();
        }
        let Walk { outputs, inputs, parked, invocation, .. } = root_walk;
        if let Some(invocation) = invocation {
            invocation.retire_cold();
        }
        let remaining = budgeted_remaining(&root_order, stopped_at, &parked, dirty);
        Ok(BudgetedEval { channels: EvalChannels { outputs: outputs.into_inner(), inputs: inputs.into_inner() }, remaining, pending_extensions })
    }

    pub fn evaluate_channels_with(
        &self,
        tree: &Tree,
        seeds: &HashMap<String, Dictionary>,
        operator_infos: &HistoryFoldIndex<String, OperatorInfo>,
        dispatch: &(dyn Fn(&str, &Dictionary) -> Result<Dictionary, EvalError> + Sync),
    ) -> Result<EvalChannels, EvalError> {
        let cache = ColdOwner::new(NeuralCache::new());
        cache.begin_epoch();
        let result = self.evaluate_channels_cached(tree, seeds, operator_infos, dispatch, &cache, &HashSet::new(), None);
        cache.sweep();
        result
    }

    #[allow(clippy::too_many_arguments, reason = "incremental cache eval needs tree+seeds+infos+dispatch+cache+dirty+previous together; splitting into a params struct would ripple into flow/core/rs call sites outside this ticket's scope")]
    pub fn evaluate_channels_cached(
        &self,
        tree: &Tree,
        seeds: &HashMap<String, Dictionary>,
        operator_infos: &HistoryFoldIndex<String, OperatorInfo>,
        dispatch: &(dyn Fn(&str, &Dictionary) -> Result<Dictionary, EvalError> + Sync),
        cache: &NeuralCache,
        dirty: &HashSet<String>,
        previous: Option<&EvalChannels>,
    ) -> Result<EvalChannels, EvalError> {
        self.walk(tree, seeds, operator_infos, &mut |kind, input| dispatch(kind, input), cache, dirty, previous, EvalStepBudget::UNBOUNDED, &|_| true, false).map(|walked| walked.channels)
    }

    /// 🧮️ Evaluates a tree as a function: in dictionary to out dictionary via boundary neurons.
    pub fn evaluate_function(&self, tree: &Tree, in_dict: &Dictionary) -> Result<Dictionary, EvalError> {
        self.evaluate_function_with(tree, in_dict, &HistoryFoldIndex::new(), &|kind, input| self.registry.dispatch(kind, input))
    }

    /// 🧮️ Evaluates a tree as a function with custom dispatch and operator metadata.
    pub fn evaluate_function_with(&self, tree: &Tree, in_dict: &Dictionary, operator_infos: &HistoryFoldIndex<String, OperatorInfo>, dispatch: &(dyn Fn(&str, &Dictionary) -> Result<Dictionary, EvalError> + Sync)) -> Result<Dictionary, EvalError> {
        let seeds = ColdOwner::new(seed_input_boundaries(tree, in_dict));
        let channels = ColdOwner::new(self.evaluate_channels_with(tree, &seeds, operator_infos, dispatch)?);
        collect_output_boundaries(tree, &channels)
    }

    /// 🧮️ Evaluates a tree as a function with caching and custom dispatch.
    pub fn evaluate_function_cached(
        &self,
        tree: &Tree,
        in_dict: &Dictionary,
        operator_infos: &HistoryFoldIndex<String, OperatorInfo>,
        dispatch: &(dyn Fn(&str, &Dictionary) -> Result<Dictionary, EvalError> + Sync),
        cache: &NeuralCache,
    ) -> Result<Dictionary, EvalError> {
        let seeds = ColdOwner::new(seed_input_boundaries(tree, in_dict));
        let channels = ColdOwner::new(self.evaluate_channels_cached(tree, &seeds, operator_infos, dispatch, cache, &HashSet::new(), None)?);
        collect_output_boundaries(tree, &channels)
    }
}

/// 🧵️ One tree being walked: the document itself or the body of a running function.
/// 🔭️ The depth of the open level the call `neuron` runs, and its path, when the calls above run the shown instances.
fn observed_level(recorder: &LevelRecorder, callers: &[Walk<'_>], neuron: &Neuron) -> Option<(usize, String)> {
    let depth = callers.len();
    if recorder.picks.get(depth)?.id != neuron.id {
        return None;
    }
    for (level, caller) in callers.iter().enumerate() {
        let invocation = caller.invocation.as_ref();
        if recorder.picks[level].id != caller.neuron().id || invocation.is_some_and(|invocation| invocation.instance() != recorder.focus(level, invocation.rounds())) {
            return None;
        }
    }
    Some((depth, callers.iter().map(|caller| caller.neuron().id.as_str()).chain([neuron.id.as_str()]).collect::<Vec<_>>().join("/")))
}

fn record_level(levels: Option<&std::sync::Mutex<LevelRecorder>>, callers: &[Walk<'_>], neuron: &Neuron, channels: EvalChannels, instance: usize, rounds: bool) {
    let Some(mut recorder) = levels.and_then(|levels| levels.lock().ok()) else { return channels.retire_cold() };
    let Some((depth, path)) = observed_level(&recorder, callers, neuron).filter(|(depth, _)| recorder.wants(*depth, instance, rounds)) else { return channels.retire_cold() };
    while let Some(at) = recorder.replaced(&path, depth, instance, rounds) {
        recorder.records.swap_remove(at).retire_cold();
    }
    recorder.records.push(LevelRecord { path, instance, total: instance + 1, rounds, stale: false, channels: SharedOwner::from_cold(channels) });
}

fn finish_level(levels: Option<&std::sync::Mutex<LevelRecorder>>, callers: &[Walk<'_>], neuron: &Neuron, total: usize) {
    let Some(mut recorder) = levels.and_then(|levels| levels.lock().ok()) else { return };
    if let Some((_, path)) = observed_level(&recorder, callers, neuron) {
        recorder.finish(|recorded| recorded == path, total);
    }
}

struct Walk<'a> {
    tree: &'a Tree,
    order: Rc<Vec<usize>>,
    position: usize,
    outputs: ColdOwner<HistoryFoldIndex<String, Dictionary>>,
    inputs: ColdOwner<HistoryFoldIndex<String, Dictionary>>,
    parked: HashSet<String>,
    invocation: Option<Invocation>,
}

impl<'a> Walk<'a> {
    fn new(tree: &'a Tree, order: Rc<Vec<usize>>) -> Self {
        Self { tree, order, position: 0, outputs: ColdOwner::new(HistoryFoldIndex::new()), inputs: ColdOwner::new(HistoryFoldIndex::new()), parked: HashSet::new(), invocation: None }
    }

    fn neuron(&self) -> &'a Neuron {
        &self.tree.neurons[self.order[self.position]]
    }

    fn retire_cold(self) {
        if let Some(invocation) = self.invocation {
            invocation.retire_cold();
        }
    }
}

/// ⛓️ Whether the first wire that cannot feed this node comes from a parked node.
fn waits_on_park(tree: &Tree, parked: &HashSet<String>, outputs: &HistoryFoldIndex<String, Dictionary>, neuron_id: &str, catches: &dyn Fn(&str) -> bool) -> bool {
    for synapse in tree.synapses.iter().filter(|synapse| !parked.is_empty() && synapse.to == neuron_id) {
        if parked.contains(&synapse.from) {
            return true;
        }
        if outputs.get(&synapse.from).is_some_and(|output| !(catches(&synapse.to_port) && failure_of(output).is_some() && !is_disabled_answer(output)) && refusal(&synapse.from, output, &synapse.from_port).map(Invocation::retire_cold).is_some()) {
            return false;
        }
    }
    false
}

fn order_of(orders: &mut HashMap<*const Tree, Rc<Vec<usize>>>, tree: &Tree) -> Result<Rc<Vec<usize>>, EvalError> {
    if let Some(order) = orders.get(&std::ptr::from_ref(tree)) {
        return Ok(order.clone());
    }
    let positions: HashMap<&str, usize> = tree.neurons.iter().enumerate().map(|(index, neuron)| (neuron.id.as_str(), index)).collect();
    let order = Rc::new(topo_order(tree)?.iter().map(|id| positions[id.as_str()]).collect::<Vec<_>>());
    orders.insert(std::ptr::from_ref(tree), order.clone());
    Ok(order)
}

fn function_literals(root: &Tree, neuron: &Neuron, literal: &Dictionary) -> Dictionary {
    let (Ok(tree), Ok(mode)) = (function_tree(root, neuron), mode_of(neuron)) else { return Dictionary::new() };
    let mut accepted = ColdDictionaryBuilder::new();
    for (key, value) in literal.iter().filter(|(key, _)| accepts_literal(tree, mode, key)) {
        accepted.insert(key.clone(), value.clone());
    }
    accepted.finish()
}

fn boundary_seed_dictionary(value: &Value) -> Dictionary {
    match value {
        Value::Dictionary(dict) => dict.clone(),
        other => Dictionary::new().insert("value", other.clone()),
    }
}

fn boundary_output_value(input: &Dictionary) -> Option<Value> {
    if input.len() == 1 {
        return input.keys().next().and_then(|key| input.get(key).cloned());
    }
    if input.is_empty() {
        return None;
    }
    Some(Value::Dictionary(input.clone()))
}

/// 🌱️ Seeds input boundary neurons from an in dictionary keyed by channel name.
pub fn seed_input_boundaries(tree: &Tree, in_dict: &Dictionary) -> HashMap<String, Dictionary> {
    let mut seeds = HashMap::new();
    for neuron in &tree.neurons {
        if neuron.kind != INPUT_KIND {
            continue;
        }
        let (channel_id, _) = contract_channel(neuron);
        let Some(value) = in_dict.get(&channel_id) else {
            continue;
        };
        seeds.insert(neuron.id.clone(), boundary_seed_dictionary(value));
    }
    seeds
}

/// 📤️ Collects output boundary neuron values into an out dictionary keyed by channel name.
pub fn collect_output_boundaries(tree: &Tree, channels: &EvalChannels) -> Result<Dictionary, EvalError> {
    let mut out = ColdDictionaryBuilder::new();
    for neuron in &tree.neurons {
        if neuron.kind != OUTPUT_KIND {
            continue;
        }
        let (channel_id, _) = contract_channel(neuron);
        let Some(neuron_input) = channels.inputs.get(&neuron.id) else {
            return Err(EvalError::MissingInput(format!("output boundary {channel_id}")));
        };
        let Some(value) = boundary_output_value(neuron_input) else {
            return Err(EvalError::MissingInput(format!("output boundary {channel_id}")));
        };
        out.insert(channel_id, value);
    }
    Ok(out.finish())
}

fn synapse_source_value(src_out: &Dictionary, from_port: &str) -> Option<Value> {
    if src_out.get(NOTICES_KEY).is_some() {
        return synapse_source_value(&ColdOwner::new(without_notices(src_out)), from_port);
    }
    if from_port.is_empty() {
        return Some(Value::Dictionary(src_out.clone()));
    }
    if let Some(value) = src_out.get(from_port) {
        return Some(value.clone());
    }
    if from_port != "out" {
        return None;
    }
    if src_out.len() == 1 && src_out.schema().is_none() {
        return src_out.entry_at_rank(0).map(|(_, value)| value.clone());
    }
    Some(Value::Dictionary(src_out.clone()))
}

/// 🚧️ The answer of a node that reads from `source`, when that source cannot feed it.
fn refusal(source: &str, output: &Dictionary, from_port: &str) -> Option<Invocation> {
    if let Some(message) = failure_of(output) {
        return Some(if output.get("source").is_some() { Invocation::answer(output.clone()) } else { Invocation::refused(source, message, output.get(FAULT_KEY)) });
    }
    let absent = !from_port.is_empty() && from_port != "out" && output.get(from_port).is_none();
    absent.then(|| Invocation::failure(format!("node `{source}` has no channel `{from_port}`"), Some(fault("noChannel", &[("node", source), ("channel", from_port)])), Some(source)))
}

fn insert_variadic_slot(acc: Dictionary, slot_key: &str, port_id: &str, value: Value) -> Dictionary {
    let mut slots = acc.get(slot_key).and_then(|v| v.as_dictionary()).cloned().unwrap_or_default();
    slots = slots.insert(port_id.to_string(), value);
    acc.insert(slot_key.to_string(), Value::Dictionary(slots))
}

fn insert_fixed_port(acc: Dictionary, port_key: &str, value: Value) -> Dictionary {
    acc.insert(port_key.to_string(), value)
}

/// 🔑️ The cache keys of the neurons of `tree` that have recorded inputs in `channels` and an operator outside `changed`. A
/// node downstream of a changed operator needs no entry here: its own key follows its inputs, so a changed value misses.
///
/// @see `🧪️tests/🧫️fixtures/🧽️unchanged-keys/🔣️.json`
pub fn unchanged_cache_keys(tree: &Tree, channels: &EvalChannels, changed: &std::collections::BTreeSet<String>) -> std::collections::BTreeSet<u64> {
    tree.neurons
        .iter()
        .filter(|neuron| !changed.contains(&neuron.kind))
        .filter_map(|neuron| {
            let input = channels.inputs.get(&neuron.id)?;
            let literal = ColdOwner::new(unwired_params(tree, neuron));
            let merged = ColdOwner::new(input.merge(&literal));
            Some(node_hash(&neuron.kind, &merged))
        })
        .collect()
}

/// 🔌️ A neuron's recorded literals without the ones its wires shadow (design §20.10): a wire into port `P` shadows the
/// literal recorded for `P`, so a compute neuron evaluates wire > recorded literal > declared default. A dictionary wire
/// (empty `to_port`) shadows nothing.
fn unwired_params(tree: &Tree, neuron: &Neuron) -> Dictionary {
    neuron.params.iter().filter(|(key, _)| !is_metadata(key)).filter(|(key, _)| !tree.synapses.iter().any(|synapse| synapse.to == neuron.id && !synapse.to_port.is_empty() && synapse.to_port == **key)).fold(Dictionary::new(), |literal, (key, value)| literal.insert(key.clone(), value.clone()))
}

/// 🔀️ Puts the converting operator `between` names on every wire whose value types differ, in this tree and every function body in it.
/// The converter is the node `<to>~<toPort>`. A tree without such wires stays untouched and nothing is allocated for it.
pub fn insert_conversions<'a>(tree: &mut Tree, info: &dyn Fn(&str) -> Option<&'a OperatorInfo>, between: &dyn Fn(&ChannelSpec, &ChannelSpec) -> Option<String>) {
    for body in tree.neurons.iter_mut().filter_map(|neuron| neuron.tree.as_deref_mut()) {
        insert_conversions(body, info, between);
    }
    let mut at: std::collections::HashMap<String, usize> = std::collections::HashMap::with_capacity(tree.neurons.len());
    for (index, neuron) in tree.neurons.iter().enumerate() {
        at.entry(neuron.id.clone()).or_insert(index);
    }
    for wire in 0..tree.synapses.len() {
        let synapse = &tree.synapses[wire];
        let declared = |id: &str| at.get(id).map(|&index| &tree.neurons[index]).filter(|neuron| !is_function(neuron)).and_then(|neuron| info(&neuron.kind));
        let (Some(source), Some(target)) = (declared(&synapse.from), declared(&synapse.to)) else { continue };
        let output = source.outputs.iter().find(|channel| channel.name == synapse.from_port).or_else(|| source.outputs.first().filter(|_| source.outputs.len() == 1 && matches!(synapse.from_port.as_str(), "" | "out")));
        let slot = target.variadic_input.as_ref().map_or(synapse.to_port.as_str(), |variadic| variadic.slot_key.as_str());
        let input = target.inputs.iter().find(|channel| channel.name == slot);
        let (Some(output), Some(input)) = (output, input) else { continue };
        let Some(operator) = between(output, input) else { continue };
        let Some((entry, exit)) = info(&operator).and_then(|converter| Some((converter.inputs.first()?.name.clone(), converter.outputs.first()?.name.clone()))) else { continue };
        let id = format!("{}~{}", synapse.to, synapse.to_port);
        let feed = Synapse { id: format!("{id}~"), from: synapse.from.clone(), to: id.clone(), from_port: synapse.from_port.clone(), to_port: entry };
        tree.neurons.push(Neuron::with_kind(id.clone(), operator, Dictionary::new()));
        tree.synapses[wire].from = id;
        tree.synapses[wire].from_port = exit;
        tree.synapses.push(feed);
    }
}

/// 💉️ Fills missing declared input keys from operator channel defaults.
pub fn inject_channel_defaults(acc: Dictionary, operator_info: &OperatorInfo) -> Dictionary {
    let mut acc = acc;
    for index in 0..operator_info.inputs.len() {
        if let Some((name, default)) = missing_default(operator_info, index, &acc) {
            acc = acc.insert(name.to_string(), default.clone());
        }
    }
    acc
}

fn inject_channel_defaults_for_operator(acc: Dictionary, operator_info: Option<&OperatorInfo>) -> Dictionary {
    match operator_info {
        Some(info) => inject_channel_defaults(acc, info),
        None => acc,
    }
}

fn collect_neuron_input(tree: &Tree, outputs: &HistoryFoldIndex<String, Dictionary>, neuron_id: &str, operator_info: Option<&OperatorInfo>, catches: &dyn Fn(&str) -> bool) -> Result<Dictionary, Invocation> {
    let mut acc = Dictionary::new();
    let variadic = operator_info.and_then(|info| info.variadic_input.as_ref());
    for syn in &tree.synapses {
        if syn.to != neuron_id {
            continue;
        }
        let Some(src_out) = outputs.get(&syn.from) else { continue };
        if catches(&syn.to_port) {
            if let Some(caught) = caught_failure(&syn.from, src_out) {
                acc = insert_fixed_port(acc, &syn.to_port, caught);
                continue;
            }
        }
        if let Some(refused) = refusal(&syn.from, src_out, &syn.from_port) {
            acc.retire_cold();
            return Err(refused);
        }
        let Some(value) = synapse_source_value(src_out, &syn.from_port) else { continue };
        if let Some(spec) = variadic {
            acc = insert_variadic_slot(acc, &spec.slot_key, variadic_port_id(&syn.to_port), value);
            continue;
        }
        if syn.to_port.is_empty() {
            if let Value::Dictionary(dict) = value {
                let next = acc.merge(&dict);
                acc.retire_cold(); dict.retire_cold(); acc = next;
            }
            continue;
        }
        acc = insert_fixed_port(acc, &syn.to_port, value);
    }
    let acc = ColdOwner::new(inject_channel_defaults_for_operator(acc, operator_info));
    if let Err(error) = validate_neuron_inputs(&acc, operator_info) {
        return Err(Invocation::error(&error));
    }
    Ok(acc.into_inner())
}

fn topo_order(tree: &Tree) -> Result<Vec<String>, EvalError> {
    Ok(topo_levels(tree)?.into_iter().flatten().collect())
}

// 🚧️ Not migrated to `graph::algorithms::topo_levels`: doing so would create a circular crate
// dependency (`neural_engine` → `semio-framework-graph` → `graph::manifest` → `neural_engine`,
// via manifest's `PropertyValue` → `neural_engine::Value` conversion). Fixing that requires relocating
// `Value`/`Atom` out of `neural_engine` into a shared lower crate — out of this ticket's scope.
fn topo_levels(tree: &Tree) -> Result<Vec<Vec<String>>, EvalError> {
    let ids: HashSet<String> = tree.neurons.iter().map(|n| n.id.clone()).collect();
    let mut incoming: HashMap<String, Vec<String>> = HashMap::new();
    for id in &ids {
        incoming.insert(id.clone(), vec![]);
    }
    for syn in &tree.synapses {
        if let Some(unknown) = [&syn.from, &syn.to].into_iter().find(|id| !ids.contains(*id)) {
            return Err(EvalError::InvalidInput(format!("wire connects unknown node `{unknown}`")));
        }
        incoming.entry(syn.to.clone()).or_default().push(syn.from.clone());
    }
    let mut indegree: HashMap<String, usize> = incoming.iter().map(|(k, v)| (k.clone(), v.len())).collect();
    let mut queue: VecDeque<String> = indegree.iter().filter(|(_, &d)| d == 0).map(|(k, _)| k.clone()).collect();
    queue.make_contiguous().sort();
    let mut levels = Vec::new();
    let mut visited = 0usize;
    while !queue.is_empty() {
        let mut level: Vec<String> = queue.drain(..).collect();
        level.sort();
        visited += level.len();
        for n in &level {
            for syn in &tree.synapses {
                if syn.from != *n {
                    continue;
                }
                if let Some(d) = indegree.get_mut(&syn.to) {
                    *d = d.saturating_sub(1);
                    if *d == 0 {
                        queue.push_back(syn.to.clone());
                    }
                }
            }
        }
        levels.push(level);
    }
    if visited != ids.len() {
        let mut cycle: Vec<&str> = indegree.iter().filter(|(_, &degree)| degree != 0).map(|(id, _)| id.as_str()).collect();
        cycle.sort_unstable();
        return Err(EvalError::InvalidInput(format!("cycle among nodes {}", cycle.join(", "))));
    }
    Ok(levels)
}
// #endregion 🔖️Evaluator
// #region 🔖️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

#[cfg(test)]
#[path = "⏱️evaluation/🧪️tests/🧩️functions/🦀️.rs"]
mod function_laws;

#[cfg(test)]
#[path = "⏱️evaluation/🧪️tests/⚖️input-law/🦀️.rs"]
mod input_law;

#[cfg(test)]
#[path = "⏱️evaluation/🧪️tests/♻️reuse/🦀️.rs"]
mod reuse;

#[cfg(test)]
#[path = "⏱️evaluation/🧪️tests/🪜️fault-path/🦀️.rs"]
mod fault_path;

#[cfg(test)]
#[path = "🧪️tests/🚦️owned-controls/🦀️.rs"]
mod owned_value_controls;

#[cfg(test)]
#[path = "🧪️tests/🌲️canonical/🦀️.rs"]
mod canonical_projection;
// #endregion 🔖️Tests

#[cfg(test)]
#[path = "⏱️evaluation/🧪️tests/🔭️levels/🦀️.rs"]
mod level_laws;
