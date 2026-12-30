/// 🏷️ The compliant example has no failure and no input error, compares its walls, and every row that is no pass says why; a compared row whose cited values are all confirmed brings the demand for a pass back.
#[test]
fn compliant_example_dsl_asset_parses_and_keeps_its_promise() {
    let text = crate::loadbearing_wall::PRIMARY_TEXT;
    assert!(text.len() > 40, "DSL asset too short");
    let doc = <semio_s_artifact_norm_en1996_model::En1996Snapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text).expect("parse loadbearing DSL asset");
    assert_eq!(doc.walls[0].id, "wall-north");
    let report = semio_s_artifact_norm_en1996_inferences::evaluate(&doc);
    assert_eq!(report.summary.fail, 0, "compliant DSL must not Fail: {:?}", report.failing().map(|c| c.id.clone()).collect::<Vec<_>>());
    let compared: Vec<_> = report.checks.iter().filter(|check| check.rated_utilisation().is_some()).collect();
    assert!(compared.len() > 10, "compliant DSL must compare its walls: {}", compared.len());
    for check in compared {
        assert!(!check.ndps().is_empty(), "{} compares without a registry row", check.id);
    }
    let confirmed = report.checks.iter().filter(|check| check.rated_utilisation().is_some() && !check.unverified_basis()).count();
    assert!(confirmed == 0 || report.summary.pass > 0, "{confirmed} compared rows rest on confirmed values only, none passes");
    for check in &report.checks {
        let status = format!("{:?}", check.status);
        let reason = !check.explanation.en.trim().is_empty() && !check.explanation.en.starts_with("Check of ") && !check.explanation.de.trim().is_empty();
        let named = check.unverified_basis() && check.ndps().iter().any(|id| check.explanation.en.contains(id.as_str()));
        match status.as_str() {
            "UnverifiedBasis" => assert!(named || (check.evidence_only && reason && !check.remedies.is_empty()), "{} is open without a named value or reason: {}", check.id, check.explanation.en),
            "Warning" => assert!(reason && !check.remedies.is_empty(), "{} warns without a reason", check.id),
            _ => {}
        }
    }
}

/// 🔖️ The strength rows of the example compare complete input and stay `UnverifiedBasis` for one reason: a norm value they cite is not confirmed in print. A missing entry, another utilisation or a confirmed value turns this red.
#[test]
fn strength_rows_are_complete_and_wait_only_for_confirmed_norm_values() {
    let doc = semio_s_artifact_norm_en1996_io::text::snapshot::decode_en1996_dsl(crate::loadbearing_wall::PRIMARY_TEXT).expect("the DSL asset decodes");
    let report = semio_s_artifact_norm_en1996_inferences::evaluate(&doc);
    for (id, utilization, open_value) in [
        ("en1996.6.1.2.compression.wall-north.ulsinz", 0.08228969658299906, "ndp.en1996.m12.einit"),
        ("en1996.6.1.2.compression.mid.wall-north.ulsinz", 0.07191011980516573, "ndp.en1996.m06.creep"),
        ("en1996.5.5.1.slenderness.wall-north", 0.21423890169453233, "ndp.en1996.m11.limit"),
        ("en1996.3.simplified.wall-north", 0.09049075475557268, "ndp.en1996.m81.phis"),
    ] {
        let check = report.checks.iter().find(|check| check.id == id).unwrap_or_else(|| panic!("{id} is missing"));
        assert_eq!(format!("{:?}", check.status), "UnverifiedBasis", "{id}");
        assert!(!check.evidence_only, "{id} compares demand and resistance, no entry is missing");
        assert!((check.utilization - utilization).abs() < 1e-6, "{id}: {} instead of {utilization}", check.utilization);
        assert!(check.unverified_basis() && check.ndps().iter().any(|cited| cited == open_value), "{id} cites {open_value}: {:?}", check.ndps());
    }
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
