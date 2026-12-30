use crate::En1990Family;
use semio_s_artifact_norm_en1990_inferences::evaluate;
use semio_s_artifact_norm_en1990_model::En1990Snapshot;

/// 🕳️ The default document with every list cleared: the first state of a new project, which is evaluated and drawn like any other.
fn emptied() -> En1990Snapshot {
    let mut document = En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    document.project_id = "emptied".into();
    (document.permanents.clear(), document.variables.clear(), document.accidentals.clear(), document.seismics.clear(), document.members.clear(), document.bridge_sls.clear(), document.effects.clear());
    (document.fatigue_spectra.clear(), document.reliability_analyses.clear(), document.test_series.clear(), document.placements.clear(), document.cases.clear(), document.factor_overrides.clear(), document.traffic_groups.clear());
    document
}

pub(super) fn documents() -> Vec<En1990Snapshot> {
    { use semio_s_artifact_norm_en1990_examples as e; vec![En1990Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De), e::high_consequence_office::reference_snapshot(), e::road_bridge_compliant::reference_snapshot(), e::road_bridge_failing::reference_snapshot(), e::accidental_seismic_compliant::reference_snapshot(), e::accidental_seismic_failing::reference_snapshot(), e::fatigue_compliant::reference_snapshot(), e::fatigue_failing::reference_snapshot(), emptied()] }
}

semio_s_plugin_norm_compliance::incremental_laws!(source = En1990Family, full = evaluate, live = semio_s_artifact_norm_en1990_inferences::live::report, documents = documents());

#[test]
fn a_row_field_edit_leaves_the_non_row_units_clean() {
    use semio_s_plugin_norm_compliance::incremental_evaluation::UnitSource;
    let units = <En1990Family as UnitSource>::units(&documents().remove(0));
    let reads = |id: &str| units.iter().find(|unit| unit.id.0 == id).map(|unit| unit.reads.clone()).unwrap_or_else(|| panic!("the unit {id}"));
    let global = reads("global:document");
    assert!(global.covers("annex") && global.covers("permanents.0.qk") && global.covers("effects.0.memberId") && global.covers("members.0.id") && global.covers("cases.0.id"));
    assert!(!global.overlaps("members.0.length") && !global.overlaps("members.0.span") && !global.overlaps("cases.0.entryId") && !global.overlaps("placements.0.x") && !global.overlaps("reliabilityAnalyses.0.beta"), "a drag of a member, case or placement field leaves the global unit clean");
    let bounds = reads("part:input-bounds");
    assert!(["members.0.rdStr", "reliabilityAnalyses.0.actionSd", "testSeries.0.mean", "fatigueSpectra.0.cycles", "referencePeriodYears"].iter().all(|path| bounds.covers(path)) && !bounds.overlaps("cases.0.entryId") && !bounds.overlaps("placements.0.x"));
}
