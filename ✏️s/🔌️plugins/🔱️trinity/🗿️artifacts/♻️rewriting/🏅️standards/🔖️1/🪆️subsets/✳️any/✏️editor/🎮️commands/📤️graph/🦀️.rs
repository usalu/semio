//! 📤️ Rewriting app commands: graph files in and out. `exportGraph` answers a `DownloadMediaExport`, `importGraphRequest` a
//! `RequestFileOpen` the shell answers with `importGraph`, which replaces the working graph as one undoable edit.

use crate::standards::v1::subsets::any::content::{read, working_child_emit};
use crate::standards::v1::subsets::any::io::exchange::{from_exchange, to_exchange, RewritingDocument};
use crate::standards::v1::subsets::any::schema::mutations::RewriteRuleMutation;
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use semio_plugin::app::ChildContentView;
use semio_plugin::{Effect, Emit, Fault, FaultCode, FaultOrigin, NoConfigMutation, ViewModel};
use semio_s_artifact_stdio_exchange_graph::{export, import, GraphFormat, Language, Notice};
use semio_s_artifact_stdio_semio_graph::schema::mutations::{create_edge::CreateEdge, create_node::CreateNode, delete_edge::DeleteEdge, delete_node::DeleteNode, SemioGraphMutation};
use semio_s_artifact_stdio_semio_graph::schema::snapshot::SemioGraphSnapshot;

/// 📦️ The file-open request id the shell echoes back on `importGraph`.
pub const REWRITING_GRAPH_FILE_OPEN_REQUEST: u64 = 1_502;
/// 📏️ The largest graph file the picker or a drop hands over.
pub const REWRITING_GRAPH_FILE_RAW_BYTES: u32 = 2 * 1024 * 1024;
/// 🧮️ The largest payload string: the raw ceiling as a base64 data url.
pub const REWRITING_GRAPH_FILE_BYTES: usize = (REWRITING_GRAPH_FILE_RAW_BYTES as usize).div_ceil(3) * 4 + 256;
/// 🏷️ The longest file name `importGraph` takes.
pub const REWRITING_GRAPH_FILE_NAME_BYTES: usize = 1_024;

/// 📁️ What the file picker and a drop accept for an import.
pub fn graph_file_extensions() -> [String; GraphFormat::IMPORT_EXTENSIONS.len()] {
    GraphFormat::IMPORT_EXTENSIONS.map(|extension| format!(".{extension}"))
}

fn fault(code: &'static str, message: impl std::fmt::Display) -> Fault {
    Fault::new(FaultOrigin::App, FaultCode::new(code), message.to_string())
}

/// 📣️ One notification naming every notice in the viewer's language; a run without a view carries every language.
fn notice_effect(notices: &[Notice], view: Option<&ViewModel>) -> Option<Effect> {
    let languages = match view.map(|view| view.locale) {
        Some(semio_ui_locale::Locale::De) => vec![Language::De],
        Some(_) => vec![Language::En],
        None => vec![Language::En, Language::De],
    };
    (!notices.is_empty()).then(|| Effect::Notify { message: languages.into_iter().flat_map(|language| notices.iter().map(move |notice| notice.message(language).to_string())).collect::<Vec<_>>().join(" ") })
}

/// 📥️ The file the shell opened, raw text or a `data:…;base64,…` url, as bytes.
fn opened_file_bytes(payload: &str) -> Result<Vec<u8>, Fault> {
    let unreadable = "trinity.rewriting.exchange-unreadable";
    let Some(rest) = payload.strip_prefix("data:") else { return Ok(payload.as_bytes().to_vec()) };
    let (header, body) = rest.split_once(',').ok_or_else(|| fault(unreadable, "data url without a payload"))?;
    if header.ends_with(";base64") {
        base64_codec::base64_standard_decode(body.trim().as_bytes()).map_err(|error| fault(unreadable, error))
    } else {
        Ok(body.as_bytes().to_vec())
    }
}

/// 🔁️ The leaves that turn the graph `current` into `next`; edges go first so no node delete cascades.
fn replace_content(current: &SemioGraphSnapshot, next: &SemioGraphSnapshot) -> Vec<SemioGraphMutation> {
    if current.nodes == next.nodes && current.edges == next.edges {
        return Vec::new();
    }
    let mut leaves: Vec<SemioGraphMutation> = current.edges.iter().map(|edge| SemioGraphMutation::DeleteEdge(DeleteEdge { id: edge.id.clone() })).collect();
    leaves.extend(current.nodes.iter().map(|node| SemioGraphMutation::DeleteNode(DeleteNode { id: node.id.clone() })));
    leaves.extend(next.nodes.iter().cloned().map(|node| SemioGraphMutation::CreateNode(CreateNode { id: node.id, kind: node.kind, label: node.label, position: node.position, width: node.width, height: node.height, ports: node.ports, properties: node.properties, at: None })));
    leaves.extend(next.edges.iter().cloned().map(|edge| SemioGraphMutation::CreateEdge(CreateEdge { id: edge.id, source: edge.source, target: edge.target, kind: edge.kind, label: edge.label, source_port: edge.source_port, target_port: edge.target_port, properties: edge.properties, at: None })));
    leaves
}

/// 📤️ The download, and the notice of what the format does not hold.
pub fn export_graph(format: &str, state: &RewritingSnapshot, children: &ChildContentView, view: Option<&ViewModel>) -> Result<Emit<RewriteRuleMutation, NoConfigMutation>, Fault> {
    let format = GraphFormat::from_id(format).ok_or_else(|| fault("trinity.rewriting.exchange-format", format!("unknown graph format {format:?}")))?;
    let content = SemioGraphSnapshot::clone(&*read(state, children)?);
    let exported = export(&to_exchange(&RewritingDocument { snapshot: state.clone(), content }), format).map_err(|error| fault("trinity.rewriting.exchange-unwritable", error))?;
    let (data, encoding) = match String::from_utf8(exported.bytes) {
        Ok(text) if format.is_text() => (text, None),
        Ok(text) => (base64_codec::base64_standard_encode(text.as_bytes()), Some("base64".to_string())),
        Err(error) => (base64_codec::base64_standard_encode(error.as_bytes()), Some("base64".to_string())),
    };
    let name = state.working_graph.name.trim().replace(['/', '\\'], "-");
    let name = if name.is_empty() { "rewriting" } else { name.as_str() };
    let mut emit: Emit<RewriteRuleMutation, NoConfigMutation> = Emit::effect(Effect::DownloadMediaExport { filename: format!("{name}{}", format.file_suffix()), mime_type: format.media_type().to_string(), data, encoding });
    emit.effects.extend(notice_effect(&exported.notices, view));
    Ok(emit)
}

/// 📂️ Asks the shell for one graph file.
pub fn import_graph_request() -> Emit<RewriteRuleMutation, NoConfigMutation> {
    Emit::effect(Effect::RequestFileOpen {
        max_file_bytes: Some(REWRITING_GRAPH_FILE_RAW_BYTES),
        req: semio_plugin::RequestId(REWRITING_GRAPH_FILE_OPEN_REQUEST),
        accept: graph_file_extensions().join(","),
        read_as: Some("dataUrl".into()),
        import_action: "importGraph".into(),
        multiple: false,
        args: None,
    })
}

/// 📥️ Replaces the working graph with the file's graph. The rule, its parameter bindings and its layout have no replace
/// mutation and stay; the notice names it when the file carries other ones.
pub fn import_graph(name: &str, payload: &str, state: &RewritingSnapshot, children: &ChildContentView, view: Option<&ViewModel>) -> Result<Emit<RewriteRuleMutation, NoConfigMutation>, Fault> {
    let format = GraphFormat::of_file_name(name).ok_or_else(|| fault("trinity.rewriting.exchange-format", format!("{name:?} is not an importable graph file")))?;
    let imported = import(&opened_file_bytes(payload)?, format).map_err(|error| fault("trinity.rewriting.exchange-unreadable", error))?;
    let (document, notices) = from_exchange(&imported.exchange).map_err(|error| fault("trinity.rewriting.exchange-unreadable", error))?;
    let mut all = imported.notices;
    all.extend(notices);
    let file = &document.snapshot;
    if file.rule != state.rule || file.parameter_bindings != state.parameter_bindings || file.rule_layout != state.rule_layout {
        all.push(Notice::new("rewriting.rule-kept", "Only the example graph was imported; the rule, its parameter values and its layout stay as they are.", "Nur der Beispielgraph wurde importiert; die Regel, ihre Parameterwerte und ihr Layout bleiben unverändert."));
    }
    let mut emit: Emit<RewriteRuleMutation, NoConfigMutation> = working_child_emit(state, replace_content(&*read(state, children)?, &document.content));
    emit.effects.extend(notice_effect(&all, view));
    Ok(emit)
}
