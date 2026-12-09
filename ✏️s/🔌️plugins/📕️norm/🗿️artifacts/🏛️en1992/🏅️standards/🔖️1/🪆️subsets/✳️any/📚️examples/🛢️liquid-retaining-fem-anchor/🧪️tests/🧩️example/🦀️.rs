#[semio_framework_async_macros::async_test]
async fn primary_asset_is_nonempty() {
    let text = include_str!("../../../../🖼️assets/🛢️liquid-retaining-fem-anchor/🛢️liquid-retaining-fem-anchor/🗣️.dsl.semio");
    assert!(text.len() > 8);
    let snap = <semio_s_artifact_norm_en1992_model::En1992Snapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text).expect("parse liquid example");
    assert!(!snap.members.is_empty());
    assert!(snap.members.iter().any(|m| m.tightness.is_some() || m.kind == semio_s_artifact_norm_en1992_model::MemberKind::LiquidRetaining));
    let report = semio_s_artifact_norm_en1992_inferences::evaluate(&snap);
    assert!(!report.checks.is_empty(), "liquid example must produce checks");
    assert!(
        report.checks.iter().any(|c| c.id.contains("liquid") || c.id.contains("7.3") || c.explanation.en.to_lowercase().contains("crack") || c.explanation.de.to_lowercase().contains("riss")),
        "missing EN 1992-3 crack-class checks: {:?}",
        report.checks.iter().map(|c| c.id.clone()).collect::<Vec<_>>()
    );
}

#[semio_framework_async_macros::async_test]
async fn inference_determinism_law() {
    use semio_s_artifact_norm_en1992_inferences::En1992Inference;
    use semio_s_artifact_norm_en1992_model::En1992Snapshot;
    use protocol::Inference;
    let snapshot = En1992Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    assert_eq!(En1992Inference::infer(&snapshot).expect("valid materialized inference fixture"), En1992Inference::infer(&snapshot).expect("valid materialized inference fixture"));
}

#[semio_framework_async_macros::async_test]
async fn inference_default_law() {
    use semio_s_artifact_norm_en1992_inferences::En1992Inference;
    use semio_s_artifact_norm_en1992_model::En1992Snapshot;
    use protocol::Inference;
    assert_eq!(En1992Inference::infer(&En1992Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De)).expect("valid materialized inference fixture"), En1992Inference::default());
}

/// 🔧️ The op log is a codec-shaped edit script: each line decodes through the artifact's own mutation codec, every id it names is a row of the example, and every edit is admitted and changes the example document.
#[test]
fn op_log_decodes_through_the_codec_and_applies_to_the_example() {
    let text = include_str!("../../🖼️assets/🔧️liquid-retaining-fem-anchor.op.semio");
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some("semio norm.en1992.op v1"));
    let edits: Vec<_> = lines
        .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
        .map(|line| semio_s_artifact_norm_en1992_io::text::mutations::decode_en1992_mutation_json(line).unwrap_or_else(|error| panic!("{line}: {error}")))
        .collect();
    assert!(edits.len() >= 3, "the op log carries its edits");
    let base = semio_s_artifact_norm_en1992_io::text::snapshot::decode_en1992_dsl(crate::liquid_retaining_fem_anchor::PRIMARY_TEXT).expect("the DSL asset decodes");
    let failures = semio_os_store_test_support::mutation_demo_case_failures(&base, edits);
    assert!(failures.is_empty(), "{} op breach(es): {failures:#?}", failures.len());
}

/// 📡️ The snapshot asset is the pack print of the DSL document through the io codecs; with `SEMIO_UPDATE_GOLDEN=1` it is rewritten from the DSL first.
#[test]
fn snapshot_asset_is_the_pack_print_of_the_dsl_document() {
    use semio_s_artifact_norm_en1992_io::binary::snapshot::{decode_en1992_pack, encode_en1992_pack};
    let document = semio_s_artifact_norm_en1992_io::text::snapshot::decode_en1992_dsl(crate::liquid_retaining_fem_anchor::PRIMARY_TEXT).expect("the DSL asset decodes");
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../🛢️liquid-retaining-fem-anchor/🖼️assets/📡️liquid-retaining-fem-anchor.spr.semio");
    if std::env::var_os("SEMIO_UPDATE_GOLDEN").is_some() {
        std::fs::write(path, encode_en1992_pack(&document)).expect("write the snapshot asset");
    }
    let bytes = std::fs::read(path).expect("read the snapshot asset");
    assert!(bytes.len() > 64, "the snapshot asset carries a real document");
    assert!(decode_en1992_pack(&bytes).expect("the snapshot asset decodes") == document);
    assert!(encode_en1992_pack(&document) == bytes, "the snapshot asset is the canonical print of its document");
}
