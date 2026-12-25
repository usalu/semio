//! 🔺️ Sparse diff builder for `UpdateAnalysisSettings`.
use super::UpdateAnalysisSettings;
use semio_s_artifact_fem_3d_diff::standards::v1::subsets::any::schema::diff::Fem3dAnalysisPatch;
use semio_s_artifact_fem_3d_diff::standards::v1::subsets::any::schema::diff::Fem3dDiff;
use semio_s_artifact_fem_3d_guards::standards::v1::subsets::any::schema::guards::analysis_breach;
use semio_s_artifact_fem_3d_guards::standards::v1::subsets::any::schema::guards::invariant;

use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshotValue;

//#region 🔖️Diff
pub fn diff(payload: &UpdateAnalysisSettings, base: &Fem3dSnapshotValue) -> protocol::MutationOutcome<Fem3dDiff> {
    if payload.settings == base.analysis {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "Analysis settings already have that value.".to_string());
    }
    if let Some(breach) = analysis_breach(&payload.settings) {
        return invariant(breach, Vec::new());
    }
    let patch = Fem3dAnalysisPatch::between(&base.analysis, &payload.settings);
    protocol::MutationOutcome::new(Fem3dDiff { analysis: Some(patch), ..Default::default() })
}
//#endregion 🔖️Diff
