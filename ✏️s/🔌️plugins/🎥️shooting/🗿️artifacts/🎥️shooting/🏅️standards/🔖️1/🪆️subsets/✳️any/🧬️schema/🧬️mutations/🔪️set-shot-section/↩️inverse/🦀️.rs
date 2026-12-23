//! ↩️ Restores a shot's previous cut plane.

use super::SetShotSection;
use crate::ShootingSnapshot;

pub fn inverse<Op: From<SetShotSection>>(payload: &SetShotSection, base: &ShootingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok(base.shots.iter().find(|shot| shot.id == payload.id).map(|shot| {
        Op::from(SetShotSection { id: payload.id.clone(), section: shot.section.clone() })
    }).into_iter().collect())
}
