//! ↩️ Restores a shot's previous ordered selection.
use super::SetShotSources;
use crate::ShootingSnapshot;
pub fn inverse<Op: From<SetShotSources>>(payload: &SetShotSources, base: &ShootingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok(base.shots.iter().find(|shot| shot.id == payload.id).map(|shot| Op::from(SetShotSources { id: payload.id.clone(), sources: shot.sources.clone() })).into_iter().collect())
}
