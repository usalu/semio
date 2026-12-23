//! 📐️ `geometry` — the named inference that evaluates every widget of a generation3d snapshot to typed geometry values.
//!
//! It is an `InferredField` keyed by widget id: the plan is the topological order over synapses, a widget's dependency
//! input is its kind, stored literals and incoming wiring, and its compute resolves typed inputs from the parents'
//! evaluations and starts the catalogue kind's compute as a stepped job. The heavy values live in the instance-owned
//! [`engine::GeometryEngine`]; the inference record carries per-widget summaries.
#![allow(clippy::result_large_err)]
extern crate semio_os_kernel as protocol;

#[path = "🚂️engine/🦀️.rs"]
pub mod engine;
#[path = "🗃️registry/🦀️.rs"]
pub mod registry;
#[path = "🛰️service/🦀️.rs"]
pub mod service;
#[path = "🪄️widgets/🦀️.rs"]
pub mod widgets;

#[path="🚀️original-field/🦀️.rs"]
pub mod original_field;

use semio_s_artifact_procedural_3d_model::catalogue::Catalogue;
use semio_s_artifact_procedural_3d_model::catalogue::Kind;
use semio_s_artifact_procedural_3d_model::catalogue::Port;
use semio_s_artifact_procedural_3d_model::catalogue::PortType;
use semio_s_artifact_procedural_3d_model::catalogue::Quality;
use semio_s_artifact_procedural_3d_model::widget_id;
use semio_s_artifact_procedural_3d_model::snapshot::Generation3dSnapshot;
use semio_s_artifact_procedural_3d_geometry_compute::WidgetJob;
use semio_s_artifact_procedural_3d_geometry_compute::WidgetStep;
use semio_s_artifact_procedural_3d_geometry_inputs::resolve_inputs;
use protocol::{ComputeStep, InferenceWorkFailure, InferenceFault, InferencePending, InferenceStep, InferredField, OriginalInferredField};
use semio_framework_artifact_flow_flow::{FlowHostSnapshot, SynapseSpec, Widget};
use semio_framework_artifact_flow_flow::neural::Dictionary;
use std::any::Any;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::Arc;
use semio_s_artifact_procedural_3d_geometry_value::GeometryValue;
use semio_s_artifact_procedural_3d_geometry_value::WidgetEvaluation;
use semio_s_artifact_procedural_3d_geometry_value::SharedEvaluation;
use semio_s_artifact_procedural_3d_geometry_value::WidgetFault;
use semio_s_artifact_procedural_3d_geometry_value::FAULT_PREFIX;


//#region 🔖️Graph
/// 🔗️ The distinct existing widgets wired into `key`, in synapse order — the parents of its plan step.
fn parent_ids(host: &FlowHostSnapshot, key: &str) -> Vec<String> {
    let mut parents: Vec<String> = Vec::new();
    for synapse in host.synapses.iter().filter(|synapse| synapse.to == key) {
        if !parents.contains(&synapse.from) && host.widgets.iter().any(|widget| widget_id(widget) == synapse.from) {
            parents.push(synapse.from.clone());
        }
    }
    parents
}

/// 🧭️ The evaluation order: Kahn over the distinct parents in document order; widgets on or downstream of a cycle trail as parentless steps.
fn plan_of(host: &FlowHostSnapshot) -> Vec<InferenceStep<String>> {
    let mut seen = BTreeSet::new();
    let ids: Vec<&str> = host.widgets.iter().map(widget_id).filter(|id| seen.insert(*id)).collect();
    let mut incoming: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for synapse in &host.synapses {
        incoming.entry(synapse.to.as_str()).or_default().push(synapse.from.as_str());
    }
    let mut parents: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for id in &ids {
        let mut list: Vec<&str> = Vec::new();
        for from in incoming.get(id).into_iter().flatten() {
            if seen.contains(from) && !list.contains(from) {
                list.push(from);
            }
        }
        parents.insert(id, list);
    }
    let mut waiting: BTreeMap<&str, usize> = ids.iter().map(|id| (*id, parents[id].len())).collect();
    let mut children: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for id in &ids {
        for parent in &parents[id] {
            children.entry(parent).or_default().push(id);
        }
    }
    let mut queue: VecDeque<&str> = ids.iter().copied().filter(|id| waiting[id] == 0).collect();
    let mut order: Vec<&str> = Vec::new();
    while let Some(id) = queue.pop_front() {
        order.push(id);
        for child in children.get(id).into_iter().flatten() {
            if let Some(count) = waiting.get_mut(child) {
                *count -= 1;
                if *count == 0 {
                    queue.push_back(child);
                }
            }
        }
    }
    let ordered: BTreeSet<&str> = order.iter().copied().collect();
    let mut plan: Vec<InferenceStep<String>> = order.iter().map(|id| InferenceStep { key: id.to_string(), parents: parents[id].iter().map(|parent| parent.to_string()).collect() }).collect();
    plan.extend(ids.iter().filter(|id| !ordered.contains(*id)).map(|id| InferenceStep { key: id.to_string(), parents: Vec::new() }));
    plan
}
//#endregion 🔖️Graph

//#region 🔖️Dependency
/// 🔌️ One wire into a widget, as far as its evaluation reads it.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue)]
#[value(rename_all = "camelCase")]
pub struct GeometryWire {
    pub from: String,
    pub from_port: String,
    pub to_port: String,
}

/// 🌿️ Native dependency literals preserve dictionary sharing and keep source scalars as ordinary semantic fields.
#[derive(Clone, Debug, PartialEq)]
pub enum GeometryDependencyLiteral {
    Parameters(Dictionary),
    Number { value: f64 },
    Text { value: String },
    Absent,
}

#[derive(semio_framework_value::ToValue)]
struct GeometryScalarLiteral<T: semio_framework_value::ToValue> {
    value: T,
}

impl semio_framework_value::ToValue for GeometryDependencyLiteral {
    fn to_value(&self) -> semio_framework_value::DslValue {
        use semio_framework_value::ToValue;
        match self {
            Self::Parameters(value) => value.to_value(),
            Self::Number { value } => GeometryScalarLiteral { value: *value }.to_value(),
            Self::Text { value } => GeometryScalarLiteral { value: value.as_str() }.to_value(),
            Self::Absent => semio_framework_value::DslValue::Null,
        }
    }
    fn to_value_controlled(&self, control: &mut semio_framework_value::NativeEncodeControl<'_>) -> Result<semio_framework_value::DslValue, semio_framework_value::ValueError> {
        use semio_framework_value::ToValue;
        match self {
            Self::Parameters(value) => value.to_value_controlled(control),
            Self::Number { value } => GeometryScalarLiteral { value: *value }.to_value_controlled(control),
            Self::Text { value } => GeometryScalarLiteral { value: value.as_str() }.to_value_controlled(control),
            Self::Absent => semio_framework_value::DslValue::Null.to_value_controlled(control),
        }
    }
}

/// 🔑️ Everything a widget's evaluation reads besides its parents' values: the widget variant, admitted kind definition, stored literals and incoming wiring.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue)]
#[value(rename_all = "camelCase")]
pub struct GeometryDependency {
    pub variant: String,
    pub kind: String,
    pub kind_definition: Option<Kind>,
    pub literal: GeometryDependencyLiteral,
    pub wiring: Vec<GeometryWire>,
}

fn dependency_of(host: &FlowHostSnapshot, catalogue: &Catalogue, key: &str) -> GeometryDependency {
    let wiring = host.synapses.iter().filter(|synapse| synapse.to == key).map(|synapse| GeometryWire { from: synapse.from.clone(), from_port: synapse.from_port.clone(), to_port: synapse.to_port.clone() }).collect();
    let number = |value: f64| GeometryDependencyLiteral::Number { value };
    let text = |value: &str| GeometryDependencyLiteral::Text { value: value.to_string() };
    let (variant, kind, literal) = match host.widgets.iter().find(|widget| widget_id(widget) == key) {
        Some(Widget::Neuron { neuron_kind, params, .. }) => ("neuron", neuron_kind.clone(), GeometryDependencyLiteral::Parameters(params.clone())),
        Some(Widget::InputSlider { value, .. }) => ("input-slider", String::new(), number(*value)),
        Some(Widget::InputNote { text: note, .. }) => ("input-note", String::new(), text(note)),
        Some(Widget::InputImage { src, .. }) => ("input-image", String::new(), text(src)),
        Some(Widget::Variable { name, .. }) => ("variable", String::new(), text(name)),
        Some(Widget::OutputPreview { .. }) => ("output-preview", String::new(), GeometryDependencyLiteral::Absent),
        Some(Widget::OutputAction { .. }) => ("output-action", String::new(), GeometryDependencyLiteral::Absent),
        Some(Widget::OutputExport { .. }) => ("output-export", String::new(), GeometryDependencyLiteral::Absent),
        Some(Widget::Cluster { name, .. }) => ("cluster", String::new(), text(name)),
        None => ("missing", String::new(), GeometryDependencyLiteral::Absent),
    };
    GeometryDependency { variant: variant.to_string(), kind_definition: catalogue.kind(&kind).cloned(), kind, literal, wiring }
}
//#endregion 🔖️Dependency

//#region 🔖️Start
enum Started {
    Ready(WidgetEvaluation),
    Job(Box<dyn WidgetJob>, String),
}

fn faulted(code: &str, en: String, de: String, quality: Quality) -> Started {
    Started::Ready(WidgetEvaluation::faulted(WidgetFault::new(format!("{FAULT_PREFIX}{code}"), en, de), quality))
}

fn begin(snapshot: &GeometryInput<'_>, key: &str, parents: &[SharedEvaluation]) -> Started {
    let host = &snapshot.snapshot.host_snapshot;
    let Some(widget) = host.widgets.iter().find(|widget| widget_id(widget) == key) else {
        return faulted("widget-missing", format!("Widget \u{201c}{key}\u{201d} does not exist."), format!("Widget \u{201c}{key}\u{201d} existiert nicht."), Quality::ExactAnalytic);
    };
    let expected = parent_ids(host, key);
    let kind = match widget {
        Widget::Neuron { neuron_kind, .. } => snapshot.catalogue.kind(neuron_kind),
        _ => None,
    };
    let quality = kind.map_or(Quality::ExactAnalytic, |kind| kind.quality);
    if parents.is_empty() && !expected.is_empty() {
        return faulted("cycle", format!("Widget \u{201c}{key}\u{201d} is part of a wiring cycle or depends on one."), format!("Widget \u{201c}{key}\u{201d} ist Teil eines Verbindungszyklus oder hängt von einem ab."), quality);
    }
    let wires: Vec<&SynapseSpec> = host.synapses.iter().filter(|synapse| synapse.to == key).collect();
    let by_id: BTreeMap<&str, &SharedEvaluation> = expected.iter().map(String::as_str).zip(parents.iter()).collect();
    let parent = |id: &str| by_id.get(id).map(|evaluation| (*evaluation).clone());
    if let Some(evaluation) = widgets::evaluate(widget, &wires, &parent) {
        return Started::Ready(evaluation);
    }
    let Widget::Neuron { neuron_kind, params, .. } = widget else {
        return faulted("widget-unsupported", format!("Widget \u{201c}{key}\u{201d} has no geometry meaning."), format!("Widget \u{201c}{key}\u{201d} hat keine Geometriebedeutung."), quality);
    };
    let Some(kind) = kind else {
        return faulted("kind-unknown", format!("The widget kind \u{201c}{neuron_kind}\u{201d} is not in the catalogue."), format!("Der Widget-Typ \u{201c}{neuron_kind}\u{201d} ist nicht im Katalog."), quality);
    };
    match resolve_inputs(kind, key, params, &wires, &parent) {
        Ok(inputs) => Started::Job(snapshot.computes.start(kind, inputs), kind.id.clone()),
        Err(fault) => Started::Ready(WidgetEvaluation::faulted(fault, kind.quality)),
    }
}

fn matches_port(port: &Port, found: &GeometryValue) -> bool {
    let element = |found: &GeometryValue| match (port.port_type, found) {
        (PortType::Number | PortType::Length | PortType::Angle, GeometryValue::Number(_)) => true,
        (PortType::Integer, GeometryValue::Integer(_)) => true,
        (PortType::Boolean, GeometryValue::Boolean(_)) => true,
        (PortType::Text | PortType::Enum, GeometryValue::Text(_)) => true,
        (PortType::Vector, GeometryValue::Vector(_)) => true,
        (PortType::Point, GeometryValue::Point(_)) => true,
        (PortType::Plane, GeometryValue::Plane(_)) => true,
        (PortType::Shape | PortType::Shapes, GeometryValue::Shape(shape)) => port.shape_kinds.as_deref().is_none_or(|kinds| kinds.contains(&semio_s_artifact_procedural_3d_geometry_value::shape_kind(shape.kind()))),
        (PortType::Mesh, GeometryValue::Mesh(_)) => true,
        (PortType::Selection, GeometryValue::Selection(_)) => true,
        (PortType::Any, _) => true,
        _ => false,
    };
    if port.list || port.port_type == PortType::Shapes {
        return matches!(found, GeometryValue::List(items) if items.iter().all(element));
    }
    element(found)
}

/// ⚖️ Enforces the output contract of a finished job: a faulted evaluation has no outputs, a successful one has exactly the catalogue's output ports with matching value variants.
pub(crate) fn contract_checked(kind: &Kind, evaluation: WidgetEvaluation) -> WidgetEvaluation {
    if let Some(fault) = evaluation.fault {
        return WidgetEvaluation::faulted(fault, evaluation.quality);
    }
    let violation = kind.outputs.iter().find(|port| evaluation.outputs.get(&port.name).is_none_or(|found| !matches_port(port, found))).map(|port| port.name.clone()).or_else(|| evaluation.outputs.iter().map(|(port, _)| port).find(|name| kind.output(name).is_none()).cloned());
    match violation {
        None => evaluation,
        Some(port) => WidgetEvaluation::faulted(
            WidgetFault::new(format!("{FAULT_PREFIX}output-contract"), format!("The widget \u{201c}{}\u{201d} produced no valid value for output \u{201c}{port}\u{201d}.", kind.label.en), format!("Das Widget \u{201c}{}\u{201d} hat keinen gültigen Wert für den Ausgang \u{201c}{port}\u{201d} erzeugt.", kind.label.de)).at(port),
            evaluation.quality,
        ),
    }
}
//#endregion 🔖️Start

//#region 🔖️Field
const COLD_FUEL: u64 = 1 << 20;
const COLD_GRANT: semio_framework_value::RetainedCloneGrant = semio_framework_value::RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 2 << 20, maximum_depth: 128 };

/// 🚫️ A turn the funded context refused is a typed inference fault that carries the refusal.
fn turn_fault(failure: semio_framework_job::OriginalTurnFailure) -> InferenceFault {
    InferenceFault::new(format!("{FAULT_PREFIX}step-refused"), format!("the funded step context refused this turn: {failure:?}"))
}

/// ⏳ The widget job parked in the driver's cursor between calls.
struct GeometryPending {
    job: Box<dyn WidgetJob>,
    kind: String,
    catalogue: Arc<Catalogue>,
}

impl InferencePending for GeometryPending {
    fn cancel(&mut self) {
        self.job.cancel();
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// 🌾️ The `geometry` field: widget id to the shared evaluation of that widget.
pub struct Generation3dGeometry;

/// 🧩️ The admitted semantic inputs of one inference run.
pub struct GeometryInput<'a> {
    pub snapshot: &'a Generation3dSnapshot,
    pub catalogue: &'a Arc<Catalogue>,
    pub computes: &'a dyn semio_s_artifact_procedural_3d_geometry_compute::GeometryComputeContext,
}

impl<'a> GeometryInput<'a> {
    /// 🏗️ Binds a snapshot to an explicitly admitted immutable catalogue.
    pub fn new(snapshot: &'a Generation3dSnapshot, catalogue: &'a Arc<Catalogue>, computes:&'a dyn semio_s_artifact_procedural_3d_geometry_compute::GeometryComputeContext) -> Self { Self { snapshot, catalogue, computes } }
}

impl<'a> InferredField<GeometryInput<'a>> for Generation3dGeometry {
    type Key = String;
    type Value = SharedEvaluation;
    type Dependency = GeometryDependency;

    const FIELD_ID: &'static str = "s.procedural.generation3d.inference.geometry";
    const SCHEMA_VERSION: u32 = 2;

    fn reads() -> &'static [&'static str] {
        &["hostSnapshot/widgets", "hostSnapshot/synapses"]
    }

    fn plan(snapshot: &GeometryInput<'_>) -> Vec<InferenceStep<Self::Key>> {
        plan_of(&snapshot.snapshot.host_snapshot)
    }

    fn dep_input(snapshot: &GeometryInput<'_>, key: &Self::Key, _parents: &[Self::Key]) -> Self::Dependency {
        dependency_of(&snapshot.snapshot.host_snapshot, &snapshot.catalogue, key)
    }

    fn compute(snapshot: &GeometryInput<'_>, key: &Self::Key, parents: &[Self::Value]) -> Self::Value {
        let mut pending = None;
        loop {
            let (mut sequence, mut receipt) = (0, semio_framework_value::RetainedCloneProgress::default());
            let budget = semio_framework_job::StepBudget::new(COLD_FUEL, u64::MAX, COLD_GRANT);
            let mut cx = semio_framework_job::StepContext::new(semio_framework_job::allocate_operation_id(), semio_framework_job::Generation(1), budget, semio_framework_job::root_cancel_token(), semio_framework_job::default_now_us, &mut sequence, &mut receipt);
            match Self::compute_cold_step(snapshot, key, parents, &mut pending, &mut cx) {
                Ok(ComputeStep::Done { value, .. }) => return value,
                Ok(ComputeStep::Working { .. }) => continue,
                Err(fault) => return SharedEvaluation::new(WidgetEvaluation::faulted(WidgetFault::new(fault.code, fault.message.clone(), fault.message), Quality::ExactAnalytic)),
            }
        }
    }

    fn value_bytes(value: &Self::Value) -> usize {
        value.byte_len()
    }

}

impl<'a> OriginalInferredField<GeometryInput<'a>> for Generation3dGeometry {
    type Source = Generation3dSnapshot;

    fn validate_source(input: &GeometryInput<'a>, source: &Self::Source, cx: &semio_framework_job::StepContext<'_>) -> Result<(), InferenceWorkFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !std::ptr::eq(input.snapshot, source) {
            return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "generation3d geometry inference changed its original input owner").into());
        }
        Ok(())
    }

    fn plan_source_extent(_: &GeometryInput<'a>, source: &Self::Source) -> Option<(usize, usize)> {
        Some((source.host_snapshot.widgets.len(), source.host_snapshot.synapses.len()))
    }

    fn plan_source_node<'view>(_: &'view GeometryInput<'a>, source: &'view Self::Source, ordinal: usize) -> Option<&'view str> {
        source.host_snapshot.widgets.get(ordinal).map(widget_id)
    }

    fn plan_source_key<'view>(_: &'view GeometryInput<'a>, source: &'view Self::Source, ordinal: usize) -> Option<&'view String> {
        source_widget_key(source, ordinal)
    }

    fn plan_source_link<'view>(_: &'view GeometryInput<'a>, source: &'view Self::Source, ordinal: usize) -> Option<(&'view str, &'view str)> {
        source.host_snapshot.synapses.get(ordinal).map(|link| (link.from.as_str(), link.to.as_str()))
    }

    fn source_identity(_: &GeometryInput<'a>, source: &Self::Source) -> usize {
        std::ptr::from_ref(source) as usize
    }

    fn original_dependency_step(_: &GeometryInput<'a>, source: &Self::Source, ordinal: usize, pending: &mut Option<Box<dyn InferencePending>>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<protocol::OriginalDependencyStep, InferenceWorkFailure> {
        original_field::dependency::step(source, ordinal, pending, cx)
    }

    fn original_cache_weight(value: &Self::Value) -> Option<usize> {
        original_field::dependency::weight(value)
    }

    fn clone_original_parent(original:&Self::Value,output:&mut Option<Self::Value>,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,InferenceWorkFailure>{
        let _=cx.original_source_parent()?.source_identity()?;if let Some(output)=output.as_ref(){if !Arc::ptr_eq(original,output){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,"original inferred parent donor changed its source owner").into())}return Ok(true)}
        let grant=cx.retained_grant();let bytes=std::mem::size_of::<Self::Value>();if cx.should_yield()||cx.is_cancelled()||grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes{return Ok(false)}
        cx.consume_retained(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})?;cx.consume_fuel(1);*output=Some(original.clone());Ok(true)
    }

    fn compute_step(snapshot:&GeometryInput<'a>,_source:&Self::Source,key:&Self::Key,parents:&[Self::Value],pending:&mut Option<Box<dyn InferencePending>>,cx:&mut semio_framework_job::StepContext<'_>)->Result<ComputeStep<Self::Value>,InferenceWorkFailure>{original_field::compute_step(snapshot,key,parents,pending,cx)}
    fn compute_cyclic_step(snapshot:&GeometryInput<'a>,_source:&Self::Source,key:&Self::Key,pending:&mut Option<Box<dyn InferencePending>>,cx:&mut semio_framework_job::StepContext<'_>)->Result<ComputeStep<Self::Value>,InferenceWorkFailure>{original_field::compute_cyclic_step(snapshot,key,pending,cx)}
}

impl Generation3dGeometry{
    fn compute_cold_step(snapshot: &GeometryInput<'_>, key: &String, parents: &[SharedEvaluation], pending: &mut Option<Box<dyn InferencePending>>, cx: &mut semio_framework_job::StepContext<'_>) -> Result<ComputeStep<SharedEvaluation>, InferenceFault> {
        if pending.is_none() {
            match begin(snapshot, key, parents) {
                Started::Ready(evaluation) => return Ok(ComputeStep::Done { value: SharedEvaluation::new(evaluation), fuel_used: 1 }),
                Started::Job(job, kind) => *pending = Some(Box::new(GeometryPending { job, kind, catalogue: Arc::clone(&snapshot.catalogue) })),
            }
        }
        let parked = pending.as_mut().and_then(|parked| parked.as_any_mut().downcast_mut::<GeometryPending>()).ok_or_else(|| InferenceFault::new(format!("{FAULT_PREFIX}internal"), "the pending slot does not hold a geometry job"))?;
        let before = cx.fuel_remaining();
        let used = |cx: &semio_framework_job::StepContext<'_>| usize::try_from(before.saturating_sub(cx.fuel_remaining())).unwrap_or(usize::MAX).max(1);
        match parked.job.step(cx).map_err(turn_fault)? {
            None => Ok(ComputeStep::Working { fuel_used: used(cx), progress: 0.0 }),
            Some(WidgetStep::Working { progress }) => Ok(ComputeStep::Working { fuel_used: used(cx), progress }),
            Some(WidgetStep::Done(evaluation)) => {
                let checked = contract_checked(parked.catalogue.kind(&parked.kind).ok_or_else(|| InferenceFault::new(format!("{FAULT_PREFIX}internal"), "the admitted kind is missing"))?, evaluation);
                *pending = None;
                Ok(ComputeStep::Done { value: SharedEvaluation::new(checked), fuel_used: 1 })
            }
        }
    }
}
//#endregion 🔖️Field

//#region 🔖️Record
/// 💥️ A fault as the inference record states it.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue)]
#[value(rename_all = "camelCase")]
pub struct Generation3dFaultRecord {
    pub code: String,
    pub en: String,
    pub de: String,
    pub port: Option<String>,
}

/// 📇️ One output of a widget as the inference record states it: the port, the value kind and a one-line detail.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue)]
#[value(rename_all = "camelCase")]
pub struct Generation3dOutputRecord {
    pub port: String,
    pub kind: String,
    pub detail: String,
}

/// 🔄️ One widget's evaluation as the inference record states it.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue)]
#[value(rename_all = "camelCase")]
pub struct Generation3dWidgetRecord {
    pub quality: Quality,
    pub fault: Option<Generation3dFaultRecord>,
    pub outputs: Vec<Generation3dOutputRecord>,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub notices: Vec<semio_s_artifact_procedural_3d_geometry_value::Notice>,
}

/// 🏷️ `geometry` — the evaluation of every widget, summarised: quality, fault and the kind and detail of each output.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue)]
#[value(rename_all = "camelCase")]
pub struct Generation3dGeometryRecord {
    pub widgets: BTreeMap<String, Generation3dWidgetRecord>,
    pub faulted: u32,
}

impl Generation3dWidgetRecord {
    /// 🌀️ The record of one evaluation.
    pub fn of(evaluation: &WidgetEvaluation) -> Self {
        Self {
            quality: evaluation.quality,
            fault: evaluation.fault.as_ref().map(|fault| Generation3dFaultRecord { code: fault.code.clone(), en: fault.message.en.clone(), de: fault.message.de.clone(), port: fault.port.clone() }),
            outputs: evaluation.outputs.iter().map(|(port, value)| {
                let summary = value.summary();
                Generation3dOutputRecord { port: port.clone(), kind: summary.kind, detail: summary.detail }
            }).collect(),
            notices: evaluation.notices.0.clone(),
        }
    }
}

impl Generation3dGeometryRecord {
    /// 🈵️ The record of a full evaluation.
    pub fn of(evaluations: &BTreeMap<String, SharedEvaluation>) -> Self {
        Self { widgets: evaluations.iter().map(|(id, evaluation)| (id.clone(), Generation3dWidgetRecord::of(evaluation))).collect(), faulted: evaluations.values().filter(|evaluation| evaluation.fault.is_some()).count() as u32 }
    }
}

/// 🧲️ Evaluates a snapshot completely and cold, the semantic source every cached or stepped run equals.
pub fn infer_geometry(snapshot: &GeometryInput<'_>) -> BTreeMap<String, SharedEvaluation> {
    protocol::infer_field::<GeometryInput<'_>, Generation3dGeometry>(snapshot, None)
}
//#endregion 🔖️Record

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

/// 🪪️ The retained source widget ID is borrowed directly from its snapshot ordinal.
pub(crate) fn source_widget_key(snapshot:&Generation3dSnapshot,ordinal:usize)->Option<&String>{snapshot.host_snapshot.widgets.get(ordinal).map(|widget|match widget{Widget::Neuron{id,..}|Widget::InputSlider{id,..}|Widget::InputNote{id,..}|Widget::InputImage{id,..}|Widget::Variable{id,..}|Widget::OutputPreview{id,..}|Widget::OutputAction{id,..}|Widget::OutputExport{id,..}|Widget::Cluster{id,..}=>id})}
