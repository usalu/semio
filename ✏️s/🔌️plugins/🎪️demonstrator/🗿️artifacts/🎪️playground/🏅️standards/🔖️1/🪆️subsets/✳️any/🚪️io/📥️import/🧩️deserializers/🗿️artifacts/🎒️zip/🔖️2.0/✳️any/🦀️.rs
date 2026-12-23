//! 📚️ playground ← zip — the DSL member of a document archive written by the sibling export leaf (or any
//! archive carrying that member), parsed as this artifact's own DSL (`IoFidelity::Exact`).
use crate::standards::v1::subsets::any::schema::snapshot::PlaygroundSnapshot;
use semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::io::{decode_document_archive, decode_zip, document_archive_member};

pub fn register() {}

pub fn deserialize_bytes(bytes: &[u8]) -> Result<PlaygroundSnapshot, semio_framework_diagnostic::TextError> {
    decode_document_archive(bytes).map_err(|error| semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue,format!("playground←zip: {error}"), semio_framework_diagnostic::TextSpan::at(1, 1)))
}

/// 🕳️ The archive members beside the document's DSL text and its JSON rendition.
pub fn ignored_members(bytes: &[u8]) -> Result<Vec<String>, semio_framework_diagnostic::TextError> {
    let archive = decode_zip(bytes).map_err(|error| semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, error.to_string(), semio_framework_diagnostic::TextSpan::at(1, 1)))?;
    let member = document_archive_member::<PlaygroundSnapshot>();
    Ok(archive.entries.into_iter().map(|entry| entry.name).filter(|name| *name != member && name != "snapshot.json").collect())
}
