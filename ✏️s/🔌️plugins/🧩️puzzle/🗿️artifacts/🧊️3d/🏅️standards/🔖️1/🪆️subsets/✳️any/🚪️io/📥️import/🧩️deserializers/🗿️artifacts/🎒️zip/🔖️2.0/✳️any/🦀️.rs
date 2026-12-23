//! 📥️ puzzle3d ← zip: the DSL member of a document archive written by the sibling export leaf.
use semio_s_artifact_puzzle_3d_model::snapshot::Puzzle3dSnapshot;
use semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::io::decode_document_archive;

pub fn deserialize_bytes(bytes: &[u8]) -> Result<Puzzle3dSnapshot, semio_framework_diagnostic::TextError> {
    decode_document_archive(bytes).map_err(|error| semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("puzzle3d←zip: {error}"), semio_framework_diagnostic::TextSpan::at(1, 1)))
}
