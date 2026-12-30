//! ↩️ `remove-zone` inverse: undo applies the last step first, so the row comes last, back at its position, and its stated zeros survive its return.

use crate::remove_zone::RemoveZone;
use crate::insert_zone::InsertZone;

use semio_s_artifact_norm_din18599_model::Din18599Snapshot;

pub fn inverse<Op>(payload: &RemoveZone, base: &Din18599Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<InsertZone> + From<semio_s_artifact_norm_din18599_mut_building_more::change_stated_zero::ChangeStatedZero> {
    let Some(index) = base.zones.iter().position(|row| row.id == payload.id) else { return Ok(Vec::new()) };
    let restored = std::iter::once(Op::from(InsertZone { index, zone: base.zones[index].clone() }));
    Ok(semio_s_artifact_norm_din18599_mut_building_more::change_stated_zero::restating(crate::remove_zone::diff::diff(payload, base).diff(), base).chain(restored).collect())
}
