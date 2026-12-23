//! 📜️ Generation2d artifact — textual document grammar surface + laws (constitutional: dsl).
//!
//! `FlowHostSnapshot`/`Widget`/`SynapseSpec`/`WidgetLayout`/`CameraJson` (from `flow`) and
//! `GenerationPlayState`/`FormGeneration`/`GenerationMutation` (from `playbook`) are all foreign to
//! this crate, so none can carry a `#[derive(dsl::Dsl...)]` themselves — Rust's orphan rule requires
//! the impl target type to live in the crate that also owns the trait or the type, and neither is
//! true here. The `*Dsl` types re-exported below (owned by `semio_s_procedural_core_generation_sqlite_native`, shared with generation3d) are LOCAL structural twins the real types convert to/from right
//! at the `parse_dsl`/`print_dsl`/`parse_op`/`print_op` boundary (same pattern as `fem_2d`'s `FemDof`
//! and `imperative_core`'s `ValueDsl`/`StepNodeDsl`/`PathDsl`) — `Generation2dSnapshot`/
//! `Generation2dMutation` themselves keep their ORIGINAL foreign field types unchanged.

//#region 📖️SemioGrammar
/// 📖️ Normative handcrafted text grammar for this facet (`dialect grammar`).
pub const COMPONENT_GRAMMAR_SEMIO: &str = include_str!("📖️.grammar.semio");
pub const COMPONENT_GRAMMAR_PATH: &str = concat!(module_path!(), "::📖️.grammar.semio");
//#endregion 📖️SemioGrammar

use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;
use semio_framework_artifact_flow_flow::FlowHostSnapshot;
#[cfg(test)]
use semio_framework_artifact_flow_flow::Widget;
use semio_framework_artifact_playbook_playbook::GenerationPlayState;
#[cfg(test)]
use semio_framework_artifact_playbook_playbook::FormGeneration;
use std::collections::BTreeMap;

/// 📦️ The `procedural2d-play` "default" example, embedded at compile time as handcrafted `.generation2d`
/// DSL text — shared by the manifest's `.example(...)` registration, the `default_snapshot` fallback,
/// and every test host_snapshot.
pub const GENERATION2D_EXAMPLE_TEXT: &str = include_str!("../../../📚️examples/🎬️demo/🖼️assets/🗣️.dsl.semio");

//#region 🔖️DslMirror
pub use semio_s_artifact_procedural_2d_model::dsl_mirror::*;
//#endregion 🔖️DslMirror

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

//#region 🚚️Carrier
/// 🚚️ The carrier this facet's `parse`/`print` speak, named as the schema names the export.
pub type Generation2dSnapshotText = String;

pub use semio_s_artifact_procedural_2d_model::sqlite_codec::{decode_sqlite_native, encode_sqlite_native};
//#endregion 🚚️Carrier

#[allow(unused_imports)]
mod snapshot_codec {
use super::*;
use semio_s_artifact_procedural_2d_model::*;
use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;
use semio_os_infinite_directed_presentation::DagHostSnapshot;
use semio_framework_artifact_playbook_playbook::GenerationPlayRoot;
use semio_os_flow::forms_bridge::apply_generation_values_to_host_snapshot;
use ::semio_framework_schema::ArtifactSchema;
use semio_os_flow::{flow_neuron_kind_info_map, FlowEvalSession, FlowHost};
use semio_ui_declaration::ui::{NodeGraphEdgeRecord, NodeGraphNodeRecord, NodeGraphPortRecord};
use semio_framework_value_derive::{FromValue, ToValue};
use pack::snapshot::ArtifactDsl;
use semio_os_flow_preview::{collect_evaluated_drawings, evaluated_drawing_layers, scene_layers_from_evaluated_drawing};
/// 🔁️ Entities this module's schema exports and its crate declares elsewhere.
use semio_framework_artifact_flow_flow::CameraJson;
use semio_framework_artifact_flow_flow::FlowHostSnapshot;

pub fn generation_preview_host(host_snapshot: &FlowHostSnapshot, values: &semio_framework_artifact_playbook_playbook::PlaybookValues) -> FlowHost {
    let snapshot_json = semio_framework_pack_json::to_json_string(host_snapshot);
    let object: semio_framework_pack_json::Object = values.iter().map(|(key, value)| (key.clone(), semio_framework_pack_json::from_dsl_value(value))).collect();
    let patched = apply_generation_values_to_host_snapshot(&snapshot_json, &object);
    let patched_fixture = FlowHost::parse_host_snapshot_json(&patched).unwrap_or_else(|_| host_snapshot.clone());
    FlowHost::from_host_snapshot(patched_fixture).with_history_store_factory(::semio_framework_artifact_flow_flow::FLOW_HISTORY_STORE_FACTORY)
}

/// 📤️ The drawings a program OUTPUTS: every drawing a synapse delivers into an output widget
/// (`output-preview`, `output-export`), read off the evaluation at the synapse's source port, in
/// synapse order without repeats. Intermediate drawings (a shape before its style) are not outputs.
pub fn output_drawing_handles(host_snapshot: &FlowHostSnapshot, outputs: &semio_framework_pack_json::Value) -> Vec<String> {
    output_drawings(host_snapshot, outputs).into_iter().map(|(handle, _)| handle.to_owned()).collect()
}

fn output_drawings<'a>(host_snapshot: &FlowHostSnapshot, outputs: &'a semio_framework_pack_json::Value) -> Vec<(&'a str, &'a semio_framework_pack_json::Value)> {
    use semio_framework_artifact_flow_flow::Widget;
    let is_output = |id: &str| host_snapshot.widgets.iter().any(|widget| matches!(widget, Widget::OutputPreview { id: output, .. } | Widget::OutputExport { id: output, .. } if output == id));
    let mut drawings = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for synapse in host_snapshot.synapses.iter().filter(|synapse| is_output(&synapse.to)) {
        let Some(out) = outputs.get(&synapse.from).and_then(|node| node.get("out")) else { continue; };
        let delivered = if synapse.from_port.is_empty() { Some(out) } else { out.get(&synapse.from_port) };
        let mut found = Vec::new();
        if let Some(value) = delivered {
            collect_evaluated_drawings(value, &mut found);
        }
        drawings.extend(found.into_iter().filter(|(handle, _)| seen.insert(*handle)));
    }
    drawings
}

/// 🖼️ Projects the program outputs to the scene layers published by the drawing port.
pub fn generation_output_layers(host_snapshot: &FlowHostSnapshot, eval_json: &str) -> String {
    semio_os_flow::read_owned_drawing_scenes(eval_json);
    let layers: Vec<semio_framework_pack_json::Value> = semio_framework_pack_json::parse(eval_json, semio_framework_pack_json::JsonMemberPolicy::Reject)
        .map(|outputs| output_drawings(host_snapshot, &outputs).into_iter().flat_map(|(handle, drawing)| scene_layers_from_evaluated_drawing(handle, drawing, "generation2d-drawing-out")).collect())
        .unwrap_or_default();
    semio_framework_pack_json::to_string(&semio_framework_pack_json::Value::from(layers))
}

pub fn generation_preview_layers(eval_json: &str) -> String {
    let layers = evaluated_drawing_layers(eval_json, "generation2d-generate-preview");
    semio_framework_pack_json::to_string(&semio_framework_pack_json::Value::from(layers))
}
}
pub use snapshot_codec::*;

#[allow(unused_imports)]
mod snapshot_wire_codec {
use semio_s_artifact_procedural_2d_model::*;
use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;
use semio_os_infinite_directed_presentation::DagHostSnapshot;
use semio_framework_artifact_playbook_playbook::GenerationPlayRoot;
use semio_os_flow::forms_bridge::apply_generation_values_to_host_snapshot;
use semio_os_flow::render_scene_json;
use ::semio_framework_schema::ArtifactSchema;
use semio_os_flow::{flow_neuron_kind_info_map, FlowEvalSession, FlowHost};
use semio_ui_declaration::ui::{NodeGraphEdgeRecord, NodeGraphNodeRecord, NodeGraphPortRecord};
use semio_framework_value_derive::{FromValue, ToValue};
use pack::snapshot::ArtifactDsl;
/// 🧬️ Entities this module's schema exports and its crate declares elsewhere.
use semio_framework_artifact_flow_flow::CameraJson;
use semio_framework_artifact_flow_flow::FlowHostSnapshot;

/// 📄️ The `procedural2d-play` "default" document — parsed from the bundled `.generation2d` example
/// host_snapshot, falling back to the empty document if the fixture ever fails to parse.
pub fn default_snapshot() -> Generation2dSnapshot {
    Generation2dSnapshot::parse_dsl(crate::snapshot::GENERATION2D_EXAMPLE_TEXT).unwrap_or_default()
}
}
pub use snapshot_wire_codec::*;

/// 🚨️ Why a generation2d program could not be evaluated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Generation2dEvaluationError {
    Evaluation(String),
    Retirement(String),
}

impl Generation2dEvaluationError {
    /// 📣️ The localized notice of the refusal, with its technical cause.
    pub fn label(&self) -> semio_ui_locale::LocalizedLabel {
        match self {
            Self::Evaluation(cause) => semio_ui_locale::LocalizedLabel::native(&format!("The program could not be evaluated: {cause}"), &format!("Das Programm konnte nicht ausgewertet werden: {cause}")),
            Self::Retirement(cause) => semio_ui_locale::LocalizedLabel::native(&format!("The evaluation could not be closed: {cause}"), &format!("Die Auswertung konnte nicht abgeschlossen werden: {cause}")),
        }
    }
}

impl std::fmt::Display for Generation2dEvaluationError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Evaluation(cause) => write!(formatter, "generation2d evaluation failed: {cause}"),
            Self::Retirement(cause) => write!(formatter, "generation2d evaluation retirement failed: {cause}"),
        }
    }
}

impl std::error::Error for Generation2dEvaluationError {}

/// 🧮️ Evaluates a generation2d program with the given values, answering the evaluation JSON or why there is none.
pub fn evaluate_generation(host_snapshot: &FlowHostSnapshot, values: &semio_framework_artifact_playbook_playbook::PlaybookValues) -> Result<String, Generation2dEvaluationError> {
    let mut host = generation_preview_host(host_snapshot, values);
    let evaluated = host.evaluate_with_seeds(|_| {}).map_err(|error| Generation2dEvaluationError::Evaluation(error.to_string()));
    if let Err(refusal) = host.retire_cold() {
        refusal.resolve().map_err(|error| Generation2dEvaluationError::Retirement(error.into_message().to_string()))?;
    }
    evaluated
}

/// 🖼️ The evaluation JSON a preview port carries; a failed evaluation travels as its `error` envelope.
pub fn evaluate_generation_preview(host_snapshot: &FlowHostSnapshot, values: &semio_framework_artifact_playbook_playbook::PlaybookValues) -> String {
    evaluate_generation(host_snapshot, values).unwrap_or_else(|error| {
        let envelope: semio_framework_pack_json::Object = [("error".into(), semio_framework_pack_json::Value::from(error.to_string()))].into_iter().collect();
        semio_framework_pack_json::to_string(&semio_framework_pack_json::Value::Object(envelope))
    })
}
