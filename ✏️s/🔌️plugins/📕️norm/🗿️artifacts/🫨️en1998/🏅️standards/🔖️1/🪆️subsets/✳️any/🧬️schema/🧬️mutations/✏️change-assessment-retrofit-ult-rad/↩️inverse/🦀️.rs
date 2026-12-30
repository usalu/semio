//! ↩️ `change-assessment-retrofit-ult-rad` inverse: restores the previous `retrofit_chord_rotation_ultimate_rad`.

use crate::change_assessment_retrofit_ult_rad::ChangeAssessmentRetrofitUltRad;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

pub fn inverse<Op>(payload: &ChangeAssessmentRetrofitUltRad, base: &En1998Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<crate::change_assessment_retrofit_ult_rad::ChangeAssessmentRetrofitUltRad> {
    Ok(previous(payload, base).map(|restore| vec![Op::from(restore)]).unwrap_or_default())
}

fn previous(payload: &ChangeAssessmentRetrofitUltRad, base: &En1998Snapshot) -> Option<ChangeAssessmentRetrofitUltRad> {
    let r0 = base.assessments.iter().find(|row| row.id == payload.id)?;
    Some(ChangeAssessmentRetrofitUltRad { id: payload.id.clone(), new_retrofit_chord_rotation_ultimate_rad: r0.retrofit_chord_rotation_ultimate_rad })
}
