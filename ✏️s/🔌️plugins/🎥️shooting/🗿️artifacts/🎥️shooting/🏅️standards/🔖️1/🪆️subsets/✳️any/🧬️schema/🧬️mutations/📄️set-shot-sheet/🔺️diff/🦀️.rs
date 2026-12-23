//! 🔺️ Assigns the affected shot's resolution and drawing scale.

use super::SetShotSheet;
use crate::{ShootingAssigned, ShootingShot, ShootingShotPatch, ShootingSnapshot, diff::ShootingDiff};

pub fn diff(payload: &SetShotSheet, base: &ShootingSnapshot) -> protocol::MutationOutcome<ShootingDiff> {
    let Some(shot) = base.shots.iter().find(|shot| shot.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Shot \"{}\" does not exist.", payload.id), [payload.id.clone()]);
    };
    if !ShootingShot::is_sheet_valid(payload.resolution, payload.scale) {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Shot \"{}\" has an invalid resolution or drawing scale.", payload.id), [payload.id.clone()]);
    }
    if shot.resolution == payload.resolution && shot.scale == payload.scale {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Shot \"{}\" already has this sheet.", payload.id));
    }
    protocol::MutationOutcome::new(ShootingDiff::shot_patches([(payload.id.clone(), ShootingShotPatch {
        resolution: (shot.resolution != payload.resolution).then(|| ShootingAssigned::new(payload.resolution)),
        scale: (shot.scale != payload.scale).then(|| ShootingAssigned::new(payload.scale)),
        ..Default::default()
    })]))
}
