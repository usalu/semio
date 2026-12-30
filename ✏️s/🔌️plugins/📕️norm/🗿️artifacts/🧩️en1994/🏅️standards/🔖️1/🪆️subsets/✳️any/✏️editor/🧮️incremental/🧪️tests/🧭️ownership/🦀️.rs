use super::tests::documents;
use crate::En1994Family;
use semio_s_artifact_norm_en1994_examples::{composite_bridge_girder, composite_floor_beam, composite_floor_beam_failing};
use semio_s_artifact_norm_en1994_io::text::snapshot::decode_en1994_dsl;
use semio_s_artifact_norm_en1994_model::En1994Snapshot;
use semio_s_artifact_norm_en1994_scene as scene;
use semio_s_plugin_norm_compliance::incremental_evaluation::{evaluate_units, UnitSource};
use semio_s_plugin_norm_structural_scene::projection::refusal::REFUSAL_NOTE_ID;
use semio_s_plugin_norm_structural_scene::projection_kit::{audit_owners, ownership_audit};

/// 🎞️ The documents of the laws, the full showcase, the three committed examples and a document without rows; the laws edit each of their documents forty times, so the larger ones stay here.
fn drawn_documents() -> Vec<(&'static str, En1994Snapshot)> {
    let decoded = |text| decode_en1994_dsl(text).expect("a committed example decodes");
    let emptied = En1994Snapshot { beams: vec![], columns: vec![], slabs: vec![], placements: vec![], studs: vec![], cases: vec![], ..En1994Snapshot::default() };
    let named = [
        ("full-showcase", En1994Snapshot::full_showcase()),
        (composite_floor_beam::ID, decoded(composite_floor_beam::PRIMARY_TEXT)),
        (composite_floor_beam_failing::ID, decoded(composite_floor_beam_failing::PRIMARY_TEXT)),
        (composite_bridge_girder::ID, decoded(composite_bridge_girder::PRIMARY_TEXT)),
        ("emptied", emptied),
    ];
    documents().into_iter().map(|document| ("constructed", document)).chain(named).collect()
}

#[test]
fn every_check_of_every_demo_document_has_an_owner_or_is_documented_global_and_a_failure_colours_its_entity() {
    for (name, document) in drawn_documents() {
        let report = evaluate_units::<En1994Family>(&document);
        let drawn = scene::live_scene_of(&document, &report);
        assert!(drawn.annotations.iter().all(|annotation| annotation.id() != REFUSAL_NOTE_ID), "{name}: {}", drawn.description.en);
        let owners = audit_owners(&document, &scene::entities_of(&document));
        let audit = ownership_audit(&report, &drawn, &owners, |id| En1994Family::OWNERS.is_document_level(id));
        assert!(audit.is_clean(), "{name}: {audit:?}");
    }
}
