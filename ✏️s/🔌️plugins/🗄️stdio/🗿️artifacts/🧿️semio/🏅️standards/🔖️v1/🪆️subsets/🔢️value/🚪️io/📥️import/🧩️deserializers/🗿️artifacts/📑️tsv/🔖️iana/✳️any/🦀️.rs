//! 📑️ `SemioValueFromTsv` — the first record names the keys, every cell is text.

use semio_s_artifact_stdio_semio_value_model::schema::snapshot::{SemioValueSnapshot, STDIO_SEMIOVALUE_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_tsv_snapshot::standards::iana::subsets::any::schema::snapshot::TsvSnapshot;
use semio_s_artifact_stdio_csv::schema::snapshot::{CsvField, CsvRecord};
use semio_s_artifact_stdio_csv::{CsvSnapshot, STDIO_CSV_DOCUMENT_SCHEMA};
use crate::deserializers::artifacts::csv::v_rfc4180::any::semio_value_from_csv;
use {semio_plugin::ArtifactDeserializer,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

//#region 🔖️Deserializer
pub struct SemioValueFromTsv;

impl ArtifactDeserializer for SemioValueFromTsv {
    type From = TsvSnapshot;
    type Into = SemioValueSnapshot;
    const FROM: Dialect = Dialect { artifact_kind: "s.stdio.tsv", standard: StandardId("iana"), subset: SubsetId::ANY };
    const INTO: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("value") };

    async fn deserialize(from: &Self::From) -> Result<Self::Into, store::PackError> {
        let records = from.records.iter().map(|record| CsvRecord { fields: record.iter().map(|value| CsvField { value: value.clone(), quoted: false }).collect() }).collect();
        let csv = CsvSnapshot { schema: STDIO_CSV_DOCUMENT_SCHEMA.into(), has_header: true, records };
        Ok(SemioValueSnapshot { schema: STDIO_SEMIOVALUE_DOCUMENT_SCHEMA.into(), root: semio_value_from_csv(&csv), nodes: Vec::new() })
    }
}

pub fn register() {}
//#endregion 🔖️Deserializer

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
