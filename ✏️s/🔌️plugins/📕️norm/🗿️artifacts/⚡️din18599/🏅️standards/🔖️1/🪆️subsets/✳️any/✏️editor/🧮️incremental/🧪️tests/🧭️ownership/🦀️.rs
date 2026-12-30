use super::tests::documents;
use crate::DinV18599Family;
use semio_s_artifact_norm_din18599_scene as scene;
use semio_s_plugin_norm_compliance::incremental_evaluation::{evaluate_units, UnitSource};
use semio_s_plugin_norm_structural_scene::projection_kit::{audit_owners, ownership_audit};

#[test]
fn every_check_of_every_demo_document_has_an_owner_or_is_documented_global_and_a_failure_colours_its_entity() {
    for document in documents() {
        let report = evaluate_units::<DinV18599Family>(&document);
        let drawn = scene::live_scene_of(&document, &report);
        assert!(drawn.annotations.iter().all(|note| note.id() != semio_s_plugin_norm_structural_scene::projection::refusal::REFUSAL_NOTE_ID), "{:?}", drawn.description);
        let owners = audit_owners(&document, &scene::entities_of(&document));
        let audit = ownership_audit(&report, &drawn, &owners, |id| DinV18599Family::OWNERS.is_document_level(id));
        assert!(audit.is_clean(), "{audit:?}");
    }
}
