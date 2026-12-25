//! 🪟️ 🧩️ Flow play app commands command — `patch-flow-widgets`: a widget field (every field of a source or output node, and
//! `param:<type>:<name>` for a typed value of a change) set as the ABSOLUTE `set-node-param` leaf of the composed content child (design §13.1: for a value the intent is the value). A
//! dragged control carries its press as the dispatch's own `gesture`/`commit`, so the framework scrub machine keeps every tick
//! provisional and commits the release as ONE child edit stamped with its `TransactionRef` (design §12); this never reads a
//! gesture and never coalesces.

use crate::editor::flow::calls;
use crate::editor::flow::cluster_ports::{apply_cluster_field, is_cluster_field};
use crate::editor::flow::edit_rules::ContentEdit;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use crate::{FlowMutation, FlowSnapshot};
use flow::artifact_nodes::outputs;
use flow::FlowEvalSession;
use semio_framework::kernel::UiDirtyScope;
use semio_framework_artifact_flow_flow::neural;
use semio_plugin::{app::ChildEmitPreparation, ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value::DslValue;
use semio_framework_value_derive::{FromValue, ToValue};
use {semio_s_artifact_stdio_semio_flow::schema::mutations::set_node_param::SetNodeParam, semio_s_artifact_stdio_semio_flow::schema::mutations::SemioFlowMutation};
use semio_s_artifact_stdio_semio_flow::schema::snapshot::{FlowNode, SemioFlowSnapshot};
use semio_s_artifact_flow_flow_schema::{annotation_param_admits, is_annotation_node};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[derive(semio_framework_value::RetireOwned)]
pub struct PatchFlowWidgets {
    pub widget_ids: Vec<String>,
    pub field: String,
    pub value: String,
}

/// 🎚️ The ABSOLUTE `set-node-param` leaf that sets `field` of `node` to the raw UI input `raw`: a slider's `value` (parsed,
/// finite, written in the node's own number form), a note's `text` verbatim. `None` for a field the widget does not carry,
/// an unparsable number, or the value the widget already holds — a control back at its start yields nothing.
pub fn widget_field_leaf(node: &FlowNode, field: &str, raw: &str) -> Option<SemioFlowMutation> {
    let current = node.params.iter().find(|param| param.key == field).map(|param| param.value.as_str());
    let value = match (field, node.kind.as_str()) {
        ("value", "inputSlider") => raw.parse::<f64>().ok().filter(|value| value.is_finite() && current.and_then(|current| current.parse::<f64>().ok()) != Some(*value))?.to_string(),
        ("text", "inputNote") => (current != Some(raw)).then(|| raw.to_string())?,
        _ => return None,
    };
    Some(SemioFlowMutation::SetNodeParam(SetNodeParam { id: node.id.clone(), key: field.into(), value, at: None }))
}

/// 🔤️ The field names `patchFlowWidgets` accepts: a widget's own fields, a cluster port change
/// `port:<add|rename|type|move|remove>:<input|output>[:<channel>]` and a typed value `param:<type>:<name>`.
/// @see `🧪️tests/🧫️fixtures/🔤️field-pattern/🔣️.json`
pub const FIELD_PATTERN: &str = r"^(value|label|min|max|step|text|color|src|name|schema|format|action|mode|maximum|disabled|function|port:(add|rename|type|move|remove):(input|output)(:.+)?|param:[^:]+:.+)$";

const SLIDER_DEFAULTS: (f64, f64) = (0.0, 10.0);

/// 🎚️ The leaves that set any other field of `node` to the raw UI input `raw`. A value outside the slider's range is kept at its
/// nearest end; a number that is none, a minimum not below the maximum, a step not above zero, an empty name and an unlisted
/// format or action are refused in every language. A field the node does not carry yields nothing.
pub fn node_field_leaves(content: &SemioFlowSnapshot, node: &FlowNode, field: &str, raw: &str) -> Result<Vec<SemioFlowMutation>, Fault> {
    let refuse = |code: &str, en: &str, de: &str| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(code), format!("{en} · {de}"));
    let number = || raw.trim().parse::<f64>().ok().filter(|number| number.is_finite()).ok_or_else(|| refuse("flow.field-number", "Enter a number", "Gib eine Zahl ein"));
    let held = |key: &str, default: f64| param_text(node, key).and_then(|text| text.parse::<f64>().ok()).unwrap_or(default);
    if is_annotation_node(node) {
        return Ok(annotation_field_leaves(content, node, field, raw));
    }
    let (key, value) = match (field, node.kind.as_str()) {
        ("value", "inputSlider") => {
            let (min, max) = (held("min", SLIDER_DEFAULTS.0), held("max", SLIDER_DEFAULTS.1));
            return Ok(widget_field_leaf(node, field, &number()?.max(min).min(max).to_string()).into_iter().collect());
        }
        ("min", "inputSlider") => {
            let min = number()?;
            if min >= held("max", SLIDER_DEFAULTS.1) {
                return Err(refuse("flow.field-range", "The minimum must be below the maximum", "Das Minimum muss unter dem Maximum liegen"));
            }
            (field, DslValue::float(min))
        }
        ("max", "inputSlider") => {
            let max = number()?;
            if max <= held("min", SLIDER_DEFAULTS.0) {
                return Err(refuse("flow.field-range", "The maximum must be above the minimum", "Das Maximum muss über dem Minimum liegen"));
            }
            (field, DslValue::float(max))
        }
        ("step", "inputSlider") => {
            let step = number()?;
            if step <= 0.0 {
                return Err(refuse("flow.field-step", "The step must be above zero", "Die Schrittweite muss grösser als null sein"));
            }
            (field, DslValue::float(step))
        }
        ("name", "variable") if raw.trim().is_empty() => return Err(refuse("flow.field-empty", "Enter a name", "Gib einen Namen ein")),
        ("format", "outputExport") if !outputs::catalogue().formats.iter().any(|format| format.id == raw) => return Err(refuse("flow.field-unlisted", "This export format does not exist", "Dieses Exportformat gibt es nicht")),
        ("action", "outputAction") if !outputs::catalogue().actions.iter().any(|action| action.id == raw) => return Err(refuse("flow.field-unlisted", "This action does not exist", "Diese Aktion gibt es nicht")),
        ("label", "inputSlider") | ("src", "inputImage") | ("name" | "schema", "variable") | ("format", "outputExport") | ("action", "outputAction") => (field, DslValue::String(raw.to_string())),
        (typed, "neuron") => {
            let Some((value_type, name)) = typed.strip_prefix("param:").and_then(|typed| typed.split_once(':')) else { return Ok(Vec::new()) };
            let value = match outputs::argument(value_type, &DslValue::String(raw.to_string())) {
                Some(value) => value,
                None if raw.is_empty() => DslValue::Null,
                None => return Err(refuse("flow.field-type", "The value does not fit this field", "Der Wert passt nicht zu diesem Feld")),
            };
            (name, value)
        }
        _ => return Ok(Vec::new()),
    };
    let mut edit = ContentEdit::new(content.clone());
    edit.set_node_value(&node.id, key, &value).map_err(|reason| Fault::from(format!("patchFlowWidgets refusal: {reason}")))?;
    Ok(edit.leaves)
}

/// 🗒️ The leaves that set the text or colour of a comment or frame; an unlisted colour and the held value yield nothing.
fn annotation_field_leaves(content: &SemioFlowSnapshot, node: &FlowNode, field: &str, raw: &str) -> Vec<SemioFlowMutation> {
    let mut edit = ContentEdit::new(content.clone());
    match field {
        "text" if node.label != raw => { edit.set_label(&node.id, raw); }
        "color" if annotation_param_admits(field, raw) && param_text(node, field) != Some(raw) => { edit.set_param(&node.id, field, raw); }
        _ => {}
    }
    edit.leaves
}

/// 🎛️ The modes a function node offers, each with its English and German label.
pub const FUNCTION_MODE_LABELS: [(&str, &str, &str); 5] = [("once", "Once", "Einmal"), ("each", "Each item", "Je Element"), ("filter", "Filter", "Filtern"), ("fold", "Fold", "Zusammenfassen"), ("repeat", "Repeat", "Wiederholen")];

fn param_text<'a>(node: &'a FlowNode, key: &str) -> Option<&'a str> {
    node.params.iter().find(|param| param.key == key).map(|param| param.value.as_str())
}

/// 🧩️ Sets the `mode` or `maximum` in the `params` of the function node `id` (a cluster or a `call` neuron) in `edit`. A `call` whose
/// mode changes takes the ports of its function and loses the wires of ports it no longer has. A node that is no function, an
/// unknown mode and a number outside the engine's bounds change nothing.
pub fn apply_function_field(edit: &mut ContentEdit, id: &str, field: &str, raw: &str) {
    let Some(node) = edit.content.nodes.iter().find(|node| node.id == id) else { return };
    let call = node.kind == "neuron" && param_text(node, "neuronKind") == Some("call");
    let value = match field {
        "mode" if FUNCTION_MODE_LABELS.iter().any(|(mode, ..)| *mode == raw) => Some(neural::Atom::String(raw.to_string())),
        "maximum" => raw.parse::<usize>().ok().filter(|rounds| (1..=neural::MAXIMUM_REPEAT_ROUNDS).contains(rounds)).map(|rounds| neural::Atom::Integer(rounds as i64)),
        _ => None,
    };
    let (Some(value), true) = (value, call || node.kind == "cluster") else { return };
    let params = neural::ColdOwner::new(param_text(node, "params").and_then(|text| semio_framework_pack_json::from_json_str::<neural::Dictionary>(text, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()).unwrap_or_default());
    let next = neural::ColdOwner::new((*params).clone().insert(field, neural::Value::Atom(value)));
    edit.set_param(id, "params", &semio_framework_pack_json::to_json_string(&*next));
    if call && field == "mode" {
        let library = calls::library(&edit.content);
        calls::reshape(edit, &library, id);
        calls::retire_library(library);
    }
}

/// 📴️ Turns the operator, `call` or cluster node `id` off (`raw` = `true`) or on again (`false`) in `edit`. Any other value,
/// a node without parameters of its own and the held state change nothing.
pub fn apply_disabled_field(edit: &mut ContentEdit, id: &str, raw: &str) {
    let off = match raw {
        "true" => true,
        "false" => false,
        _ => return,
    };
    let Some(node) = edit.content.nodes.iter().find(|node| node.id == id && matches!(node.kind.as_str(), "neuron" | "cluster")) else { return };
    let params = neural::ColdOwner::new(param_text(node, "params").and_then(|text| semio_framework_pack_json::from_json_str::<neural::Dictionary>(text, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()).unwrap_or_default());
    if neural::disables(&params) == off {
        return;
    }
    let kept = (*params).iter().filter(|(key, _)| key.as_str() != neural::DISABLED_KEY).fold(neural::Dictionary::new(), |kept, (key, value)| kept.insert(key.clone(), value.clone()));
    let next = neural::ColdOwner::new(if off { kept.insert(neural::DISABLED_KEY, neural::Value::Atom(neural::Atom::Boolean(true))) } else { kept });
    edit.set_param(id, "params", &semio_framework_pack_json::to_json_string(&*next));
}

/// 📜️ The leaves [`apply_function_field`] makes on `content`.
pub fn function_field_leaves(content: &SemioFlowSnapshot, node: &FlowNode, field: &str, raw: &str) -> Vec<SemioFlowMutation> {
    let mut edit = ContentEdit::new(content.clone());
    apply_function_field(&mut edit, &node.id, field, raw);
    edit.leaves
}

/// 🧮️ The leaves `payload` means on `content`, in content order, for every addressed node whose field it changes.
pub fn patch_flow_widgets_leaves(content: &SemioFlowSnapshot, payload: &PatchFlowWidgets, seed: &str) -> Result<Vec<SemioFlowMutation>, Fault> {
    if payload.field == "function" {
        let library = calls::library(content);
        let mut edit = ContentEdit::new(content.clone());
        let changed = payload.widget_ids.iter().filter(|id| content.nodes.iter().any(|node| node.id == **id && calls::called_function(node).is_some())).try_for_each(|id| calls::set_function(&mut edit, &library, id, &payload.value));
        calls::retire_library(library);
        changed.map_err(|reason| Fault::from(format!("patchFlowWidgets refusal: {reason}")))?;
        return Ok(edit.leaves);
    }
    if payload.field == "disabled" {
        let mut edit = ContentEdit::new(content.clone());
        for id in &payload.widget_ids {
            apply_disabled_field(&mut edit, id, &payload.value);
        }
        return Ok(edit.leaves);
    }
    if is_cluster_field(&payload.field) {
        let mut edit = ContentEdit::new(content.clone());
        for id in &payload.widget_ids {
            if content.nodes.iter().any(|node| node.id == *id && node.kind == "cluster") {
                apply_cluster_field(&mut edit, id, &payload.field, &payload.value, seed).map_err(|reason| Fault::from(format!("patchFlowWidgets refusal: {reason}")))?;
            }
        }
        if !edit.leaves.is_empty() {
            if payload.field == "mode" {
                for node in content.nodes.iter().filter(|node| node.kind == "neuron" && payload.widget_ids.contains(&node.id)) {
                    apply_function_field(&mut edit, &node.id, &payload.field, &payload.value);
                }
            }
            return Ok(edit.leaves);
        }
    }
    let mut leaves = Vec::new();
    for node in content.nodes.iter().filter(|node| payload.widget_ids.contains(&node.id)) {
        match (payload.field.as_str(), node.kind.as_str()) {
            ("mode" | "maximum", "neuron" | "cluster") => leaves.extend(function_field_leaves(content, node, &payload.field, &payload.value)),
            ("text", "inputNote") => leaves.extend(widget_field_leaf(node, &payload.field, &payload.value)),
            _ => leaves.extend(node_field_leaves(content, node, &payload.field, &payload.value)?),
        }
    }
    Ok(leaves)
}

/// 📮️ ONE plain edit of `leaves` on the content child `child_id`; nothing changed is the empty emit (zero trace).
pub fn widget_leaves_emit(child_id: &str, leaves: Vec<SemioFlowMutation>) -> Emit<FlowMutation, NoConfigMutation> {
    if leaves.is_empty() {
        return Emit::default();
    }
    Emit { child_preparations: std::collections::VecDeque::from([ChildEmitPreparation::of::<SemioFlowSnapshot, _>("content", child_id, leaves)]), ui_scope: UiDirtyScope::Full, ..Default::default() }
}

pub fn handle(payload: &PatchFlowWidgets, doc: &ArtifactView<'_, FlowSnapshot>, _cfg: &ConfigView<'_, NoConfig>, _session: &mut FlowEvalSession) -> Result<Emit<FlowMutation, NoConfigMutation>, Fault> {
    let child_id = &doc.snapshot.content.child_id;
    let content = doc.children.typed_read::<SemioFlowSnapshot>("content", child_id)?;
    let seed = doc.operation_optional().map_or("", |operation| operation.authoring_seed.as_str());
    Ok(widget_leaves_emit(child_id, patch_flow_widgets_leaves(&content, payload, seed)?))
}

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod field_pattern_tests;
//#endregion 🧪️Tests
