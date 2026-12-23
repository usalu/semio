//! 🏢️ space index → zip: the shared document archive, the DSL text plus its rfc8259 rendition.
use crate::standards::v1::subsets::any::schema::snapshot::SSpaceSnapshot;
use semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::io::encode_document_archive;

pub fn serialize_bytes(snapshot: &SSpaceSnapshot) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    encode_document_archive(snapshot).map_err(|error| {
        let message = format!("space→zip: {error}");
        semio_framework_diagnostic::TextError::new(error.into_value_error().kind, message, semio_framework_diagnostic::TextSpan::at(1, 1))
    })
}
