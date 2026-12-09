/// 🚨️ The DSL primary asset decodes through the io codec of the artifact and the evaluated frame fails at least two checks.
#[test]
fn primary_asset_decodes_and_fails_compliance() {
    use semio_s_artifact_norm_en1993_inferences::evaluate;
    use semio_s_artifact_norm_en1993_io::text::snapshot::decode_en1993_dsl;
    let snapshot = decode_en1993_dsl(crate::high_strength_connection::PRIMARY_TEXT).expect("decode non-compliant DSL");
    let report = evaluate(&snapshot);
    assert!(!report.complies());
    assert!(report.failing().count() >= 2, "expected ≥2 fails, got {}", report.failing().count());
}

#[semio_framework_async_macros::async_test]
async fn inference_determinism_law() {
    use semio_s_artifact_norm_en1993_inferences::En1993Inference;
    use semio_s_artifact_norm_en1993_model::En1993Snapshot;
    use protocol::Inference;
    let snapshot = En1993Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    assert_eq!(En1993Inference::infer(&snapshot).expect("valid materialized inference fixture"), En1993Inference::infer(&snapshot).expect("valid materialized inference fixture"));
}

#[semio_framework_async_macros::async_test]
async fn inference_default_law() {
    use semio_s_artifact_norm_en1993_inferences::En1993Inference;
    use semio_s_artifact_norm_en1993_model::En1993Snapshot;
    use protocol::Inference;
    assert_eq!(En1993Inference::infer(&En1993Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De)).expect("valid materialized inference fixture"), En1993Inference::default());
}

/// 🔧️ The op log is a codec-shaped edit script: each line decodes through the artifact's own mutation codec, every id it names is a row of the example, and every edit is admitted and changes the example document.
#[test]
fn op_log_decodes_through_the_codec_and_applies_to_the_example() {
    let text = include_str!("../../🖼️assets/🔧️high-strength-connection.op.semio");
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some("semio norm.en1993.op v1"));
    let edits: Vec<_> = lines
        .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
        .map(|line| semio_s_artifact_norm_en1993_io::text::mutations::decode_en1993_mutation_json(line).unwrap_or_else(|error| panic!("{line}: {error}")))
        .collect();
    assert!(edits.len() >= 3, "the op log carries its edits");
    let base = semio_s_artifact_norm_en1993_io::text::snapshot::decode_en1993_dsl(crate::high_strength_connection::PRIMARY_TEXT).expect("the DSL asset decodes");
    let failures = semio_os_store_test_support::mutation_demo_case_failures(&base, edits);
    assert!(failures.is_empty(), "{} op breach(es): {failures:#?}", failures.len());
}

/// 📡️ The snapshot asset is the pack print of the DSL document through the io codecs; with `SEMIO_UPDATE_GOLDEN=1` it is rewritten from the DSL first.
#[test]
fn snapshot_asset_is_the_pack_print_of_the_dsl_document() {
    use semio_s_artifact_norm_en1993_io::binary::snapshot::{decode_en1993_pack, encode_en1993_pack};
    let document = semio_s_artifact_norm_en1993_io::text::snapshot::decode_en1993_dsl(crate::high_strength_connection::PRIMARY_TEXT).expect("the DSL asset decodes");
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../🔩️high-strength-connection/🖼️assets/📡️high-strength-connection.spr.semio");
    if std::env::var_os("SEMIO_UPDATE_GOLDEN").is_some() {
        std::fs::write(path, encode_en1993_pack(&document)).expect("write the snapshot asset");
    }
    let bytes = std::fs::read(path).expect("read the snapshot asset");
    assert!(bytes.len() > 64, "the snapshot asset carries a real document");
    assert!(decode_en1993_pack(&bytes).expect("the snapshot asset decodes") == document);
    assert!(encode_en1993_pack(&document) == bytes, "the snapshot asset is the canonical print of its document");
}
