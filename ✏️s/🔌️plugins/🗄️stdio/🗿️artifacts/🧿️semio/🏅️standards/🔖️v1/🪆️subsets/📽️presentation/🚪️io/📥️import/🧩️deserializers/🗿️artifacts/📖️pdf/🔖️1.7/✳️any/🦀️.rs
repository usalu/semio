//! 📥️ `s.stdio.semio/v1/presentation` from `s.stdio.pdf` (1.7): the text of each page as one slide.

use semio_s_artifact_stdio_semio_presentation::schema::snapshot::SemioPresentationSnapshot;
use {semio_plugin::ArtifactDeserializer,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::schema::snapshot::PdfSnapshot;

/// 🚫️ The refusal a conversion reports for a document the exchange crate rejects.
fn refusal(error: semio_s_artifact_stdio_exchange_deck::ExchangeError) -> store::PackError {
    store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, error.to_string()))
}

//#region 🔖️Deserializer
pub struct SemioPresentationFromPdf;

impl ArtifactDeserializer for SemioPresentationFromPdf {
    type From = PdfSnapshot;
    type Into = SemioPresentationSnapshot;
    const FROM: Dialect = Dialect { artifact_kind: "s.stdio.pdf", standard: StandardId("1.7"), subset: SubsetId::ANY };
    const INTO: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("presentation") };

    async fn deserialize(from: &Self::From) -> Result<Self::Into, store::PackError> {
        semio_s_artifact_stdio_exchange_deck::deck_from_pdf(from).map(|imported| imported.deck).map_err(refusal)
    }
}
//#endregion 🔖️Deserializer

//#region 🔖️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🔖️Tests
