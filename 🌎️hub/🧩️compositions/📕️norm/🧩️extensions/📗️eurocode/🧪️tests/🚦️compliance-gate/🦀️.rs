//! 🚦️ Compliance gate — examples, locales, paths, remedies, annex divergence for the families this plugin owns.

#![allow(clippy::type_complexity)]

use std::fmt::Write as _;

include!("../../../../🧪️tests/🚦️compliance-gate/🧰️harness/🦀️.rs");

#[test]
fn compliance_gate_all_families() {
    let mut results = Vec::new();

    results.push(gate_family::<semio_s_artifact_norm_en1990_editor::En1990Family>(
        "en1990",
        &[
            (
                "high_consequence_office",
                semio_s_artifact_norm_en1990_examples::high_consequence_office::PRIMARY_TEXT,
            ),
            (
                "road_bridge_compliant",
                semio_s_artifact_norm_en1990_examples::road_bridge_compliant::PRIMARY_TEXT,
            ),
            (
                "road_bridge_failing",
                semio_s_artifact_norm_en1990_examples::road_bridge_failing::PRIMARY_TEXT,
            ),
        ],
    ));
    results.push(gate_family::<semio_s_artifact_norm_en1991_editor::En1991Family>(
        "en1991",
        &[
            ("de_office_compliant", semio_s_artifact_norm_en1991_examples::de_office_compliant::PRIMARY_TEXT),
            ("multi_fail_noncompliant", semio_s_artifact_norm_en1991_examples::multi_fail_noncompliant::PRIMARY_TEXT),
        ],
    ));

    let mut summary = String::new();
    let mut failed = 0usize;
    for result in &results {
        let _ = writeln!(summary, "{}", result.summary());
        if !result.ok() {
            failed += 1;
        }
    }
    assert_eq!(results.len(), 2, "gate must cover all 2 families this plugin owns");
    if failed > 0 {
        panic!("{failed}/2 families failed compliance gate:\n{summary}");
    }
}
