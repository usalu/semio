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
use semio_os_flow::render_scene_json;
use ::semio_framework_schema::ArtifactSchema;
use semio_os_flow::{flow_neuron_kind_info_map, FlowEvalSession, FlowHost};
use semio_ui_declaration::ui::{NodeGraphEdgeRecord, NodeGraphNodeRecord, NodeGraphPortRecord};
use semio_framework_value_derive::{FromValue, ToValue};
use pack::snapshot::ArtifactDsl;
/// 🔁️ Entities this module's schema exports and its crate declares elsewhere.
use semio_framework_artifact_flow_flow::CameraJson;
use semio_framework_artifact_flow_flow::FlowHostSnapshot;

fn collect_evaluated_drawings<'a>(value: &'a semio_framework_pack_json::Value, drawings: &mut Vec<(&'a str, &'a semio_framework_pack_json::Value)>) {
    match value {
        semio_framework_pack_json::Value::Object(map) => {
            if map.get("$schema").and_then(|entry| entry.as_str()) == Some("draw.drawing") {
                if let Some(handle) = map.get("handle").and_then(|entry| entry.as_str()) {
                    drawings.push((handle, value));
                }
            }
            for (_, entry) in map.iter() {
                collect_evaluated_drawings(entry, drawings);
            }
        }
        semio_framework_pack_json::Value::Array(items) => {
            for item in items {
                collect_evaluated_drawings(item, drawings);
            }
        }
        _ => {}
    }
}

pub fn collect_drawing_handles_from_eval(value: &semio_framework_pack_json::Value, handles: &mut Vec<String>) {
    let mut drawings = Vec::new();
    collect_evaluated_drawings(value, &mut drawings);
    handles.extend(drawings.into_iter().map(|(handle, _)| handle.to_owned()));
}

pub fn affine_transform_array(value: &semio_framework_pack_json::Value) -> [f64; 6] {
    if let Some(matrix) = value.as_array() {
        let mut out = [0.0, 0.0, 0.0, 0.0, 0.0, 1.0];
        for (index, entry) in matrix.iter().take(6).enumerate() {
            out[index] = entry.as_f64().unwrap_or(if index == 0 || index == 3 { 1.0 } else { 0.0 });
        }
        return out;
    }
    if let Some(matrix) = value.get("0").and_then(|entry| entry.as_array()) {
        let wrapped = semio_framework_pack_json::Value::Array(matrix.clone());
        return affine_transform_array(&wrapped);
    }
    [1.0, 0.0, 0.0, 1.0, 0.0, 0.0]
}

pub fn path_segments_from_node(node: &semio_framework_pack_json::Value) -> Vec<semio_framework_pack_json::Value> {
    if let Some(segments) = node.get("segments").and_then(|entry| entry.as_array()) {
        return segments.clone();
    }
    for key in ["path", "shape", "line", "polyline", "rect", "ellipse", "circle", "polygon"] {
        if let Some(inner) = node.get(key) {
            if let Some(segments) = inner.get("segments").and_then(|entry| entry.as_array()) {
                return segments.clone();
            }
        }
    }
    let json = semio_os_flow::drawing_node_segments_json(&semio_framework_pack_json::to_string(node));
    semio_framework_pack_json::parse(&json, semio_framework_pack_json::JsonMemberPolicy::Reject).ok().and_then(|value| value.as_array().cloned()).unwrap_or_default()
}

fn canvas_text_fields(family: &str, content: &str, x: f64, baseline: f64, size: f64) -> Option<semio_framework_pack_json::Object> {
    use semio_framework_pack_json::{Object, Value};
    semio_os_flow::DrawingFontFamily::parse(family)?;
    let y = baseline - size;
    if !x.is_finite() || !y.is_finite() || !size.is_finite() || size <= 0.0 { return None; }
    let text: Object = [("content".into(), content.into()), ("fontFamily".into(), family.into()), ("size".into(), size.into())].into_iter().collect();
    Some([("x".into(), x.into()), ("y".into(), y.into()), ("text".into(), Value::Object(text))].into_iter().collect())
}

/// 🔤 Projects baseline text onto the canvas text-layer coordinate convention.
pub fn preview_text_layer(node: &semio_framework_pack_json::Value) -> Option<semio_framework_pack_json::Value> {
    canvas_text_fields(node.get("family")?.as_str()?, node.get("content")?.as_str()?, node.get("x")?.as_f64()?, node.get("y")?.as_f64()?, node.get("size")?.as_f64()?).map(semio_framework_pack_json::Value::Object)
}

/// 🔠 Projects the accepted Draw text body into one canvas layer without a second JSON decode.
pub fn received_text_layer(handle: &str, prefix: &str, body: &semio_framework_value::DslValue) -> Option<semio_framework_pack_json::Value> {
    use semio_framework_pack_json::{Object, Value};
    use semio_framework_value::DslValue;
    let field = |key| body.get(key);
    let finite = |value: &DslValue| value.as_f64().filter(|number| number.is_finite());
    let unit = |value: &DslValue| finite(value).filter(|number| (0.0..=1.0).contains(number));
    let rgba = |value: &DslValue| {
        let [red, green, blue, alpha] = value.as_array()? else { return None; };
        Some([unit(red)?, unit(green)?, unit(blue)?, unit(alpha)?])
    };
    let values = |numbers: &[f64]| Value::from(numbers.iter().copied().map(Value::from).collect::<Vec<_>>());
    let [a, b, c, d, tx, ty] = field("transform")?.as_array()? else { return None; };
    let transform = values(&[finite(a)?, finite(b)?, finite(c)?, finite(d)?, finite(tx)?, finite(ty)?]);
    let color = match field("fill")? { DslValue::Null => [0.0, 0.0, 0.0, 1.0], other => rgba(other)? };
    let fill: Object = [("kind".into(), "solid".into()), ("color".into(), values(&color))].into_iter().collect();
    let stroke = match field("stroke")? {
        DslValue::Null => Value::Null,
        stroke => {
            if stroke.get("cap")?.as_str()? != "butt" || stroke.get("join")?.as_str()? != "miter" { return None; }
            let width = finite(stroke.get("width")?).filter(|width| *width >= 0.0)?;
            Value::Object([("cap".into(), "butt".into()), ("join".into(), "miter".into()), ("color".into(), values(&rgba(stroke.get("color")?)?)), ("width".into(), width.into()), ("dash".into(), Value::from(Vec::<Value>::new()))].into_iter().collect())
        }
    };
    let opacity = unit(field("opacity")?)?;
    let mut layer = canvas_text_fields(
        field("family")?.as_str()?, field("content")?.as_str()?, finite(field("x")?)?, finite(field("y")?)?, finite(field("size")?)?,
    )?;
    layer.insert("id", format!("{prefix}-{handle}-0").into());
    layer.insert("transform", transform);
    layer.insert("opacity", opacity.into());
    layer.insert("fill", Value::Object(fill));
    layer.insert("stroke", stroke);
    layer.insert("segments", Value::from(Vec::<Value>::new()));
    layer.insert("blendMode", "normal".into());
    layer.insert("visible", true.into());
    layer.insert("needsKernel", false.into());
    Some(Value::Object(layer))
}

pub fn scene_layers_from_drawing_handle(handle: &str, prefix: &str) -> Vec<semio_framework_pack_json::Value> {
    let scene_json = render_scene_json(handle);
    let Ok(scene) = semio_framework_pack_json::parse(&scene_json, semio_framework_pack_json::JsonMemberPolicy::Reject) else {
        return Vec::new();
    };
    if scene.get("error").is_some() {
        return Vec::new();
    }
    let Some(nodes) = scene.get("nodes").and_then(|entry| entry.as_array()) else {
        return Vec::new();
    };
    scene_layers_from_nodes(nodes, handle, prefix)
}

fn scene_layers_from_nodes(nodes: &[semio_framework_pack_json::Value], handle: &str, prefix: &str) -> Vec<semio_framework_pack_json::Value> {
    nodes
        .iter()
        .enumerate()
        .map(|(index, node)| {
            let node_body = node.get("node").unwrap_or(node);
            let transform: Vec<semio_framework_pack_json::Value> = affine_transform_array(node.get("transform").unwrap_or(&semio_framework_pack_json::Value::Null)).into_iter().map(semio_framework_pack_json::Value::from).collect();
            let mut object = semio_framework_pack_json::Object::new();
            object.insert("id", semio_framework_pack_json::Value::from(format!("{prefix}-{handle}-{index}")));
            object.insert("transform", semio_framework_pack_json::Value::from(transform));
            object.insert("segments", semio_framework_pack_json::Value::from(path_segments_from_node(node_body)));
            object.insert("fill", node.get("fill").cloned().unwrap_or(semio_framework_pack_json::Value::Null));
            object.insert("stroke", node.get("stroke").cloned().unwrap_or(semio_framework_pack_json::Value::Null));
            object.insert("opacity", semio_framework_pack_json::Value::from(node.get("opacity").and_then(|entry| entry.as_f64()).unwrap_or(1.0)));
            object.insert("blendMode", semio_framework_pack_json::Value::from("normal"));
            object.insert("visible", semio_framework_pack_json::Value::from(true));
            object.insert("needsKernel", semio_framework_pack_json::Value::from(false));
            if node_body.get("kind").and_then(|kind| kind.as_str()) == Some("text") {
                if let Some(text_layer) = preview_text_layer(node_body) {
                    for key in ["x", "y", "text"] { object.insert(key, text_layer.get(key).unwrap().clone()); }
                    if node.get("fill").is_none_or(|fill| fill.is_null()) {
                        let mut fill = semio_framework_pack_json::Object::new();
                        fill.insert("kind", "solid".into());
                        fill.insert("color", semio_framework_pack_json::Value::from(vec![semio_framework_pack_json::Value::from(0.0), semio_framework_pack_json::Value::from(0.0), semio_framework_pack_json::Value::from(0.0), semio_framework_pack_json::Value::from(1.0)]));
                        object.insert("fill", semio_framework_pack_json::Value::Object(fill));
                    }
                }
            }
            semio_framework_pack_json::Value::Object(object)
        })
        .collect()
}

fn scene_layers_from_evaluated_drawing(handle: &str, drawing: &semio_framework_pack_json::Value, prefix: &str) -> Vec<semio_framework_pack_json::Value> {
    use semio_framework_pack_json::{Object, Value};
    let Some(projection) = drawing.get("projection").and_then(Value::as_str).filter(|projection| *projection != "unsupported") else {
        return scene_layers_from_drawing_handle(handle, prefix);
    };
    let Ok(rectangle) = semio_os_flow::decode_rectangle_projection(projection) else { return Vec::new(); };
    let node: Object = [
        ("kind".into(), Value::from("rect")),
        ("x".into(), Value::from(rectangle.x)),
        ("y".into(), Value::from(rectangle.y)),
        ("width".into(), Value::from(rectangle.width)),
        ("height".into(), Value::from(rectangle.height)),
    ].into_iter().collect();
    let mut scene = Object::new();
    scene.insert("node", Value::Object(node));
    scene.insert("transform", Value::from([1.0, 0.0, 0.0, 1.0, 0.0, 0.0].into_iter().map(Value::from).collect::<Vec<_>>()));
    scene.insert("opacity", Value::from(1.0));
    if let Some(fill) = rectangle.fill {
        let style: Object = [
            ("kind".into(), Value::from("solid")),
            ("color".into(), Value::from(fill.into_iter().map(Value::from).collect::<Vec<_>>())),
        ].into_iter().collect();
        scene.insert("fill", Value::Object(style));
    }
    if let Some(stroke) = rectangle.stroke {
        let style: Object = [
            ("color".into(), Value::from(stroke.color.into_iter().map(Value::from).collect::<Vec<_>>())),
            ("width".into(), Value::from(stroke.width)),
            ("cap".into(), Value::from("butt")),
            ("join".into(), Value::from("miter")),
            ("dash".into(), Value::from(Vec::<Value>::new())),
        ].into_iter().collect();
        scene.insert("stroke", Value::Object(style));
    }
    scene_layers_from_nodes(&[Value::Object(scene)], handle, prefix)
}

/// 🧿️ Renders evaluated drawing values in the stable handle order shared by both preview windows.
pub fn evaluated_drawing_layers(eval_json: &str, prefix: &str) -> Vec<semio_framework_pack_json::Value> {
    evaluated_drawing_layers_with_text(eval_json, prefix, |_| None)
}

/// 📮 Uses the accepted Text reply only for the corresponding drawing in the current evaluation.
pub fn evaluated_drawing_layers_with_text<'a>(
    eval_json: &str, prefix: &str, mut text_reply: impl FnMut(&str) -> Option<&'a semio_framework_value::DslValue>,
) -> Vec<semio_framework_pack_json::Value> {
    let Ok(outputs) = semio_framework_pack_json::parse(eval_json, semio_framework_pack_json::JsonMemberPolicy::Reject) else { return Vec::new(); };
    let mut drawings = Vec::new();
    collect_evaluated_drawings(&outputs, &mut drawings);
    drawings.sort_by(|left, right| left.0.cmp(right.0));
    drawings.dedup_by(|left, right| left.0 == right.0);
    drawings.into_iter().flat_map(|(handle, drawing)| {
        if drawing.get("kind").and_then(semio_framework_pack_json::Value::as_str) == Some("text") {
            if let Some(reply) = text_reply(handle) { return received_text_layer(handle, prefix, reply).into_iter().collect(); }
        }
        scene_layers_from_evaluated_drawing(handle, drawing, prefix)
    }).collect()
}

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

pub fn evaluate_generation_preview(host_snapshot: &FlowHostSnapshot, values: &semio_framework_artifact_playbook_playbook::PlaybookValues) -> String {
    let mut host = generation_preview_host(host_snapshot, values);
    let evaluated = host.evaluate().unwrap_or_default();
    match host.retire_cold() {
        Ok(()) => evaluated,
        Err(refusal) => match refusal.resolve() {
            Ok(()) => evaluated,
            Err(error) => format!("{{\"error\":{:?}}}", error.into_message()),
        },
    }
}
