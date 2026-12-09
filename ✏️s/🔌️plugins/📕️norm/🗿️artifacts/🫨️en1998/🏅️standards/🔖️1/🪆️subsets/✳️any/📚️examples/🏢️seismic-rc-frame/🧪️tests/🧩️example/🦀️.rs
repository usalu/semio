#[semio_framework_async_macros::async_test]
async fn primary_asset_is_nonempty() {
    let text = include_str!("../../../../🖼️assets/🏢️seismic-rc-frame/🏢️seismic-rc-frame/🗣️.dsl.semio");
    assert!(text.len() > 8);
}

#[semio_framework_async_macros::async_test]
async fn inference_determinism_law() {
    use semio_s_artifact_norm_en1998_inferences::En1998Inference;
    use semio_s_artifact_norm_en1998_model::En1998Snapshot;
    use protocol::Inference;
    let snapshot = En1998Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    assert_eq!(En1998Inference::infer(&snapshot).expect("valid materialized inference fixture"), En1998Inference::infer(&snapshot).expect("valid materialized inference fixture"));
}

#[semio_framework_async_macros::async_test]
async fn inference_default_law() {
    use semio_s_artifact_norm_en1998_inferences::En1998Inference;
    use semio_s_artifact_norm_en1998_model::En1998Snapshot;
    use protocol::Inference;
    assert_eq!(En1998Inference::infer(&En1998Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De)).expect("valid materialized inference fixture"), En1998Inference::default());
}

/// 🖼️ Every en1998 example asset (what the picker, the descriptor and `setActiveExample` load) decodes to exactly its
/// code-built snapshot (what the compliance gate evaluates) — the August flat-format assets stopped parsing when the
/// snapshot moved to `layout = "lines"`, and the old hand-kept `setActiveExample` arms hid it by loading the constructors.
#[semio_framework_async_macros::async_test]
async fn every_example_asset_decodes_to_its_code_built_snapshot() {
    for (id, text, snapshot) in [
        (crate::seismic_rc_frame::ID, crate::seismic_rc_frame::PRIMARY_TEXT, crate::seismic_rc_frame::snapshot()),
        (crate::seismic_rc_frame_fail::ID, crate::seismic_rc_frame_fail::PRIMARY_TEXT, crate::seismic_rc_frame_fail::snapshot()),
        (crate::seismic_multipart::ID, crate::seismic_multipart::PRIMARY_TEXT, crate::seismic_multipart::snapshot()),
        (crate::seismic_multipart_fail::ID, crate::seismic_multipart_fail::PRIMARY_TEXT, crate::seismic_multipart_fail::snapshot()),
    ] {
        let decoded = semio_s_artifact_norm_en1998_io::text::snapshot::decode_en1998_dsl(text).unwrap_or_else(|error| panic!("{id}: {error}"));
        assert!(decoded == snapshot, "{id}: the committed asset must be the code-built snapshot");
    }
}

/// 🎒️ The committed binary twin decodes to the code-built snapshot; with `SEMIO_UPDATE_GOLDEN=1` it is rewritten from the committed DSL text first.
#[semio_framework_async_macros::async_test]
async fn committed_pack_twin_matches_the_code_built_snapshot() {
    use semio_s_artifact_norm_en1998_io::binary::snapshot::{decode_en1998_pack, encode_en1998_pack};
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../🖼️assets/🏢️seismic-rc-frame/🎒️.pack.semio");
    if std::env::var_os("SEMIO_UPDATE_GOLDEN").is_some() {
        let decoded = semio_s_artifact_norm_en1998_io::text::snapshot::decode_en1998_dsl(crate::seismic_rc_frame::PRIMARY_TEXT).expect("committed DSL text");
        std::fs::write(path, encode_en1998_pack(&decoded)).expect("write committed pack twin");
    }
    let bytes = std::fs::read(path).expect("read committed pack twin");
    assert!(decode_en1998_pack(&bytes).expect("decode committed pack twin") == crate::seismic_rc_frame::snapshot());
}

/// 🌋️ The showcase asset (picker-only, no code-built twin) decodes through the production decoder.
#[semio_framework_async_macros::async_test]
async fn showcase_asset_decodes() {
    let text = include_str!("../../../../🖼️assets/🏢️seismic-showcase/🏢️seismic-showcase/🗣️.dsl.semio");
    semio_s_artifact_norm_en1998_io::text::snapshot::decode_en1998_dsl(text).unwrap_or_else(|error| panic!("seismic-showcase: {error}"));
}

#[test]
fn primary_asset_has_no_failing_check() {
    let snap = semio_s_artifact_norm_en1998_io::text::snapshot::decode_en1998_dsl(crate::seismic_rc_frame::PRIMARY_TEXT).expect("decodes");
    let report = semio_s_artifact_norm_en1998_inferences::evaluate(&snap);
    let fails: Vec<_> = report.failing().map(|c| c.id.clone()).collect();
    assert!(!report.checks.is_empty(), "the compliant RC frame emits checks");
    assert!(fails.is_empty(), "fails={fails:?}");
}

/// 🔧️ The op log is a codec-shaped edit script: each line decodes through the artifact's own mutation codec, every id it names is a row of the example, and every edit is admitted and changes the example document.
#[test]
fn op_log_decodes_through_the_codec_and_applies_to_the_example() {
    let text = include_str!("../../🖼️assets/🔧️seismic-rc-frame.op.semio");
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some("semio norm.en1998.op v1"));
    let edits: Vec<_> = lines
        .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
        .map(|line| semio_s_artifact_norm_en1998_io::text::mutations::decode_en1998_mutation_json(line).unwrap_or_else(|error| panic!("{line}: {error}")))
        .collect();
    assert!(edits.len() >= 3, "the op log carries its edits");
    let base = semio_s_artifact_norm_en1998_io::text::snapshot::decode_en1998_dsl(crate::seismic_rc_frame::PRIMARY_TEXT).expect("the DSL asset decodes");
    let failures = semio_os_store_test_support::mutation_demo_case_failures(&base, edits);
    assert!(failures.is_empty(), "{} op breach(es): {failures:#?}", failures.len());
}

/// 📡️ The snapshot asset is the pack print of the DSL document through the io codecs; with `SEMIO_UPDATE_GOLDEN=1` it is rewritten from the DSL first.
#[test]
fn snapshot_asset_is_the_pack_print_of_the_dsl_document() {
    use semio_s_artifact_norm_en1998_io::binary::snapshot::{decode_en1998_pack, encode_en1998_pack};
    let document = semio_s_artifact_norm_en1998_io::text::snapshot::decode_en1998_dsl(crate::seismic_rc_frame::PRIMARY_TEXT).expect("the DSL asset decodes");
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../🏢️seismic-rc-frame/🖼️assets/📡️seismic-rc-frame.spr.semio");
    if std::env::var_os("SEMIO_UPDATE_GOLDEN").is_some() {
        std::fs::write(path, encode_en1998_pack(&document)).expect("write the snapshot asset");
    }
    let bytes = std::fs::read(path).expect("read the snapshot asset");
    assert!(bytes.len() > 64, "the snapshot asset carries a real document");
    assert!(decode_en1998_pack(&bytes).expect("the snapshot asset decodes") == document);
    assert!(encode_en1998_pack(&document) == bytes, "the snapshot asset is the canonical print of its document");
}
