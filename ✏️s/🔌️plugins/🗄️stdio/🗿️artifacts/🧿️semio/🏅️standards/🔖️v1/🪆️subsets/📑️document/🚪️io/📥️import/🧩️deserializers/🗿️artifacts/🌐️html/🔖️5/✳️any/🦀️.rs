//! 📥️ `s.stdio.semio` `document` from an HTML snapshot, through the document exchange.

use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_plugin::ArtifactDeserializer;
use semio_s_artifact_stdio_exchange_document::{html, Losses};
use semio_s_artifact_stdio_html_snapshot::standards::v5::subsets::any::schema::snapshot::HtmlSnapshot;
use semio_s_artifact_stdio_semio_document::schema::snapshot::SemioDocumentSnapshot;

pub struct SemioDocumentFromHtml;

impl ArtifactDeserializer for SemioDocumentFromHtml {
    type From = HtmlSnapshot;
    type Into = SemioDocumentSnapshot;
    const FROM: Dialect = Dialect { artifact_kind: "s.stdio.html", standard: StandardId("5"), subset: SubsetId::ANY };
    const INTO: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("document") };

    async fn deserialize(from: &Self::From) -> Result<Self::Into, store::PackError> {
        Ok(html::document(from, &mut Losses::default()))
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
