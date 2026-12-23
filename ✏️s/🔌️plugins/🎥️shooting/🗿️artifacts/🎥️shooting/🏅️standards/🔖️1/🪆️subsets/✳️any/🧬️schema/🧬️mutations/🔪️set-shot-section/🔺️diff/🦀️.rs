//! 🔺️ Assigns the affected shot's cut plane.

use super::SetShotSection;
use crate::{ShootingAssigned, ShootingSection, ShootingShotPatch, ShootingSnapshot, diff::ShootingDiff};

pub fn diff(payload: &SetShotSection, base: &ShootingSnapshot) -> protocol::MutationOutcome<ShootingDiff> {
    let Some(shot) = base.shots.iter().find(|shot| shot.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Shot \"{}\" does not exist.", payload.id), [payload.id.clone()]);
    };
    if payload.section.as_ref().is_some_and(|section| !ShootingSection::is_valid(section)) {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Shot \"{}\" has an invalid section cut.", payload.id), [payload.id.clone()]);
    }
    if shot.section == payload.section {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Shot \"{}\" already has this section cut.", payload.id));
    }
    protocol::MutationOutcome::new(ShootingDiff::shot_patches([(payload.id.clone(), ShootingShotPatch {
        section: Some(ShootingAssigned::new(payload.section.clone())),
        ..Default::default()
    })]))
}
