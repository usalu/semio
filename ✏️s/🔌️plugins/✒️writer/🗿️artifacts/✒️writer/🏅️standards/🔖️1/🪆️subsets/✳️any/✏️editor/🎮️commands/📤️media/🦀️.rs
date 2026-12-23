//! 📤️ Writer play app commands — files in and out: `exportDocument` answers a `DownloadMediaExport`, `loadDocumentRequest` a `RequestFileOpen` the shell answers
//! with `importDocumentFile`, which loads the file as one undoable edit. The formats live in `🚪️io/🔀️exchange`; every loss is shown as a notice.

use crate::op::WriterMutation;
use crate::mutations::{ChangeLanguage, ChangeUri, EditText, RenameWriter};
use crate::WriterSnapshot;
use semio_framework::kernel::Effect;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation};
use semio_s_artifact_writer_writer_inferences::standards::v1::subsets::any::io::exchange::{export_file, import_file, WriterFileFormat, WriterImportedFile, WriterNotice};
use semio_ui_locale::Locale;

/// 📦️ The file-open request id the shell echoes back on `importDocumentFile`.
pub const WRITER_FILE_OPEN_REQUEST: u64 = 1_302;
/// 📏️ The largest file the picker or a drop hands over.
pub const WRITER_FILE_RAW_BYTES: u32 = 4 * 1024 * 1024;
/// 🧮️ The largest payload string: the raw ceiling as a base64 data url.
pub const WRITER_FILE_BYTES: usize = (WRITER_FILE_RAW_BYTES as usize).div_ceil(3) * 4 + 256;
/// 🧱️ The largest text an import writes into the document.
pub const WRITER_DOCUMENT_TEXT_MAXIMUM_BYTES: usize = 1024 * 1024;
/// 📁️ What the picker and a drop accept.
pub const WRITER_FILE_EXTENSIONS: [&str; 6] = [".docx", ".html", ".json", ".md", ".pdf", ".txt"];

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

fn localized(locale: Option<Locale>, english: &str, german: &str) -> String {
    match locale {
        Some(Locale::De) => german.to_string(),
        Some(_) => english.to_string(),
        None => format!("{english} / {german}"),
    }
}

/// 🩺️ One notification listing everything lost, or nothing when nothing was.
fn notify(emit: &mut Emit<WriterMutation, NoConfigMutation>, notices: &[WriterNotice], locale: Option<Locale>) {
    if !notices.is_empty() {
        emit.effects.push(Effect::Notify { message: notices.iter().map(|notice| localized(locale, &notice.english, &notice.german)).collect::<Vec<_>>().join("\n") });
    }
}

fn refusal(locale: Option<Locale>, english: &str, german: &str, detail: &str) -> Emit<WriterMutation, NoConfigMutation> {
    Emit { effects: vec![Effect::Notify { message: format!("{}: {detail}", localized(locale, english, german)) }], ..Default::default() }
}

/// 📤️ The download of the document in the asked format.
pub fn export_emit(payload: &ExportDocument, snapshot: &WriterSnapshot, locale: Option<Locale>) -> Emit<WriterMutation, NoConfigMutation> {
    let failed = |detail: &str| refusal(locale, "The document could not be exported", "Das Dokument konnte nicht exportiert werden", detail);
    let Some(format) = WriterFileFormat::from_extension(&payload.format) else { return failed(&payload.format) };
    match export_file(snapshot, format) {
        Ok(file) => {
            let (data, encoding) = match String::from_utf8(file.bytes) {
                Ok(text) => (text, None),
                Err(error) => (base64_codec::base64_standard_encode(error.as_bytes()), Some("base64".to_string())),
            };
            let mut emit = Emit { effects: vec![Effect::DownloadMediaExport { filename: file.name, mime_type: file.media_type.to_string(), data, encoding }], ..Default::default() };
            notify(&mut emit, &file.notices, locale);
            emit
        }
        Err(error) => failed(&error.to_string()),
    }
}

/// 📂️ The file picker for a document.
pub fn load_request_emit() -> Emit<WriterMutation, NoConfigMutation> {
    Emit {
        effects: vec![Effect::RequestFileOpen {
            max_file_bytes: Some(WRITER_FILE_RAW_BYTES),
            req: semio_plugin::RequestId(WRITER_FILE_OPEN_REQUEST),
            accept: WRITER_FILE_EXTENSIONS.join(","),
            read_as: Some("dataUrl".into()),
            import_action: "importDocumentFile".into(),
            multiple: false,
            args: None,
        }],
        ..Default::default()
    }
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

/// 🧬️ The mutations that turn `snapshot` into the imported content; nothing that is already equal is written.
pub fn import_mutations(snapshot: &WriterSnapshot, imported: &WriterImportedFile) -> Vec<WriterMutation> {
    let mut mutations = Vec::new();
    if let Some((id, uri)) = &imported.identity {
        if *id != snapshot.id {
            mutations.push(WriterMutation::RenameWriter(RenameWriter { new_id: id.clone() }));
        }
        if *uri != snapshot.uri {
            mutations.push(WriterMutation::ChangeUri(ChangeUri { new_uri: uri.clone() }));
        }
    }
    if imported.language_id != snapshot.language_id {
        mutations.push(WriterMutation::ChangeLanguage(ChangeLanguage { new_language_id: imported.language_id.clone() }));
    }
    if imported.text != snapshot.text {
        mutations.push(WriterMutation::EditText(EditText { text: imported.text.clone() }));
    }
    mutations
}

/// 📥️ Loads the opened file as one edit.
pub fn import_emit(payload: &ImportDocumentFile, snapshot: &WriterSnapshot, locale: Option<Locale>) -> Emit<WriterMutation, NoConfigMutation> {
    let failed = |detail: &str| refusal(locale, "The file could not be imported", "Die Datei konnte nicht importiert werden", detail);
    let imported = match opened_file_bytes(&payload.payload).and_then(|bytes| import_file(&payload.name, &bytes).map_err(|error| error.to_string())) {
        Ok(imported) => imported,
        Err(error) => return failed(&error),
    };
    if imported.text.len() > WRITER_DOCUMENT_TEXT_MAXIMUM_BYTES {
        return failed(&localized(locale, "its text is larger than 1 MiB", "ihr Text ist größer als 1 MiB"));
    }
    let mut emit = Emit::mutations(import_mutations(snapshot, &imported));
    notify(&mut emit, &imported.notices, locale);
    emit
}

pub mod export_document {
    pub use super::ExportDocument;
    use super::*;

    pub fn handle(payload: &ExportDocument, doc: &ArtifactView<'_, WriterSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<WriterMutation, NoConfigMutation>, Fault> {
        Ok(export_emit(payload, doc.snapshot, None))
    }
}

pub mod load_document_request {
    pub use super::LoadDocumentRequest;
    use super::*;

    pub fn handle(_payload: &LoadDocumentRequest, _doc: &ArtifactView<'_, WriterSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<WriterMutation, NoConfigMutation>, Fault> {
        Ok(load_request_emit())
    }
}

pub mod import_document_file {
    pub use super::ImportDocumentFile;
    use super::*;

    pub fn handle(payload: &ImportDocumentFile, doc: &ArtifactView<'_, WriterSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<WriterMutation, NoConfigMutation>, Fault> {
        Ok(import_emit(payload, doc.snapshot, None))
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
