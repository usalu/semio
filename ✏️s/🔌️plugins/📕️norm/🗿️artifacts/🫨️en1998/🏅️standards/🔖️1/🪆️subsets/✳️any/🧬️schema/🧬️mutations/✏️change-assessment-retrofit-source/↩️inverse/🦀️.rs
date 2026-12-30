//! ↩️ `change-assessment-retrofit-source` inverse: restores the previous `retrofit_capacity_source`.

use crate::change_assessment_retrofit_source::ChangeAssessmentRetrofitSource;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

pub fn inverse<Op>(payload: &ChangeAssessmentRetrofitSource, base: &En1998Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<crate::change_assessment_retrofit_source::ChangeAssessmentRetrofitSource> {
    Ok(previous(payload, base).map(|restore| vec![Op::from(restore)]).unwrap_or_default())
}

fn previous(payload: &ChangeAssessmentRetrofitSource, base: &En1998Snapshot) -> Option<ChangeAssessmentRetrofitSource> {
    let r0 = base.assessments.iter().find(|row| row.id == payload.id)?;
    Some(ChangeAssessmentRetrofitSource { id: payload.id.clone(), new_retrofit_capacity_source: r0.retrofit_capacity_source.clone() })
}
