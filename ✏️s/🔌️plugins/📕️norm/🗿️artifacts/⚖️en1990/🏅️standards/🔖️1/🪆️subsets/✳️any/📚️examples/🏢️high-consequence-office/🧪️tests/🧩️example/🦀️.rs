use semio_s_artifact_norm_en1990_inferences::evaluate;
use semio_s_artifact_norm_en1990_io::text::snapshot::decode_en1990_dsl;

fn decoded() -> semio_s_artifact_norm_en1990_model::En1990Snapshot {
    decode_en1990_dsl(crate::high_consequence_office::PRIMARY_TEXT).expect("high-consequence-office DSL decodes")
}

#[test]
fn primary_asset_decodes_to_the_reference_snapshot() {
    assert_eq!(decoded(), crate::high_consequence_office::reference_snapshot());
}

#[test]
fn decoded_example_fails_the_claimed_checks_with_remedies() {
    let report = evaluate(&decoded());
    let failing: Vec<_> = report.failing().collect();
    for id in ["en1990.annex-c.beta", "en1990.str.beam-B1.6.10a", "en1990.a14.deflection.beam-B1"] {
        assert!(failing.iter().any(|c| c.id == id), "{id} must fail; failing: {:?}", failing.iter().map(|c| c.id.clone()).collect::<Vec<_>>());
    }
    for check in &failing {
        assert!(!check.remedies.is_empty(), "{} has no remedy", check.id);
    }
}

/// 🔧️ The op log is a codec-shaped edit script: each line decodes through the artifact's own mutation codec, every id it names is a row of the example, and every edit is admitted and changes the example document.
#[test]
fn op_log_decodes_through_the_codec_and_applies_to_the_example() {
    let text = include_str!("../../🖼️assets/🔧️high-consequence-office.op.semio");
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some("semio norm.en1990.op v1"));
    let edits: Vec<_> = lines
        .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
        .map(|line| semio_s_artifact_norm_en1990_io::text::mutations::decode_en1990_mutation_json(line).unwrap_or_else(|error| panic!("{line}: {error}")))
        .collect();
    assert!(edits.len() >= 3, "the op log carries its edits");
    let base = semio_s_artifact_norm_en1990_io::text::snapshot::decode_en1990_dsl(crate::high_consequence_office::PRIMARY_TEXT).expect("the DSL asset decodes");
    let failures = semio_os_store_test_support::mutation_demo_case_failures(&base, edits);
    assert!(failures.is_empty(), "{} op breach(es): {failures:#?}", failures.len());
}

/// 📡️ The snapshot asset is the pack print of the DSL document through the io codecs; with `SEMIO_UPDATE_GOLDEN=1` it is rewritten from the DSL first.
#[test]
fn snapshot_asset_is_the_pack_print_of_the_dsl_document() {
    use semio_s_artifact_norm_en1990_io::binary::snapshot::{decode_en1990_pack, encode_en1990_pack};
    let document = semio_s_artifact_norm_en1990_io::text::snapshot::decode_en1990_dsl(crate::high_consequence_office::PRIMARY_TEXT).expect("the DSL asset decodes");
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../🏢️high-consequence-office/🖼️assets/📡️high-consequence-office.spr.semio");
    if std::env::var_os("SEMIO_UPDATE_GOLDEN").is_some() {
        std::fs::write(path, encode_en1990_pack(&document)).expect("write the snapshot asset");
    }
    let bytes = std::fs::read(path).expect("read the snapshot asset");
    assert!(bytes.len() > 64, "the snapshot asset carries a real document");
    assert!(decode_en1990_pack(&bytes).expect("the snapshot asset decodes") == document);
    assert!(encode_en1990_pack(&document) == bytes, "the snapshot asset is the canonical print of its document");
}
