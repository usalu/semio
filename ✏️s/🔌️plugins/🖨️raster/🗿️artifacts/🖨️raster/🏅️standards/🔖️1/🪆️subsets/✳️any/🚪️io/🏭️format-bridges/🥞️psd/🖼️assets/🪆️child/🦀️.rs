//! 🪆️ Hashes one unchanged decoded Photoshop image into its canonical Raster child.
use semio_framework_value::{retained_clone::retained_clone_grant_admits, RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError};
use semio_s_artifact_raster_raster_model::{RasterAssetChild, RasterImageContentHash, RasterImagePayload, RASTER_IMAGE_CHILD_ID_BYTES};
use std::mem::size_of;

const HASH_PAGE: usize = 4096;
const MAXIMUM_ASSET_ID_BYTES: usize = 64;
const ARTIFACT_SUFFIX: &str = "-image";

/// 🪢️ Holds only the source-bound digest cursor until a funded child handle can move.
#[derive(Default)]
pub struct RasterPsdAssetChildWork {
    hash: Option<RasterImageContentHash>,
    source: Option<(usize, usize, usize)>,
    ready: bool,
    completed: bool,
}

impl RasterPsdAssetChildWork {
    /// ⛽️ Quotes the output handle and its exact owned canonical fields.
    pub fn next_demand(&self, id: &str) -> Result<RetirementDemand, ValueError> {
        if id.is_empty() || id.len() > MAXIMUM_ASSET_ID_BYTES {
            return Err(ValueError::invariant("Photoshop asset identity is outside its bounds"));
        }
        let capacity_bytes = if self.ready {
            RASTER_IMAGE_CHILD_ID_BYTES + id.len() + ARTIFACT_SUFFIX.len()
                + "s.stdio.semio".len() + "v1".len() + "image".len()
        } else { 0 };
        let copy_bytes = if self.ready { size_of::<Option<RasterAssetChild>>() + capacity_bytes } else { 0 };
        Ok(RetirementDemand { copy_bytes, capacity_bytes, depth: 2, ..Default::default() })
    }

    /// 🔑️ Advances at most one bounded hash interval or publishes one privately owned child.
    pub fn advance(&mut self, id: &str, asset: &RasterImagePayload, output: &mut Option<RasterAssetChild>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if self.completed || output.is_some() {
            return Err(ValueError::invariant("Photoshop child output is already occupied"));
        }
        let source = (asset.image() as *const _ as usize, id.as_ptr() as usize, id.len());
        if self.source.is_some_and(|held| held != source) {
            return Err(ValueError::invariant("Photoshop asset changed during child construction"));
        }
        let demand = self.next_demand(id)?;
        let grant = effect.grant();
        if grant.maximum_items == 0 || !retained_clone_grant_admits(grant, demand) {
            return Ok(RetainedCloneProgress::default());
        }
        if !self.ready {
            let count = HASH_PAGE.min(usize::try_from(effect.remaining_work_units()?).unwrap_or(usize::MAX));
            if count == 0 || !effect.performed(count as u64)? {
                return Ok(RetainedCloneProgress::default());
            }
            self.source = Some(source);
            self.ready = self.hash.get_or_insert_with(RasterImageContentHash::new).advance(asset.image(), count)
                .map_err(ValueError::invariant)?.done;
            return Ok(RetainedCloneProgress::default());
        }
        if effect.actual().is_some() || !effect.performed(2)? {
            return Ok(RetainedCloneProgress::default());
        }
        let (owner, _) = asset.owner(grant).result?;
        let child = self.hash.take().and_then(|hash| hash.finish_child(id))
            .ok_or_else(|| ValueError::invariant("Photoshop asset digest is incomplete"))?
            .with_local_owner(owner);
        let capacity = child.child_id.capacity() + child.target.artifact_id.capacity()
            + child.target.dialect.artifact_kind.capacity() + child.target.dialect.standard.capacity()
            + child.target.dialect.subset.capacity();
        *effect.actual() = Some(capacity);
        *output = Some(child);
        self.completed = true;
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: capacity, ..Default::default() })
    }
}
