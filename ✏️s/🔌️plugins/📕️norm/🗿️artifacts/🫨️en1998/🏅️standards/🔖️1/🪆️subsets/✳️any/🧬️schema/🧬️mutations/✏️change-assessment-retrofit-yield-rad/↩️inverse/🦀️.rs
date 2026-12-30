//! ↩️ `change-assessment-retrofit-yield-rad` inverse: restores the previous `retrofit_chord_rotation_yield_rad`.

use crate::change_assessment_retrofit_yield_rad::ChangeAssessmentRetrofitYieldRad;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

pub fn inverse<Op>(payload: &ChangeAssessmentRetrofitYieldRad, base: &En1998Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<crate::change_assessment_retrofit_yield_rad::ChangeAssessmentRetrofitYieldRad> {
    Ok(previous(payload, base).map(|restore| vec![Op::from(restore)]).unwrap_or_default())
}

fn previous(payload: &ChangeAssessmentRetrofitYieldRad, base: &En1998Snapshot) -> Option<ChangeAssessmentRetrofitYieldRad> {
    let r0 = base.assessments.iter().find(|row| row.id == payload.id)?;
    Some(ChangeAssessmentRetrofitYieldRad { id: payload.id.clone(), new_retrofit_chord_rotation_yield_rad: r0.retrofit_chord_rotation_yield_rad })
}
