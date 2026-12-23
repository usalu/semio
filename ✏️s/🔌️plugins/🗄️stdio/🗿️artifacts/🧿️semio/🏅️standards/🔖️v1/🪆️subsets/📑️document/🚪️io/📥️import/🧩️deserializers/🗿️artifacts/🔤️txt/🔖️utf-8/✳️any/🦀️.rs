//! 📥️ `s.stdio.semio` `document` from plain text, through the document exchange.

use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_plugin::ArtifactDeserializer;
use semio_s_artifact_stdio_exchange_document::{text};
use semio_s_artifact_stdio_txt::TxtSnapshot;
use semio_s_artifact_stdio_semio_document::schema::snapshot::SemioDocumentSnapshot;

pub struct SemioDocumentFromTxt;

impl ArtifactDeserializer for SemioDocumentFromTxt {
    type From = TxtSnapshot;
    type Into = SemioDocumentSnapshot;
    const FROM: Dialect = Dialect { artifact_kind: "s.stdio.txt", standard: StandardId("utf-8"), subset: SubsetId::ANY };
    const INTO: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("document") };

    async fn deserialize(from: &Self::From) -> Result<Self::Into, store::PackError> {
        Ok(text::document(from))
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
