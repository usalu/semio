//! 📤️ VCS play app commands — files in and out: `exportFile` answers a `DownloadMediaExport`, `importFileRequest` a `RequestFileOpen` the shell answers with
//! `importFile`, which applies the file as the document mutations of one edit. The formats live in `🚪️io`.

use crate::editor::vcs::config::{VcsDemoConfig, VcsDemoConfigMutation};
use crate::editor::vcs::terminology::{vcs_play_labels, VcsPlayLabels};
use crate::{op::VcsDemoMutation, VcsSnapshot};
use semio_framework::kernel::Effect;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, FaultCode, FaultOrigin, ViewModel};
use semio_s_artifact_vcs_vcs_inferences::standards::v1::subsets::any::io::exchange::{export_vcs_file, import_vcs_file, VcsFileError, VCS_FILE_EXTENSIONS};
use semio_s_artifact_vcs_vcs_inferences::standards::v1::subsets::any::io::table::VcsTableIssue;

/// 📦️ The file-open request id the shell echoes back on `importFile`.
pub const VCS_FILE_OPEN_REQUEST: u64 = 1_401;
/// 📏️ The largest file the picker or a drop hands over.
pub const VCS_FILE_RAW_BYTES: u32 = 1024 * 1024;
/// 🧮️ The largest payload string: the raw ceiling as a base64 data url.
pub const VCS_FILE_PAYLOAD_BYTES: usize = (VCS_FILE_RAW_BYTES as usize).div_ceil(3) * 4 + 256;

/// 📁️ The extensions a file picker or a drop takes.
pub fn vcs_file_accept() -> [String; 6] {
    VCS_FILE_EXTENSIONS.map(|extension| format!(".{extension}"))
}

fn file_fault(error: VcsFileError) -> Fault {
    let code = match error {
        VcsFileError::UnknownFormat(_) => "vcs.file.unknown-format",
        VcsFileError::Unreadable(_) => "vcs.file.unreadable",
        VcsFileError::NoKnownColumn => "vcs.file.no-known-column",
    };
    Fault::new(FaultOrigin::App, FaultCode::new(code), error.to_string())
}

fn issue_text(labels: &VcsPlayLabels, issue: &VcsTableIssue) -> String {
    let row = issue.row().map(|row| row.to_string()).unwrap_or_default();
    let (label, value) = match issue {
        VcsTableIssue::UnknownColumn { column } => (&labels.issue_unknown_column, column.as_str()),
        VcsTableIssue::DuplicateColumn { column } => (&labels.issue_duplicate_column, column.as_str()),
        VcsTableIssue::NoValueRow => (&labels.issue_no_value_row, ""),
        VcsTableIssue::IgnoredRow { .. } => (&labels.issue_ignored_row, ""),
        VcsTableIssue::InvalidCounter { value, .. } => (&labels.issue_invalid_counter, value.as_str()),
        VcsTableIssue::FixedSchema { value } => (&labels.issue_fixed_schema, value.as_str()),
        VcsTableIssue::DuplicateTag { tag } => (&labels.issue_duplicate_tag, tag.as_str()),
        VcsTableIssue::SemicolonInTag { tag } => (&labels.issue_semicolon_in_tag, tag.as_str()),
        VcsTableIssue::ControlCharacter { column } => (&labels.issue_control_character, column.as_str()),
    };
    label.fill(&[("row", row.as_str()), ("value", value)]).into_string()
}

/// 📣️ One notice naming every issue in the viewer's language; silent without issues or without a view.
fn issue_notice(view: Option<&ViewModel>, issues: &[VcsTableIssue]) -> Vec<Effect> {
    let Some(view) = view.filter(|_| !issues.is_empty()) else { return Vec::new() };
    let labels = vcs_play_labels(view);
    vec![Effect::Notify { message: issues.iter().map(|issue| issue_text(labels, issue)).collect::<Vec<_>>().join("\n") }]
}

/// 📥️ The mutations turning `current` into `next`; tags are kept up to their first difference and re-added from there, so order survives.
pub fn import_mutations(current: &VcsSnapshot, next: &VcsSnapshot) -> Vec<VcsDemoMutation> {
    use crate::mutations::{add_tag_at, change_counter, change_notes, change_status, remove_tag, rename_vcs};
    let mut mutations = Vec::new();
    if next.title != current.title {
        mutations.push(rename_vcs(next.title.clone()));
    }
    if next.counter != current.counter {
        mutations.push(change_counter(next.counter));
    }
    if next.status != current.status {
        mutations.push(change_status(next.status.clone()));
    }
    if next.notes != current.notes {
        mutations.push(change_notes(next.notes.clone()));
    }
    let kept = current.tags.iter().zip(&next.tags).take_while(|(before, after)| before == after).count();
    mutations.extend(current.tags.iter().skip(kept).map(|tag| remove_tag(tag.clone())));
    mutations.extend(next.tags.iter().enumerate().skip(kept).map(|(index, tag)| add_tag_at(tag.clone(), index as u32)));
    mutations
}

/// 📥️ The file the shell opened — raw text, or a `data:…;base64,…` url — as bytes.
pub fn opened_file_bytes(payload: &str) -> Result<Vec<u8>, Fault> {
    let unreadable = |detail: String| file_fault(VcsFileError::Unreadable(detail));
    let Some(rest) = payload.strip_prefix("data:") else { return Ok(payload.as_bytes().to_vec()) };
    let (header, body) = rest.split_once(',').ok_or_else(|| unreadable("data url without a payload".into()))?;
    if header.ends_with(";base64") {
        base64_codec::base64_standard_decode(body.trim().as_bytes()).map_err(|error| unreadable(error.to_string()))
    } else {
        Ok(body.as_bytes().to_vec())
    }
}

//#region 🔖️ExportFile
pub mod export_file {
    use super::*;

    #[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "export-file")]
    pub struct ExportFile {
        pub format: String,
    }

    /// 📤️ Downloads the document in the chosen format and reports what that format cannot hold.
    pub fn export(payload: &ExportFile, snapshot: &VcsSnapshot, view: Option<&ViewModel>) -> Result<Emit<VcsDemoMutation, VcsDemoConfigMutation>, Fault> {
        let (file, issues) = export_vcs_file(snapshot, &payload.format).map_err(file_fault)?;
        let (data, encoding) = match String::from_utf8(file.bytes) {
            Ok(text) => (text, None),
            Err(error) => (base64_codec::base64_standard_encode(error.as_bytes()), Some("base64".to_string())),
        };
        let mut effects = vec![Effect::DownloadMediaExport { filename: file.name, mime_type: file.mime.to_string(), data, encoding }];
        effects.extend(issue_notice(view, &issues));
        Ok(Emit { effects, ..Default::default() })
    }

    pub fn handle(payload: &ExportFile, doc: &ArtifactView<'_, VcsSnapshot>, _cfg: &ConfigView<'_, VcsDemoConfig>) -> Result<Emit<VcsDemoMutation, VcsDemoConfigMutation>, Fault> {
        export(payload, doc.snapshot, None)
    }
}
//#endregion 🔖️ExportFile

//#region 🔖️ImportFileRequest
pub mod import_file_request {
    use super::*;

    #[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "import-file-request")]
    pub struct ImportFileRequest {}

    pub fn handle(_payload: &ImportFileRequest, _doc: &ArtifactView<'_, VcsSnapshot>, _cfg: &ConfigView<'_, VcsDemoConfig>) -> Result<Emit<VcsDemoMutation, VcsDemoConfigMutation>, Fault> {
        Ok(Emit::effect(Effect::RequestFileOpen {
            max_file_bytes: Some(VCS_FILE_RAW_BYTES),
            req: semio_plugin::RequestId(VCS_FILE_OPEN_REQUEST),
            accept: vcs_file_accept().join(","),
            read_as: Some("dataUrl".into()),
            import_action: "importFile".into(),
            multiple: false,
            args: None,
        }))
    }
}
//#endregion 🔖️ImportFileRequest

//#region 🔖️ImportFile
pub mod import_file {
    use super::*;

    #[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "import-file")]
    pub struct ImportFile {
        pub name: String,
        pub payload: String,
    }

    /// 📥️ Applies the opened file as one edit and reports what could not be used.
    pub fn import(payload: &ImportFile, snapshot: &VcsSnapshot, view: Option<&ViewModel>) -> Result<Emit<VcsDemoMutation, VcsDemoConfigMutation>, Fault> {
        let (next, issues) = import_vcs_file(snapshot, &payload.name, &opened_file_bytes(&payload.payload)?).map_err(file_fault)?;
        Ok(Emit { artifact_mutations: import_mutations(snapshot, &next), effects: issue_notice(view, &issues), ..Default::default() })
    }

    pub fn handle(payload: &ImportFile, doc: &ArtifactView<'_, VcsSnapshot>, _cfg: &ConfigView<'_, VcsDemoConfig>) -> Result<Emit<VcsDemoMutation, VcsDemoConfigMutation>, Fault> {
        import(payload, doc.snapshot, None)
    }
}
//#endregion 🔖️ImportFile
