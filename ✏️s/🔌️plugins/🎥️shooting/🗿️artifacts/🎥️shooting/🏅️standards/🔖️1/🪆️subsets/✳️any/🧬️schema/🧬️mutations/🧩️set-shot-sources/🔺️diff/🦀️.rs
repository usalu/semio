//! 🔺️ Assigns a validated shot selection.
use super::SetShotSources;
use crate::{ShootingAssigned, ShootingShotPatch, ShootingSnapshot, diff::ShootingDiff};
pub fn diff(payload: &SetShotSources, base: &ShootingSnapshot) -> protocol::MutationOutcome<ShootingDiff> {
    let Some(shot) = base.shots.iter().find(|shot| shot.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Shot \"{}\" does not exist.", payload.id), [payload.id.clone()]);
    };
    if payload.sources.as_ref().is_some_and(|sources| !crate::shooting_sources_valid(sources) || sources.iter().any(|source| !base.assets.iter().any(|asset| asset.id == source.asset_id))) {
        return protocol::MutationOutcome::fatal("mutation.invariant", format!("Shot \"{}\" has invalid sources.", payload.id), [payload.id.clone()]);
    }
    if shot.sources == payload.sources { return protocol::MutationOutcome::empty().warning("mutation.no-op", format!("Shot \"{}\" already has these sources.", payload.id)); }
    protocol::MutationOutcome::new(ShootingDiff::shot_patches([(payload.id.clone(), ShootingShotPatch { sources: Some(ShootingAssigned::new(payload.sources.clone())), ..Default::default() })]))
}
