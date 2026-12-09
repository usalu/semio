use semio_s_artifact_norm_en1999_inferences::evaluate;
use semio_s_artifact_norm_en1999_io::text::snapshot::decode_en1999_dsl;

#[test]
fn primary_asset_complies_with_no_failing_check() {
    let report = evaluate(&decode_en1999_dsl(crate::aluminium_roof_purlin::PRIMARY_TEXT).expect("aluminium-roof-purlin DSL decodes"));
    assert!(!report.checks.is_empty());
    assert!(report.failing().next().is_none(), "fails: {:?}", report.failing().map(|c| c.id.clone()).collect::<Vec<_>>());
}

#[test]
fn primary_asset_is_the_reference_snapshot() {
    assert_eq!(decode_en1999_dsl(crate::aluminium_roof_purlin::PRIMARY_TEXT).expect("aluminium-roof-purlin DSL decodes"), crate::aluminium_roof_purlin::snapshot());
}

#[test]
fn pack_and_json_twins_equal_the_reference_snapshot() {
    use semio_s_artifact_norm_en1999_io::binary::snapshot::{decode_en1999_pack, encode_en1999_pack};
    use semio_s_artifact_norm_en1999_io::text::snapshot::decode_en1999_snapshot_json;
    let snapshot = crate::aluminium_roof_purlin::snapshot();
    let pack = include_bytes!("../../../../🖼️assets/🏠️aluminium-roof-purlin/🎒️.pack.semio");
    assert_eq!(decode_en1999_pack(pack).expect("pack decodes"), snapshot);
    assert_eq!(encode_en1999_pack(&snapshot), pack);
    assert_eq!(decode_en1999_snapshot_json(include_str!("../../../../🖼️assets/🏠️aluminium-roof-purlin/🏠️aluminium-roof-purlin/🔣️.json")).expect("json decodes"), snapshot);
}

/// 🔧️ The op log is a codec-shaped edit script: each line decodes through the artifact's own mutation codec, every id it names is a row of the example, and every edit is admitted and changes the example document.
#[test]
fn op_log_decodes_through_the_codec_and_applies_to_the_example() {
    let text = include_str!("../../🖼️assets/🔧️aluminium-roof-purlin.op.semio");
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some("semio norm.en1999.op v1"));
    let edits: Vec<_> = lines
        .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
        .map(|line| semio_s_artifact_norm_en1999_io::text::mutations::decode_en1999_mutation_json(line).unwrap_or_else(|error| panic!("{line}: {error}")))
        .collect();
    assert!(edits.len() >= 3, "the op log carries its edits");
    let base = semio_s_artifact_norm_en1999_io::text::snapshot::decode_en1999_dsl(crate::aluminium_roof_purlin::PRIMARY_TEXT).expect("the DSL asset decodes");
    let failures = semio_os_store_test_support::mutation_demo_case_failures(&base, edits);
    assert!(failures.is_empty(), "{} op breach(es): {failures:#?}", failures.len());
}

/// 📡️ The snapshot asset is the pack print of the DSL document through the io codecs; with `SEMIO_UPDATE_GOLDEN=1` it is rewritten from the DSL first.
#[test]
fn snapshot_asset_is_the_pack_print_of_the_dsl_document() {
    use semio_s_artifact_norm_en1999_io::binary::snapshot::{decode_en1999_pack, encode_en1999_pack};
    let document = semio_s_artifact_norm_en1999_io::text::snapshot::decode_en1999_dsl(crate::aluminium_roof_purlin::PRIMARY_TEXT).expect("the DSL asset decodes");
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../🏠️aluminium-roof-purlin/🖼️assets/📡️aluminium-roof-purlin.spr.semio");
    if std::env::var_os("SEMIO_UPDATE_GOLDEN").is_some() {
        std::fs::write(path, encode_en1999_pack(&document)).expect("write the snapshot asset");
    }
    let bytes = std::fs::read(path).expect("read the snapshot asset");
    assert!(bytes.len() > 64, "the snapshot asset carries a real document");
    assert!(decode_en1999_pack(&bytes).expect("the snapshot asset decodes") == document);
    assert!(encode_en1999_pack(&document) == bytes, "the snapshot asset is the canonical print of its document");
}
