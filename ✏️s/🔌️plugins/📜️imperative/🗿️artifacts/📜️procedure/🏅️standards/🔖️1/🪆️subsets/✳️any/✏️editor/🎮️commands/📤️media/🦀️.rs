//! 📤️ Procedure files in and out: `exportDocument` answers a `DownloadMediaExport`, `loadDocumentRequest` a `RequestFileOpen`
//! the shell answers with `importDocumentFile`, which replaces the program and variables as one undoable edit. The formats live
//! in `🚪️io/🔀️exchange`; every loss is shown as a notice.

use crate::editor::procedure::config::{ImperativeConfig, ImperativeConfigMutation};
use crate::mutations::ProcedureMutation;
use crate::standards::v1::subsets::any::io::exchange::{export_scene, import_named_file, procedure_import_emit, Language, ProcedureExchangeError, ProcedureFileFormat, ProcedureNotice};
use crate::ProcedureSnapshot;
use semio_framework::kernel::Effect;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_stdio_semio_text_model::schema::snapshot::SemioTextSnapshot;
use semio_ui_locale::Locale;

/// 📦️ The file-open request id the shell echoes back on `importDocumentFile`.
pub const PROCEDURE_FILE_OPEN_REQUEST: u64 = 1_303;
/// 📏️ The largest file the picker or a drop hands over.
pub const PROCEDURE_FILE_RAW_BYTES: u32 = 4 * 1024 * 1024;
/// 🧮️ The largest payload string: the raw ceiling as a base64 data url.
pub const PROCEDURE_FILE_BYTES: usize = (PROCEDURE_FILE_RAW_BYTES as usize).div_ceil(3) * 4 + 256;
/// 📁️ What the picker and a drop accept.
pub const PROCEDURE_FILE_EXTENSIONS: [&str; 5] = [".docx", ".html", ".json", ".md", ".txt"];

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "export-document")]
pub struct ExportDocument {
    pub format: String,
}

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "load-document-request")]
pub struct LoadDocumentRequest {}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "import-document-file")]
pub struct ImportDocumentFile {
    pub name: String,
    pub payload: String,
}

pub type FileEmit = Emit<ProcedureMutation, ImperativeConfigMutation>;

fn localized(locale: Option<Locale>, english: &str, german: &str) -> String {
    match locale {
        Some(Locale::De) => german.to_string(),
        Some(_) => english.to_string(),
        None => format!("{english} / {german}"),
    }
}

fn headings(locale: Option<Locale>) -> Option<Language> {
    locale.map(|locale| if locale == Locale::De { Language::De } else { Language::En })
}

/// 🩺️ One notification listing everything lost, or nothing when nothing was.
fn notify(emit: &mut FileEmit, notices: &[ProcedureNotice], locale: Option<Locale>) {
    if !notices.is_empty() {
        emit.effects.push(Effect::Notify { message: notices.iter().map(|notice| localized(locale, &notice.english, &notice.german)).collect::<Vec<_>>().join("\n") });
    }
}

fn refusal(locale: Option<Locale>, english: &str, german: &str, error: &ProcedureExchangeError) -> FileEmit {
    let message = format!("{}: {}", localized(locale, english, german), localized(locale, &error.english, &error.german));
    Emit { effects: vec![Effect::Notify { message }], ..Default::default() }
}

/// 📤️ The download of the procedure in the asked format.
pub fn export_emit(payload: &ExportDocument, doc: &ArtifactView<'_, ProcedureSnapshot>, locale: Option<Locale>) -> Result<FileEmit, Fault> {
    let failed = |error: &ProcedureExchangeError| refusal(locale, "The procedure could not be exported", "Die Prozedur konnte nicht exportiert werden", error);
    let Some(format) = ProcedureFileFormat::from_extension(&payload.format) else {
        return Ok(failed(&ProcedureExchangeError { english: format!("unknown format {}", payload.format), german: format!("unbekanntes Format {}", payload.format) }));
    };
    let scene = crate::procedure_scene(doc)?;
    Ok(match export_scene(&scene, format, headings(locale)) {
        Ok(file) => {
            let (data, encoding) = match String::from_utf8(file.bytes) {
                Ok(text) => (text, None),
                Err(error) => (base64_codec::base64_standard_encode(error.as_bytes()), Some("base64".to_string())),
            };
            let mut emit = Emit { effects: vec![Effect::DownloadMediaExport { filename: file.name, mime_type: file.media_type.to_string(), data, encoding }], ..Default::default() };
            notify(&mut emit, &file.notices, locale);
            emit
        }
        Err(error) => failed(&error),
    })
}

/// 📂️ The file picker for a procedure file.
pub fn load_request_emit() -> FileEmit {
    Emit {
        effects: vec![Effect::RequestFileOpen {
            max_file_bytes: Some(PROCEDURE_FILE_RAW_BYTES),
            req: semio_plugin::RequestId(PROCEDURE_FILE_OPEN_REQUEST),
            accept: PROCEDURE_FILE_EXTENSIONS.join(","),
            read_as: Some("dataUrl".into()),
            import_action: "importDocumentFile".into(),
            multiple: false,
            args: None,
        }],
        ..Default::default()
    }
}

/// 📥️ The file the shell opened — raw text, or a `data:…;base64,…` url — as bytes.
pub fn opened_file_bytes(payload: &str) -> Result<Vec<u8>, ProcedureExchangeError> {
    let unreadable = || ProcedureExchangeError { english: "the file could not be decoded".into(), german: "die Datei konnte nicht dekodiert werden".into() };
    let Some(rest) = payload.strip_prefix("data:") else { return Ok(payload.as_bytes().to_vec()) };
    let (header, body) = rest.split_once(',').ok_or_else(unreadable)?;
    if header.ends_with(";base64") {
        base64_codec::base64_standard_decode(body.trim().as_bytes()).map_err(|_| unreadable())
    } else {
        Ok(body.as_bytes().to_vec())
    }
}

/// 📥️ Loads the opened file as one edit of the composed flow and text children.
pub fn import_emit(payload: &ImportDocumentFile, doc: &ArtifactView<'_, ProcedureSnapshot>, locale: Option<Locale>) -> Result<FileEmit, Fault> {
    let imported = match opened_file_bytes(&payload.payload).and_then(|bytes| import_named_file(&payload.name, &bytes)) {
        Ok(imported) => imported,
        Err(error) => return Ok(refusal(locale, "The file could not be imported", "Die Datei konnte nicht importiert werden", &error)),
    };
    let base = crate::procedure_scene(doc)?;
    let text = doc.children.typed_read::<SemioTextSnapshot>("text", &doc.snapshot.text.child_id)?;
    let mut emit = procedure_import_emit(doc.snapshot, &base, &text, &imported.scene);
    notify(&mut emit, &imported.notices, locale);
    Ok(emit)
}

pub mod export_document {
    pub use super::ExportDocument;
    use super::*;

    pub fn handle(payload: &ExportDocument, doc: &ArtifactView<'_, ProcedureSnapshot>, _cfg: &ConfigView<'_, ImperativeConfig>) -> Result<FileEmit, Fault> {
        export_emit(payload, doc, None)
    }
}

pub mod load_document_request {
    pub use super::LoadDocumentRequest;
    use super::*;

    pub fn handle(_payload: &LoadDocumentRequest, _doc: &ArtifactView<'_, ProcedureSnapshot>, _cfg: &ConfigView<'_, ImperativeConfig>) -> Result<FileEmit, Fault> {
        Ok(load_request_emit())
    }
}

pub mod import_document_file {
    pub use super::ImportDocumentFile;
    use super::*;

    pub fn handle(payload: &ImportDocumentFile, doc: &ArtifactView<'_, ProcedureSnapshot>, _cfg: &ConfigView<'_, ImperativeConfig>) -> Result<FileEmit, Fault> {
        import_emit(payload, doc, None)
    }
}
