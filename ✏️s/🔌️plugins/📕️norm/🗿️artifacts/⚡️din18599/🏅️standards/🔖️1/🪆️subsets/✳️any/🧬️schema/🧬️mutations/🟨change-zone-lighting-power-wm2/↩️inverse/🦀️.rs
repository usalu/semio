//! ↩️ `change-zone-lighting-power-wm2` inverse: undo applies the last step first, so the value comes last and the stated zeros survive its change.

use crate::change_zone_lighting_power_wm2::ChangeZoneLightingPowerWM2;

use semio_s_artifact_norm_din18599_model::Din18599Snapshot;

pub fn inverse<Op>(payload: &ChangeZoneLightingPowerWM2, base: &Din18599Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<crate::change_zone_lighting_power_wm2::ChangeZoneLightingPowerWM2> + From<semio_s_artifact_norm_din18599_mut_building_more::change_stated_zero::ChangeStatedZero> {
    let Some(row) = base.zones.iter().find(|row| row.id == payload.zone_id) else { return Ok(Vec::new()) };
    let restored = std::iter::once(Op::from(ChangeZoneLightingPowerWM2 { zone_id: payload.zone_id.clone(), new_lighting_power_w_m2: row.lighting_power_w_m2 }));
    Ok(semio_s_artifact_norm_din18599_mut_building_more::change_stated_zero::restating(crate::change_zone_lighting_power_wm2::diff::diff(payload, base).diff(), base).chain(restored).collect())
}
