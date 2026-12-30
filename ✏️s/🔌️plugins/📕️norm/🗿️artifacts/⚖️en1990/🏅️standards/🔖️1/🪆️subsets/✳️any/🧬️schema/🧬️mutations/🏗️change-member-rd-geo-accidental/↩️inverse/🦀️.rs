//! ↩️ `change-member-rd-geo-accidental` inverse: restores the previous `rd_geo_accidental`.

use crate::change_member_rd_geo_accidental::ChangeMemberRdGeoAccidental;
use semio_s_artifact_norm_en1990_model::En1990Snapshot;

pub fn inverse<Op>(payload: &ChangeMemberRdGeoAccidental, base: &En1990Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<crate::change_member_rd_geo_accidental::ChangeMemberRdGeoAccidental> {
    Ok(previous(payload, base).map(|restore| vec![Op::from(restore)]).unwrap_or_default())
}

fn previous(payload: &ChangeMemberRdGeoAccidental, base: &En1990Snapshot) -> Option<ChangeMemberRdGeoAccidental> {
    let r0 = base.members.iter().find(|row| row.id == payload.id)?;
    Some(ChangeMemberRdGeoAccidental { id: payload.id.clone(), new_rd_geo_accidental: r0.rd_geo_accidental })
}
