//! 🧩️ Closely related Jack editor components.

pub mod load_document_json {
//! 🗺️ 🗺️ Trinity Jack app command — `load-document-json`.

use crate::standards::v1::subsets::any::schema::mutations::TrinityGraphMutation;
use crate::standards::v1::subsets::any::schema::snapshot::JackSnapshot;
use semio_plugin::{Emit, NoConfigMutation};

pub fn load_document_json(json: &str) -> Emit<TrinityGraphMutation, NoConfigMutation> {
    match JackSnapshot::from_json(json) {
        Ok(next) => Emit { effects: vec![crate::editor::jack::reset_document_effect(&next)], ..Default::default() },
        Err(_) => Emit::default(),
    }
}

}

pub mod set_active_example {
//! 🔎️ 🔎️ Trinity Jack app command — `set-active-example`.

use crate::standards::v1::subsets::any::schema::mutations::TrinityGraphMutation;
use crate::standards::v1::subsets::any::schema::snapshot::JackSnapshot;
use semio_plugin::{Emit, NoConfigMutation};
use pack::snapshot::ArtifactDsl;

pub fn preset_query(preset_id: &str) -> &'static str {
    match preset_id {
        "branch-chain" => "MATCH (a:Piece)-[r:Connection]->(b:Piece) RETURN a, r, b",
        _ => crate::standards::v1::subsets::any::schema::graph::TRINITY_JACK_DEFAULT_QUERY,
    }
}

/// 🎬️ The authored composition supplies each explicit example with its original selected child; the empty id `""` is the blank graph document.
pub fn set_active_example<C:crate::standards::v1::subsets::any::schema::composition::JackComposition>(example_id:&str)->Emit<TrinityGraphMutation,NoConfigMutation>{
 match Some(example_id).filter(|id|!id.is_empty()).map_or_else(||Some(C::initial_viewer_snapshot()),C::example_snapshot){Some(mut next)=>{next.query=preset_query(example_id).into();Emit{effects:vec![crate::editor::jack::reset_document_effect(&next)],..Default::default()}},None=>Emit::default()}
}

}

pub mod graph_files {
//! 📤️ Jack app commands: graph files in and out. `exportGraph` answers a `DownloadMediaExport`, `importGraphRequest` a
//! `RequestFileOpen` the shell answers with `importGraph`, which replaces the document content as one undoable edit.

use crate::standards::v1::subsets::any::io::exchange::{export_document, export_file_name, from_exchange, GraphError, GraphFormat, JackDocument, Language, Notice, JACK_EXCHANGE_KIND};
use crate::standards::v1::subsets::any::schema::composition::{jack_scene_from_children, JackComposition};
use crate::standards::v1::subsets::any::schema::graph::{GraphEffect, JACK_QUERY_MAXIMUM_BYTES};
use crate::standards::v1::subsets::any::schema::mutations::{clear_deleted_root, set_query, set_root, TrinityGraphMutation};
use crate::standards::v1::subsets::any::schema::snapshot::JackSnapshot;
use semio_plugin::app::ChildContentView;
use semio_plugin::{Effect, Emit, Fault, FaultCode, FaultOrigin, NoConfigMutation, NoDraftMutation, ViewModel};

/// 📦️ The file-open request id the shell echoes back on `importGraph`.
pub const JACK_GRAPH_FILE_OPEN_REQUEST: u64 = 1_501;
/// 📏️ The largest graph file the picker or a drop hands over.
pub const JACK_GRAPH_FILE_RAW_BYTES: u32 = 2 * 1024 * 1024;
/// 🧮️ The largest payload string: the raw ceiling as a base64 data url.
pub const JACK_GRAPH_FILE_BYTES: usize = (JACK_GRAPH_FILE_RAW_BYTES as usize).div_ceil(3) * 4 + 256;
/// 🏷️ The longest file name `importGraph` takes.
pub const JACK_GRAPH_FILE_NAME_BYTES: usize = 1_024;

/// 📁️ What the file picker and a drop accept for an import.
pub fn graph_file_extensions() -> [String; GraphFormat::IMPORT_EXTENSIONS.len()] {
    GraphFormat::IMPORT_EXTENSIONS.map(|extension| format!(".{extension}"))
}

fn fault(code: &'static str, message: impl std::fmt::Display) -> Fault {
    Fault::new(FaultOrigin::App, FaultCode::new(code), message.to_string())
}

fn unreadable(error: GraphError) -> Fault {
    fault("jack.exchange.unreadable", error)
}

/// 📣️ One notification text naming every notice in the viewer's language; a run without a view carries every language.
pub fn notice_message(notices: &[Notice], view: Option<&ViewModel>) -> Option<String> {
    let languages = match view.map(|view| view.locale) {
        Some(semio_ui_locale::Locale::De) => vec![Language::De],
        Some(_) => vec![Language::En],
        None => vec![Language::En, Language::De],
    };
    (!notices.is_empty()).then(|| languages.into_iter().flat_map(|language| notices.iter().map(move |notice| notice.message(language).to_string())).collect::<Vec<_>>().join(" "))
}

fn document_of<C: JackComposition>(snapshot: &JackSnapshot, children: &ChildContentView) -> Result<JackDocument, Fault> {
    let scene = jack_scene_from_children::<C>(snapshot, children)?;
    Ok(JackDocument { snapshot: snapshot.clone(), nodes: scene.nodes, edges: scene.edges })
}

/// 📤️ The download, and the notice of what the format does not hold.
pub fn export_graph<C: JackComposition>(format: &str, snapshot: &JackSnapshot, children: &ChildContentView, view: Option<&ViewModel>) -> Result<Emit<TrinityGraphMutation, NoConfigMutation, NoDraftMutation>, Fault> {
    let format = GraphFormat::from_id(format).ok_or_else(|| fault("jack.exchange.format", format!("unknown graph format {format:?}")))?;
    let exported = export_document(&document_of::<C>(snapshot, children)?, format).map_err(|error| fault("jack.exchange.unwritable", error))?;
    let (data, encoding) = match String::from_utf8(exported.bytes) {
        Ok(text) if format.is_text() => (text, None),
        Ok(text) => (base64_codec::base64_standard_encode(text.as_bytes()), Some("base64".to_string())),
        Err(error) => (base64_codec::base64_standard_encode(error.as_bytes()), Some("base64".to_string())),
    };
    let mut emit: Emit<TrinityGraphMutation, NoConfigMutation, NoDraftMutation> = Emit::effect(Effect::DownloadMediaExport { filename: export_file_name(snapshot, format), mime_type: format.media_type().to_string(), data, encoding });
    emit.effects.extend(notice_message(&exported.notices, view).map(|message| Effect::Notify { message }));
    Ok(emit)
}

/// 📂️ Asks the shell for one graph file.
pub fn import_graph_request() -> Emit<TrinityGraphMutation, NoConfigMutation, NoDraftMutation> {
    Emit::effect(Effect::RequestFileOpen {
        max_file_bytes: Some(JACK_GRAPH_FILE_RAW_BYTES),
        req: semio_plugin::RequestId(JACK_GRAPH_FILE_OPEN_REQUEST),
        accept: graph_file_extensions().join(","),
        read_as: Some("dataUrl".into()),
        import_action: "importGraph".into(),
        multiple: false,
        args: None,
    })
}

/// 📥️ The file the shell opened, raw text or a `data:…;base64,…` url, as bytes.
fn opened_file_bytes(payload: &str) -> Result<Vec<u8>, Fault> {
    let Some(rest) = payload.strip_prefix("data:") else { return Ok(payload.as_bytes().to_vec()) };
    let (header, body) = rest.split_once(',').ok_or_else(|| fault("jack.exchange.unreadable", "data url without a payload"))?;
    if header.ends_with(";base64") {
        base64_codec::base64_standard_decode(body.trim().as_bytes()).map_err(|error| fault("jack.exchange.unreadable", error))
    } else {
        Ok(body.as_bytes().to_vec())
    }
}

/// 🧾️ One import as the edit it becomes: content effects, parent leaves and the notice of what was not applied.
pub struct JackGraphImport {
    pub effects: Vec<GraphEffect>,
    pub mutations: Vec<TrinityGraphMutation>,
    pub notice: Option<String>,
}

/// 📥️ Replaces the content with the file's graph; a Jack file also sets its query and root. Name, manifest and camera
/// have no mutation, so a Jack file that carries other ones is named in the notice.
pub fn import_graph<C: JackComposition>(name: &str, payload: &str, snapshot: &JackSnapshot, children: &ChildContentView, view: Option<&ViewModel>) -> Result<JackGraphImport, Fault> {
    let format = GraphFormat::of_file_name(name).ok_or_else(|| fault("jack.exchange.format", format!("{name:?} is not an importable graph file")))?;
    let read = semio_s_artifact_stdio_exchange_graph::import(&opened_file_bytes(payload)?, format).map_err(unreadable)?;
    let imported = from_exchange(&read.exchange).map_err(unreadable)?;
    let mut notices = read.notices;
    notices.extend(imported.notices);
    let next = imported.document;
    let current = document_of::<C>(snapshot, children)?;
    let mut effects = Vec::new();
    if current.nodes != next.nodes || current.edges != next.edges {
        effects.extend(current.edges.into_iter().map(|edge| GraphEffect::DeleteEdge(edge.id)));
        effects.extend(current.nodes.into_iter().map(|node| GraphEffect::DeleteNode(node.id)));
        effects.extend(next.nodes.into_iter().map(GraphEffect::CreateNode));
        effects.extend(next.edges.into_iter().map(GraphEffect::CreateEdge));
    }
    let mut mutations = Vec::new();
    if read.exchange.kind == JACK_EXCHANGE_KIND {
        let file = next.snapshot;
        if file.root_node_id != snapshot.root_node_id {
            mutations.push(set_root(file.root_node_id));
        }
        if file.query != snapshot.query {
            if file.query.len() <= JACK_QUERY_MAXIMUM_BYTES {
                mutations.push(set_query(file.query));
            } else {
                notices.push(Notice::new("jack.query-kept", "The file's query is too long; the query of this document stays.", "Die Abfrage der Datei ist zu lang; die Abfrage dieses Dokuments bleibt."));
            }
        }
        if file.name != snapshot.name {
            notices.push(Notice::new("jack.name-kept", "The name of this document stays as it is.", "Der Name dieses Dokuments bleibt unverändert."));
        }
        if file.manifest_id != snapshot.manifest_id {
            notices.push(Notice::new("jack.manifest-kept", "The manifest of this document stays as it is.", "Das Manifest dieses Dokuments bleibt unverändert."));
        }
        if file.camera != snapshot.camera {
            notices.push(Notice::new("jack.camera-kept", "The camera of this document stays as it is.", "Die Kamera dieses Dokuments bleibt unverändert."));
        }
    } else {
        mutations.extend(clear_deleted_root(snapshot, &effects));
    }
    Ok(JackGraphImport { effects, mutations, notice: notice_message(&notices, view) })
}

}

