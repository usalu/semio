//! 🚦️ Compliance gate — examples, locales, paths, remedies, annex divergence for the families this plugin owns.

#![allow(clippy::type_complexity)]

use std::fmt::Write as _;

include!("../../../../🧪️tests/🚦️compliance-gate/🧰️harness/🦀️.rs");
include!("../../../../🧪️tests/🚦️compliance-gate/🔎️gaming/🦀️.rs");

/// 🏷️ Artifact folders of the families this composition gates.
const OWNED_FAMILY_DIRS: &[&str] = &["📇️iso16757", "🏭️vdi3805"];

#[test]
fn compliance_gate_all_families() {
    let mut results = Vec::new();

    results.push(gate_family::<semio_s_artifact_norm_iso16757_editor::Iso16757Family>(
        "iso16757",
        &[
            ("demo", semio_s_artifact_norm_iso16757_examples::demo::PRIMARY_TEXT),
            ("broken", semio_s_artifact_norm_iso16757_examples::broken::PRIMARY_TEXT),
        ],
    ));
    results.push(gate_family::<semio_s_artifact_norm_vdi3805_editor::Vdi3805Family>(
        "vdi3805",
        &[
            ("demo", semio_s_artifact_norm_vdi3805_examples::demo::PRIMARY_TEXT),
            ("nonconforming", semio_s_artifact_norm_vdi3805_examples::nonconforming::PRIMARY_TEXT),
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
