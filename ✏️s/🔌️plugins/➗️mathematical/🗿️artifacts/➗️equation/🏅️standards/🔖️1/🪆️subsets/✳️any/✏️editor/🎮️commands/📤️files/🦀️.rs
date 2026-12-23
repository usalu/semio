//! 📤️ Equation editor commands — files in and out: `exportDocument` answers a `DownloadMediaExport`, `loadDocumentRequest` a
//! `RequestFileOpen` the shell answers with `importDocumentFile`, which imports the file as one undoable edit. The formats live
//! in `🚪️io`; every loss is named in a notice.

use crate::editor::equation::{EQUATION_MAX_EDGES, EQUATION_MAX_NODES, EQUATION_MAX_POINTS, EQUATION_MAX_TEXT_BYTES};
use crate::op::EquationMutation;
use crate::standards::v1::subsets::equation::schema::mutations::change_expression::ChangeExpression;
use crate::EquationSnapshot;
use semio_framework::kernel::Effect;
use semio_framework_value_derive::{FromValue as FromValueDerive, ToValue as ToValueDerive};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation, ViewModel};
use semio_s_artifact_mathematical_equation_io::exchange::{self, expression::Term, ExportedFile, Format, Loss};
use semio_s_artifact_mathematical_equation_snapshot::equation_carrier_snapshot;

/// 📦️ The file-open request id the shell echoes back on `importDocumentFile`.
pub const EQUATION_FILE_OPEN_REQUEST: u64 = 1_402;
/// 📏️ The largest file the picker or a drop hands over.
pub const EQUATION_FILE_RAW_BYTES: u32 = 1024 * 1024;
/// 🧮️ The largest payload string: the raw ceiling as a base64 data url.
pub const EQUATION_FILE_BYTES: usize = (EQUATION_FILE_RAW_BYTES as usize).div_ceil(3) * 4 + 256;
/// 📎️ The file extensions an equation is imported from.
pub const EQUATION_IMPORT_EXTENSIONS: [&str; 11] = [".md", ".markdown", ".docx", ".html", ".htm", ".txt", ".tex", ".mml", ".xml", ".json", ".csv"];

/// 📥️ The file the shell opened — raw text, or a `data:…;base64,…` url — as bytes.
pub fn opened_file_bytes(payload: &str) -> Result<Vec<u8>, Fault> {
    let Some(rest) = payload.strip_prefix("data:") else { return Ok(payload.as_bytes().to_vec()) };
    let (header, body) = rest.split_once(',').ok_or_else(|| Fault::from("equation import: data url without a payload"))?;
    if header.ends_with(";base64") {
        base64_codec::base64_standard_decode(body.trim().as_bytes()).map_err(|error| Fault::from(format!("equation import: {error}")))
    } else {
        Ok(body.as_bytes().to_vec())
    }
}

/// 📤️ The download of one exported file: text stays text, everything else travels as base64.
pub fn download_effect(file: ExportedFile) -> Effect {
    let (data, encoding) = match String::from_utf8(file.bytes) {
        Ok(text) => (text, None),
        Err(error) => (base64_codec::base64_standard_encode(error.as_bytes()), Some("base64".to_string())),
    };
    Effect::DownloadMediaExport { filename: file.name, mime_type: file.media_type.to_string(), data, encoding }
}

/// 📣️ The notice naming what a conversion could not hold; a headless run has no presentation context.
pub fn loss_notice(name: &str, losses: &[Loss], view: Option<&ViewModel>) -> Option<Effect> {
    let view = view.filter(|_| !losses.is_empty())?;
    let list = losses.iter().map(|loss| semio_plugin::surface_name(view.locale, &loss.english, &loss.german)).collect::<Vec<_>>().join(" ");
    Some(Effect::Notify { message: format!("{name}: {list}") })
}

/// 📥️ The edit that imports `name` — the concrete kinds of every part the file holds — and what it left out.
pub fn import_mutations(snapshot: &EquationSnapshot, name: &str, bytes: &[u8]) -> Result<(Vec<EquationMutation>, Vec<Loss>), Fault> {
    let held = exchange::import_file(name, bytes).map_err(|error| Fault::from(format!("equation import: {error}")))?;
    let mut mutations = Vec::new();
    if let Some(graph) = &held.graph {
        let texts = graph.nodes.iter().flat_map(|node| [&node.id, &node.label]).chain(graph.edges.iter().flat_map(|edge| [&edge.id, &edge.source, &edge.target])).chain([&graph.algorithm]).chain(&graph.algorithm_seed);
        if graph.nodes.len() > EQUATION_MAX_NODES || graph.edges.len() > EQUATION_MAX_EDGES || texts.into_iter().any(|text| text.len() > EQUATION_MAX_TEXT_BYTES) {
            return Err(Fault::from("equation import: the graph is larger than an equation holds"));
        }
        mutations.extend(super::edit_equation::equation_graph_edit_leaves(&snapshot.graph, graph));
    }
    if let Some(geometry) = &held.geometry {
        if geometry.points.len() > EQUATION_MAX_POINTS {
            return Err(Fault::from("equation import: more points than an equation holds"));
        }
        mutations.extend(super::edit_equation::equation_point_edit_leaves(&snapshot.geometry.points, &geometry.points));
    }
    if let Some(expression) = &held.expression {
        let read = Term::from_node(&expression.expr).map_err(|error| Fault::from(format!("equation import: {error}")))?;
        if Term::from_node(&snapshot.equation.expr).ok().as_ref() != Some(&read) {
            let root = snapshot.equation.expr.label.0;
            let next = if expression.expr.label.0 == root { expression.clone() } else { read.to_snapshot_rooted(root, snapshot.equation.next_label) };
            mutations.push(EquationMutation::ChangeExpression(ChangeExpression { expression: next.expr.kind, next_label: next.next_label }));
        }
    }
    Ok((mutations, held.losses))
}

//#region 🔖️ExportDocument
pub mod export_document {
    use super::*;

    #[derive(Clone, Debug, Default, PartialEq, ToValueDerive, FromValueDerive, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "export-document")]
    pub struct ExportDocument {
        pub format: String,
    }

    pub fn handle(payload: &ExportDocument, doc: &ArtifactView<'_, EquationSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<EquationMutation, NoConfigMutation>, Fault> {
        handle_in_view(payload, doc.snapshot, None)
    }

    /// 📤️ The download, and in a window the notice of what the format does not hold.
    pub fn handle_in_view(payload: &ExportDocument, snapshot: &EquationSnapshot, view: Option<&ViewModel>) -> Result<Emit<EquationMutation, NoConfigMutation>, Fault> {
        let format = Format::from_extension(payload.format.trim()).ok_or_else(|| Fault::from(format!("equation export: unknown format '{}'", payload.format)))?;
        let file = exchange::export_file(&equation_carrier_snapshot(snapshot), format).map_err(|error| Fault::from(format!("equation export: {error}")))?;
        let notice = loss_notice(&file.name, &file.losses, view);
        let mut emit = Emit::effect(download_effect(file));
        emit.effects.extend(notice);
        Ok(emit)
    }
}
//#endregion 🔖️ExportDocument

//#region 🔖️LoadDocumentRequest
pub mod load_document_request {
    use super::*;

    #[derive(Clone, Debug, Default, PartialEq, ToValueDerive, FromValueDerive, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "load-document-request")]
    pub struct LoadDocumentRequest {}

    /// 📁️ Opens the host's file picker for a file an equation is read from.
    pub fn effect() -> Effect {
        Effect::RequestFileOpen {
            max_file_bytes: Some(EQUATION_FILE_RAW_BYTES),
            req: semio_plugin::RequestId(EQUATION_FILE_OPEN_REQUEST),
            accept: EQUATION_IMPORT_EXTENSIONS.join(","),
            read_as: Some("dataUrl".into()),
            import_action: "importDocumentFile".into(),
            multiple: false,
            args: None,
        }
    }

    pub fn handle(_payload: &LoadDocumentRequest, _doc: &ArtifactView<'_, EquationSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<EquationMutation, NoConfigMutation>, Fault> {
        Ok(Emit::effect(effect()))
    }
}
//#endregion 🔖️LoadDocumentRequest

//#region 🔖️ImportDocumentFile
pub mod import_document_file {
    use super::*;

    #[derive(Clone, Debug, Default, PartialEq, ToValueDerive, FromValueDerive, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "import-document-file")]
    pub struct ImportDocumentFile {
        pub name: String,
        pub payload: String,
    }

    pub fn handle(payload: &ImportDocumentFile, doc: &ArtifactView<'_, EquationSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<EquationMutation, NoConfigMutation>, Fault> {
        handle_in_view(payload, doc.snapshot, None)
    }

    /// 📥️ The import edit, and in a window the notice of what did not survive it.
    pub fn handle_in_view(payload: &ImportDocumentFile, snapshot: &EquationSnapshot, view: Option<&ViewModel>) -> Result<Emit<EquationMutation, NoConfigMutation>, Fault> {
        let (mutations, losses) = import_mutations(snapshot, &payload.name, &opened_file_bytes(&payload.payload)?)?;
        Ok(Emit { artifact_mutations: mutations, effects: loss_notice(&payload.name, &losses, view).into_iter().collect(), ..Default::default() })
    }
}
//#endregion 🔖️ImportDocumentFile

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
