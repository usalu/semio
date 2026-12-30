use super::tests::documents;
use crate::En1993Family;
use semio_s_artifact_norm_en1993_scene as scene;
use semio_s_plugin_norm_compliance::incremental_evaluation::{evaluate_units, UnitSource};
use semio_s_artifact_norm_en1993_examples::{heb240_compliant, high_strength_connection};
use semio_s_artifact_norm_en1993_io::text::snapshot::decode_en1993_dsl;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;
use semio_s_plugin_norm_structural_scene::projection::refusal::REFUSAL_NOTE_ID;
use semio_s_plugin_norm_structural_scene::projection_kit::{audit_owners, ownership_audit};

/// 🎬️ The demo documents, both complete showcases, the two stored examples and a document without any row.
fn drawn_documents() -> Vec<En1993Snapshot> {
    let mut all = documents();
    all.extend([En1993Snapshot::annex_showcase(), semio_s_artifact_norm_en1993_showcase::full_showcase()]);
    all.extend([heb240_compliant::PRIMARY_TEXT, high_strength_connection::PRIMARY_TEXT].map(|text| decode_en1993_dsl(text).expect("stored example")));
    let mut empty = all[2].clone();
    empty.materials.clear();
    empty.sections.clear();
    empty.load_cases.clear();
    empty.member_actions.clear();
    all.push(empty);
    all
}

#[test]
fn every_check_of_every_demo_document_has_an_owner_or_is_documented_global_and_a_failure_colours_its_entity() {
    for document in drawn_documents() {
        let report = evaluate_units::<En1993Family>(&document);
        let drawn = scene::live_scene_of(&document, &report);
        assert!(drawn.annotations.iter().all(|a| a.id() != REFUSAL_NOTE_ID), "the scene is refused: {}", drawn.description.en);
        let owners = audit_owners(&document, &scene::entities_of(&document));
        let audit = ownership_audit(&report, &drawn, &owners, |id| En1993Family::OWNERS.is_document_level(id));
        assert!(audit.is_clean(), "{audit:?}");
    }
}
