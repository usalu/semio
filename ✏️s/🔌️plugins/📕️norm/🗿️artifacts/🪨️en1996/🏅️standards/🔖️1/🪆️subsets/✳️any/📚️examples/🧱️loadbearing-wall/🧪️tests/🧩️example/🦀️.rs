#[test]
fn compliant_example_dsl_asset_parses_and_passes() {
    let text = crate::loadbearing_wall::PRIMARY_TEXT;
    assert!(text.len() > 40, "DSL asset too short");
    let doc = <semio_s_artifact_norm_en1996_model::En1996Snapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text).expect("parse loadbearing DSL asset");
    assert_eq!(doc.walls[0].id, "wall-north");
    let report = semio_s_artifact_norm_en1996_inferences::evaluate(&doc);
    assert_eq!(report.summary.fail, 0, "compliant DSL must not Fail: {:?}", report.failing().map(|c| c.id.clone()).collect::<Vec<_>>());
    assert!(report.summary.pass > 0, "compliant DSL must verify at least one check");
}

/// 🔧️ The op log is a codec-shaped edit script: each line decodes through the artifact's own mutation codec, every id it names is a row of the example, and every edit is admitted and changes the example document.
#[test]
fn op_log_decodes_through_the_codec_and_applies_to_the_example() {
    let text = include_str!("../../🖼️assets/🔧️loadbearing-wall.op.semio");
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some("semio norm.en1996.op v1"));
    let edits: Vec<_> = lines
        .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
        .map(|line| semio_s_artifact_norm_en1996_io::text::mutations::decode_en1996_mutation_json(line).unwrap_or_else(|error| panic!("{line}: {error}")))
        .collect();
    assert!(edits.len() >= 3, "the op log carries its edits");
    let base = semio_s_artifact_norm_en1996_io::text::snapshot::decode_en1996_dsl(crate::loadbearing_wall::PRIMARY_TEXT).expect("the DSL asset decodes");
    let failures = semio_os_store_test_support::mutation_demo_case_failures(&base, edits);
    assert!(failures.is_empty(), "{} op breach(es): {failures:#?}", failures.len());
}

/// 📡️ The snapshot asset is the pack print of the DSL document through the io codecs; with `SEMIO_UPDATE_GOLDEN=1` it is rewritten from the DSL first.
#[test]
fn snapshot_asset_is_the_pack_print_of_the_dsl_document() {
    use semio_s_artifact_norm_en1996_io::binary::snapshot::{decode_en1996_pack, encode_en1996_pack};
    let document = semio_s_artifact_norm_en1996_io::text::snapshot::decode_en1996_dsl(crate::loadbearing_wall::PRIMARY_TEXT).expect("the DSL asset decodes");
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../🧱️loadbearing-wall/🖼️assets/📡️loadbearing-wall.spr.semio");
    if std::env::var_os("SEMIO_UPDATE_GOLDEN").is_some() {
        std::fs::write(path, encode_en1996_pack(&document)).expect("write the snapshot asset");
    }
    let bytes = std::fs::read(path).expect("read the snapshot asset");
    assert!(bytes.len() > 64, "the snapshot asset carries a real document");
    assert!(decode_en1996_pack(&bytes).expect("the snapshot asset decodes") == document);
    assert!(encode_en1996_pack(&document) == bytes, "the snapshot asset is the canonical print of its document");
}
