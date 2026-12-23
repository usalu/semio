//! 📤️ Launcher document files in and out: `exportDocument` answers a download, `openDocumentRequest` a file picker the shell answers with
//! `importDocumentFile`, which is also what a dropped file runs. The formats live in `🚪️io/🔀️exchange`.
//! @see ../../../🚪️io/🔀️exchange/🦀️.rs

use crate::editor::home::config::{HomeConfig, HomeConfigMutation};
use crate::standards::v1::subsets::any::io::exchange::{export_file, import_file, ExportedFile, ImportedFile};
use crate::standards::v1::subsets::any::schema::mutations::{change_catalog_generation, SHomeMutation};
use crate::SHomeSnapshot;
use semio_s_artifact_space_home_schema::standards::v1::subsets::any::schema::snapshot::{HOME_EXPORT_STDIO_KINDS, HOME_IMPORT_STDIO_KINDS};
use semio_framework::kernel::Effect;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, FaultCode, FaultOrigin, ViewModel};
use semio_ui_locale::LocalizedLabel;

/// 🎫️ The file-open request id the shell echoes back on `importDocumentFile`.
pub const HOME_FILE_REQUEST: u64 = 1_321;
/// 📏️ The largest file the picker or a drop hands over.
pub const HOME_FILE_RAW_BYTES: u32 = 4 * 1024;
/// 🧮️ The largest payload string: the raw ceiling as a base64 data url.
pub const HOME_FILE_BYTES: usize = (HOME_FILE_RAW_BYTES as usize).div_ceil(3) * 4 + 256;

const UNREADABLE: &str = "s.home.import.unreadable";

/// 🗣️ The refusals of the file commands in every language.
pub fn fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
    static NOTICES: std::sync::LazyLock<[(&str, LocalizedLabel); 1]> = std::sync::LazyLock::new(|| {
        [(UNREADABLE, LocalizedLabel::native("This file could not be read as a launcher document. Nothing was changed.", "Diese Datei konnte nicht als Startseiten-Dokument gelesen werden. Nichts wurde geändert."))]
    });
    NOTICES.as_slice()
}

fn unreadable(detail: impl std::fmt::Display) -> Fault {
    Fault::new(FaultOrigin::App, FaultCode::new(UNREADABLE), detail.to_string())
}

/// 🧩️ The file extensions of `kinds`.
fn extensions(kinds: &[&str]) -> Vec<String> {
    kinds.iter().map(|kind| format!(".{}", kind.trim_start_matches("stdio."))).collect()
}

/// 🎛️ The export choices, one per export kind.
pub fn export_options() -> Vec<semio_plugin::ActionArgOption> {
    HOME_EXPORT_STDIO_KINDS
        .iter()
        .map(|kind| {
            let format = kind.trim_start_matches("stdio.");
            let label = match format {
                "json" => LocalizedLabel::native("JSON: the launcher document, without studios", "JSON: das Startseiten-Dokument, ohne Studios"),
                "txt" => LocalizedLabel::native("Text: the launcher document, without studios", "Text: das Startseiten-Dokument, ohne Studios"),
                "zip" => LocalizedLabel::native("ZIP: document text and JSON, without studios", "ZIP: Dokumenttext und JSON, ohne Studios"),
                other => LocalizedLabel::native(other, other),
            };
            semio_plugin::ActionArgOption::new(format, label)
        })
        .collect()
}

/// 🧲️ The dropped or picked file types.
pub fn import_drop_args() -> Vec<semio_plugin::ActionArgDef> {
    let accept = extensions(HOME_IMPORT_STDIO_KINDS);
    semio_plugin::ActionArgDef::file_drop(&accept.iter().map(String::as_str).collect::<Vec<_>>(), HOME_FILE_RAW_BYTES)
}

/// 📥️ The file the shell handed over, raw text or a `data:…;base64,…` url, as bytes.
pub fn opened_file_bytes(payload: &str) -> Result<Vec<u8>, Fault> {
    let Some(rest) = payload.strip_prefix("data:") else { return Ok(payload.as_bytes().to_vec()) };
    let (header, body) = rest.split_once(',').ok_or_else(|| unreadable("data url without a payload"))?;
    if header.ends_with(";base64") {
        semio_framework_io_base64::base64_standard_decode(body.trim()).map_err(unreadable)
    } else {
        Ok(body.as_bytes().to_vec())
    }
}

/// 📤️ The download of one exported file: text stays text, everything else travels as base64.
pub fn download_effect(file: ExportedFile) -> Effect {
    let (data, encoding) = match String::from_utf8(file.bytes) {
        Ok(text) => (text, None),
        Err(error) => (semio_framework_io_base64::base64_standard_encode(error.as_bytes()), Some("base64".to_string())),
    };
    Effect::DownloadMediaExport { filename: file.name, mime_type: file.mime.to_string(), data, encoding }
}

fn read(name: &str, payload: &str) -> Result<ImportedFile, Fault> {
    import_file(name, &opened_file_bytes(payload)?).map_err(unreadable)
}

//#region 🔖️ExportDocument
pub mod export_document {
    use super::*;

    #[derive(Clone, Debug, Default, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "export-document")]
    pub struct ExportDocument {
        pub format: String,
    }

    pub fn handle(payload: &ExportDocument, doc: &ArtifactView<'_, SHomeSnapshot>, _cfg: &ConfigView<'_, HomeConfig>) -> Result<Emit<SHomeMutation, HomeConfigMutation>, Fault> {
        let file = export_file(doc.snapshot, payload.format.trim()).map_err(|error| Fault::new(FaultOrigin::App, FaultCode::new("s.home.export.format"), error.to_string()))?;
        Ok(Emit::effect(download_effect(file)))
    }
}
//#endregion 🔖️ExportDocument

//#region 🔖️OpenDocumentRequest
pub mod open_document_request {
    use super::*;

    #[derive(Clone, Debug, Default, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "open-document-request")]
    pub struct OpenDocumentRequest {}

    pub fn handle(_payload: &OpenDocumentRequest, _doc: &ArtifactView<'_, SHomeSnapshot>, _cfg: &ConfigView<'_, HomeConfig>) -> Result<Emit<SHomeMutation, HomeConfigMutation>, Fault> {
        Ok(Emit::effect(Effect::RequestFileOpen {
            max_file_bytes: Some(HOME_FILE_RAW_BYTES),
            req: semio_plugin::RequestId(HOME_FILE_REQUEST),
            accept: extensions(HOME_IMPORT_STDIO_KINDS).join(","),
            read_as: Some("dataUrl".into()),
            import_action: "importDocumentFile".into(),
            multiple: false,
            args: None,
        }))
    }
}
//#endregion 🔖️OpenDocumentRequest

//#region 🔖️ImportDocumentFile
pub mod import_document_file {
    use super::*;

    #[derive(Clone, Debug, Default, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "import-document-file")]
    pub struct ImportDocumentFile {
        pub name: String,
        pub payload: String,
    }

    pub fn handle(payload: &ImportDocumentFile, _doc: &ArtifactView<'_, SHomeSnapshot>, _cfg: &ConfigView<'_, HomeConfig>) -> Result<Emit<SHomeMutation, HomeConfigMutation>, Fault> {
        let imported = read(&payload.name, &payload.payload)?;
        Ok(Emit { artifact_mutations: vec![change_catalog_generation(imported.snapshot.catalog_generation)], ..Default::default() })
    }
}
//#endregion 🔖️ImportDocumentFile

/// 📣️ What the last file command could not carry, in the language of the view that asked: studios are never part of the
/// launcher document, and members without a field are named.
pub fn notice(imported_from: Option<(&str, &str)>, view: &ViewModel) -> Effect {
    let mut message = LocalizedLabel::native("The launcher document holds no studios: export or import each studio on its own.", "Das Startseiten-Dokument enthält keine Studios: exportieren oder importieren Sie jedes Studio einzeln.").resolve(view.terminology, view.locale).to_string();
    if let Some(imported) = imported_from.and_then(|(name, payload)| read(name, payload).ok()).filter(|imported| !imported.ignored.is_empty()) {
        let label = LocalizedLabel::native("Not read", "Nicht gelesen");
        message.push_str(&format!(" {}: {}", label.resolve(view.terminology, view.locale), imported.ignored.join(", ")));
    }
    Effect::Notify { message }
}
