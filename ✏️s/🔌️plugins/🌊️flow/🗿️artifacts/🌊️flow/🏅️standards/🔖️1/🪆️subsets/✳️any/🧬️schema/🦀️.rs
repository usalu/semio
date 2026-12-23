//! 🧬️ Flow artifact schema — every field of the artifact with its state class.

use crate::{FlowContentChild, FlowSnapshot};

use framework_schema::ArtifactSchema;

//#region 🧩️Annotations
#[path = "🗒️annotations/🦀️.rs"]
pub mod annotations;
//#endregion 🧩️Annotations

//#region 🔖️Constants
/// 🖱️ Default proximity-select distance used by each concrete Flow main-window configuration,
/// homed here rather than app-side because this schema's own `FlowArtifact::from_snapshot` needs it too
/// and an artifact must never depend on an app.
pub const FLOW_DEFAULT_PROXIMITY_DISTANCE: f64 = 48.0;
/// 🔳️ Default canvas grid factor — see [`FLOW_DEFAULT_PROXIMITY_DISTANCE`] for why it lives here.
pub const FLOW_DEFAULT_GRID_FACTOR: f64 = 10.0;
//#endregion 🔖️Constants

//#region 🔖️Widgets
/// 🎛️ Every `Widget` variant carries its own `id: String` as its first field — this reaches through
/// the tag to read it generically.
pub fn widget_id(widget: &Widget) -> &str {
    match widget {
        Widget::Neuron { id, .. }
        | Widget::InputSlider { id, .. }
        | Widget::InputNote { id, .. }
        | Widget::InputImage { id, .. }
        | Widget::Variable { id, .. }
        | Widget::OutputPreview { id, .. }
        | Widget::OutputAction { id, .. }
        | Widget::OutputExport { id, .. }
        | Widget::Cluster { id, .. } => id,
    }
}

pub fn widget_kind_label(widget: &Widget) -> &'static str {
    match widget {
        Widget::Neuron { .. } => "neuron",
        Widget::InputSlider { .. } => "inputSlider",
        Widget::InputNote { .. } => "inputNote",
        Widget::InputImage { .. } => "inputImage",
        Widget::Variable { .. } => "variable",
        Widget::OutputPreview { .. } => "outputPreview",
        Widget::OutputAction { .. } => "outputAction",
        Widget::OutputExport { .. } => "outputExport",
        Widget::Cluster { .. } => "cluster",
    }
}

/// 👯️ Clones a widget with every field but `id` copied verbatim — the `duplicate-widget` composite
/// mutation's plan uses this to mint the copy it hands to `create-widget`.
pub fn widget_with_id(widget: &Widget, id: String) -> Widget {
    let mut copy = widget.clone();
    match &mut copy {
        Widget::Neuron { id: widget_id, .. }
        | Widget::InputSlider { id: widget_id, .. }
        | Widget::InputNote { id: widget_id, .. }
        | Widget::InputImage { id: widget_id, .. }
        | Widget::Variable { id: widget_id, .. }
        | Widget::OutputPreview { id: widget_id, .. }
        | Widget::OutputAction { id: widget_id, .. }
        | Widget::OutputExport { id: widget_id, .. }
        | Widget::Cluster { id: widget_id, .. } => *widget_id = id,
    }
    copy
}

pub fn widget_tree_label(widget: &Widget) -> String {
    match widget {
        Widget::Neuron { id, neuron_kind, .. } => format!("{id} ({neuron_kind})"),
        Widget::InputSlider { id, .. } => format!("{id} (slider)"),
        Widget::InputNote { id, .. } => format!("{id} (note)"),
        Widget::OutputPreview { id, .. } => format!("{id} (preview)"),
        Widget::Variable { id, name, .. } => format!("{id} ({name})"),
        widget => format!("{} ({})", widget_id(widget), widget_kind_label(widget)),
    }
}
//#endregion 🔖️Widgets

//#region 🔹Artifact
/// 🧬️ flow document artifact state.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, ArtifactSchema, semio_framework_dsl_record_derive::DslRecord)]
#[value(rename_all = "camelCase")]
#[artifact_schema(id = "s.flow.flow")]
pub struct FlowArtifact {
    #[state(artifact)]
    pub schema: String,
    #[state(artifact)]
    #[child(kind = "s.stdio.semio")]
    pub content: FlowContentChild,
}
//#endregion 🔹Artifact

//#region 🔹Conversions
impl Default for FlowArtifact {
    fn default() -> Self {
        Self::from_snapshot(FlowSnapshot::default())
    }
}

impl FlowArtifact {
    /// 📸️ Persisted subset.
    pub fn to_snapshot(&self) -> FlowSnapshot {
        FlowSnapshot { schema: self.schema.clone(), content: self.content.clone() }
    }

    /// 🧬️ Builds the document artifact from its snapshot.
    pub fn from_snapshot(snapshot: FlowSnapshot) -> Self {
        Self { schema: snapshot.schema, content: snapshot.content }
    }

    /// 🔄 Writes persistent fields from a snapshot into this artifact.
    pub fn set_snapshot(&mut self, snapshot: FlowSnapshot) {
        self.schema = snapshot.schema;
        self.content = snapshot.content;
    }
}
//#endregion 🔹Conversions

//#region 🔹Descriptor
/// 🧬️ Descriptor for `s.flow.flow` — twenty handcrafted schema leaves.
pub fn flow_artifact_schema_descriptor() -> semio_framework_schema_registry::ArtifactSchemaDescriptor {
    ::semio_framework_schema_registry::register_schema_leaf_documents(&[
        ::semio_framework_schema_registry::SchemaLeafDocument { scope: "s.flow.flow", export: "artifact", format: ::semio_framework_schema_registry::SchemaFormat::Rust, path: "✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs" },
        ::semio_framework_schema_registry::SchemaLeafDocument { scope: "s.flow.flow", export: "artifact", format: ::semio_framework_schema_registry::SchemaFormat::Typescript, path: "✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🟦️.ts" },
        ::semio_framework_schema_registry::SchemaLeafDocument { scope: "s.flow.flow", export: "artifact", format: ::semio_framework_schema_registry::SchemaFormat::Graphql, path: "✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔗️.graphql" },
        ::semio_framework_schema_registry::SchemaLeafDocument { scope: "s.flow.flow", export: "artifact", format: ::semio_framework_schema_registry::SchemaFormat::Protobuf, path: "✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🛰️.proto" },
        ::semio_framework_schema_registry::SchemaLeafDocument { scope: "s.flow.flow", export: "snapshot", format: ::semio_framework_schema_registry::SchemaFormat::Rust, path: "✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🦀️.rs" },
        ::semio_framework_schema_registry::SchemaLeafDocument { scope: "s.flow.flow", export: "snapshot", format: ::semio_framework_schema_registry::SchemaFormat::Typescript, path: "✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🟦️.ts" },
        ::semio_framework_schema_registry::SchemaLeafDocument { scope: "s.flow.flow", export: "snapshot", format: ::semio_framework_schema_registry::SchemaFormat::Graphql, path: "✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🔗️.graphql" },
        ::semio_framework_schema_registry::SchemaLeafDocument { scope: "s.flow.flow", export: "snapshot", format: ::semio_framework_schema_registry::SchemaFormat::Protobuf, path: "✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🛰️.proto" },
        ::semio_framework_schema_registry::SchemaLeafDocument { scope: "s.flow.flow", export: "diff", format: ::semio_framework_schema_registry::SchemaFormat::Rust, path: "✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs" },
        ::semio_framework_schema_registry::SchemaLeafDocument { scope: "s.flow.flow", export: "diff", format: ::semio_framework_schema_registry::SchemaFormat::Typescript, path: "✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🟦️.ts" },
        ::semio_framework_schema_registry::SchemaLeafDocument { scope: "s.flow.flow", export: "diff", format: ::semio_framework_schema_registry::SchemaFormat::Graphql, path: "✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🔗️.graphql" },
        ::semio_framework_schema_registry::SchemaLeafDocument { scope: "s.flow.flow", export: "diff", format: ::semio_framework_schema_registry::SchemaFormat::Protobuf, path: "✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🛰️.proto" },
        ::semio_framework_schema_registry::SchemaLeafDocument { scope: "s.flow.flow", export: "mutations", format: ::semio_framework_schema_registry::SchemaFormat::Rust, path: "✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🦀️.rs" },
        ::semio_framework_schema_registry::SchemaLeafDocument { scope: "s.flow.flow", export: "mutations", format: ::semio_framework_schema_registry::SchemaFormat::Typescript, path: "✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🟦️.ts" },
        ::semio_framework_schema_registry::SchemaLeafDocument { scope: "s.flow.flow", export: "mutations", format: ::semio_framework_schema_registry::SchemaFormat::Graphql, path: "✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔗️.graphql" },
        ::semio_framework_schema_registry::SchemaLeafDocument { scope: "s.flow.flow", export: "mutations", format: ::semio_framework_schema_registry::SchemaFormat::Protobuf, path: "✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🛰️.proto" },
    ]);
    semio_framework_schema_registry::install_default_schema_leaf_reader(semio_plugin::reactor::package_asset);
    semio_framework_schema_registry::ArtifactSchemaDescriptor {
        id: "s.flow.flow",
        artifact: semio_framework_schema_registry::FacetLeaves { rust: "", typescript: "", graphql: "", json_schema: include_str!("🔣️.json"), proto: "" },
        snapshot: semio_framework_schema_registry::FacetLeaves {
            rust: "",
            typescript: "",
            graphql: "",
            json_schema: include_str!("📸️snapshot/🔣️.json"),
            proto: "",
        },
        diff: semio_framework_schema_registry::FacetLeaves {
            rust: "",
            typescript: "",
            graphql: "",
            json_schema: include_str!("🔺️diff/🔣️.json"),
            proto: "",
        },
        mutations: semio_framework_schema_registry::FacetLeaves {
            rust: "",
            typescript: "",
            graphql: "",
            json_schema: include_str!("🧬️mutations/🔣️.json"),
            proto: "",
        },
    }
}
//#endregion 🔹Descriptor
//#region 🏗️DerivedConstruction

//#endregion 🏗️DerivedConstruction

//#region 🧐️DerivedAnalysis

//#endregion 🧐️DerivedAnalysis

//#region 🧬️DerivedArtifactFacets

//#endregion 🧬️DerivedArtifactFacets

//#region 🧪️Tests

//#endregion 🧪️Tests

//#region 🔁️Re-exports
/// 🔁️ Entities this module's schema exports and its crate declares elsewhere.
pub use semio_framework_artifact_flow_flow::CameraJson;
pub use semio_framework_artifact_flow_flow::Widget;
//#endregion 🔁️Re-exports

//#region 🧩️ArtifactItems
pub mod artifact_items {
//#region 🔖️Types
/// 🌊️ Owns the composed Flow document codec independently from its framework host.
pub const FLOW_DOCUMENT_SCHEMA: &str = "s.flow.flow";
/// 📥️ The stdio kinds a flow document is read from.
pub const FLOW_IMPORT_STDIO_KINDS: &[&str] = &["stdio.json", "stdio.txt", "stdio.xml"];
/// 📤️ The stdio kinds a flow document is written to.
pub const FLOW_EXPORT_STDIO_KINDS: &[&str] = &["stdio.json", "stdio.txt", "stdio.xml", "stdio.csv", "stdio.xlsx", "stdio.svg", "stdio.pdf", "stdio.png"];
//#endregion 🔖️Types
}
//#endregion 🧩️ArtifactItems

//#region 🧩️ArtifactItems3
pub mod artifact_items_3 {
use semio_framework_artifact_flow_flow::{FlowGui, FlowNodeGui, NodeChrome, SynapseSpec, Widget, WidgetLayout};
use flow::neural::{Atom, ColdRetire, Neuron, Synapse, Tree, Value as NeuralValue, CLUSTER_KIND, INPUT_KIND, OUTPUT_KIND};
use semio_s_artifact_stdio_semio_flow::schema::snapshot::{FlowEdge as SemioFlowEdge, FlowNode as SemioFlowNode, FlowParam as SemioFlowParam, PortRef as SemioPortRef, SemioFlowSnapshot, STDIO_SEMIOFLOW_DOCUMENT_SCHEMA};
use std::collections::HashMap;
use std::io::Write;
use std::sync::Arc;

//#region 🔖️ContentBridge
/// 🕸️ Owned CHILD handle type for the composed `s.stdio.semio@v1/flow` document — the flow plugin's
/// widgets/synapses/layout now live in this composed child's `nodes`/`edges` rather than inline on
/// `FlowSnapshot`.
pub type FlowContentChild = store::os_store::artifact_child::ArtifactChild<SemioFlowSnapshot>;

pub struct FlowContentHashWriter {
    hasher: semio_framework_hash::Sha256,
    written: usize,
    maximum_bytes: usize,
}

impl Write for FlowContentHashWriter {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        let next = self.written.checked_add(bytes.len()).ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidData, "Flow content byte count overflow"))?;
        if next > self.maximum_bytes {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "Flow content exceeds its retained byte cap"));
        }
        self.hasher.update(bytes);
        self.written = next;
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// 🎛️ Per-widget-variant fields flattened into id-ordered string key/value `FlowParam`s — structured
/// sub-values (`Dictionary`, port lists, `expanded` sets, cluster `Tree`/`FlowGui`) are JSON-encoded
/// into the string value, the same "honest string boundary" `SemioFlowSnapshot`'s own doc comment
/// describes for a generic flow DAG's per-node config. Every `Widget` field is covered — this is a
/// real lossless mapping, not a stub.
pub fn widget_params(widget: &Widget) -> Vec<SemioFlowParam> {
    fn p(key: &str, value: String) -> SemioFlowParam {
        SemioFlowParam { key: key.into(), value }
    }
    match widget {
        Widget::Neuron { neuron_kind, params, input_ports, output_ports, preview, .. } => vec![
            p("neuronKind", neuron_kind.clone()),
            p("params", semio_framework_pack_json::to_json_string(params)),
            p("inputPorts", serde_json::to_string(input_ports).unwrap_or_default()),
            p("outputPorts", serde_json::to_string(output_ports).unwrap_or_default()),
            p("preview", preview.to_string()),
        ],
        Widget::InputSlider { label, value, min, max, step, .. } => vec![p("label", label.clone()), p("value", value.to_string()), p("min", min.to_string()), p("max", max.to_string()), p("step", step.to_string())],
        Widget::InputNote { text, .. } => vec![p("text", text.clone())],
        Widget::InputImage { src, .. } => vec![p("src", src.clone())],
        Widget::Variable { name, schema, .. } => vec![p("name", name.clone()), p("schema", schema.clone())],
        Widget::OutputPreview { preview, expanded, .. } => vec![p("preview", semio_framework_pack_json::to_json_string(preview)), p("expanded", semio_framework_pack_json::to_json_string(expanded))],
        Widget::OutputAction { action, .. } => vec![p("action", action.clone())],
        Widget::OutputExport { format, .. } => vec![p("format", format.clone())],
        Widget::Cluster { name, tree, flow: nested, params, .. } => vec![p("name", name.clone()), p("tree", semio_framework_pack_json::to_json_string(tree)), p("flow", semio_framework_pack_json::to_json_string(nested)), p("params", semio_framework_pack_json::to_json_string(params))],
    }
}

/// 🌉 Inverse of [`widget_params`] — reconstructs the exact `Widget` variant from its `kind` tag and
/// flattened params; an unrecognized `kind` honestly surfaces as a note carrying the raw tag rather
/// than silently dropping the node.
pub fn widget_from_node(node: &SemioFlowNode) -> Widget {
    let params: HashMap<&str, &str> = node.params.iter().map(|param| (param.key.as_str(), param.value.as_str())).collect();
    let get = |key: &str| params.get(key).map(|value| value.to_string()).unwrap_or_default();
    let id = node.id.clone();
    match node.kind.as_str() {
        "neuron" => Widget::Neuron {
            id,
            neuron_kind: get("neuronKind"),
            params: semio_framework_pack_json::from_json_str(&get("params"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap_or_default(),
            input_ports: serde_json::from_str(&get("inputPorts")).unwrap_or_default(),
            output_ports: serde_json::from_str(&get("outputPorts")).unwrap_or_default(),
            preview: get("preview").parse().unwrap_or(true),
        },
        "inputSlider" => Widget::InputSlider { id, label: node.label.clone(), value: get("value").parse().unwrap_or(0.0), min: get("min").parse().unwrap_or(0.0), max: get("max").parse().unwrap_or(10.0), step: get("step").parse().unwrap_or(0.1) },
        "inputNote" => Widget::InputNote { id, text: get("text") },
        "inputImage" => Widget::InputImage { id, src: get("src") },
        "variable" => Widget::Variable { id, name: get("name"), schema: get("schema") },
        "outputPreview" => Widget::OutputPreview { id, preview: semio_framework_pack_json::from_json_str(&get("preview"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap_or_default(), expanded: semio_framework_pack_json::from_json_str(&get("expanded"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap_or_default() },
        "outputAction" => Widget::OutputAction { id, action: get("action") },
        "outputExport" => Widget::OutputExport { id, format: get("format") },
        "cluster" => {
            let mut cluster = Widget::Cluster { id, name: get("name"), tree: semio_framework_pack_json::from_json_str(&get("tree"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap_or_default(), flow: semio_framework_pack_json::from_json_str(&get("flow"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap_or_default(), params: semio_framework_pack_json::from_json_str(&get("params"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap_or_default() };
            apply_cluster_overlay(&mut cluster, node);
            cluster
        }
        other => Widget::InputNote { id, text: format!("[unknown widget kind {other:?}]") },
    }
}

/// 🫳️ Lays the values a held control shows over `widget`, assembled from `node`: a slider's number, a note's text, a neuron's inputs and the fields edited inside a cluster.
/// Every other key waits for the release.
pub fn apply_provisional_params(widget: &mut Widget, node: &SemioFlowNode, held: &[(&str, &str)]) {
    match widget {
        Widget::InputSlider { value, .. } => {
            if let Some(next) = held.iter().rev().find(|(key, _)| *key == "value").and_then(|(_, text)| text.parse().ok()) {
                *value = next;
            }
        }
        Widget::InputNote { text, .. } => {
            if let Some((_, next)) = held.iter().rev().find(|(key, _)| *key == "text") {
                *text = (*next).to_string();
            }
        }
        Widget::Neuron { params, .. } => {
            if let Some(next) = held.iter().rev().find(|(key, _)| *key == "params").and_then(|(_, text)| semio_framework_pack_json::from_json_str::<flow::neural::Dictionary>(text, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()) {
                std::mem::replace(params, next).retire_cold();
            }
        }
        Widget::Cluster { .. } => {
            let mut shown = node.clone();
            for (key, value) in held {
                put_param(&mut shown, key, value);
            }
            apply_cluster_overlay(widget, &shown);
        }
        _ => {}
    }
}

//#region 🔖️ClusterOverlay
/// 🪜️ The edits made inside a cluster are params of its node, one per inner node field, place and wired input, so that concurrent edits of different things both stay and
/// the same thing resolves like any node param: `~node|id` is the kind of an inner node (empty once removed), `~field|id|key` one of its params, `~at|id` its place and
/// `~wire|node|port` the wire entering that port (`[wire, from, port]`, empty once removed). An id `cluster::id` reaches into a cluster inside.
const OVERLAY: char = '~';
const DEEPER: &str = "::";
const SLIDER_LABEL: &str = "@label";
const BOUNDARY_GAP: f64 = 220.0;
const BOUNDARY_ROW: f64 = 80.0;

fn put_param(node: &mut SemioFlowNode, key: &str, value: &str) {
    match node.params.iter_mut().find(|param| param.key == key) {
        Some(param) => param.value = value.into(),
        None => node.params.push(SemioFlowParam { key: key.into(), value: value.into() }),
    }
}

fn place_text(node: &SemioFlowNode) -> String {
    format!("{},{}", node.position.x, node.position.y)
}

fn entering(body: &SemioFlowSnapshot) -> std::collections::BTreeMap<(&str, &str), String> {
    body.edges.iter().map(|edge| ((edge.to.node.as_str(), edge.to.port.as_str()), serde_json::json!([edge.id, edge.from.node, edge.from.port]).to_string())).collect()
}

/// 🔢️ Two replicas can add an input or output under the same channel name: in the order of their ids the later ones take the name with a number, so no two ports merge.
fn number_repeated_channels(body: &mut SemioFlowSnapshot) {
    let mut ends: Vec<(String, usize)> = body.nodes.iter().enumerate().filter(|(_, node)| node.params.iter().any(|param| param.key == "neuronKind" && (param.value == INPUT_KIND || param.value == OUTPUT_KIND))).map(|(at, node)| (node.id.clone(), at)).collect();
    ends.sort();
    let mut taken: Vec<String> = Vec::new();
    for (_, at) in ends {
        let node = &mut body.nodes[at];
        let Some(held) = node.params.iter().find(|param| param.key == "params").map(|param| param.value.clone()) else { continue };
        let Ok(params) = semio_framework_pack_json::from_json_str::<flow::neural::Dictionary>(&held, semio_framework_pack_json::JsonMemberPolicy::Reject) else { continue };
        let Some(channel) = params.get("channel").and_then(NeuralValue::as_atom).and_then(Atom::as_str).map(str::to_string) else {
            params.retire_cold();
            continue;
        };
        let free = std::iter::once(channel.clone()).chain((2u32..).map(|serial| format!("{channel}_{serial}"))).find(|name| !taken.contains(name)).unwrap_or_default();
        if free == channel {
            params.retire_cold();
        } else {
            let renamed = params.insert("channel", NeuralValue::Atom(Atom::String(free.clone())));
            put_param(node, "params", &semio_framework_pack_json::to_json_string(&renamed));
            renamed.retire_cold();
        }
        taken.push(free);
    }
}

/// ✏️ The overlay params that turn the cluster body `before` into `after`.
pub fn cluster_overlay_entries(before: &SemioFlowSnapshot, after: &SemioFlowSnapshot) -> Vec<(String, String)> {
    let mut entries = Vec::new();
    for node in before.nodes.iter().filter(|node| after.nodes.iter().all(|kept| kept.id != node.id)) {
        entries.push((format!("~node|{}", node.id), String::new()));
    }
    for node in &after.nodes {
        let known = before.nodes.iter().find(|known| known.id == node.id);
        if known.is_none_or(|known| known.kind != node.kind) {
            entries.push((format!("~node|{}", node.id), node.kind.clone()));
        }
        if known.is_none_or(|known| known.position != node.position) {
            entries.push((format!("~at|{}", node.id), place_text(node)));
        }
        if node.kind == "inputSlider" && known.is_none_or(|known| known.label != node.label) {
            entries.push((format!("~field|{}|{SLIDER_LABEL}", node.id), node.label.clone()));
        }
        for param in &node.params {
            if known.is_none_or(|known| known.params.iter().all(|held| held.key != param.key || held.value != param.value)) {
                entries.push((format!("~field|{}|{}", node.id, param.key), param.value.clone()));
            }
        }
    }
    let (held, wanted) = (entering(before), entering(after));
    for (node, port) in held.keys().filter(|end| !wanted.contains_key(*end)) {
        entries.push((format!("~wire|{node}|{port}"), String::new()));
    }
    for ((node, port), wire) in &wanted {
        if held.get(&(*node, *port)) != Some(wire) {
            entries.push((format!("~wire|{node}|{port}"), wire.clone()));
        }
    }
    entries
}

/// 🪜️ The overlay key of a cluster as the cluster around it, `head` being its id there, keeps it.
pub fn nested_overlay_key(head: &str, key: &str) -> String {
    match key.split_once('|') {
        Some((tag, rest)) => format!("{tag}|{head}{DEEPER}{rest}"),
        None => key.into(),
    }
}

/// 🪆️ Applies the overlay params of a cluster node to the cluster widget read from its founding body. A wire whose end is gone is dropped, as is an edit of a node that is gone.
pub fn apply_cluster_overlay(widget: &mut Widget, node: &SemioFlowNode) {
    let mut entries: Vec<(&str, &str)> = node.params.iter().filter(|param| param.key.starts_with(OVERLAY)).map(|param| (param.key.as_str(), param.value.as_str())).collect();
    if entries.is_empty() {
        return;
    }
    let Some(mut body) = cluster_body(widget) else { return };
    entries.sort_unstable();
    let mut inner: Vec<(&str, &str, &str)> = Vec::new();
    let mut deeper: Vec<(&str, String, &str)> = Vec::new();
    for (key, value) in entries {
        let Some((tag, rest)) = key.split_once('|') else { continue };
        let target = rest.split('|').next().unwrap_or_default();
        match target.split_once(DEEPER) {
            Some((head, _)) => deeper.push((head, format!("{tag}|{}", &rest[head.len() + DEEPER.len()..]), value)),
            None => inner.push((tag, rest, value)),
        }
    }
    for (_, id, kind) in inner.iter().filter(|entry| entry.0 == "~node") {
        if kind.is_empty() {
            body.nodes.retain(|node| node.id != *id);
        } else if let Some(node) = body.nodes.iter_mut().find(|node| node.id == *id) {
            node.kind = (*kind).into();
        } else {
            body.nodes.push(SemioFlowNode { id: (*id).into(), kind: (*kind).into(), label: (*kind).into(), params: Vec::new(), position: Default::default() });
        }
    }
    for (tag, rest, value) in &inner {
        match *tag {
            "~field" => {
                let Some((id, key)) = rest.split_once('|') else { continue };
                let Some(node) = body.nodes.iter_mut().find(|node| node.id == id) else { continue };
                if key == SLIDER_LABEL {
                    node.label = (*value).into();
                } else {
                    put_param(node, key, value);
                }
            }
            "~at" => {
                let Some(node) = body.nodes.iter_mut().find(|node| node.id == *rest) else { continue };
                if let Some((Ok(x), Ok(y))) = value.split_once(',').map(|(x, y)| (x.parse::<f64>(), y.parse::<f64>())) {
                    node.position = semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2 { x, y };
                }
            }
            _ => {}
        }
    }
    for (head, key, value) in deeper {
        if let Some(node) = body.nodes.iter_mut().find(|node| node.id == head) {
            put_param(node, &key, value);
        }
    }
    for (_, rest, value) in inner.iter().filter(|entry| entry.0 == "~wire") {
        let Some((to, port)) = rest.split_once('|') else { continue };
        body.edges.retain(|edge| edge.to.node != to || edge.to.port != port);
        let Ok([id, from, from_port]) = serde_json::from_str::<[String; 3]>(value) else { continue };
        let id = if body.edges.iter().any(|edge| edge.id == id) { format!("{id}-{to}-{port}") } else { id };
        body.edges.push(SemioFlowEdge { id, from: SemioPortRef { node: from, port: from_port }, to: SemioPortRef { node: to.into(), port: port.into() }, kind: "data".into() });
    }
    let ids: std::collections::HashSet<&str> = body.nodes.iter().map(|node| node.id.as_str()).collect();
    body.edges.retain(|edge| ids.contains(edge.from.node.as_str()) && ids.contains(edge.to.node.as_str()));
    drop(ids);
    number_repeated_channels(&mut body);
    write_cluster_body(widget, &body);
}

/// 📍️ The places a cluster keeps for the cluster `id` inside it: its own entries are named `id/inner`.
fn nested_places(gui: &FlowGui, id: &str) -> FlowGui {
    let prefix = format!("{id}/");
    FlowGui { camera: gui.camera.clone(), nodes: gui.nodes.iter().filter_map(|(key, placed)| key.strip_prefix(&prefix).map(|inner| (inner.to_string(), placed.clone()))).collect(), previews: Vec::new() }
}

/// 📐️ Every node of a cluster's body where the cluster stored it; one without a stored place goes in a column, inputs left and outputs right of the stored ones. The
/// canvas places an opened level by the same rule.
fn body_places(tree: &Tree, gui: &FlowGui) -> Vec<WidgetLayout> {
    let stored: Vec<&WidgetLayout> = tree.neurons.iter().filter_map(|neuron| gui.nodes.get(&neuron.id).map(|placed| &placed.layout)).collect();
    let extreme = |values: Vec<f64>, pick: fn(f64, f64) -> f64| values.into_iter().reduce(pick).unwrap_or(0.0);
    let left = extreme(stored.iter().map(|at| at.x).collect(), f64::min);
    let right = extreme(stored.iter().map(|at| at.x).collect(), f64::max);
    let top = extreme(stored.iter().map(|at| at.y).collect(), f64::min);
    let mut rows = [0.0_f64; 3];
    tree.neurons
        .iter()
        .map(|neuron| {
            if let Some(placed) = gui.nodes.get(&neuron.id) {
                return placed.layout.clone();
            }
            let (side, x) = match neuron.kind.as_str() {
                INPUT_KIND => (0, left - BOUNDARY_GAP),
                OUTPUT_KIND => (1, right + BOUNDARY_GAP),
                _ => (2, left),
            };
            let y = top + rows[side] * BOUNDARY_ROW;
            rows[side] += 1.0;
            WidgetLayout { x, y }
        })
        .collect()
}

fn body_widget(neuron: &Neuron, gui: &FlowGui) -> Widget {
    if neuron.kind == INPUT_KIND || neuron.kind == OUTPUT_KIND {
        return Widget::Neuron { id: neuron.id.clone(), neuron_kind: neuron.kind.clone(), params: neuron.params.clone(), input_ports: Vec::new(), output_ports: Vec::new(), preview: false };
    }
    match neuron.tree.as_deref() {
        Some(tree) => Widget::Cluster { id: neuron.id.clone(), name: neuron.params.get("name").and_then(NeuralValue::as_atom).and_then(Atom::as_str).unwrap_or_default().into(), tree: tree.clone(), flow: nested_places(gui, &neuron.id), params: neuron.params.clone() },
        None => {
            let mut widget = flow::bridge::neuron_to_exploded_widget(neuron);
            if let (Widget::Neuron { preview, .. }, Some(NodeChrome::Plain { preview: shown })) = (&mut widget, gui.nodes.get(&neuron.id).map(|placed| &placed.chrome)) {
                *preview = *shown;
            }
            widget
        }
    }
}

fn body_neuron(widget: &Widget) -> Option<Neuron> {
    match widget {
        Widget::Cluster { id, name, tree, params, .. } => Some(Neuron { id: id.clone(), kind: CLUSTER_KIND.into(), params: params.clone().insert("name", NeuralValue::Atom(Atom::String(name.clone()))), tree: Some(Box::new(tree.clone())) }),
        Widget::Neuron { id, neuron_kind, params, output_ports, .. } if !output_ports.is_empty() => Some(Neuron { id: id.clone(), kind: neuron_kind.clone(), params: params.clone().insert("count", NeuralValue::Atom(Atom::Decimal(output_ports.len() as f64))), tree: None }),
        other => flow::bridge::widget_to_inner_neuron(other),
    }
}

/// 🪆️ A cluster's body as content the edit rules and a working host read.
pub fn cluster_body(cluster: &Widget) -> Option<SemioFlowSnapshot> {
    let Widget::Cluster { tree, flow: gui, .. } = cluster else { return None };
    let nodes = tree
        .neurons
        .iter()
        .zip(body_places(tree, gui))
        .map(|(neuron, place)| {
            let widget = body_widget(neuron, gui);
            let node = flow_content_node_from_working(&widget, Some(&place));
            widget.retire_cold();
            node
        })
        .collect();
    let edges = tree.synapses.iter().map(|synapse| SemioFlowEdge { id: synapse.id.clone(), from: SemioPortRef { node: synapse.from.clone(), port: synapse.from_port.clone() }, to: SemioPortRef { node: synapse.to.clone(), port: synapse.to_port.clone() }, kind: "data".into() }).collect();
    Some(SemioFlowSnapshot { schema: STDIO_SEMIOFLOW_DOCUMENT_SCHEMA.into(), nodes, edges })
}

/// 🗜️ Writes the edited `body` back into the cluster: its tree and the places of its nodes.
fn write_cluster_body(cluster: &mut Widget, body: &SemioFlowSnapshot) {
    let Widget::Cluster { tree, flow: gui, .. } = cluster else { return };
    let mut neurons = Vec::with_capacity(body.nodes.len());
    let mut nested: Vec<(String, FlowNodeGui)> = Vec::new();
    let mut shown: HashMap<String, bool> = HashMap::new();
    for node in &body.nodes {
        let widget = widget_from_node(node);
        let neuron = body_neuron(&widget);
        if let Widget::Cluster { flow: inner, .. } = &widget {
            nested.extend(inner.nodes.iter().map(|(key, placed)| (format!("{}/{key}", node.id), placed.clone())));
        }
        if let Widget::Neuron { preview, .. } = &widget {
            shown.insert(node.id.clone(), *preview);
        }
        widget.retire_cold();
        neurons.extend(neuron);
    }
    let synapses = body.edges.iter().map(|edge| Synapse { id: edge.id.clone(), from: edge.from.node.clone(), to: edge.to.node.clone(), from_port: edge.from.port.clone(), to_port: edge.to.port.clone() }).collect();
    let gone: Vec<String> = tree.neurons.iter().filter(|neuron| body.nodes.iter().all(|node| node.id != neuron.id)).map(|neuron| neuron.id.clone()).collect();
    std::mem::replace(tree, Tree { neurons, synapses }).retire_cold();
    let stale: Vec<String> = gui.nodes.keys().filter(|key| gone.iter().any(|id| *key == id) || key.contains('/')).cloned().collect();
    for key in &stale {
        gui.nodes.remove(key);
    }
    for (key, placed) in nested {
        gui.nodes.insert(key, placed);
    }
    for node in &body.nodes {
        let chrome = shown.get(&node.id).map_or_else(|| gui.nodes.get(&node.id).map_or(NodeChrome::Plain { preview: true }, |placed| placed.chrome.clone()), |preview| NodeChrome::Plain { preview: *preview });
        gui.nodes.insert(node.id.clone(), FlowNodeGui { layout: WidgetLayout { x: node.position.x, y: node.position.y }, chrome });
    }
}
//#endregion 🔖️ClusterOverlay

/// 🌉 REAL bidirectional converter between the app's live `Widget`/`SynapseSpec`/`WidgetLayout`
/// editing state and the composed child's own `SemioFlowSnapshot` node/edge graph (the
/// "ModelBridge"/"DocumentBridge" pattern from `📓️wave3-reports/cad-report.md` and
/// `📓️wave3-reports/writer-report.md`) — every widget variant's fields round-trip through
/// [`widget_params`]/[`widget_from_node`]; `layout` merges directly into `FlowNode::position`;
/// `SynapseSpec` maps onto `FlowEdge` 1:1 (`kind` is a constant "data" tag on encode, discarded on
/// decode — lossless, since `SynapseSpec` carries no `kind` of its own to lose).
pub fn flow_content_snapshot_from_working(widgets: &[Widget], synapses: &[SynapseSpec], layout: &flow::OrderedMap<WidgetLayout>) -> SemioFlowSnapshot {
    let nodes = widgets
        .iter()
        .map(|widget| {
            let id = crate::schema::widget_id(widget);
            flow_content_node_from_working(widget, layout.get(id))
        })
        .collect();
    let edges = synapses
        .iter()
        .map(|synapse| SemioFlowEdge { id: synapse.id.clone(), from: SemioPortRef { node: synapse.from.clone(), port: synapse.from_port.clone() }, to: SemioPortRef { node: synapse.to.clone(), port: synapse.to_port.clone() }, kind: "data".into() })
        .collect();
    SemioFlowSnapshot { schema: STDIO_SEMIOFLOW_DOCUMENT_SCHEMA.into(), nodes, edges }
}

/// 🌉 Maps one exact working widget and layout entry into its typed Semio child node.
pub fn flow_content_node_from_working(widget: &Widget, layout: Option<&WidgetLayout>) -> SemioFlowNode {
    let id = crate::schema::widget_id(widget).to_string();
    let kind = crate::schema::widget_kind_label(widget).to_string();
    let position = layout.map(|entry| semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2 { x: entry.x, y: entry.y }).unwrap_or_default();
    let label = match widget {
        Widget::InputSlider { label, .. } => label.clone(),
        _ => kind.clone(),
    };
    SemioFlowNode { id, kind, label, params: widget_params(widget), position }
}

/// 🌉 Inverse of [`flow_content_snapshot_from_working`].
pub fn working_from_flow_content_snapshot(content: &SemioFlowSnapshot) -> (Vec<Widget>, Vec<SynapseSpec>, flow::OrderedMap<WidgetLayout>) {
    let mut widgets = Vec::with_capacity(content.nodes.len());
    let mut layout = flow::OrderedMap::new();
    for node in content.nodes.iter().filter(|node| !crate::standards::v1::subsets::any::schema::annotations::is_annotation_node(node)) {
        widgets.push(widget_from_node(node));
        layout.insert(node.id.clone(), WidgetLayout { x: node.position.x, y: node.position.y });
    }
    semio_framework_artifact_flow_flow::derive_call_contracts(&mut widgets);
    let synapses = content.edges.iter().map(|edge| SynapseSpec { id: edge.id.clone(), from: edge.from.node.clone(), from_port: edge.from.port.clone(), to: edge.to.node.clone(), to_port: edge.to.port.clone() }).collect();
    (widgets, synapses, layout)
}

/// 🕸️ Deterministic content-addressed CHILD handle for the flow content — same `(child_id, target)`
/// for identical `(widgets, synapses, layout)`, a different pair once the content actually changes;
/// mirrors writer's `document_child_handle`/cad's `cad_model_child_handle`.
pub fn flow_content_child_handle(widgets: &[Widget], synapses: &[SynapseSpec], layout: &flow::OrderedMap<WidgetLayout>) -> FlowContentChild {
    flow_content_child_handle_bounded(widgets, synapses, layout, usize::MAX).expect("Flow content serialization")
}

/// 🌊️ Mints a content-addressed child while enforcing the caller's exact serialization cap without staging JSON.
pub fn flow_content_child_handle_bounded(widgets: &[Widget], synapses: &[SynapseSpec], layout: &flow::OrderedMap<WidgetLayout>, maximum_bytes: usize) -> Result<FlowContentChild, String> {
    let digest = flow_content_digest(widgets, synapses, layout, maximum_bytes)?;
    Ok(flow_content_child_from_digest(digest, Arc::new(FlowWorkingScene { widgets: widgets.to_vec(), synapses: synapses.to_vec(), layout: layout.clone() })))
}

/// 🔐️ The canonical content digest alone, over borrowed scene parts — split out of
/// [`flow_content_child_handle_bounded`] so a caller that already OWNS the scene can move it into the
/// child's local owner instead of cloning it (an `OrderedMap` clone that is later dropped rather than
/// retired aborts the guest: "ordered-map root must be explicitly retired before drop").
pub fn flow_content_digest(widgets: &[Widget], synapses: &[SynapseSpec], layout: &flow::OrderedMap<WidgetLayout>, maximum_bytes: usize) -> Result<[u8; 32], String> {
    let mut writer = FlowContentHashWriter { hasher: semio_framework_hash::Sha256::new(), written: 0, maximum_bytes };
    writer.hasher.update(FLOW_CONTENT_ID_DOMAIN);
    let value = semio_framework_value::DslValue::object([
        ("widgets".to_string(), semio_framework_value::DslValue::Array(widgets.iter().map(semio_framework_value::ToValue::to_value).collect())),
        ("synapses".to_string(), semio_framework_value::DslValue::Array(synapses.iter().map(semio_framework_value::ToValue::to_value).collect())),
        ("layout".to_string(), semio_framework_value::ToValue::to_value(layout)),
    ]);
    let json: serde_json::Value = value.into();
    serde_json::to_writer(&mut writer, &json).map_err(|error| error.to_string())?;
    Ok(writer.hasher.finalize())
}

/// 🪪️ Portable content identity framing; scene bytes follow this NUL-terminated UTF-8 domain.
pub const FLOW_CONTENT_ID_DOMAIN: &[u8] = b"semio.flow.scene.sha256.v1\0";

/// 🪆️ Adopts the exact prepared scene allocation after its complete canonical digest is known.
pub fn flow_content_child_from_digest(digest: [u8; 32], scene: Arc<FlowWorkingScene>) -> FlowContentChild {
    let child_id = format!("flow-content-sha256-{}", semio_framework_hash::hex_lower(&digest));
    let dialect = semio_framework_artifact_reference::ArtifactDialect { artifact_kind: "s.stdio.semio".into(), standard: "v1".into(), subset: "flow".into() };
    let target = semio_framework_artifact_reference::ArtifactRef { artifact_id: child_id.clone(), dialect };
    store::os_store::artifact_child::ArtifactChild::new(child_id, target).with_local_owner(scene)
}
//#endregion 🔖️ContentBridge

//#region 🔖️WorkingScene
/// 🌱 Immutable artifact-instance owner of one composed content child's live
/// widgets/synapses/layout. The typed owner is retained by the exact `ArtifactChild`, omitted from
/// every wire codec, and dies with its final child/snapshot clone. Durable child-id reuse therefore
/// cannot replace or resolve another app instance's scene.
#[derive(Clone, Debug, Default, value_derive::ToValue)]
pub struct FlowWorkingScene {
    pub widgets: Vec<Widget>,
    pub synapses: Vec<SynapseSpec>,
    pub layout: flow::OrderedMap<WidgetLayout>,
}

/// ♻️ A scene value RETIRES its own layout root. `flow::OrderedMap`'s `Drop` is fail-closed
/// ("ordered-map root must be explicitly retired before drop"), and this type is handed out by value
/// to every reader — a diff that refuses early, an inverse that only reads a prior position, a test
/// that counts widgets. Retiring here is what makes "just drop it" correct for all of them; a caller
/// that TRANSFERS the parts on (into a new content child, into a `FlowHostSnapshot`) takes them
/// through [`FlowWorkingScene::into_parts`] instead, which leaves an empty root behind.
impl Drop for FlowWorkingScene {
    fn drop(&mut self) {
        let mut retirement = semio_framework_artifact_flow_flow::retained::FlowRetirement::default();
        retirement.push(semio_framework_artifact_flow_flow::retained::FlowOwner::Layouts(std::mem::take(&mut self.layout)));
        retirement.retire_cold();
    }
}

impl FlowWorkingScene {
    /// 🚚️ Moves the three owned parts out for a caller that transfers them onward, leaving this
    /// scene's own root empty so its retiring [`Drop`] has nothing left to close.
    pub fn into_parts(self) -> (Vec<Widget>, Vec<SynapseSpec>, flow::OrderedMap<WidgetLayout>) {
        let original=std::mem::ManuallyDrop::new(self);
        unsafe{(std::ptr::read(&original.widgets),std::ptr::read(&original.synapses),std::ptr::read(&original.layout))}
    }
}

/// 📝 Replaces one exact child handle's local scene owner without publishing process state.
pub fn cache_flow_content(handle: &mut FlowContentChild, widgets: Vec<Widget>, synapses: Vec<SynapseSpec>, layout: flow::OrderedMap<WidgetLayout>) {
    handle.set_local_owner(Arc::new(FlowWorkingScene { widgets, synapses, layout }));
}

/// 🔎 Reads the exact child-local live scene, failing soft only for a wire-decoded unresolved handle.
pub fn flow_working_scene_for_handle(handle: &FlowContentChild) -> FlowWorkingScene {
    handle.local_owner::<FlowWorkingScene>().map(|scene| (*scene).clone()).unwrap_or_default()
}

/// 🏗️ Mints a new content-addressed handle and MOVES the caller's scene into its exact
/// artifact-instance owner.
///
/// 🩸️ It used to mint the handle from borrowed parts and then let `widgets`/`synapses`/`layout` fall
/// out of scope — and `layout` is a `flow::OrderedMap`, whose fail-closed `Drop` panics with
/// "ordered-map root must be explicitly retired before drop". Every caller that owns a live scene
/// (`FlowSnapshot::from_host_snapshot`, and through it `rename-flow-widget`, `patchFlowWidgets`,
/// every `FlowMutation` that rebuilds the content child) therefore aborted the guest on a populated
/// document. The scene is now moved into the child's local owner, which `♻️retirement::retire_scene`
/// closes — no clone is minted and nothing is dropped.
pub fn flow_content_child_handle_and_cache(widgets: Vec<Widget>, synapses: Vec<SynapseSpec>, layout: flow::OrderedMap<WidgetLayout>) -> FlowContentChild {
    let digest = flow_content_digest(&widgets, &synapses, &layout, usize::MAX).expect("Flow content serialization");
    flow_content_child_from_digest(digest, Arc::new(FlowWorkingScene { widgets, synapses, layout }))
}
//#endregion 🔖️WorkingScene
}
//#endregion 🧩️ArtifactItems3

//#region 🧩️ArtifactItems4
pub mod artifact_items_4 {
use crate::{FlowWorkingScene, flow_content_snapshot_from_working, flow_working_scene_for_handle, working_from_flow_content_snapshot};
use semio_s_artifact_stdio_semio_flow::schema::snapshot::SemioFlowSnapshot;
use std::sync::Arc;
pub use crate::standards::v1::subsets::any::schema::snapshot::FlowSnapshot;

//#region 🔖️SnapshotBridge
/// 🔎 Reads the current document's live widgets/synapses/layout off its `content` child handle — the
/// single read call site every mutation diff/inverse in this plugin uses instead of the old
/// `snapshot.widgets`/`.synapses`/`.layout` field access.
pub fn flow_working_scene(snapshot: &FlowSnapshot) -> FlowWorkingScene {
    flow_working_scene_for_handle(&snapshot.content)
}

/// 🌱️ The initial pack for the `content` child this document declares but no archive member carries —
/// derived from the working scene the parent already caches on its own content handle, which is the
/// same bytes `register_content_child` composes in the unit fixture.
///
/// 🩸️ Without it `ArtifactEditor::genesis_child_pack`'s default `None` leaves the child uncomposed in
/// a live shell, so `context.children.dialect("content", …)` never resolves, `FlowChildGroupWork`'s
/// `admitted_child` returns `None` at its second `?`, and every `Child`-lane verb is refused before
/// any capacity is measured — measured on :6216 as *"addWidget refused: dispatch-failed (user
/// window=flow-main) — retained command work refused the command before any capacity was measured"*
/// (ticket 26/09/18, slices PB1 §3 / PB3 §3.4), while the same command passes natively, where the
/// fixture registers the child by hand.
pub fn flow_genesis_content_pack(document: &FlowSnapshot, slot: &str, child_id: &str) -> Option<Vec<u8>> {
    if slot != "content" || child_id != document.content.child_id {
        return None;
    }
    let scene = document.content.local_owner::<FlowWorkingScene>()?;
    Some(<SemioFlowSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&flow_content_snapshot_from_working(&scene.widgets, &scene.synapses, &scene.layout)))
}

/// 🪆️ The flow document every reader and writer works on: the parent's exact `content` coordinate carrying the scene
/// of the composed child it names. That child is flow's only persisted scene — the parent pack holds just the
/// coordinate — so the parent's own working-scene owner, which only a parsed or genesis document carries and no edit
/// refreshes, rendered graphs without the widgets `addWidget` had added and let every parent-lane edit re-point the
/// coordinate at a child no store held (ticket 26/09/23, P8 `wp-p8.md` § flow). A coordinate whose child is not composed
/// yet (a document parsed from text, before genesis) reads the scene genesis will compose it from.
pub fn flow_composed_snapshot(snapshot: &FlowSnapshot, children: &semio_plugin::ChildContentView) -> Result<FlowSnapshot, semio_plugin::Fault> {
    let child_id = &snapshot.content.child_id;
    let scene = match children.dialect("content", child_id) {
        Some(dialect) if dialect.artifact_kind == "s.stdio.semio" && dialect.standard == "v1" && dialect.subset == "flow" => {
            let content = children.typed_read::<SemioFlowSnapshot>("content", child_id)?;
            let (widgets, synapses, layout) = working_from_flow_content_snapshot(&content);
            Arc::new(FlowWorkingScene { widgets, synapses, layout })
        }
        Some(dialect) => {
            return Err(semio_plugin::Fault::new(
                semio_plugin::FaultOrigin::App,
                semio_plugin::FaultCode::new("flow.content-dialect"),
                format!("the flow content child \"{child_id}\" is {}@{}/{}, not s.stdio.semio@v1/flow", dialect.artifact_kind, dialect.standard, dialect.subset),
            ))
        }
        None => snapshot.content.local_owner::<FlowWorkingScene>().ok_or_else(|| {
            semio_plugin::Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("flow.content-unavailable"), format!("the flow content child \"{child_id}\" is not composed"))
        })?,
    };
    let mut content = snapshot.content.clone();
    content.set_local_owner(scene);
    Ok(FlowSnapshot { schema: snapshot.schema.clone(), content })
}
//#endregion 🔖️SnapshotBridge
}
//#endregion 🧩️ArtifactItems4
