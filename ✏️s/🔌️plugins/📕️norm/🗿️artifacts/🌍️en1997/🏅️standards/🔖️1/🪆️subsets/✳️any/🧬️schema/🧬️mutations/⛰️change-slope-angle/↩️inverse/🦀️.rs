use crate::change_slope_angle::ChangeSlopeAngle;

use semio_s_artifact_norm_en1997_model::En1997Snapshot;
pub fn inverse(payload: &ChangeSlopeAngle, base: &En1997Snapshot) -> Option<crate::change_slope_angle::ChangeSlopeAngle> {
    (|| {
    let a = base.slopes.iter().find(|f| f.id == payload.id).map(|f| f.angle_deg).unwrap_or(payload.new_angle_deg);
    Some(ChangeSlopeAngle { id: payload.id.clone(), new_angle_deg: a })

    })()
}
