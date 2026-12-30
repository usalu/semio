//! ↩️ `change-member-rd-geo-seismic` inverse: restores the previous `rd_geo_seismic`.

use crate::change_member_rd_geo_seismic::ChangeMemberRdGeoSeismic;
use semio_s_artifact_norm_en1990_model::En1990Snapshot;

pub fn inverse<Op>(payload: &ChangeMemberRdGeoSeismic, base: &En1990Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<crate::change_member_rd_geo_seismic::ChangeMemberRdGeoSeismic> {
    Ok(previous(payload, base).map(|restore| vec![Op::from(restore)]).unwrap_or_default())
}

fn previous(payload: &ChangeMemberRdGeoSeismic, base: &En1990Snapshot) -> Option<ChangeMemberRdGeoSeismic> {
    let r0 = base.members.iter().find(|row| row.id == payload.id)?;
    Some(ChangeMemberRdGeoSeismic { id: payload.id.clone(), new_rd_geo_seismic: r0.rd_geo_seismic })
}
