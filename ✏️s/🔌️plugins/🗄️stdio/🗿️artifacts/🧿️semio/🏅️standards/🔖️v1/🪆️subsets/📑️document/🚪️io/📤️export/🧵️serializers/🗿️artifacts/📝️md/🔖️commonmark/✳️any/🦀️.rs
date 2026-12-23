//! 📤️ `s.stdio.semio` `document` to a CommonMark snapshot, through the document exchange.

use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_plugin::ArtifactSerializer;
use semio_s_artifact_stdio_exchange_document::{markdown, Losses};
use semio_s_artifact_stdio_md::MdSnapshot;
use semio_s_artifact_stdio_semio_document::schema::snapshot::SemioDocumentSnapshot;

pub struct SemioDocumentToMd;

impl ArtifactSerializer for SemioDocumentToMd {
    type From = SemioDocumentSnapshot;
    type Into = MdSnapshot;
    const FROM: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("document") };
    const INTO: Dialect = Dialect { artifact_kind: "s.stdio.md", standard: StandardId("commonmark"), subset: SubsetId::ANY };

    async fn serialize(from: &Self::From) -> Result<Self::Into, store::PackError> {
        Ok(markdown::snapshot(from, &mut Losses::default()))
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
