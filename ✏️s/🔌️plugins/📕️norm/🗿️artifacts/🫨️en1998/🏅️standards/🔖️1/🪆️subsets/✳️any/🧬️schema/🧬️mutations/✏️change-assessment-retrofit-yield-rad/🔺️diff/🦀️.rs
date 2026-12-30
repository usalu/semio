//! ✏️ `change-assessment-retrofit-yield-rad` diff: patches `retrofit_chord_rotation_yield_rad` of the addressed assessment row.

use crate::change_assessment_retrofit_yield_rad::ChangeAssessmentRetrofitYieldRad;
use semio_s_artifact_norm_en1998_diff::{En1998AssessmentDelta, En1998AssessmentPatch, En1998Diff};
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

pub fn diff(payload: &ChangeAssessmentRetrofitYieldRad, base: &En1998Snapshot) -> protocol::MutationOutcome<En1998Diff> {
    if !payload.new_retrofit_chord_rotation_yield_rad.is_finite() {
        return protocol::MutationOutcome::fatal("mutation.invariant", "The value must be finite.", Vec::<String>::new());
    }
    let Some(r0) = base.assessments.iter().find(|row| row.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("assessment {} does not exist.", payload.id), [payload.id.clone()]);
    };
    if r0.retrofit_chord_rotation_yield_rad == payload.new_retrofit_chord_rotation_yield_rad {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "The assessment already has this value.");
    }
    protocol::MutationOutcome::new(En1998Diff { assessments: En1998AssessmentDelta::modification(&payload.id, En1998AssessmentPatch { retrofit_chord_rotation_yield_rad: Some(payload.new_retrofit_chord_rotation_yield_rad), ..Default::default() }), ..Default::default() })
}
