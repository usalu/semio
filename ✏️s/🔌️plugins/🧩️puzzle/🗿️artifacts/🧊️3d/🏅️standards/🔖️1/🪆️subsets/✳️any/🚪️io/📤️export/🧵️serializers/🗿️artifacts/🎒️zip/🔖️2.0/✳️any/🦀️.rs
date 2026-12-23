//! 🎒️ puzzle3d → zip: the shared document archive (this artifact's DSL and its JSON rendition), lossless.
use semio_s_artifact_puzzle_3d_model::snapshot::Puzzle3dSnapshot;
use semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::io::encode_document_archive;

pub fn serialize_bytes(snapshot: &Puzzle3dSnapshot) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    encode_document_archive(snapshot).map_err(|error| semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("puzzle3d→zip: {error}"), semio_framework_diagnostic::TextSpan::at(1, 1)))
}
