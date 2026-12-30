//! ↩️ `change-member-rd-str-seismic` inverse: restores the previous `rd_str_seismic`.

use crate::change_member_rd_str_seismic::ChangeMemberRdStrSeismic;
use semio_s_artifact_norm_en1990_model::En1990Snapshot;

pub fn inverse<Op>(payload: &ChangeMemberRdStrSeismic, base: &En1990Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<crate::change_member_rd_str_seismic::ChangeMemberRdStrSeismic> {
    Ok(previous(payload, base).map(|restore| vec![Op::from(restore)]).unwrap_or_default())
}

fn previous(payload: &ChangeMemberRdStrSeismic, base: &En1990Snapshot) -> Option<ChangeMemberRdStrSeismic> {
    let r0 = base.members.iter().find(|row| row.id == payload.id)?;
    Some(ChangeMemberRdStrSeismic { id: payload.id.clone(), new_rd_str_seismic: r0.rd_str_seismic })
}
