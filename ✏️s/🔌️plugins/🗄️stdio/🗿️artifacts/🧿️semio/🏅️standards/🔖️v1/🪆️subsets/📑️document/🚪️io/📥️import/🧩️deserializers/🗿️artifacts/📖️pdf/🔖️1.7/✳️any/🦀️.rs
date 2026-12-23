//! 📥️ `s.stdio.semio` `document` from a PDF snapshot, through the document exchange.

use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_plugin::ArtifactDeserializer;
use semio_s_artifact_stdio_exchange_document::{pdf, Losses, ExchangeError};
use semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::schema::snapshot::PdfSnapshot;
use semio_s_artifact_stdio_semio_document::schema::snapshot::SemioDocumentSnapshot;

/// 🚫️ An exchange refusal as a pack error.
fn refused(error: ExchangeError) -> store::PackError {
    store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, error.message))
}

pub struct SemioDocumentFromPdf;

impl ArtifactDeserializer for SemioDocumentFromPdf {
    type From = PdfSnapshot;
    type Into = SemioDocumentSnapshot;
    const FROM: Dialect = Dialect { artifact_kind: "s.stdio.pdf", standard: StandardId("1.7"), subset: SubsetId::ANY };
    const INTO: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("document") };

    async fn deserialize(from: &Self::From) -> Result<Self::Into, store::PackError> {
        pdf::document(from, &mut Losses::default()).map_err(refused)
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
