//! 🚦️ Compliance gate — examples, locales, paths, remedies, annex divergence for the families this plugin owns.

#![allow(clippy::type_complexity)]

use std::fmt::Write as _;

include!("../../../../🧪️tests/🚦️compliance-gate/🧰️harness/🦀️.rs");
include!("../../../../🧪️tests/🚦️compliance-gate/🔎️gaming/🦀️.rs");

/// 🏷️ Artifact folders of the families this composition gates.
const OWNED_FAMILY_DIRS: &[&str] = &["🧱️din4108", "🌬️din16798"];

#[test]
fn compliance_gate_all_families() {
    let mut results = Vec::new();

    results.push(gate_family::<semio_s_artifact_norm_din18599_editor::DinV18599Family>(
        "din18599",
        &[
            ("demo", semio_s_artifact_norm_din18599_examples::demo::PRIMARY_TEXT),
            ("compliant_detached", semio_s_artifact_norm_din18599_examples::compliant_detached::PRIMARY_TEXT),
            ("noncompliant_detached", semio_s_artifact_norm_din18599_examples::noncompliant_detached::PRIMARY_TEXT),
            ("cooled_office", semio_s_artifact_norm_din18599_examples::cooled_office::PRIMARY_TEXT),
        ],
    ));
    results.push(gate_family::<semio_s_artifact_norm_din4108_editor::Din4108Family>(
        "din4108",
        &[
            ("demo", semio_s_artifact_norm_din4108_examples::demo::PRIMARY_TEXT),
            ("failing_thin_insulation", semio_s_artifact_norm_din4108_examples::failing_thin_insulation::PRIMARY_TEXT),
        ],
    ));
    results.push(gate_family::<semio_s_artifact_norm_din16798_editor::DinEn16798Family>(
        "din16798",
        &[
            ("compliant_office", semio_s_artifact_norm_din16798_examples::compliant_office::PRIMARY_TEXT),
            ("noncompliant_office", semio_s_artifact_norm_din16798_examples::noncompliant_office::PRIMARY_TEXT),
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
    assert_eq!(results.len(), 3, "gate must cover all 3 families this plugin owns");
    if failed > 0 {
        panic!("{failed}/3 families failed compliance gate:\n{summary}");
    }
}
