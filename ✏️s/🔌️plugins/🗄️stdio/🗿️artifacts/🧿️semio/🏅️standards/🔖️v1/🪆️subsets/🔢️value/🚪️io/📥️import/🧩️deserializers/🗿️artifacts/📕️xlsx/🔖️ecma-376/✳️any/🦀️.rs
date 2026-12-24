//! 📕️ `SemioValueFromXlsx` — typed cells; a date reads as its ISO text, a formula as its cached value.

use semio_s_artifact_stdio_semio_value_model::schema::snapshot::SemioValueSnapshot;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_exchange_table::spreadsheet::tables;
use semio_s_artifact_stdio_exchange_table::Losses;
use crate::tables::snapshot;
use {semio_plugin::ArtifactDeserializer,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

//#region 🔖️Deserializer
pub struct SemioValueFromXlsx;

impl ArtifactDeserializer for SemioValueFromXlsx {
    type From = XlsxSnapshot;
    type Into = SemioValueSnapshot;
    const FROM: Dialect = Dialect { artifact_kind: "s.stdio.xlsx", standard: StandardId("ecma-376"), subset: SubsetId::ANY };
    const INTO: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("value") };

    async fn deserialize(from: &Self::From) -> Result<Self::Into, store::PackError> {
        let decoded = tables(from, &mut Losses::default()).map_err(|error| store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("xlsx->value: {error}"))))?;
        Ok(snapshot(&decoded))
    }
}

pub fn register() {}
//#endregion 🔖️Deserializer

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
