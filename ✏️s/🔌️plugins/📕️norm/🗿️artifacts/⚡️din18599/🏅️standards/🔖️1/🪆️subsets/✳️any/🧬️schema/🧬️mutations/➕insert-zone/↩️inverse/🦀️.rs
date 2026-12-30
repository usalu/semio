//! ↩️ `insert-zone` inverse: undo applies the last step first, so the removal of the inserted row comes last and the statements that already named the new row survive it.

use crate::insert_zone::InsertZone;
use crate::remove_zone::RemoveZone;

use semio_s_artifact_norm_din18599_model::Din18599Snapshot;

pub fn inverse<Op>(payload: &InsertZone, base: &Din18599Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<RemoveZone> + From<semio_s_artifact_norm_din18599_mut_building_more::change_stated_zero::ChangeStatedZero> {
    let restored = std::iter::once(Op::from(RemoveZone { id: payload.zone.id.clone() }));
    Ok(semio_s_artifact_norm_din18599_mut_building_more::change_stated_zero::restating(crate::insert_zone::diff::diff(payload, base).diff(), base).chain(restored).collect())
}
