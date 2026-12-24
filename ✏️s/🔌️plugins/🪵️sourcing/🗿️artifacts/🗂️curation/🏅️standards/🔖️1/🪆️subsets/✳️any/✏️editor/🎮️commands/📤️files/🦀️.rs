//! 📤️ Curation files in and out: `exportCurationFile` answers a `DownloadMediaExport`, `openCurationFile` a `RequestFileOpen` the shell answers with
//! `importCurationFile` — the action a dropped file takes too. An import is one undoable edit merged by object id; what a file could not carry over is told to the user.

use crate::standards::v1::subsets::any::io::exchange::{export_file, import_extensions, read_file};
use crate::standards::v1::subsets::any::io::tables::{plan_import, TableIssue};
use crate::standards::v1::subsets::any::schema::mutations::SourcingMutation;
use crate::editor::sourcing::config::{SourcingCurationConfig, SourcingCurationConfigMutation};
use crate::CurationSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Effect, Emit, Fault, FaultCode, FaultOrigin, Locale};
use semio_framework_value_derive::{FromValue, ToValue};

/// 🪪️ The file-open request id of this app's picker.
pub const CURATION_FILE_OPEN_REQUEST: u64 = 1_731;
/// 📏️ The largest file the picker or a drop hands over.
pub const CURATION_FILE_RAW_BYTES: u32 = 2 * 1024 * 1024;
/// 🧮️ The largest payload string: the raw ceiling as a base64 data url.
pub const CURATION_FILE_BYTES: usize = (CURATION_FILE_RAW_BYTES as usize).div_ceil(3) * 4 + 256;
/// 🗣️ The most problems one notice names; the rest is counted.
pub const CURATION_NOTICE_PROBLEMS: usize = 8;
/// 🚫️ The fault of a file that cannot be read.
pub const FILE_UNREADABLE: &str = "sourcing.file.unreadable";
/// 🚫️ The fault of an export format the curation does not write.
pub const FILE_UNSUPPORTED: &str = "sourcing.file.unsupported";

type CurationEmit = Emit<SourcingMutation, SourcingCurationConfigMutation>;

fn fault(code: &'static str, detail: impl std::fmt::Display) -> Fault {
    Fault::new(FaultOrigin::App, FaultCode::new(code), detail.to_string())
}

/// 📥️ The file the shell opened — a `data:…;base64,…` url, or plain text — as bytes.
pub fn opened_file_bytes(payload: &str) -> Result<Vec<u8>, Fault> {
    let Some(rest) = payload.strip_prefix("data:") else { return Ok(payload.as_bytes().to_vec()) };
    let (header, body) = rest.split_once(',').ok_or_else(|| fault(FILE_UNREADABLE, "data url without a payload"))?;
    if header.ends_with(";base64") {
        base64_codec::base64_standard_decode(body.trim().as_bytes()).map_err(|error| fault(FILE_UNREADABLE, error))
    } else {
        Ok(body.as_bytes().to_vec())
    }
}

/// 🗣️ `summary` followed by the problems, as one notice.
pub fn notice(summary: String, issues: &[TableIssue], locale: Locale) -> Effect {
    let mut lines = vec![summary];
    lines.extend(issues.iter().take(CURATION_NOTICE_PROBLEMS).map(|issue| issue.text(locale)));
    let rest = issues.len().saturating_sub(CURATION_NOTICE_PROBLEMS);
    if rest > 0 {
        lines.push(match locale {
            Locale::En => format!("and {rest} more"),
            Locale::De => format!("und {rest} weitere"),
        });
    }
    Effect::Notify { message: lines.join("\n") }
}

//#region 🔖️ExportCurationFile
pub mod export_curation_file {
    use super::*;

    #[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "export-curation-file")]
    pub struct ExportCurationFile {
        pub format: String,
    }

    /// 📤️ The download, with a notice in `locale` when the format holds less than the curation.
    pub fn run(payload: &ExportCurationFile, doc: &ArtifactView<'_, CurationSnapshot>, locale: Option<Locale>) -> Result<CurationEmit, Fault> {
        let file = export_file(doc.snapshot, payload.format.trim()).map_err(|error| fault(FILE_UNSUPPORTED, error))?;
        let notice = locale.filter(|_| !file.issues.is_empty()).map(|locale| {
            let summary = match locale {
                Locale::En => format!("Exported {} without everything:", file.name),
                Locale::De => format!("{} ohne alles exportiert:", file.name),
            };
            super::notice(summary, &file.issues, locale)
        });
        let (data, encoding) = match String::from_utf8(file.bytes) {
            Ok(text) => (text, None),
            Err(error) => (base64_codec::base64_standard_encode(error.as_bytes()), Some("base64".to_string())),
        };
        let download = Effect::DownloadMediaExport { filename: file.name, mime_type: file.mime.to_string(), data, encoding };
        Ok(Emit { effects: std::iter::once(download).chain(notice).collect(), ..Default::default() })
    }

    pub fn handle(payload: &ExportCurationFile, doc: &ArtifactView<'_, CurationSnapshot>, _cfg: &ConfigView<'_, SourcingCurationConfig>) -> Result<CurationEmit, Fault> {
        run(payload, doc, None)
    }
}
//#endregion 🔖️ExportCurationFile

//#region 🔖️OpenCurationFile
pub mod open_curation_file {
    use super::*;

    #[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "open-curation-file")]
    pub struct OpenCurationFile {}

    pub fn handle(_payload: &OpenCurationFile, _doc: &ArtifactView<'_, CurationSnapshot>, _cfg: &ConfigView<'_, SourcingCurationConfig>) -> Result<CurationEmit, Fault> {
        Ok(Emit::effect(Effect::RequestFileOpen {
            max_file_bytes: Some(CURATION_FILE_RAW_BYTES),
            req: semio_plugin::RequestId(CURATION_FILE_OPEN_REQUEST),
            accept: import_extensions().join(","),
            read_as: Some("dataUrl".into()),
            import_action: "importCurationFile".into(),
            multiple: false,
            args: None,
        }))
    }
}
//#endregion 🔖️OpenCurationFile

//#region 🔖️ImportCurationFile
pub mod import_curation_file {
    use super::*;
    use crate::editor::sourcing::commands::curation_set_count::mutation_for;

    #[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "import-curation-file")]
    pub struct ImportCurationFile {
        pub name: String,
        pub payload: String,
    }

    /// 📥️ Merges the file into the curation as one edit and, in `locale`, says how much changed and what was left behind.
    pub fn run(payload: &ImportCurationFile, doc: &ArtifactView<'_, CurationSnapshot>, locale: Option<Locale>) -> Result<CurationEmit, Fault> {
        let tables = read_file(&payload.name, &opened_file_bytes(&payload.payload)?).map_err(|error| fault(FILE_UNREADABLE, error))?;
        let (decisions, issues) = plan_import(doc.snapshot, &tables);
        let artifact_mutations: Vec<SourcingMutation> = decisions.into_iter().filter_map(mutation_for).collect();
        let effects = locale.map(|locale| {
            let changed = artifact_mutations.len();
            let summary = match locale {
                Locale::En => format!("{}: {changed} curated entries changed", payload.name),
                Locale::De => format!("{}: {changed} kuratierte Einträge geändert", payload.name),
            };
            notice(summary, &issues, locale)
        });
        Ok(Emit { artifact_mutations, effects: effects.into_iter().collect(), ..Default::default() })
    }

    pub fn handle(payload: &ImportCurationFile, doc: &ArtifactView<'_, CurationSnapshot>, _cfg: &ConfigView<'_, SourcingCurationConfig>) -> Result<CurationEmit, Fault> {
        run(payload, doc, None)
    }
}
//#endregion 🔖️ImportCurationFile
