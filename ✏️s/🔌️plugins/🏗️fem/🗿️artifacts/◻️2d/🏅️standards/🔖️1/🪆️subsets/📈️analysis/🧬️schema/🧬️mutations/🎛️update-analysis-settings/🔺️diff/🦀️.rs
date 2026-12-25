//! 🔺️ Sparse diff builder for `UpdateAnalysisSettings`.
//!
//! Guards, in the order they run: the shared `guards::analysis_bounds` (`mutation.invariant`,
//! Fatal) — at least one modal and one buckling mode, and a real positive deformation scale — then
//! `mutation.no-op` when the settings are already what the payload asks for. The bounds run FIRST
//! so a document already holding out-of-range settings cannot launder them through as a no-op.
use super::UpdateAnalysisSettings;
use semio_s_artifact_fem_2d_diff::standards::v1::subsets::any::schema::diff::Fem2dAnalysisPatch;
use semio_s_artifact_fem_2d_diff::standards::v1::subsets::any::schema::diff::Fem2dDiff;
use semio_s_artifact_fem_2d_guards::standards::v1::subsets::any::schema::guards;
use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::Fem2dSnapshotValue;

//#region 🔖️Diff
pub fn diff(payload: &UpdateAnalysisSettings, base: &Fem2dSnapshotValue) -> protocol::MutationOutcome<Fem2dDiff> {
    if let Some(rejection) = guards::analysis_bounds(&payload.settings) {
        return rejection;
    }
    if payload.settings == base.analysis {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "Analysis settings are unchanged.".to_string());
    }
    let patch = Fem2dAnalysisPatch::between(&base.analysis, &payload.settings);
    protocol::MutationOutcome::new(Fem2dDiff { analysis: Some(patch), ..Default::default() })
}
//#endregion 🔖️Diff
