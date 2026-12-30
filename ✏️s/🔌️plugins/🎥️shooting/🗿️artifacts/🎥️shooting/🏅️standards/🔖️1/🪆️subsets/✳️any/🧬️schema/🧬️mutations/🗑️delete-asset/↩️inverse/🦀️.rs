//! ↩ Inverse constructor for `DeleteAsset` — reconstructed from BASE state.

use super::DeleteAsset;
use crate::ShootingSnapshot;

pub fn inverse<Op>(payload: &DeleteAsset, base: &ShootingSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::create_asset::CreateAsset> + From<crate::standards::v1::subsets::any::schema::mutations::set_shot_sources::SetShotSources>,
{
    let Some(index) = base.assets.iter().position(|entry| entry.id == payload.id) else { return Ok(Vec::new()) };
    let mut inverse = vec![Op::from(crate::mutations::create_asset::CreateAsset { asset: base.assets[index].clone(), index: Some(index) })];
    if base.assets.iter().filter(|asset| asset.id == payload.id).count() == 1 {
        inverse.extend(base.shots.iter().filter(|shot| shot.sources.as_ref().is_some_and(|sources| sources.iter().any(|source| source.asset_id == payload.id))).map(|shot| Op::from(crate::standards::v1::subsets::any::schema::mutations::set_shot_sources::SetShotSources { id: shot.id.clone(), sources: shot.sources.clone() })));
    }
    Ok(inverse)
}
