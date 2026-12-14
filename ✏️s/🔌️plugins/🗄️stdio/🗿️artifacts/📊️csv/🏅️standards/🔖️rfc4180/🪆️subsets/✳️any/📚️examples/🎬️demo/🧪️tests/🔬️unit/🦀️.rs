use crate::standards::v_rfc4180::subsets::any::examples::demo::*;
use crate::schema::snapshot::{CsvField, CsvRecord};
use crate::standards::v_rfc4180::subsets::any::schema::inferences::CsvInference;
use crate::{CsvMutation, CsvSnapshot};
use protocol::Inference;

use semio_os_store_test_support::{self, ExampleAsset, IoFidelityClass, SubsetRoundtripSpec};

#[semio_framework_async_macros::async_test]
async fn demo_source_nonempty() {
    assert!(!PRIMARY_TEXT.is_empty());
    let _ = source();
}

struct CsvAnyRoundtrip;

impl SubsetRoundtripSpec for CsvAnyRoundtrip {
    type Snapshot = CsvSnapshot;
    type Mutation = CsvMutation;
    type Inference = CsvInference;

    async fn dialect() -> semio_framework_artifact_reference::ArtifactDialect {
        semio_framework_artifact_reference::ArtifactDialect { artifact_kind: "s.stdio.csv".into(), standard: "rfc4180".into(), subset: "*".into() }
    }

    async fn fidelity() -> IoFidelityClass {
        IoFidelityClass::Exact
    }

    async fn drops() -> &'static [&'static str] {
        &[]
    }

    async fn parse_native(asset: &ExampleAsset<'_>) -> Result<Self::Snapshot, String> {
        let text = std::str::from_utf8(asset.bytes).map_err(|e| e.to_string())?;
        Ok(crate::standards::v_rfc4180::subsets::any::io::text::snapshot::decode_csv_with(text, true))
    }

    async fn export_native(snapshot: &Self::Snapshot) -> Result<Vec<u8>, String> {
        Ok(crate::standards::v_rfc4180::subsets::any::io::text::snapshot::encode_csv(snapshot).into_bytes())
    }

    async fn reimport_native(bytes: &[u8]) -> Result<Self::Snapshot, String> {
        let text = std::str::from_utf8(bytes).map_err(|e| e.to_string())?;
        Ok(crate::standards::v_rfc4180::subsets::any::io::text::snapshot::decode_csv_with(text, true))
    }

    async fn infer(snapshot: &Self::Snapshot) -> Result<Self::Inference, semio_framework_value::ValueError> {
        CsvInference::infer(snapshot)
    }

    async fn sample_mutations(snapshot: &Self::Snapshot) -> Vec<Self::Mutation> {
        vec![CsvMutation::InsertRecord(crate::schema::mutations::insert_record::InsertRecord { index: snapshot.records.len(), record: CsvRecord { fields: vec![CsvField { value: "roundtrip".into(), quoted: false }] } })]
    }

    async fn validate_payload(bytes: &[u8]) -> Result<(), Vec<String>> {
        std::str::from_utf8(bytes).map_err(|e| vec![e.to_string()]).and_then(|text| crate::standards::v_rfc4180::subsets::any::io::text::snapshot::decode_csv(text).map_err(|e| vec![e])).map(|_| ())
    }

    async fn validate_negative(_bytes: &[u8]) -> Result<Vec<String>, String> {
        Err("SKIP:owning subset has no negative fixture".into())
    }
}

#[semio_framework_async_macros::async_test]
async fn demo_subset_integrated_roundtrip() {
    let asset = ExampleAsset { bytes: NATIVE_BYTES, text: Some(std::str::from_utf8(NATIVE_BYTES).expect("utf-8 csv")), provenance: "✳️any/📚️examples/🎬️demo/🖼️assets/🧪️example/📊️.csv" };
    semio_os_store_test_support::assert_subset_roundtrip::<CsvAnyRoundtrip>(&asset, None).await;
}

#[test]
fn the_shipped_op_decodes_to_the_record_insertion() {
    let mutation = <CsvMutation as protocol::OpBinary>::decode_op(SPR_BYTES).expect("decode shipped op");
    let CsvMutation::InsertRecord(insert) = mutation else { panic!("expected an insert-record op") };
    assert_eq!(insert.index, 1);
    assert_eq!(insert.record.fields.iter().map(|field| field.value.as_str()).collect::<Vec<_>>(), ["gamma", "a longer note that rides along with the freshly inserted record", "kept-quoted"]);
    assert_eq!(<CsvMutation as protocol::OpBinary>::encode_op(&CsvMutation::InsertRecord(insert)).expect("encode op"), SPR_BYTES);
}
