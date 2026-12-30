//! ↩️ `remove-curve` — undo re-`create`s the curve from BASE state and then states its zeros again (the steps run from last to first); missing id ⇒ `Vec::new()`.

use crate::remove_curve::RemoveCurve;
use crate::add_curve;
use semio_s_artifact_norm_vdi3805_model::Vdi3805Snapshot;

//#region 🔖️Inverse
pub fn inverse<Op>(payload: &RemoveCurve, base: &Vdi3805Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<crate::add_curve::AddCurve> + From<semio_s_artifact_norm_vdi3805_mut_file::change_stated_zero::ChangeStatedZero> {
    let Some(curve) = base.curves.get(&payload.id) else { return Ok(Vec::new()) };
    let restored = Op::from(add_curve::AddCurve { curve: curve.clone() });
    Ok(semio_s_artifact_norm_vdi3805_mut_file::change_stated_zero::restating(crate::remove_curve::diff::diff(payload, base).diff(), base).chain([restored]).collect())
}
//#endregion 🔖️Inverse
