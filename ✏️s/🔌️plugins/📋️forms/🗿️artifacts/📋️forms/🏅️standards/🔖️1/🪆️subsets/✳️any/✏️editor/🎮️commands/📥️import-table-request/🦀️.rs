//! 📥️ Ask the host for a table or form file; it answers with `importTableFile`.
use crate::forms_config::{FormsConfig, FormsConfigMutation};
use crate::{op::FormMutation, FormsSnapshot};
use semio_plugin::{ArtifactView, ConfigView, Effect, Emit, Fault};

/// 📦️ The file-open request id the shell echoes back on `importTableFile`.
pub const FORMS_TABLE_FILE_OPEN_REQUEST: u64 = 1_401;
/// 📁️ What the file picker and a drop accept.
pub const FORMS_TABLE_EXTENSIONS: [&str; 5] = [".csv", ".tsv", ".xlsx", ".json", ".zip"];
/// 📏️ The largest file the picker or a drop hands over.
pub const FORMS_TABLE_FILE_RAW_BYTES: u32 = 2 * 1024 * 1024;
/// 🧮️ The largest payload string: the raw ceiling as a base64 data url.
pub const FORMS_TABLE_FILE_BYTES: usize = (FORMS_TABLE_FILE_RAW_BYTES as usize).div_ceil(3) * 4 + 256;

#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "import-table-request")]
pub struct ImportTableRequest {}

pub fn handle(_payload: &ImportTableRequest, _doc: &ArtifactView<'_, FormsSnapshot>, _cfg: &ConfigView<'_, FormsConfig>) -> Result<Emit<FormMutation, FormsConfigMutation>, Fault> {
    Ok(Emit::effect(Effect::RequestFileOpen {
        max_file_bytes: Some(FORMS_TABLE_FILE_RAW_BYTES),
        req: semio_plugin::RequestId(FORMS_TABLE_FILE_OPEN_REQUEST),
        accept: FORMS_TABLE_EXTENSIONS.join(","),
        read_as: Some("dataUrl".into()),
        import_action: "importTableFile".into(),
        multiple: false,
        args: None,
    }))
}
