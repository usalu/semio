//! ↩️ `change-member-rd-str-accidental` inverse: restores the previous `rd_str_accidental`.

use crate::change_member_rd_str_accidental::ChangeMemberRdStrAccidental;
use semio_s_artifact_norm_en1990_model::En1990Snapshot;

pub fn inverse<Op>(payload: &ChangeMemberRdStrAccidental, base: &En1990Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<crate::change_member_rd_str_accidental::ChangeMemberRdStrAccidental> {
    Ok(previous(payload, base).map(|restore| vec![Op::from(restore)]).unwrap_or_default())
}

fn previous(payload: &ChangeMemberRdStrAccidental, base: &En1990Snapshot) -> Option<ChangeMemberRdStrAccidental> {
    let r0 = base.members.iter().find(|row| row.id == payload.id)?;
    Some(ChangeMemberRdStrAccidental { id: payload.id.clone(), new_rd_str_accidental: r0.rd_str_accidental })
}
