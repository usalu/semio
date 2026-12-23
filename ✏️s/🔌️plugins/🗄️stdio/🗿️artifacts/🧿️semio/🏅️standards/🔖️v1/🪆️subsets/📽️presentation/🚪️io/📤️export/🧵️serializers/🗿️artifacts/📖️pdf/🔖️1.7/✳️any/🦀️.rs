//! 📤️ `s.stdio.semio/v1/presentation` as `s.stdio.pdf` (1.7), one page per slide, composed by the deck exchange crate.

use semio_s_artifact_stdio_semio_presentation::schema::snapshot::SemioPresentationSnapshot;
use {semio_plugin::ArtifactSerializer,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_pdf::standards::v1_7::subsets::base::schema::snapshot::PdfSnapshot;

/// 🚫️ The refusal a conversion reports for a document the exchange crate rejects.
fn refusal(error: semio_s_artifact_stdio_exchange_deck::ExchangeError) -> store::PackError {
    store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, error.to_string()))
}

//#region 🔖️Serializer
pub struct SemioPresentationToPdf;

impl ArtifactSerializer for SemioPresentationToPdf {
    type From = SemioPresentationSnapshot;
    type Into = PdfSnapshot;
    const FROM: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("presentation") };
    const INTO: Dialect = Dialect { artifact_kind: "s.stdio.pdf", standard: StandardId("1.7"), subset: SubsetId::ANY };

    async fn serialize(from: &Self::From) -> Result<Self::Into, store::PackError> {
        semio_s_artifact_stdio_exchange_deck::deck_to_pdf(from).map(|(snapshot, _losses)| snapshot).map_err(refusal)
    }
}
//#endregion 🔖️Serializer

//#region 🔖️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🔖️Tests
