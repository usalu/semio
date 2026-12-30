use crate::En1992Family;
use semio_s_artifact_norm_en1992_inferences::evaluate;
use semio_s_artifact_norm_en1992_model::En1992Snapshot;

pub(super) fn documents() -> Vec<En1992Snapshot> {
    vec![En1992Snapshot::compliant_office_frame(), En1992Snapshot::failing_under_reinforced(), En1992Snapshot::failing_prestressed_beam(), En1992Snapshot::compliant_prestressed_beam(), En1992Snapshot::liquid_retaining_fem_anchor(), En1992Snapshot::flat_slab_punching(), En1992Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De)]
}

/// 🎨️ The examples, the full showcase and a document without members, anchors and cases: what the live scene has to draw.
pub(super) fn drawn_documents() -> Vec<En1992Snapshot> {
    let mut emptied = En1992Snapshot::compliant_office_frame();
    emptied.members.clear();
    emptied.anchors.clear();
    emptied.cases.clear();
    documents().into_iter().chain([semio_s_artifact_norm_en1992_showcase::full_showcase(), emptied]).collect()
}

/// 🪶️ Documents for the laws that evaluate hundreds of random edits: one member of every kind of the examples with links, tendons, studs, anchors and placements, one of them with fire data. The laws are about which unit reads what, not about how many members there are.
fn lean_documents() -> Vec<En1992Snapshot> {
    let mut kinds = Vec::new();
    let mut lean: Vec<En1992Snapshot> = [En1992Snapshot::compliant_office_frame(), En1992Snapshot::compliant_prestressed_beam(), En1992Snapshot::liquid_retaining_fem_anchor(), En1992Snapshot::flat_slab_punching()]
        .into_iter()
        .map(|mut document| {
            document.members.retain(|member| {
                let key = (member.kind, member.prestress.is_some(), member.stud_rows.is_empty());
                let new = !kinds.contains(&key);
                if new {
                    kinds.push(key);
                }
                new
            });
            document
        })
        .collect();
    lean.iter_mut().flat_map(|document| document.members.iter_mut()).skip(1).for_each(|member| member.fire = None);
    lean
}

semio_s_plugin_norm_compliance::incremental_laws!(source = En1992Family, full = evaluate, live = semio_s_artifact_norm_en1992_inferences::live::report, documents = lean_documents());

/// 🧮️ The units of the complete examples, with every failing member and its remedies, add up to the full evaluation.
#[test]
fn the_units_of_every_example_equal_its_full_evaluation() {
    use semio_s_plugin_norm_compliance::incremental_evaluation::{evaluate_units, owned};
    for document in documents() {
        assert_eq!(evaluate_units::<En1992Family>(&document), owned::<En1992Family>(&document, evaluate(&document)));
    }
}

#[test]
fn a_row_field_edit_leaves_the_non_row_units_clean() {
    use semio_s_plugin_norm_compliance::incremental_evaluation::UnitSource;
    let units = <En1992Family as UnitSource>::units(&documents().remove(0));
    let reads = |id: &str| units.iter().find(|unit| unit.id.0 == id).map(|unit| unit.reads.clone()).unwrap_or_else(|| panic!("the unit {id}"));
    let global = reads("global:document");
    assert!(global.covers("annex") && global.covers("members.0.id") && global.covers("concreteGrades.0.fCk") && global.covers("prestressSteels.0.fPk"));
    assert!(!global.overlaps("members.0.fire") && !global.overlaps("anchors.0.depth") && !global.overlaps("cases.0.entryId"), "a member or anchor field edit leaves the global unit clean");
}
