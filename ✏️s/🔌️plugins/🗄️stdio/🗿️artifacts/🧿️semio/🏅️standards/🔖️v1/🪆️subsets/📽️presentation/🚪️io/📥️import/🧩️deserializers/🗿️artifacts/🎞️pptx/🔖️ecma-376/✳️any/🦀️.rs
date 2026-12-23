//! 📥️ `s.stdio.semio/v1/presentation` from `s.stdio.pptx` (ecma-376), read by the deck exchange crate.

use semio_s_artifact_stdio_semio_presentation::schema::snapshot::SemioPresentationSnapshot;
use {semio_plugin::ArtifactDeserializer,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_pptx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::PptxSnapshot;

/// 🚫️ The refusal a conversion reports for a document the exchange crate rejects.
fn refusal(error: semio_s_artifact_stdio_exchange_deck::ExchangeError) -> store::PackError {
    store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, error.to_string()))
}

//#region 🔖️Deserializer
pub struct SemioPresentationFromPptx;

impl ArtifactDeserializer for SemioPresentationFromPptx {
    type From = PptxSnapshot;
    type Into = SemioPresentationSnapshot;
    const FROM: Dialect = Dialect { artifact_kind: "s.stdio.pptx", standard: StandardId("ecma-376"), subset: SubsetId::ANY };
    const INTO: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("presentation") };

    async fn deserialize(from: &Self::From) -> Result<Self::Into, store::PackError> {
        semio_s_artifact_stdio_exchange_deck::deck_from_pptx(from).map(|imported| imported.deck).map_err(refusal)
    }
}
//#endregion 🔖️Deserializer

//#region 🔖️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🔖️Tests
