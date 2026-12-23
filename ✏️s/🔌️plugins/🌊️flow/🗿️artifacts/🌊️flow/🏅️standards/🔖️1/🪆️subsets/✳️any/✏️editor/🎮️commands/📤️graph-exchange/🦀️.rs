//! 📤️ Flow play app commands for graph files: `exportGraph` downloads the document, `importGraphRequest` opens the file picker and `importGraph` replaces the graph with the opened file as one undoable edit.

use crate::{FlowMutation, FlowSnapshot};
use flow::FlowEvalSession;
use semio_plugin::{ArtifactView, ConfigView, Effect, Emit, Fault, Locale, NoConfig, NoConfigMutation};
pub use semio_s_artifact_flow_flow_exchange::GraphFormat;
use semio_s_artifact_flow_flow_exchange::{export_document, import_document, FlowGraphDocument, Language, Notice};
use semio_s_artifact_stdio_semio_flow::schema::mutations::{insert_edge, insert_node, SemioFlowMutation};
use semio_s_artifact_stdio_semio_flow::schema::snapshot::SemioFlowSnapshot;

/// 🧰️ The retained tool ids of the graph file commands.
pub const FLOW_GRAPH_EXCHANGE_TOOL_IDS: &[&str] = &["exportGraph", "importGraphRequest", "importGraph"];
/// 📏️ The largest file the picker or a drop hands over.
pub const FLOW_GRAPH_FILE_RAW_BYTES: u32 = 2 * 1024 * 1024;
/// 🧮️ The largest command wire: the file as a base64 data url and its name.
pub const FLOW_GRAPH_EXCHANGE_RAW_BYTES: usize = (FLOW_GRAPH_FILE_RAW_BYTES as usize).div_ceil(3) * 4 + 4_096;
const FLOW_GRAPH_FILE_OPEN_REQUEST: u64 = 1_401;

fn fault(code: &'static str, message: impl Into<String>) -> Fault {
    Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(code), message.into())
}

fn route_only() -> Fault {
    fault("flow.retained.legacy-dispatch", "Flow graph file commands execute only through their retained job factory")
}

fn notice_effect(notices: &[Notice], locale: Option<Locale>) -> Option<Effect> {
    let language = match locale.filter(|_| !notices.is_empty())? {
        Locale::En => Language::En,
        Locale::De => Language::De,
    };
    Some(Effect::Notify { message: notices.iter().map(|notice| notice.message(language)).collect::<Vec<_>>().join(" ") })
}

/// 📥️ The file the shell opened, raw text or a `data:…;base64,…` url, as bytes.
fn opened_file_bytes(payload: &str) -> Result<Vec<u8>, Fault> {
    let unreadable = |message: String| fault("flow.graph.import-unreadable", message);
    let Some(rest) = payload.strip_prefix("data:") else { return Ok(payload.as_bytes().to_vec()) };
    let (header, body) = rest.split_once(',').ok_or_else(|| unreadable("data url without a payload".into()))?;
    if header.ends_with(";base64") {
        base64_codec::base64_standard_decode(body.trim().as_bytes()).map_err(|error| unreadable(error.to_string()))
    } else {
        Ok(body.as_bytes().to_vec())
    }
}

fn file_stem(name: &str) -> String {
    let stem: String = name.chars().map(|c| if c.is_alphanumeric() || matches!(c, '-' | '_') { c } else { '-' }).collect();
    if stem.is_empty() {
        "flow".into()
    } else {
        stem
    }
}

/// 📤️ The download of the composed document in one format, and the notice of what the format does not hold.
pub fn export_effects(schema: &str, content: &SemioFlowSnapshot, name: &str, format_id: &str, locale: Option<Locale>) -> Result<Vec<Effect>, Fault> {
    let format = GraphFormat::from_id(format_id).ok_or_else(|| fault("flow.graph.format-unknown", format!("unknown export format {format_id:?}")))?;
    let document = FlowGraphDocument::from_content(schema, content);
    let exported = export_document(&document, format);
    document.retire_cold();
    let exported = exported.map_err(|error| fault("flow.graph.export-failed", error.message))?;
    let (data, encoding) = match String::from_utf8(exported.bytes) {
        Ok(text) if format.is_text() => (text, None),
        Ok(text) => (base64_codec::base64_standard_encode(text.as_bytes()), Some("base64".to_string())),
        Err(error) => (base64_codec::base64_standard_encode(error.as_bytes()), Some("base64".to_string())),
    };
    let download = Effect::DownloadMediaExport { filename: format!("{}{}", file_stem(name), format.file_suffix()), mime_type: format.media_type().into(), data, encoding };
    Ok(std::iter::once(download).chain(notice_effect(&exported.notices, locale)).collect())
}

/// 🗂️ The select options of the export format argument, one per graph format.
pub fn export_format_options() -> Vec<semio_plugin::ActionArgOption> {
    GraphFormat::ALL.into_iter().map(|format| semio_plugin::ActionArgOption::new(format.id(), semio_ui_locale::LocalizedLabel::native(format.label(Language::En), format.label(Language::De)))).collect()
}

/// 📂️ The file picker for an importable graph file.
pub fn import_request_effect() -> Effect {
    Effect::RequestFileOpen {
        max_file_bytes: Some(FLOW_GRAPH_FILE_RAW_BYTES),
        req: semio_plugin::RequestId(FLOW_GRAPH_FILE_OPEN_REQUEST),
        accept: GraphFormat::IMPORT_EXTENSIONS.map(|extension| format!(".{extension}")).join(","),
        read_as: Some("dataUrl".into()),
        import_action: "importGraph".into(),
        multiple: false,
        args: None,
    }
}

/// 📥️ The child leaves that put the opened file's graph in place of `removal`'s graph, and the notice of what the file did not yield.
pub fn import_leaves(removal: Vec<SemioFlowMutation>, name: &str, payload: &str, maximum_items: usize, maximum_leaves: usize, locale: Option<Locale>) -> Result<(Vec<SemioFlowMutation>, Option<Effect>), Fault> {
    let format = GraphFormat::of_file_name(name).ok_or_else(|| fault("flow.graph.format-unknown", format!("{name:?} is not a json, txt or GraphML file")))?;
    let read = import_document(&opened_file_bytes(payload)?, format).map_err(|error| fault("flow.graph.import-unreadable", error.message))?;
    let content = read.document.to_content();
    read.document.retire_cold();
    let mut notices = read.notices;
    let held: std::collections::HashSet<&str> = content.nodes.iter().map(|node| node.id.as_str()).collect();
    let edges: Vec<_> = content.edges.iter().filter(|edge| held.contains(edge.from.node.as_str()) && held.contains(edge.to.node.as_str())).cloned().collect();
    let dangling = content.edges.len() - edges.len();
    if dangling > 0 {
        notices.push(Notice::new("flow.synapse-dangling", format!("{dangling} synapse(s) to missing widgets were dropped"), format!("{dangling} Synapsen zu fehlenden Widgets wurden verworfen")));
    }
    let mut leaves = removal;
    if content.nodes.len() > maximum_items || edges.len() > maximum_items || leaves.len() + content.nodes.len() + edges.len() > maximum_leaves {
        return Err(fault("flow.graph.too-large", format!("{} widgets and {} synapses replacing {} items exceed one edit", content.nodes.len(), edges.len(), leaves.len())));
    }
    leaves.extend(content.nodes.iter().map(|node| SemioFlowMutation::InsertNode(insert_node::InsertNode { node: node.clone(), at: None })));
    leaves.extend(edges.into_iter().map(|edge| SemioFlowMutation::InsertEdge(insert_edge::InsertEdge::new(edge))));
    Ok((leaves, notice_effect(&notices, locale)))
}

//#region 🔖️ExportGraph
pub mod export_graph {
    use super::*;

    #[derive(Clone, Debug, Default, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "export-graph")]
    pub struct ExportGraph {
        pub format: String,
    }

    pub fn handle(_payload: &ExportGraph, _doc: &ArtifactView<'_, FlowSnapshot>, _cfg: &ConfigView<'_, NoConfig>, _session: &mut FlowEvalSession) -> Result<Emit<FlowMutation, NoConfigMutation>, Fault> {
        Err(route_only())
    }
}
//#endregion 🔖️ExportGraph

//#region 🔖️ImportGraphRequest
pub mod import_graph_request {
    use super::*;

    #[derive(Clone, Debug, Default, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "import-graph-request")]
    pub struct ImportGraphRequest {}

    pub fn handle(_payload: &ImportGraphRequest, _doc: &ArtifactView<'_, FlowSnapshot>, _cfg: &ConfigView<'_, NoConfig>, _session: &mut FlowEvalSession) -> Result<Emit<FlowMutation, NoConfigMutation>, Fault> {
        Ok(Emit::effect(import_request_effect()))
    }
}
//#endregion 🔖️ImportGraphRequest

//#region 🔖️ImportGraph
pub mod import_graph {
    use super::*;

    #[derive(Clone, Debug, Default, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "import-graph")]
    pub struct ImportGraph {
        pub name: String,
        pub payload: String,
    }

    pub fn handle(_payload: &ImportGraph, _doc: &ArtifactView<'_, FlowSnapshot>, _cfg: &ConfigView<'_, NoConfig>, _session: &mut FlowEvalSession) -> Result<Emit<FlowMutation, NoConfigMutation>, Fault> {
        Err(route_only())
    }
}
//#endregion 🔖️ImportGraph
