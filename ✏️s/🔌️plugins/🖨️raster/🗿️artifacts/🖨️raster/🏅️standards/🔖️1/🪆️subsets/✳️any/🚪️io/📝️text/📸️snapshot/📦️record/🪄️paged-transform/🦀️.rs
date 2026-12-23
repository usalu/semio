//! 🪄️ Converts the native Raster record into a retained document snapshot.
#[path = "🖼️assets/🦀️.rs"]
mod assets;
#[path = "🧬️structure/🦀️.rs"]
mod structure;
#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
pub(crate) mod structural_wire;

use super::{RasterNativeAsset, RasterNativeDocument, RasterNativeImage, RasterNativeImageFrame, RasterSnapshot};
use assets::{AssetCursor, AssetData};
use semio_framework_value::{
    OriginalReceivingPrimary, OriginalRetirementPoll, RetainedAllocationEffect,
    RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll,
    RetirementDemand, RetirementPollExit, ValueError, ValueRefusalKind,
    retained_clone::{RetainedCloneClose, retained_clone_grant_admits},
};
use std::mem::size_of;
use store::os_store::serialization::PagedSnapshotAction;
use structure::RasterPagedStructure;

#[derive(semio_framework_value::RetireOwned)]
struct TransformBody {
    structure: Option<RasterPagedStructure>,
    assets: AssetData,
    snapshot: Option<RasterSnapshot>,
}

#[derive(Clone, Copy)]
enum Phase { Structure, TakeLayers, RetireStructure, Assets }

pub struct RasterPagedSnapshotTransform {
    body: Option<TransformBody>,
    assets: AssetCursor,
    phase: Phase,
    structure_close: RetainedCloneClose,
    retirement: RetainedCloneClose,
}

impl RasterPagedSnapshotTransform {
    pub fn birth_demand() -> RetirementDemand {
        fixed(size_of::<Option<Self>>() + size_of::<Self>() + size_of::<Option<RasterNativeDocument>>())
    }

    pub fn admit(input: &mut Option<RasterNativeDocument>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Self, RetainedCloneProgress)>, ValueError> {
        if let Some(record) = input.as_ref() {
            record.canvas.validate().map_err(ValueError::invariant)?;
            crate::validate_raster_guides(&record.guides).map_err(ValueError::invariant)?;
        }
        let demand = Self::birth_demand();
        if input.is_none() || !funded(effect, demand, 1)? { return Ok(None); }
        paid(effect, 1)?;
        let RasterNativeDocument { schema, id, title, canvas, guides, layers, assets, values, items, members } = input.take().expect("Raster native record is resident");
        let body = TransformBody {
            structure: Some(RasterPagedStructure::new(layers, values, items, members)),
            assets: AssetData::new(assets),
            snapshot: Some(RasterSnapshot { schema, id, title, canvas, guides, layers: Vec::new(), assets: crate::RasterOwnedMap::new() }),
        };
        Ok(Some((Self {
            body: Some(body), assets: AssetCursor::new(), phase: Phase::Structure,
            structure_close: RetainedCloneClose::default(), retirement: RetainedCloneClose::default(),
        }, progress(demand))))
    }

    pub fn demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        let Some(data) = self.body.as_ref() else { return Ok(Default::default()); };
        match self.phase {
            Phase::Structure => {
                let structure = data.structure.as_ref().expect("Raster structure is resident");
                if structure.is_ready() { Ok(fixed(size_of::<Phase>())) } else { structure.demand(body) }
            },
            Phase::TakeLayers => Ok(Self::layers_demand()),
            Phase::RetireStructure => {
                if data.structure.is_none() && self.structure_close.is_empty() { return Ok(fixed(size_of::<Phase>())); }
                self.structure_close.next_owner_demands::<RasterPagedStructure>(data.structure.is_some(), &None, body)
            }
            Phase::Assets => Ok(self.assets.demand(&data.assets, &data.snapshot.as_ref().expect("Raster snapshot is resident").assets, body)),
        }
    }

    pub fn select_advance(&self, body: usize, work: u64) -> Result<PagedSnapshotAction, ValueError> {
        let data = self.body.as_ref().ok_or_else(|| ValueError::invariant("Raster snapshot transform is absent"))?;
        let work = match self.phase {
            Phase::Structure => {
                let structure = data.structure.as_ref().expect("Raster structure is resident");
                if structure.is_ready() { 1 } else { structure.select_work(work)? }
            },
            Phase::TakeLayers => 1,
            Phase::RetireStructure => {
                if data.structure.is_none() && self.structure_close.is_empty() { 1 } else {
                    self.structure_close.next_owner_work::<RasterPagedStructure>(data.structure.is_some(), &None, body)?
                }
            }
            Phase::Assets => self.assets.work(work),
        };
        Ok(PagedSnapshotAction::Local { work })
    }

    fn layers_demand() -> RetirementDemand {
        fixed(size_of::<Phase>() + 2 * size_of::<Vec<crate::RasterLayerNode>>())
    }
    
    pub fn step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkPoll<RetainedCloneProgress, OriginalReceivingPrimary> {
        if matches!(self.phase, Phase::RetireStructure) {
            let data = self.body.as_mut().expect("Raster transform body is resident");
            if !self.structure_close.is_empty() || data.structure.is_some() {
                return advance_close(&mut self.structure_close, &mut data.structure, effect).map(|step| step.progress()).map_err(Into::into);
            }
        }
        let result = (|| {
            let data = self.body.as_mut().ok_or_else(|| ValueError::invariant("Raster snapshot transform is absent"))?;
            match self.phase {
                Phase::Structure => {
                    let structure = data.structure.as_mut().expect("Raster structure is resident");
                    if structure.is_ready() {
                        let demand = fixed(size_of::<Phase>());
                        if !funded(effect, demand, 1)? { return Ok(Default::default()); }
                        paid(effect, 1)?;
                        self.phase = Phase::TakeLayers;
                        Ok(progress(demand))
                    } else {
                        structure.step(effect)
                    }
                }
                Phase::TakeLayers => {
                    let demand = Self::layers_demand();
                    if !funded(effect, demand, 1)? { return Ok(Default::default()); }
                    paid(effect, 1)?;
                    data.snapshot.as_mut().expect("Raster snapshot is resident").layers =
                        data.structure.as_mut().expect("Raster structure is resident").take_ready();
                    self.phase = Phase::RetireStructure;
                    Ok(progress(demand))
                }
                Phase::RetireStructure => {
                    let demand = fixed(size_of::<Phase>());
                    if !funded(effect, demand, 1)? { return Ok(Default::default()); }
                    paid(effect, 1)?;
                    self.phase = Phase::Assets;
                    Ok(progress(demand))
                }
                Phase::Assets => self.assets.step(&mut data.assets, &mut data.snapshot.as_mut().expect("Raster snapshot is resident").assets, effect),
            }
        })();
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result: result.map_err(Into::into), work: effect.performed_work() })
    }

    pub fn is_ready(&self) -> bool {
        matches!(self.phase, Phase::Assets) && self.assets.is_ready() && self.body.as_ref().is_some_and(|body| body.snapshot.is_some())
    }

    pub fn take_demand(&self) -> Result<RetirementDemand, ValueError> {
        Ok(fixed(size_of::<Option<TransformBody>>() + size_of::<TransformBody>() + 2 * size_of::<Option<RasterSnapshot>>()))
    }

    pub fn take_into(&mut self, output: &mut Option<RasterSnapshot>, grant: RetainedCloneGrant) -> Result<RetainedCloneProgress, ValueError> {
        if output.is_some() { return Err(ValueError::invariant("Raster snapshot destination is occupied")); }
        let demand = self.take_demand()?;
        if !self.is_ready() || grant.maximum_items == 0 || !retained_clone_grant_admits(grant, demand) {
            return Ok(Default::default());
        }
        let mut body = self.body.take().expect("Raster output body is resident");
        *output = body.snapshot.take();
        Ok(progress(demand))
    }

    pub fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.structure_close.is_empty() { return self.structure_close.demands(body); }
        self.retirement.next_owner_demands::<TransformBody>(self.body.is_some(), &None, body)
    }

    pub fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        if !self.structure_close.is_empty() {
            return self.structure_close.step_granted(effect.grant().maximum_copy_bytes, effect);
        }
        advance_close(&mut self.retirement, &mut self.body, effect)
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.body.is_none() && self.structure_close.is_empty() && self.retirement.is_empty()
    }
}

fn advance_close<T: semio_framework_value::retirement::RetireOwned>(
    close: &mut RetainedCloneClose, input: &mut Option<T>, effect: &mut RetainedAllocationEffect<'_>,
) -> OriginalRetirementPoll {
    if !close.is_empty() { return close.step_granted(effect.grant().maximum_copy_bytes, effect); }
    let result = close.begin_granted(input, effect).result
        .map(|step| step.unwrap_or(if input.is_some() { RetainedCloneStep::Progress(Default::default()) } else { RetainedCloneStep::Complete(Default::default()) }))
        .map_err(RetirementPollExit::from);
    RetirementPollExit::settle(effect, result)
}

pub(super) fn fixed(copy_bytes: usize) -> RetirementDemand {
    RetirementDemand { copy_bytes, depth: 1, ..Default::default() }
}

pub(super) fn funded(effect: &RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64) -> Result<bool, ValueError> {
    Ok(effect.grant().maximum_items != 0 && retained_clone_grant_admits(effect.grant(), demand) && effect.remaining_work_units()? >= work)
}

pub(super) fn paid(effect: &mut RetainedAllocationEffect<'_>, work: u64) -> Result<(), ValueError> {
    if effect.performed(work)? { return Ok(()); }
    Err(ValueError::literal(ValueRefusalKind::WorkLimit, "Raster snapshot conversion exceeded its issued Work"))
}

pub(super) fn progress(demand: RetirementDemand) -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: demand.capacity_bytes, released_bytes: demand.release_bytes, ..Default::default() }
}

fn matches_child_id(id: &str, digest: [u8; 8]) -> bool {
    let Some(suffix) = id.strip_prefix("raster-asset-") else { return false; };
    let hex = b"0123456789abcdef";
    suffix.len() == 16 && digest.into_iter().zip(suffix.as_bytes().chunks_exact(2))
        .all(|(byte, pair)| pair == [hex[usize::from(byte >> 4)], hex[usize::from(byte & 15)]])
}
