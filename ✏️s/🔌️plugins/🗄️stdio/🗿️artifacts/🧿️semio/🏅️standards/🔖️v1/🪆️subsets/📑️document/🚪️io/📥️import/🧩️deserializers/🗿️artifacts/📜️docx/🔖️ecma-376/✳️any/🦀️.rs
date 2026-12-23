//! 📥️ `s.stdio.semio` `document` from a Word package, through the document exchange.

use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_plugin::ArtifactDeserializer;
use semio_s_artifact_stdio_exchange_document::{word, Losses, ExchangeError};
use semio_s_artifact_stdio_docx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::DocxSnapshot;
use semio_s_artifact_stdio_semio_document::schema::snapshot::SemioDocumentSnapshot;

/// 🚫️ An exchange refusal as a pack error.
fn refused(error: ExchangeError) -> store::PackError {
    store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, error.message))
}

pub struct SemioDocumentFromDocx;

impl ArtifactDeserializer for SemioDocumentFromDocx {
    type From = DocxSnapshot;
    type Into = SemioDocumentSnapshot;
    const FROM: Dialect = Dialect { artifact_kind: "s.stdio.docx", standard: StandardId("ecma-376"), subset: SubsetId::ANY };
    const INTO: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("document") };

    async fn deserialize(from: &Self::From) -> Result<Self::Into, store::PackError> {
        word::document(from, &mut Losses::default()).map_err(refused)
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
