//! ↩️ `change-building-structural-model` inverse: restores the previous `structural_model`.

use crate::change_building_structural_model::ChangeBuildingStructuralModel;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

pub fn inverse<Op>(payload: &ChangeBuildingStructuralModel, base: &En1998Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<crate::change_building_structural_model::ChangeBuildingStructuralModel> {
    Ok(previous(payload, base).map(|restore| vec![Op::from(restore)]).unwrap_or_default())
}

fn previous(payload: &ChangeBuildingStructuralModel, base: &En1998Snapshot) -> Option<ChangeBuildingStructuralModel> {
    let r0 = base.buildings.iter().find(|row| row.id == payload.id)?;
    Some(ChangeBuildingStructuralModel { id: payload.id.clone(), new_structural_model: r0.structural_model })
}
