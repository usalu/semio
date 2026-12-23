//! 📑️ `SemioValueToTsv` — the csv edge's row shapes, tab-separated; a tab or line break inside a cell is refused.

use semio_s_artifact_stdio_semio_value_model::schema::snapshot::SemioValueSnapshot;
use semio_s_artifact_stdio_tsv_snapshot::standards::iana::subsets::any::schema::snapshot::{LineEnding, TsvSnapshot, STDIO_TSV_DOCUMENT_SCHEMA};
use crate::serializers::artifacts::csv::v_rfc4180::any::csv_from_semio;
use crate::tables::refuse;
use {semio_plugin::ArtifactSerializer,semio_framework_artifact_reference::Dialect,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};

//#region 🔖️Serializer
pub struct SemioValueToTsv;

impl ArtifactSerializer for SemioValueToTsv {
    type From = SemioValueSnapshot;
    type Into = TsvSnapshot;
    const FROM: Dialect = Dialect { artifact_kind: "s.stdio.semio", standard: StandardId("v1"), subset: SubsetId("value") };
    const INTO: Dialect = Dialect { artifact_kind: "s.stdio.tsv", standard: StandardId("iana"), subset: SubsetId::ANY };

    async fn serialize(from: &Self::From) -> Result<Self::Into, store::PackError> {
        let nodes: std::collections::HashMap<_, _> = from.nodes.iter().map(|node| (&node.id, &node.value)).collect();
        let csv = csv_from_semio(&from.root, &nodes, &mut Default::default())?;
        let records: Vec<Vec<String>> = csv.records.into_iter().map(|record| record.fields.into_iter().map(|field| field.value).collect()).collect();
        if records.iter().flatten().any(|field| field.contains(['\t', '\r', '\n'])) {
            return Err(refuse("value->tsv: a cell holds a tab or line break, which tab-separated values cannot escape"));
        }
        Ok(TsvSnapshot { schema: STDIO_TSV_DOCUMENT_SCHEMA.into(), records, trailing_newline: true, line_ending: LineEnding::Lf })
    }
}

pub fn register() {}
//#endregion 🔖️Serializer

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
