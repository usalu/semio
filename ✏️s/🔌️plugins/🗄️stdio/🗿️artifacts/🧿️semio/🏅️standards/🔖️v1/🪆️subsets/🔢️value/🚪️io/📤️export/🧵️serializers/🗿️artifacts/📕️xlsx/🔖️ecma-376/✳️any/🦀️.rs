//! 📕️ `SemioValueToXlsx` — typed cells, one sheet per table.

use semio_s_artifact_stdio_semio_value_model::schema::snapshot::SemioValueSnapshot;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_exchange_table::spreadsheet::workbook;
use semio_s_artifact_stdio_exchange_table::Losses;
use crate::tables::{lossless, refuse, tables};
use {semio_plugin::ArtifactSerializer,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

//#region 🔖️Serializer
pub struct SemioValueToXlsx;

impl ArtifactSerializer for SemioValueToXlsx {
    type From = SemioValueSnapshot;
    type Into = XlsxSnapshot;
    const FROM: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("value") };
    const INTO: Dialect = Dialect { artifact_kind: "s.stdio.xlsx", standard: StandardId("ecma-376"), subset: SubsetId::ANY };

    async fn serialize(from: &Self::From) -> Result<Self::Into, store::PackError> {
        let mut losses = Losses::default();
        let snapshot = workbook(&tables(from)?, &mut losses).map_err(|error| refuse(format!("value->xlsx: {error}")))?;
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
