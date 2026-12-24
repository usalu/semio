//! 📤️ DAG editor commands: graph files in and out. `exportGraph` answers a `DownloadMediaExport`, `importGraphRequest` a
//! `RequestFileOpen` the shell answers with `importGraph`, which replaces the graph child as one undoable edit.

use crate::editor::dag::config::{DagConfig, DagConfigMutation};
use crate::standards::v1::subsets::any::io::exchange::{from_exchange, to_exchange, DagDocument};
use crate::{DagMutation, DagScene, DagSnapshot, SemioGraphMutation};
use semio_framework::kernel::Effect;
use semio_framework_value::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, FaultCode, FaultOrigin, ViewModel};
use semio_s_artifact_stdio_exchange_graph::{export, import, GraphFormat, Language, Notice};

/// 📦️ The file-open request id the shell echoes back on `importGraph`.
pub const DAG_GRAPH_FILE_OPEN_REQUEST: u64 = 1_402;
/// 📏️ The largest graph file the picker or a drop hands over.
pub const DAG_GRAPH_FILE_RAW_BYTES: u32 = 2 * 1024 * 1024;
/// 🧮️ The largest payload string: the raw ceiling as a base64 data url.
pub const DAG_GRAPH_FILE_BYTES: usize = (DAG_GRAPH_FILE_RAW_BYTES as usize).div_ceil(3) * 4 + 256;

/// 📁️ What the file picker accepts for an import.
pub fn graph_file_accept() -> String {
    GraphFormat::IMPORT_EXTENSIONS.map(|extension| format!(".{extension}")).join(",")
}

fn fault(code: &'static str, message: impl std::fmt::Display) -> Fault {
    Fault::new(FaultOrigin::App, FaultCode::new(code), message.to_string())
}

/// 📣️ One notification naming every notice in the viewer's language; a run without a view carries every language.
pub fn notice_effect(notices: &[Notice], view: Option<&ViewModel>) -> Option<Effect> {
    let languages = match view.map(|view| view.locale) {
        Some(semio_ui_locale::Locale::De) => vec![Language::De],
        Some(_) => vec![Language::En],
        None => vec![Language::En, Language::De],
    };
    (!notices.is_empty()).then(|| Effect::Notify { message: languages.into_iter().flat_map(|language| notices.iter().map(move |notice| notice.message(language).to_string())).collect::<Vec<_>>().join(" ") })
}

/// 📥️ The file the shell opened, raw text or a `data:…;base64,…` url, as bytes.
fn opened_file_bytes(payload: &str) -> Result<Vec<u8>, Fault> {
    let Some(rest) = payload.strip_prefix("data:") else { return Ok(payload.as_bytes().to_vec()) };
    let (header, body) = rest.split_once(',').ok_or_else(|| fault("dag.exchange.unreadable", "data url without a payload"))?;
    if header.ends_with(";base64") {
        base64_codec::base64_standard_decode(body.trim().as_bytes()).map_err(|error| fault("dag.exchange.unreadable", error))
    } else {
        Ok(body.as_bytes().to_vec())
    }
}

/// 🔁️ The graph leaves that turn the scene `current` into `next`.
pub fn replace_content(current: &DagScene, next: &DagScene) -> Vec<SemioGraphMutation> {
    if current == next {
        return Vec::new();
    }
    let ids: Vec<String> = current.nodes.iter().map(|node| node.id.clone()).collect();
    let mut leaves = crate::schema::remove_nodes_leaves(current, &ids);
    leaves.extend(next.nodes.iter().map(crate::create_node_leaf));
    leaves.extend(next.edges.iter().map(crate::create_edge_leaf));
    leaves
}

//#region 🔖️ExportGraph
pub mod export_graph {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "export-graph")]
    pub struct ExportGraph {
        pub format: String,
    }

    pub fn handle(payload: &ExportGraph, doc: &ArtifactView<'_, DagSnapshot>, _cfg: &ConfigView<'_, DagConfig>) -> Result<Emit<DagMutation, DagConfigMutation>, Fault> {
        handle_in_view(payload, doc, None)
    }

    /// 📤️ The download, and the notice of what the format does not hold.
    pub fn handle_in_view(payload: &ExportGraph, doc: &ArtifactView<'_, DagSnapshot>, view: Option<&ViewModel>) -> Result<Emit<DagMutation, DagConfigMutation>, Fault> {
        let format = GraphFormat::from_id(&payload.format).ok_or_else(|| fault("dag.exchange.format", format!("unknown graph format {:?}", payload.format)))?;
        let document = DagDocument { snapshot: doc.snapshot.clone(), scene: crate::dag_scene(doc)? };
        let exported = export(&to_exchange(&document), format).map_err(|error| fault("dag.exchange.unwritable", error))?;
        let (data, encoding) = match String::from_utf8(exported.bytes) {
            Ok(text) if format.is_text() => (text, None),
            Ok(text) => (base64_codec::base64_standard_encode(text.as_bytes()), Some("base64".to_string())),
            Err(error) => (base64_codec::base64_standard_encode(error.as_bytes()), Some("base64".to_string())),
        };
        let mut emit = Emit::effect(Effect::DownloadMediaExport { filename: format!("dag{}", format.file_suffix()), mime_type: format.media_type().to_string(), data, encoding });
        emit.effects.extend(notice_effect(&exported.notices, view));
        Ok(emit)
    }
}
//#endregion 🔖️ExportGraph

//#region 🔖️ImportGraphRequest
pub mod import_graph_request {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "import-graph-request")]
    pub struct ImportGraphRequest {}

    pub fn handle(_payload: &ImportGraphRequest, _doc: &ArtifactView<'_, DagSnapshot>, _cfg: &ConfigView<'_, DagConfig>) -> Result<Emit<DagMutation, DagConfigMutation>, Fault> {
        Ok(Emit::effect(Effect::RequestFileOpen {
            max_file_bytes: Some(DAG_GRAPH_FILE_RAW_BYTES),
            req: semio_plugin::RequestId(DAG_GRAPH_FILE_OPEN_REQUEST),
            accept: graph_file_accept(),
            read_as: Some("dataUrl".into()),
            import_action: "importGraph".into(),
            multiple: false,
            args: None,
        }))
    }
}
//#endregion 🔖️ImportGraphRequest

//#region 🔖️ImportGraph
pub mod import_graph {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "import-graph")]
    pub struct ImportGraph {
        pub name: String,
        pub payload: String,
    }

    pub fn handle(payload: &ImportGraph, doc: &ArtifactView<'_, DagSnapshot>, _cfg: &ConfigView<'_, DagConfig>) -> Result<Emit<DagMutation, DagConfigMutation>, Fault> {
        handle_in_view(payload, doc, None)
    }

    /// 📥️ Replaces the graph with the file's graph in one edit of the `content` child.
    pub fn handle_in_view(payload: &ImportGraph, doc: &ArtifactView<'_, DagSnapshot>, view: Option<&ViewModel>) -> Result<Emit<DagMutation, DagConfigMutation>, Fault> {
        let format = GraphFormat::of_file_name(&payload.name).ok_or_else(|| fault("dag.exchange.format", format!("{:?} is not an importable graph file", payload.name)))?;
        let imported = import(&opened_file_bytes(&payload.payload)?, format).map_err(|error| fault("dag.exchange.unreadable", error))?;
        let (document, mut notices) = from_exchange(&imported.exchange).map_err(|error| fault("dag.exchange.unreadable", error))?;
        notices.splice(0..0, imported.notices);
        let mut emit = crate::dag_child_emit(doc.snapshot, replace_content(&crate::dag_scene(doc)?, &document.scene));
        emit.effects.extend(notice_effect(&notices, view));
        Ok(emit)
    }
}
//#endregion 🔖️ImportGraph
