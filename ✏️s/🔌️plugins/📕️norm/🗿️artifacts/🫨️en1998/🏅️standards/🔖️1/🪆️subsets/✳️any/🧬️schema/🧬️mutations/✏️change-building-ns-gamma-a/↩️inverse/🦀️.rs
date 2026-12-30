//! ↩️ `change-building-ns-gamma-a` inverse: restores the previous `nonstructural_gamma_a`.

use crate::change_building_ns_gamma_a::ChangeBuildingNsGammaA;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

pub fn inverse<Op>(payload: &ChangeBuildingNsGammaA, base: &En1998Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<crate::change_building_ns_gamma_a::ChangeBuildingNsGammaA> {
    Ok(previous(payload, base).map(|restore| vec![Op::from(restore)]).unwrap_or_default())
}

fn previous(payload: &ChangeBuildingNsGammaA, base: &En1998Snapshot) -> Option<ChangeBuildingNsGammaA> {
    let r0 = base.buildings.iter().find(|row| row.id == payload.id)?;
    Some(ChangeBuildingNsGammaA { id: payload.id.clone(), new_nonstructural_gamma_a: r0.nonstructural_gamma_a })
}
