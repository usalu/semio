//! 🔺 Diff constructor for `DeleteAsset`. Error `target-missing` when absent.

use super::DeleteAsset;
use crate::diff::{ShootingDiff, ShootingEdit};
use crate::{ShootingSnapshot, ShootingAssigned, ShootingShotPatch};

pub fn diff(payload: &DeleteAsset, base: &ShootingSnapshot) -> protocol::MutationOutcome<ShootingDiff> {
    let Some(index) = base.assets.iter().position(|entry| entry.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Asset \"{}\" does not exist.", payload.id), [payload.id.clone()]);
    };
    let mut diff = ShootingDiff::asset_edit(ShootingEdit::Remove { id: payload.id.clone(), index });
    if base.assets.iter().filter(|asset| asset.id == payload.id).count() == 1 {
        let patches: Vec<_> = base.shots.iter().filter_map(|shot| {
            let sources = shot.sources.as_ref()?;
            if !sources.iter().any(|source| source.asset_id == payload.id) { return None; }
            Some((shot.id.clone(), ShootingShotPatch { sources: Some(ShootingAssigned::new(Some(sources.iter().filter(|source| source.asset_id != payload.id).cloned().collect()))), ..Default::default() }))
        }).collect();
        if !patches.is_empty() { diff.shots = ShootingDiff::shot_patches(patches).shots; }
    }
    protocol::MutationOutcome::new(diff)
}
