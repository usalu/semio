//! 🌐️ `SemioValueToHtml` — one HTML table per value table.

use semio_s_artifact_stdio_semio_value_model::schema::snapshot::SemioValueSnapshot;
use semio_s_artifact_stdio_html_snapshot::standards::v5::subsets::any::schema::snapshot::HtmlSnapshot;
use semio_s_artifact_stdio_exchange_table::html::page;
use semio_s_artifact_stdio_exchange_table::Losses;
use crate::tables::{lossless, tables};
use {semio_plugin::ArtifactSerializer,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

//#region 🔖️Serializer
pub struct SemioValueToHtml;

impl ArtifactSerializer for SemioValueToHtml {
    type From = SemioValueSnapshot;
    type Into = HtmlSnapshot;
    const FROM: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("value") };
    const INTO: Dialect = Dialect { artifact_kind: "s.stdio.html", standard: StandardId("5"), subset: SubsetId::ANY };

    async fn serialize(from: &Self::From) -> Result<Self::Into, store::PackError> {
        let mut losses = Losses::default();
        let snapshot = page(&tables(from)?, &mut losses);
        lossless(snapshot, losses)
    }
}

pub fn register() {}
//#endregion 🔖️Serializer

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
