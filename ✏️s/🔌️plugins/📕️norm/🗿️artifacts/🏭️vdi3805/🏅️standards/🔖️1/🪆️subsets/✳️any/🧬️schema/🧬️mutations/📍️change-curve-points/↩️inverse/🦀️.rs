//! ↩️ `change-curve-points` — undo restores BASE's points and then states their zeros again (the steps run from last to first); missing id ⇒ `Vec::new()`.

use crate::change_curve_points::ChangeCurvePoints;
use semio_s_artifact_norm_vdi3805_model::Vdi3805Snapshot;

//#region 🔖️Inverse
pub fn inverse<Op>(payload: &ChangeCurvePoints, base: &Vdi3805Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<crate::change_curve_points::ChangeCurvePoints> + From<semio_s_artifact_norm_vdi3805_mut_file::change_stated_zero::ChangeStatedZero> {
    let Some(curve) = base.curves.get(&payload.id) else { return Ok(Vec::new()) };
    let restored = Op::from(ChangeCurvePoints { id: payload.id.clone(), new_points: curve.points.clone() });
    Ok(semio_s_artifact_norm_vdi3805_mut_file::change_stated_zero::restating(crate::change_curve_points::diff::diff(payload, base).diff(), base).chain([restored]).collect())
}
//#endregion 🔖️Inverse
