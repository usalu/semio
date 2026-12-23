//! 📤️ `s.stdio.semio` `document` to plain text, through the document exchange.

use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_plugin::ArtifactSerializer;
use semio_s_artifact_stdio_exchange_document::{text, Losses};
use semio_s_artifact_stdio_txt::TxtSnapshot;
use semio_s_artifact_stdio_semio_document::schema::snapshot::SemioDocumentSnapshot;

pub struct SemioDocumentToTxt;

impl ArtifactSerializer for SemioDocumentToTxt {
    type From = SemioDocumentSnapshot;
    type Into = TxtSnapshot;
    const FROM: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("document") };
    const INTO: Dialect = Dialect { artifact_kind: "s.stdio.txt", standard: StandardId("utf-8"), subset: SubsetId::ANY };

    async fn serialize(from: &Self::From) -> Result<Self::Into, store::PackError> {
        Ok(text::snapshot(from, &mut Losses::default()))
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
