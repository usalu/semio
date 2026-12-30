use crate::En1997Family;
use semio_s_artifact_norm_en1997_inferences::evaluate;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

/// 📚️ The demo documents, the full showcase, which fills every collection, with an entered anchor spacing, and a document whose collections are all empty.
pub(super) fn documents() -> Vec<En1997Snapshot> {
    use semio_s_artifact_norm_en1997_model::{compliant_demo, noncompliant_demo, showcase_demo};
    let emptied = En1997Snapshot {
        layers: Vec::new(),
        footings: Vec::new(),
        piles: Vec::new(),
        retaining_walls: Vec::new(),
        slopes: Vec::new(),
        uplift_cases: Vec::new(),
        anchors: Vec::new(),
        embedded_walls: Vec::new(),
        pile_groups: Vec::new(),
        lab_tests: Vec::new(),
        layer_waters: Vec::new(),
        placements: Vec::new(),
        cases: Vec::new(),
        investigations: Vec::new(),
        characteristic_bases: Vec::new(),
        ..compliant_demo()
    };
    let mut anchored = semio_s_artifact_norm_en1997_showcase::full_showcase();
    anchored.anchors.iter_mut().for_each(|anchor| anchor.spacing = Some(5.0));
    vec![compliant_demo(), noncompliant_demo(), showcase_demo(), En1997Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De), anchored, emptied]
}

semio_s_plugin_norm_compliance::incremental_laws!(source = En1997Family, full = evaluate, live = semio_s_artifact_norm_en1997_inferences::live::report, documents = documents());
