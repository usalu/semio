//! 🌐️ `SemioValueFromHtml` — the page's tables, every cell text.

use semio_s_artifact_stdio_semio_value_model::schema::snapshot::SemioValueSnapshot;
use semio_s_artifact_stdio_html_snapshot::standards::v5::subsets::any::schema::snapshot::HtmlSnapshot;
use semio_s_artifact_stdio_exchange_table::html::tables;
use semio_s_artifact_stdio_exchange_table::Losses;
use crate::tables::snapshot;
use {semio_plugin::ArtifactDeserializer,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

//#region 🔖️Deserializer
pub struct SemioValueFromHtml;

impl ArtifactDeserializer for SemioValueFromHtml {
    type From = HtmlSnapshot;
    type Into = SemioValueSnapshot;
    const FROM: Dialect = Dialect { artifact_kind: "s.stdio.html", standard: StandardId("5"), subset: SubsetId::ANY };
    const INTO: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("value") };

    async fn deserialize(from: &Self::From) -> Result<Self::Into, store::PackError> {
        Ok(snapshot(&tables(from, &mut Losses::default())))
    }
}

pub fn register() {}
//#endregion 🔖️Deserializer

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
