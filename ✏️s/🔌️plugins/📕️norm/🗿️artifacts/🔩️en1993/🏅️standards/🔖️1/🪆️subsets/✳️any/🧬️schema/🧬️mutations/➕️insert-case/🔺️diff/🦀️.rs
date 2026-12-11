use crate::insert_case::InsertCase;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_checks::case_catalogue::En1993Cases;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;
pub fn diff(payload: &InsertCase, base: &En1993Snapshot) -> protocol::MutationOutcome<En1993Diff> {
    match semio_s_plugin_norm_compliance::design_case::add_case::<En1993Cases>(&base.cases, payload.index, &payload.case) {
        Ok(cases) => protocol::MutationOutcome::new(En1993Diff { cases, ..Default::default() }),
        Err(refusal) => protocol::MutationOutcome::fatal(refusal.code(), refusal.message(), refusal.targets()),
    }
}
