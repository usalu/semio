//! ✏️ `change-assessment-retrofit-source` diff: patches `retrofit_capacity_source` of the addressed assessment row.

use crate::change_assessment_retrofit_source::ChangeAssessmentRetrofitSource;
use semio_s_artifact_norm_en1998_diff::{En1998AssessmentDelta, En1998AssessmentPatch, En1998Diff};
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

pub fn diff(payload: &ChangeAssessmentRetrofitSource, base: &En1998Snapshot) -> protocol::MutationOutcome<En1998Diff> {
    let Some(r0) = base.assessments.iter().find(|row| row.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("assessment {} does not exist.", payload.id), [payload.id.clone()]);
    };
    if r0.retrofit_capacity_source == payload.new_retrofit_capacity_source {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "The assessment already has this value.");
    }
    protocol::MutationOutcome::new(En1998Diff { assessments: En1998AssessmentDelta::modification(&payload.id, En1998AssessmentPatch { retrofit_capacity_source: Some(payload.new_retrofit_capacity_source.clone()), ..Default::default() }), ..Default::default() })
}
