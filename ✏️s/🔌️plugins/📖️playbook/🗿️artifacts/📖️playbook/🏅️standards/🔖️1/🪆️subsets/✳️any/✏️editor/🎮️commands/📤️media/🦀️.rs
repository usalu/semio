//! 📤️ Playbook play app commands — files in and out: `exportDocument` answers a `DownloadMediaExport`, `loadDocumentRequest` a
//! `RequestFileOpen` the shell answers with `importDocumentFile`, which loads the file as one undoable edit (the title on the
//! parent lane, the steps on the `flow` child's). The formats live in `🚪️io/🔀️exchange`; every loss is shown as a notice.

use crate::editor::playbook::config::{PlaybookConfig, PlaybookConfigMutation};
use crate::schema::mutations::{change_title_operation, PlaybookMutation};
use crate::standards::v1::subsets::any::io::exchange::{export_file, import_file, PlaybookFileFormat, PlaybookNotice};
use crate::{playbook_chain_leaves, playbook_composed_spec, playbook_flow_content, playbook_flow_emit, playbook_sequence_edge, playbook_step_node, playbook_step_order, steps_from_flow_content, PlaybookSnapshot, PlaybookStep};
use semio_framework::kernel::Effect;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, FaultCode, FaultOrigin};
use semio_s_artifact_stdio_semio_flow::schema::mutations::{insert_edge, insert_node, remove_node, SemioFlowMutation};
use semio_s_artifact_stdio_semio_flow::schema::snapshot::SemioFlowSnapshot;

/// 📦️ The file-open request id the shell echoes back on `importDocumentFile`.
pub const PLAYBOOK_FILE_OPEN_REQUEST: u64 = 1_303;
/// 📏️ The largest file the picker or a drop hands over.
pub const PLAYBOOK_FILE_RAW_BYTES: u32 = 4 * 1024 * 1024;
/// 🧮️ The largest payload string: the raw ceiling as a base64 data url.
pub const PLAYBOOK_FILE_BYTES: usize = (PLAYBOOK_FILE_RAW_BYTES as usize).div_ceil(3) * 4 + 256;
/// 📁️ What the picker and a drop accept.
pub const PLAYBOOK_FILE_EXTENSIONS: [&str; 5] = [".docx", ".html", ".json", ".md", ".txt"];

fn notify(notices: &[PlaybookNotice]) -> Option<Effect> {
    (!notices.is_empty()).then(|| Effect::Notify { message: notices.iter().map(|notice| format!("{} / {}", notice.english, notice.german)).collect::<Vec<_>>().join("\n") })
}

fn refusal(code: &'static str, english: &str, german: &str, detail: &str) -> Fault {
    Fault::new(FaultOrigin::App, FaultCode::new(code), format!("{english} / {german}: {detail}"))
}

/// 📥️ The file the shell opened — raw text, or a `data:…;base64,…` url — as bytes.
pub fn opened_file_bytes(payload: &str) -> Result<Vec<u8>, String> {
    let Some(rest) = payload.strip_prefix("data:") else { return Ok(payload.as_bytes().to_vec()) };
    let (header, body) = rest.split_once(',').ok_or_else(|| "data url without a payload".to_string())?;
    if header.ends_with(";base64") {
        base64_codec::base64_standard_decode(body.trim().as_bytes()).map_err(|error| error.to_string())
    } else {
        Ok(body.as_bytes().to_vec())
    }
}

/// 🧬️ The child leaves that make `content` hold exactly `steps`; content already equal yields none.
pub fn replace_step_leaves(content: &SemioFlowSnapshot, steps: &[PlaybookStep]) -> Vec<SemioFlowMutation> {
    if steps_from_flow_content(content).is_ok_and(|current| current == steps) {
        return Vec::new();
    }
    let mut leaves = playbook_chain_leaves(content, &[]);
    leaves.extend(playbook_step_order(content).into_iter().map(|id| SemioFlowMutation::RemoveNode(remove_node::RemoveNode { id: id.into() })));
    leaves.extend(steps.iter().enumerate().map(|(index, step)| SemioFlowMutation::InsertNode(insert_node::InsertNode::new(playbook_step_node(step, index)))));
    leaves.extend(steps.windows(2).map(|pair| SemioFlowMutation::InsertEdge(insert_edge::InsertEdge::new(playbook_sequence_edge(&pair[0].id, &pair[1].id)))));
    leaves
}

//#region 🔖️ExportDocument
pub mod export_document {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "export-document")]
    pub struct ExportDocument {
        pub format: String,
    }

    pub fn handle(payload: &ExportDocument, doc: &ArtifactView<'_, PlaybookSnapshot>, _cfg: &ConfigView<'_, PlaybookConfig>) -> Result<Emit<PlaybookMutation, PlaybookConfigMutation>, Fault> {
        let failed = |detail: &str| refusal("playbook.media.export", "The playbook could not be exported", "Das Playbook konnte nicht exportiert werden", detail);
        let format = PlaybookFileFormat::from_extension(&payload.format).ok_or_else(|| failed(&payload.format))?;
        let spec = playbook_composed_spec(doc.snapshot, &doc.children)?;
        let file = export_file(&spec, format).map_err(|error| failed(&error.to_string()))?;
        let (data, encoding) = match String::from_utf8(file.bytes) {
            Ok(text) => (text, None),
            Err(error) => (base64_codec::base64_standard_encode(error.as_bytes()), Some("base64".to_string())),
        };
        let mut effects = vec![Effect::DownloadMediaExport { filename: file.name, mime_type: file.media_type.to_string(), data, encoding }];
        effects.extend(notify(&file.notices));
        Ok(Emit { effects, ..Default::default() })
    }
}
//#endregion 🔖️ExportDocument

//#region 🔖️LoadDocumentRequest
pub mod load_document_request {
    use super::*;

    #[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "load-document-request")]
    pub struct LoadDocumentRequest {}

    pub fn handle(_payload: &LoadDocumentRequest, _doc: &ArtifactView<'_, PlaybookSnapshot>, _cfg: &ConfigView<'_, PlaybookConfig>) -> Result<Emit<PlaybookMutation, PlaybookConfigMutation>, Fault> {
        Ok(Emit::effect(Effect::RequestFileOpen {
            max_file_bytes: Some(PLAYBOOK_FILE_RAW_BYTES),
            req: semio_plugin::RequestId(PLAYBOOK_FILE_OPEN_REQUEST),
            accept: PLAYBOOK_FILE_EXTENSIONS.join(","),
            read_as: Some("dataUrl".into()),
            import_action: "importDocumentFile".into(),
            multiple: false,
            args: None,
        }))
    }
}
//#endregion 🔖️LoadDocumentRequest

//#region 🔖️ImportDocumentFile
pub mod import_document_file {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "import-document-file")]
    pub struct ImportDocumentFile {
        pub name: String,
        pub payload: String,
    }

    /// 📥️ Replaces the title and the steps with the file's as one edit; the playbook keeps its own identity.
    pub fn handle(payload: &ImportDocumentFile, doc: &ArtifactView<'_, PlaybookSnapshot>, _cfg: &ConfigView<'_, PlaybookConfig>) -> Result<Emit<PlaybookMutation, PlaybookConfigMutation>, Fault> {
        let failed = |detail: &str| refusal("playbook.media.import", "The file could not be imported", "Die Datei konnte nicht importiert werden", detail);
        let bytes = opened_file_bytes(&payload.payload).map_err(|error| failed(&error))?;
        let imported = import_file(&payload.name, &bytes).map_err(|error| failed(&error.to_string()))?;
        let content = playbook_flow_content(doc.snapshot, &doc.children)?;
        let leaves = replace_step_leaves(&content, &imported.spec.steps);
        let mut emit: Emit<PlaybookMutation, PlaybookConfigMutation> = Emit::default();
        if imported.spec.title != doc.snapshot.title {
            emit.artifact_mutations.push(change_title_operation(imported.spec.title.clone()));
        }
        if !leaves.is_empty() {
            emit.child_preparations.push_back(playbook_flow_emit(doc.snapshot, leaves));
        }
        emit.effects.extend(notify(&imported.notices));
        emit.ui_scope = semio_framework::kernel::UiDirtyScope::Full;
        Ok(emit)
    }
}
//#endregion 🔖️ImportDocumentFile

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
