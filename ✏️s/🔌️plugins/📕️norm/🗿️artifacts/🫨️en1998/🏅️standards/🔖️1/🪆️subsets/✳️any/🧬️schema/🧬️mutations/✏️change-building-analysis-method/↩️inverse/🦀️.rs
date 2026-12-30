//! ↩️ `change-building-analysis-method` inverse: restores the previous `analysis_method`.

use crate::change_building_analysis_method::ChangeBuildingAnalysisMethod;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

pub fn inverse<Op>(payload: &ChangeBuildingAnalysisMethod, base: &En1998Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<crate::change_building_analysis_method::ChangeBuildingAnalysisMethod> {
    Ok(previous(payload, base).map(|restore| vec![Op::from(restore)]).unwrap_or_default())
}

fn previous(payload: &ChangeBuildingAnalysisMethod, base: &En1998Snapshot) -> Option<ChangeBuildingAnalysisMethod> {
    let r0 = base.buildings.iter().find(|row| row.id == payload.id)?;
    Some(ChangeBuildingAnalysisMethod { id: payload.id.clone(), new_analysis_method: r0.analysis_method })
}
