//! 🗃️ Layout play app commands command — `import-document-request`: asks the shell for a file to open.

use crate::config::{LayoutConfig, LayoutConfigMutation};
use crate::import_document::DOCUMENT_FORMATS;
use crate::import_file::MAX_FILE_BYTES;
use semio_framework::kernel::Effect;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, RequestId};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_mutations::LayoutMutation;

/// 🎫️ The request the opened file answers.
pub const DOCUMENT_FILE_OPEN_REQUEST: u64 = 1_401;

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "import-document-request")]
pub struct ImportDocumentRequest {}

pub fn handle(_command: &ImportDocumentRequest, _doc: &ArtifactView<'_, LayoutSnapshot>, _cfg: &ConfigView<'_, LayoutConfig>) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> {
    let accept = DOCUMENT_FORMATS.iter().map(|(extension, _)| format!(".{extension}")).collect::<Vec<_>>().join(",");
    Ok(Emit::effect(Effect::RequestFileOpen { max_file_bytes: Some(MAX_FILE_BYTES), req: RequestId(DOCUMENT_FILE_OPEN_REQUEST), accept, read_as: Some("dataUrl".into()), import_action: "importDocument".into(), multiple: false, args: None }))
}
