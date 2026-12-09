use semio_s_artifact_norm_en1995_schema::checks::timber::evaluate_structure;
use semio_s_artifact_norm_en1995_io::text::snapshot::decode_en1995_dsl;
use semio_s_artifact_norm_en1995_model::En1995Snapshot;

fn decoded() -> En1995Snapshot {
    decode_en1995_dsl(crate::glulam_footbridge::PRIMARY_TEXT).expect("glulam-footbridge DSL decodes")
}

#[semio_framework_async_macros::async_test]
async fn primary_asset_decodes_to_the_compliant_bridge() {
    assert_eq!(decoded(), En1995Snapshot::compliant_bridge());
}

#[semio_framework_async_macros::async_test]
async fn decoded_example_complies_with_every_bridge_check() {
    let snap = decoded();
    let report = evaluate_structure(&snap);
    assert!(report.failing().next().is_none(), "fails: {:?}", report.failing().map(|c| c.id.clone()).collect::<Vec<_>>());
    for prefix in ["en1995.2.a.fatigue.bridge-G1", "en1995.2.b.avert.bridge-G1", "en1995.2.b.ahor.bridge-G1", "en1995.2.uls.bending.bridge-G1", "en1995.2.sls.deflection.bridge-G1"] {
        assert!(report.checks.iter().any(|c| c.id.starts_with(prefix)), "missing {prefix}");
    }
}

#[semio_framework_async_macros::async_test]
async fn inference_determinism_law() {
    use semio_s_artifact_norm_en1995_inferences::En1995Inference;
    use protocol::Inference;
    let snapshot = decoded();
    assert_eq!(En1995Inference::infer(&snapshot).expect("valid materialized inference fixture"), En1995Inference::infer(&snapshot).expect("valid materialized inference fixture"));
}

#[semio_framework_async_macros::async_test]
async fn inference_default_law() {
    use semio_s_artifact_norm_en1995_inferences::En1995Inference;
    use protocol::Inference;
    assert_eq!(En1995Inference::infer(&En1995Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De)).expect("valid materialized inference fixture"), En1995Inference::default());
}

/// 🔧️ The op log is a codec-shaped edit script: each line decodes through the artifact's own mutation codec, every id it names is a row of the example, and every edit is admitted and changes the example document.
#[test]
fn op_log_decodes_through_the_codec_and_applies_to_the_example() {
    let text = include_str!("../../🖼️assets/🔧️glulam-footbridge.op.semio");
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some("semio norm.en1995.op v1"));
    let edits: Vec<_> = lines
        .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
        .map(|line| semio_s_artifact_norm_en1995_io::text::mutations::decode_en1995_mutation_json(line).unwrap_or_else(|error| panic!("{line}: {error}")))
        .collect();
    assert!(edits.len() >= 3, "the op log carries its edits");
    let base = semio_s_artifact_norm_en1995_io::text::snapshot::decode_en1995_dsl(crate::glulam_footbridge::PRIMARY_TEXT).expect("the DSL asset decodes");
    let failures = semio_os_store_test_support::mutation_demo_case_failures(&base, edits);
    assert!(failures.is_empty(), "{} op breach(es): {failures:#?}", failures.len());
}

/// 📡️ The snapshot asset is the pack print of the DSL document through the io codecs; with `SEMIO_UPDATE_GOLDEN=1` it is rewritten from the DSL first.
#[test]
fn snapshot_asset_is_the_pack_print_of_the_dsl_document() {
    use semio_s_artifact_norm_en1995_io::binary::snapshot::{decode_en1995_pack, encode_en1995_pack};
    let document = semio_s_artifact_norm_en1995_io::text::snapshot::decode_en1995_dsl(crate::glulam_footbridge::PRIMARY_TEXT).expect("the DSL asset decodes");
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../🌉️glulam-footbridge/🖼️assets/📡️glulam-footbridge.spr.semio");
    if std::env::var_os("SEMIO_UPDATE_GOLDEN").is_some() {
        std::fs::write(path, encode_en1995_pack(&document)).expect("write the snapshot asset");
    }
    let bytes = std::fs::read(path).expect("read the snapshot asset");
    assert!(bytes.len() > 64, "the snapshot asset carries a real document");
    assert!(decode_en1995_pack(&bytes).expect("the snapshot asset decodes") == document);
    assert!(encode_en1995_pack(&document) == bytes, "the snapshot asset is the canonical print of its document");
}
