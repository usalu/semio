use super::*;
use semio_s_artifact_stdio_docx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::insert_style;
use semio_s_artifact_stdio_docx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::DocxStyle;
use semio_s_artifact_stdio_docx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::DocxInference;
use semio_s_artifact_stdio_docx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::DocxMutation;
use semio_s_artifact_stdio_docx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::DocxSnapshot;
use protocol::Inference;

use semio_os_store_test_support::{self, ExampleAsset, IoFidelityClass, SubsetRoundtripSpec};

#[semio_framework_async_macros::async_test]
async fn demo_source_nonempty() {
    assert!(!PRIMARY_TEXT.is_empty());
    let _ = source();
}

struct DocxAnyRoundtrip;

impl SubsetRoundtripSpec for DocxAnyRoundtrip {
    type Snapshot = DocxSnapshot;
    type Mutation = DocxMutation;
    type Inference = DocxInference;

    async fn dialect() -> semio_framework_artifact_reference::ArtifactDialect {
        semio_framework_artifact_reference::ArtifactDialect { artifact_kind: "s.stdio.docx".into(), standard: "ecma-376".into(), subset: "*".into() }
    }

    async fn fidelity() -> IoFidelityClass {
        IoFidelityClass::Exact
    }

    async fn drops() -> &'static [&'static str] {
        &[]
    }

    async fn parse_native(asset: &ExampleAsset<'_>) -> Result<Self::Snapshot, String> {
        crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_docx(asset.bytes).map_err(|e| e.to_string())
    }

    async fn export_native(snapshot: &Self::Snapshot) -> Result<Vec<u8>, String> {
        crate::standards::v_ecma_376::subsets::base::io::export::serializers::encode_docx(snapshot).map_err(|e| e.to_string())
    }

    async fn reimport_native(bytes: &[u8]) -> Result<Self::Snapshot, String> {
        crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_docx(bytes).map_err(|e| e.to_string())
    }

    async fn infer(snapshot: &Self::Snapshot) -> Result<Self::Inference, semio_framework_value::ValueError> {
        DocxInference::infer(snapshot)
    }

    async fn sample_mutations(_snapshot: &Self::Snapshot) -> Vec<Self::Mutation> {
        vec![DocxMutation::InsertStyle(insert_style::InsertStyle { style: DocxStyle { id: "semio-sample".into(), name: "Semio Sample".into(), based_on: None } })]
    }

    async fn validate_payload(bytes: &[u8]) -> Result<(), Vec<String>> {
        crate::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_docx(bytes).map(|_| ()).map_err(|e| vec![e.to_string()])
    }

    async fn validate_negative(_bytes: &[u8]) -> Result<Vec<String>, String> {
        Err("SKIP:owning subset has no negative fixture".into())
    }
}

#[semio_framework_async_macros::async_test]
async fn demo_subset_integrated_roundtrip() {
    let asset = ExampleAsset { bytes: NATIVE_BYTES, text: None, provenance: "✳️any/📚️examples/🎬️demo/🖼️assets/📜️example.docx" };
    semio_os_store_test_support::assert_subset_roundtrip::<DocxAnyRoundtrip>(&asset, None).await;
}
