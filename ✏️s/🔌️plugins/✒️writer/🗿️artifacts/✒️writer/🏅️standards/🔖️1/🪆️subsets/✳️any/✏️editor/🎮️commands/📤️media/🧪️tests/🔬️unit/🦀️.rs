use super::*;
use crate::writer_snapshot_with_text;

fn snapshot(language: &str, text: &str) -> WriterSnapshot {
    writer_snapshot_with_text(crate::WRITER_DOCUMENT_SCHEMA, "notes", language, "writer://notes", text)
}

fn data_url(bytes: &[u8]) -> String {
    format!("data:application/octet-stream;base64,{}", base64_codec::base64_standard_encode(bytes))
}

#[test]
fn export_downloads_the_file_and_reports_what_is_lost() {
    let emit = export_emit(&ExportDocument { format: "docx".into() }, &snapshot("jack", "match (a)"), Some(Locale::De));
    assert!(matches!(&emit.effects[0], Effect::DownloadMediaExport { filename, encoding: Some(encoding), .. } if filename == "notes.docx" && encoding == "base64"));
    assert!(matches!(&emit.effects[1], Effect::Notify { message } if message.contains("Code-Sprache")));
    assert!(emit.artifact_mutations.is_empty());
}

#[test]
fn import_is_one_edit_of_the_changed_fields_only() {
    let emit = import_emit(&ImportDocumentFile { name: "a.md".into(), payload: data_url(b"# Title") }, &snapshot("plaintext", "old"), Some(Locale::En));
    assert_eq!(emit.artifact_mutations.len(), 2);
    let same = import_emit(&ImportDocumentFile { name: "a.txt".into(), payload: data_url(b"old") }, &snapshot("plaintext", "old"), Some(Locale::En));
    assert!(same.artifact_mutations.is_empty());
}

#[test]
fn an_unreadable_file_changes_nothing_and_is_reported() {
    let emit = import_emit(&ImportDocumentFile { name: "a.docx".into(), payload: data_url(b"no zip") }, &snapshot("plaintext", "old"), Some(Locale::En));
    assert!(emit.artifact_mutations.is_empty());
    assert!(matches!(&emit.effects[0], Effect::Notify { message } if message.starts_with("The file could not be imported")));
}

#[test]
fn the_picker_accepts_every_import_extension() {
    let emit = load_request_emit();
    assert!(matches!(&emit.effects[0], Effect::RequestFileOpen { accept, import_action, .. } if accept == ".docx,.html,.json,.md,.pdf,.txt" && import_action == "importDocumentFile"));
}
