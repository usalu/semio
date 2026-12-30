//! ↩️ `change-tie-beam-displacement-limit-source` inverse: restores the previous `displacement_limit_source`.

use crate::change_tie_beam_displacement_limit_source::ChangeTieBeamDisplacementLimitSource;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

pub fn inverse<Op>(payload: &ChangeTieBeamDisplacementLimitSource, base: &En1998Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<crate::change_tie_beam_displacement_limit_source::ChangeTieBeamDisplacementLimitSource> {
    Ok(previous(payload, base).map(|restore| vec![Op::from(restore)]).unwrap_or_default())
}

fn previous(payload: &ChangeTieBeamDisplacementLimitSource, base: &En1998Snapshot) -> Option<ChangeTieBeamDisplacementLimitSource> {
    let r0 = base.tie_beams.iter().find(|row| row.id == payload.id)?;
    Some(ChangeTieBeamDisplacementLimitSource { id: payload.id.clone(), new_displacement_limit_source: r0.displacement_limit_source.clone() })
}
