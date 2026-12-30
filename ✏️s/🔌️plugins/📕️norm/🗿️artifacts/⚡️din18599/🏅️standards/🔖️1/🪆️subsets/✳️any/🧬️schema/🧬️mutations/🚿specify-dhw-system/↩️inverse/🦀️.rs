//! ↩️ `specify-dhw-system` inverse: undo applies the last step first, so the value comes last and the stated zeros survive its change.

use crate::specify_dhw_system::SpecifyDhwSystem;

use semio_s_artifact_norm_din18599_model::Din18599Snapshot;

pub fn inverse<Op>(payload: &SpecifyDhwSystem, base: &Din18599Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<crate::specify_dhw_system::SpecifyDhwSystem> + From<semio_s_artifact_norm_din18599_mut_building_more::change_stated_zero::ChangeStatedZero> {
    let restored = std::iter::once(Op::from(SpecifyDhwSystem { new_dhw: base.dhw.clone() }));
    Ok(semio_s_artifact_norm_din18599_mut_building_more::change_stated_zero::restating(crate::specify_dhw_system::diff::diff(payload, base).diff(), base).chain(restored).collect())
}
