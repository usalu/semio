//! ↩️ Restores a shot's previous resolution and drawing scale.

use super::SetShotSheet;
use crate::ShootingSnapshot;

pub fn inverse<Op: From<SetShotSheet>>(payload: &SetShotSheet, base: &ShootingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok(base.shots.iter().find(|shot| shot.id == payload.id).map(|shot| {
        Op::from(SetShotSheet { id: payload.id.clone(), resolution: shot.resolution, scale: shot.scale })
    }).into_iter().collect())
}
