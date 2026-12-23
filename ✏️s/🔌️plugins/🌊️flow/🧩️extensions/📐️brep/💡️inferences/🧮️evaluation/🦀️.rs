//! 🧮️ Whole-flow evaluation owned by the flow artifact's brep provider: every neuron in topological order through the neural evaluator and the composed flow operator registry. The graph is the artifact's composed `content` child.

use super::geometry_inference::GeometryInferenceContext;
use neural_engine::{ColdOwner, Dictionary, EvalError, Evaluator, Neuron, OperatorInfo, Registry, Synapse, Tree, INPUT_KIND};
use semio_framework_artifact_flow_flow::{FlowHostSnapshot, FlowSnapshotSource};
use semio_framework_mesh_engine::HistoryFoldIndex;
use pack::snapshot::ArtifactPack;
use semio_framework_pack_json::{json, parse, JsonMemberPolicy, Value as Json};
use semio_framework_value::retained_clone::RetainedCloneProgress;
use semio_framework_value::{RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactInferenceExecution, ArtifactInferenceExecutionError, ArtifactInferenceExecutionRequest, ArtifactInferenceExecutionStep, ArtifactInferencePayloadContract, ArtifactInferenceService, ArtifactInferenceServiceMetadata, WireArtifactInferenceDiagnostic};
use semio_s_artifact_flow_flow_schema::schema::snapshot::default_window_camera;
use semio_s_artifact_flow_flow_schema::{working_from_flow_content_snapshot, FlowSnapshot};
use semio_s_artifact_stdio_semio_flow::schema::snapshot::SemioFlowSnapshot;
use std::collections::{BTreeMap, BTreeSet, HashMap};

pub const FLOW_EVALUATION_INFERENCE_SCHEMA: &str = "s.flow.flow.evaluation";
/// ⏱️ The least work between two partial results.
const PARTIAL_INTERVAL_US: u64 = 100_000;
/// 📏️ The largest output value a partial result repeats; the final result carries every value.
const PARTIAL_OUTPUT_BYTES: usize = 512;

/// 📥️ The optional neuron the result is limited to; the bound artifact travels beside the body as its snapshot pack.
#[derive(Clone, Debug, ToValue, FromValue)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct FlowEvaluationRequest {
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub neuron_id: Option<String>,
}

/// 📚️ The operators a flow document may name: this extension's brep operators beside every sibling flow extension.
pub fn flow_evaluation_registry(mut registry: Registry) -> Registry {
    semio_s_plugin_flow_primitive::register(&mut registry);
    semio_s_plugin_flow_math::register(&mut registry);
    semio_s_plugin_flow_list::register(&mut registry);
    semio_s_plugin_flow_logic::register(&mut registry);
    semio_s_plugin_flow_text::register(&mut registry);
    semio_s_plugin_flow_dictionary::register(&mut registry);
    semio_s_plugin_flow_draw::register(&mut registry);
    semio_s_plugin_flow_bim::register(&mut registry);
    registry
}

/// 🏃️ One evaluation of one graph, advanced one neuron per [`FlowEvaluationRun::advance`].
pub struct FlowEvaluationRun {
    registry: ColdOwner<Registry>,
    tree: ColdOwner<Tree>,
    seeds: ColdOwner<HashMap<String, Dictionary>>,
    infos: ColdOwner<HistoryFoldIndex<String, OperatorInfo>>,
    outputs: ColdOwner<HashMap<String, Dictionary>>,
    order: Vec<String>,
    cyclic: BTreeSet<String>,
    rows: BTreeMap<String, Json>,
    failed: BTreeSet<String>,
    next: usize,
}

impl FlowEvaluationRun {
    /// 🌱️ Orders the graph of `host_snapshot`, limited to `neuron_id` and its ancestors when one is named.
    pub fn new(registry: Registry, host_snapshot: &dyn FlowSnapshotSource, neuron_id: Option<&str>) -> Result<Self, String> {
        let registry = ColdOwner::new(registry);
        let infos: ColdOwner<HistoryFoldIndex<String, OperatorInfo>> = ColdOwner::new(registry.operator_infos().map(|info| (info.id.clone(), info.clone())).collect());
        let tree = ColdOwner::new(flow::FlowHost::project_tree(host_snapshot, &infos));
        let seeds = ColdOwner::new(flow::FlowHost::project_seeds(host_snapshot));
        let wanted = match neuron_id {
            Some(target) => {
                if !tree.neurons.iter().any(|neuron| neuron.id == target) {
                    return Err(format!("the flow has no neuron `{target}`"));
                }
                ancestors(&tree, target)
            }
            None => tree.neurons.iter().map(|neuron| neuron.id.clone()).collect(),
        };
        let (order, cyclic) = topological_order(&tree, &wanted);
        Ok(Self { registry, tree, seeds, infos, outputs: ColdOwner::new(HashMap::new()), order, cyclic, rows: BTreeMap::new(), failed: BTreeSet::new(), next: 0 })
    }

    pub fn total(&self) -> usize {
        self.order.len()
    }

    pub fn completed(&self) -> usize {
        self.next
    }

    pub fn done(&self) -> bool {
        self.next >= self.order.len()
    }

    /// 👣️ Evaluates the next neuron. A neuron that fails keeps its typed error and blocks only what depends on it.
    pub fn advance(&mut self) {
        let Some(id) = self.order.get(self.next).cloned() else { return };
        self.next += 1;
        let Some(neuron) = self.tree.neurons.iter().find(|neuron| neuron.id == id).cloned().map(ColdOwner::new) else { return };
        let incoming: Vec<Synapse> = self.tree.synapses.iter().filter(|synapse| synapse.to == id).cloned().collect();
        let upstream: BTreeSet<String> = incoming.iter().map(|synapse| synapse.from.clone()).collect();
        let mut row = json!({ "neuronId": id.as_str(), "operatorId": neuron.kind.as_str() });
        if self.cyclic.contains(&id) {
            self.refuse(id, row, "failed", json!({ "code": "flow.evaluation.cycle", "message": "the neuron is part of or depends on a cycle" }));
            return;
        }
        let blocking: Vec<Json> = upstream.iter().filter(|source| self.failed.contains(*source)).map(|source| Json::from(source.as_str())).collect();
        if !blocking.is_empty() {
            self.refuse(id, row, "blocked", json!({ "code": "flow.evaluation.upstream-failed", "message": "an upstream neuron has no result", "upstream": Json::Array(blocking) }));
            return;
        }
        let mut seeds = ColdOwner::new(HashMap::<String, Dictionary>::new());
        let mut neurons = Vec::with_capacity(upstream.len() + 1);
        for source in &upstream {
            if let Some(output) = self.outputs.get(source) {
                seeds.insert(source.clone(), output.clone());
                neurons.push(Neuron { id: source.clone(), kind: INPUT_KIND.into(), params: Dictionary::new(), tree: None });
            }
        }
        if let Some(seed) = self.seeds.get(&id) {
            seeds.insert(id.clone(), seed.clone());
        }
        neurons.push(neuron.into_inner());
        let step = ColdOwner::new(Tree { neurons, synapses: incoming });
        let registry: &Registry = &self.registry;
        let mut fault = None;
        let mut dispatch = |kind: &str, input: &Dictionary| {
            registry.dispatch(kind, input).map_err(|error| {
                fault = Some(typed_error(&error));
                error
            })
        };
        let evaluated = Evaluator::new(registry).evaluate_channels_sequential_with(&step, &seeds, &self.infos, &mut dispatch).map(ColdOwner::new);
        match evaluated {
            Ok(channels) => match (fault, channels.outputs.get(&id)) {
                (Some(error), _) => self.refuse(id, row, "failed", error),
                (None, Some(output)) => {
                    let mut geometry = Vec::new();
                    collect_geometry(output, "", &mut geometry);
                    if let Some(object) = row.as_object_mut() {
                        object.insert("status", Json::from("ok"));
                        if let Some(quality) = self.quality(&id) {
                            object.insert("quality", Json::from(quality));
                        }
                        object.insert("outputs", parse(&semio_framework_pack_json::to_json_string(output), JsonMemberPolicy::Replace).unwrap_or(Json::Null));
                        object.insert("geometry", Json::Array(geometry));
                    }
                    self.outputs.insert(id.clone(), output.clone());
                    self.rows.insert(id, row);
                }
                (None, None) => self.refuse(id, row, "failed", json!({ "code": "flow.evaluation.failed", "message": "the neuron produced no output" })),
            },
            Err(error) => self.refuse(id, row, "failed", typed_error(&error)),
        }
    }

    fn quality(&self, id: &str) -> Option<String> {
        let kind = &self.tree.neurons.iter().find(|neuron| neuron.id == id)?.kind;
        kind.starts_with("brep.").then(|| super::geometry_inference::geometry_operator_quality(&self.registry, kind))
    }

    fn refuse(&mut self, id: String, mut row: Json, status: &str, error: Json) {
        if let Some(object) = row.as_object_mut() {
            object.insert("status", Json::from(status));
            object.insert("error", error);
        }
        self.failed.insert(id.clone());
        self.rows.insert(id, row);
    }

    /// 📤️ The result as far as it is computed, complete in itself. A partial names every neuron and repeats only small output values.
    pub fn result(&self, partial: bool) -> Json {
        let neurons = self
            .order
            .iter()
            .filter_map(|id| match self.rows.get(id) {
                Some(row) => Some(if partial { compact(row) } else { row.clone() }),
                None => {
                    let kind = &self.tree.neurons.iter().find(|neuron| neuron.id == *id)?.kind;
                    Some(json!({ "neuronId": id.as_str(), "operatorId": kind.as_str(), "status": "pending" }))
                }
            })
            .collect::<Vec<_>>();
        json!({ "schema": FLOW_EVALUATION_INFERENCE_SCHEMA, "complete": self.done(), "progress": json!({ "completed": self.next, "total": self.order.len() }), "neurons": Json::Array(neurons) })
    }

    fn diagnostics(&self) -> Vec<WireArtifactInferenceDiagnostic> {
        self.rows
            .iter()
            .filter_map(|(id, row)| {
                let error = row.get("error")?;
                Some(WireArtifactInferenceDiagnostic {
                    code: error.get("code")?.as_str()?.to_string(),
                    message: error.get("message")?.as_str()?.to_string(),
                    severity: "error".to_string(),
                    parameters: BTreeMap::from([("neuron".to_string(), id.clone())]),
                })
            })
            .collect()
    }
}

fn compact(row: &Json) -> Json {
    let mut row = row.clone();
    if let Some(object) = row.as_object_mut() {
        if object.get("outputs").is_some_and(|outputs| semio_framework_pack_json::to_string(outputs).len() > PARTIAL_OUTPUT_BYTES) {
            object.insert("outputs", json!({}));
        }
    }
    row
}

fn typed_error(error: &EvalError) -> Json {
    let code = match error {
        EvalError::UnknownKind(_) => "flow.evaluation.unknown-operator",
        EvalError::MissingInput(_) => "flow.evaluation.missing-input",
        EvalError::InvalidInput(_) => "flow.evaluation.invalid-input",
        EvalError::CardinalityViolation(_) => "flow.evaluation.cardinality",
        EvalError::HeterogeneousList(_) => "flow.evaluation.heterogeneous-list",
        EvalError::CycleDetected => "flow.evaluation.cycle",
        EvalError::PendingExtension { .. } => "flow.evaluation.extension-unavailable",
        EvalError::Retained(_) => "flow.evaluation.failed",
    };
    json!({ "code": code, "message": error.to_string() })
}

/// 🧊️ Every geometry handle an output dictionary names, with the port path it sits at.
fn collect_geometry(dictionary: &Dictionary, port: &str, out: &mut Vec<Json>) {
    if let Some(handle) = dictionary.get("handle").and_then(|value| value.as_atom()).and_then(|atom| atom.as_str()) {
        let mut reference = json!({ "port": port, "handle": handle });
        if let (Some(kind), Some(object)) = (dictionary.get("kind").and_then(|value| value.as_atom()).and_then(|atom| atom.as_str()), reference.as_object_mut()) {
            object.insert("kind", Json::from(kind));
        }
        out.push(reference);
    }
    for key in dictionary.keys() {
        if let Some(child) = dictionary.get(key).and_then(|value| value.as_dictionary()) {
            let path = if port.is_empty() { key.to_string() } else { format!("{port}.{key}") };
            collect_geometry(child, &path, out);
        }
    }
}

fn ancestors(tree: &Tree, target: &str) -> BTreeSet<String> {
    let mut incoming: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for synapse in &tree.synapses {
        incoming.entry(synapse.to.as_str()).or_default().push(synapse.from.as_str());
    }
    let mut found = BTreeSet::new();
    let mut open = vec![target];
    while let Some(id) = open.pop() {
        if found.insert(id.to_string()) {
            open.extend(incoming.get(id).into_iter().flatten().copied());
        }
    }
    found
}

/// 🧭️ The wanted neurons in dependency order, ties by id; what a cycle leaves unordered follows and is returned as cyclic.
fn topological_order(tree: &Tree, wanted: &BTreeSet<String>) -> (Vec<String>, BTreeSet<String>) {
    let mut indegree: BTreeMap<&str, usize> = tree.neurons.iter().filter(|neuron| wanted.contains(&neuron.id)).map(|neuron| (neuron.id.as_str(), 0)).collect();
    let mut outgoing: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for synapse in &tree.synapses {
        if indegree.contains_key(synapse.from.as_str()) {
            if let Some(degree) = indegree.get_mut(synapse.to.as_str()) {
                *degree += 1;
                outgoing.entry(synapse.from.as_str()).or_default().push(synapse.to.as_str());
            }
        }
    }
    let mut ready: BTreeSet<&str> = indegree.iter().filter(|(_, degree)| **degree == 0).map(|(id, _)| *id).collect();
    let mut order = Vec::with_capacity(indegree.len());
    while let Some(id) = ready.pop_first() {
        order.push(id.to_string());
        indegree.remove(id);
        for next in outgoing.get(id).into_iter().flatten() {
            if let Some(degree) = indegree.get_mut(next) {
                *degree -= 1;
                if *degree == 0 {
                    ready.insert(next);
                }
            }
        }
    }
    let cyclic: BTreeSet<String> = indegree.keys().map(|id| id.to_string()).collect();
    order.extend(cyclic.iter().cloned());
    (order, cyclic)
}

/// 🎟️ The run a context retains between the turns of one request.
pub struct FlowEvaluationTurn {
    cancellation_id: String,
    operation: u64,
    generation: u64,
    emitted: Option<u64>,
    changed: bool,
    run: FlowEvaluationRun,
}

impl FlowEvaluationTurn {
    pub(crate) fn cancellation_id(&self) -> &str {
        &self.cancellation_id
    }
}

fn refusal(code: &'static str, message: impl Into<String>) -> ArtifactInferenceExecutionError {
    ArtifactInferenceExecutionError::new(code, message)
}

/// 📄️ The flow artifact bound to this request, refused by name when it is absent or does not decode.
fn bound_flow(dependencies: &[(String, Vec<u8>)]) -> Result<FlowSnapshot, ArtifactInferenceExecutionError> {
    let pack = semio_plugin::inference_document_pack(dependencies).ok_or_else(|| refusal("artifact-inference.document-missing", "name the artifact with `artifactId`"))?;
    <FlowSnapshot as ArtifactPack>::decode_pack(pack).map_err(|error| refusal("flow.evaluation.document", format!("{error:?}")))
}

fn open_run(request: &ArtifactInferenceExecutionRequest<'_>, context: &GeometryInferenceContext) -> Result<FlowEvaluationRun, ArtifactInferenceExecutionError> {
    let text = std::str::from_utf8(request.canonical_payload).map_err(|error| refusal("flow.evaluation.request", error.to_string()))?;
    let parsed: FlowEvaluationRequest = semio_framework_pack_json::from_json_str(text, JsonMemberPolicy::Reject).map_err(|error| refusal("flow.evaluation.request", error.to_string()))?;
    let parent = bound_flow(request.dependencies)?;
    let children = semio_plugin::RequestChildren(request.dependencies);
    semio_plugin::require_inference_children(&parent, &children)?;
    let child: SemioFlowSnapshot = semio_plugin::inference_child(&children, "content", &parent.content.child_id).map_err(|error| refusal("artifact-inference.child-decode", error.to_string()))?;
    let (widgets, synapses, layout) = working_from_flow_content_snapshot(&child);
    let host_snapshot = FlowHostSnapshot { schema: parent.schema.clone(), camera: default_window_camera(), widgets, synapses, layout };
    let run = FlowEvaluationRun::new(flow_evaluation_registry(super::module_registry(context.session())), &host_snapshot, parsed.neuron_id.as_deref());
    host_snapshot.retire_cold();
    run.map_err(|error| refusal("flow.evaluation.request", error))
}

fn execution(request: &ArtifactInferenceExecutionRequest<'_>, run: &FlowEvaluationRun, partial: bool) -> ArtifactInferenceExecution {
    let diagnostics = run.diagnostics();
    ArtifactInferenceExecution {
        retirement_progress: Default::default(),
        canonical_payload: Some(semio_framework_pack_json::to_string(&run.result(partial)).into_bytes()),
        validity: if diagnostics.is_empty() { "valid" } else { "invalid" }.to_string(),
        diagnostics,
        quality: "exact".to_string(),
        complete: run.done(),
        actual_cache_mode: request.requested_cache_mode.clone(),
    }
}

/// 🧠️ One neuron per step: cancellation between neurons, a partial result at most every [`PARTIAL_INTERVAL_US`], the final one when the graph is done or the work budget is spent.
fn infer_flow(request: &ArtifactInferenceExecutionRequest<'_>, context: &dyn std::any::Any, cx: &mut semio_plugin::ArtifactInferenceStepContext<'_>) -> Result<ArtifactInferenceExecutionStep, ArtifactInferenceExecutionError> {
    let context = context.downcast_ref::<GeometryInferenceContext>().ok_or_else(|| refusal("flow.evaluation.context", "flow evaluation requires its instance's execution owner"))?;
    let pending = |retained_progress| ArtifactInferenceExecutionStep { execution: None, retained_progress, terminal: false };
    let mut owner = context.flow();
    if request.cancelled {
        *owner = None;
        return Ok(ArtifactInferenceExecutionStep { execution: None, retained_progress: Default::default(), terminal: true });
    }
    if cx.is_cancelled() {
        *owner = None;
        return Err(refusal("flow.evaluation.cancelled", "the evaluation was cancelled between neurons"));
    }
    if request.budgets.work_units == 0 || request.canonical_payload.len() as u64 > request.budgets.allocation_bytes {
        return Err(refusal("flow.evaluation.budget", "flow evaluation exceeds its execution budget"));
    }
    let grant = cx.retained_grant();
    if cx.should_yield() || grant.maximum_items == 0 || grant.maximum_depth == 0 || request.retained.maximum_items == 0 {
        return Ok(pending(Default::default()));
    }
    let receipt = RetainedCloneProgress { copied_items: 1, ..Default::default() };
    cx.consume_retained(receipt).map_err(|error| ArtifactInferenceExecutionError::native(error, true))?;
    cx.consume_fuel(1);
    let same = owner.as_ref().is_some_and(|turn| turn.operation == request.operation && turn.generation == request.generation && turn.cancellation_id == request.cancellation_id);
    if !same {
        *owner = Some(FlowEvaluationTurn {
            cancellation_id: request.cancellation_id.to_string(),
            operation: request.operation,
            generation: request.generation,
            emitted: semio_framework_job::default_now_us(),
            changed: false,
            run: open_run(request, context)?,
        });
        return Ok(pending(receipt));
    }
    let turn = owner.as_mut().ok_or_else(|| ArtifactInferenceExecutionError::native(ValueError::literal(ValueRefusalKind::InvariantViolated, "flow evaluation lost its run"), false))?;
    if !turn.run.done() {
        turn.run.advance();
        turn.changed = true;
    }
    if turn.run.done() || turn.run.completed() as u64 >= request.budgets.work_units {
        let result = execution(request, &turn.run, false);
        *owner = None;
        let mut step = result.into_step(true);
        step.retained_progress = receipt;
        return Ok(step);
    }
    let now = semio_framework_job::default_now_us();
    let due = match (now, turn.emitted) {
        (Some(now), Some(emitted)) => now.saturating_sub(emitted) >= PARTIAL_INTERVAL_US,
        _ => true,
    };
    if turn.changed && due {
        turn.changed = false;
        turn.emitted = now;
        return Ok(ArtifactInferenceExecutionStep { execution: Some(execution(request, &turn.run, true)), retained_progress: receipt, terminal: false });
    }
    Ok(pending(receipt))
}

fn no_retained_demands(_request: &ArtifactInferenceExecutionRequest<'_>, _context: &dyn std::any::Any, _copy: usize) -> Result<RetirementDemand, ValueError> {
    Ok(RetirementDemand::default())
}

pub const FLOW_EVALUATION_INFERENCE_CONTRACT: ArtifactInferencePayloadContract = ArtifactInferencePayloadContract {
    payload_schema_id: "s.flow.flow.evaluation.request",
    input_schema: include_str!("📥️request.json"),
    output_schema: include_str!("📤️result.json"),
    progress_unit: "neuron",
    artifact_binding: Some(semio_plugin::ArtifactInferenceDocumentBinding { field: "", encoding: semio_framework::INFERENCE_ARTIFACT_PACK_MEMBER, required: true }),
    commit: None,
};

/// 🪪️ Registers the whole-flow evaluation over the same retained execution owner as the operator-level geometry inference.
pub const fn flow_evaluation_inference_service() -> ArtifactInferenceService {
    ArtifactInferenceService::new_contextual(ArtifactInferenceServiceMetadata {
        owner: "flow-extension-brep",
        artifact_kind: super::geometry_inference::GEOMETRY_ARTIFACT_KIND,
        artifact_schema: "s.flow.flow",
        artifact_schema_version: 1,
        inference_schema: FLOW_EVALUATION_INFERENCE_SCHEMA,
        inference_schema_version: 1,
        algorithm_version: 1,
        policy_version: 1,
        payload: Some(FLOW_EVALUATION_INFERENCE_CONTRACT),
    }, infer_flow, no_retained_demands)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
