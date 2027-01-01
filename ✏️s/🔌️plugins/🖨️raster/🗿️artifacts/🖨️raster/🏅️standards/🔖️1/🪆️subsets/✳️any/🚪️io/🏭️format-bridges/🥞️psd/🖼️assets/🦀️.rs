//! 🖼️ Turns a private Photoshop plane into Raster's native image payload.
use super::{extent, pages::{RasterPsdCollectedPlane, RasterPsdPlaneError, RasterPsdPlaneKey, RasterPsdPlaneKind}};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use semio_s_artifact_raster_raster_model::RasterImagePayload;
use semio_s_artifact_raster_raster_mutations::{AddLayerAsset, RasterMutation};
use semio_s_artifact_stdio_psd::PsdRect;
use semio_s_artifact_stdio_semio_image::schema::snapshot::{
    SemioColorspace, SemioImageFrame, SemioImageSnapshot, STDIO_SEMIOIMAGE_DOCUMENT_SCHEMA,
};
use std::mem::size_of;

const MASK_TURN_SAMPLES: usize = 256;
const TRANSFER_METADATA: usize = size_of::<RasterPsdPlaneKey>() + size_of::<PsdRect>();

fn transfer_demand() -> RetirementDemand {
    let mut demand = RasterImagePayload::owned_birth_demands();
    demand.copy_bytes += TRANSFER_METADATA;
    demand
}

/// 🧱️ An original image payload and the PSD geometry needed to place it.
#[derive(semio_framework_value::RetireOwned)]
pub struct RasterPsdAsset {
    pub key: RasterPsdPlaneKey,
    pub rect: PsdRect,
    pub image: RasterImagePayload,
}

impl RasterPsdAsset {
    /// 🪶 Moves the paid image and the caller's paid key into Raster's standard asset mutation.
    pub fn into_add_layer_asset(self, asset_id: String) -> RasterMutation {
        RasterMutation::AddLayerAsset(AddLayerAsset { asset_id, asset: self.image })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, semio_framework_value::RetireOwned)]
enum Phase {
    MaskStorage,
    MaskSamples,
    Schema,
    FrameStorage,
    Snapshot,
    Ready,
    Stopped,
}

/// 🧵️ Builds a private image payload without repacking already interleaved colour bytes.
#[derive(semio_framework_value::RetireOwned)]
pub struct RasterPsdAssetWork {
    source: RasterPsdCollectedPlane,
    rect: PsdRect,
    default_mask: u8,
    rgba_len: usize,
    limit: usize,
    allocated: usize,
    mask_rgba: Vec<u8>,
    schema: String,
    frames: Vec<SemioImageFrame>,
    snapshot: Option<SemioImageSnapshot>,
    phase: Phase,
}

impl RasterPsdAssetWork {
    /// 📐️ Admits plane and destination geometry without moving the rejected source into temporary storage.
    pub fn new(source: RasterPsdCollectedPlane, rect: PsdRect, default_mask: u8, maximum_bytes: usize)
        -> Result<Self, (RasterPsdPlaneError, RasterPsdCollectedPlane)>
    {
        let (Ok((_, _, source_samples)), Ok((_, _, destination_samples))) = (extent(source.key.rect), extent(rect)) else {
            return Err((RasterPsdPlaneError::Extent, source));
        };
        let phase = match source.key.kind {
            RasterPsdPlaneKind::Rgba if source.key.rect == rect && source.bytes.len() == source_samples * 4 => Phase::Schema,
            RasterPsdPlaneKind::Mask if source.bytes.len() == source_samples => Phase::MaskStorage,
            _ => return Err((RasterPsdPlaneError::Page, source)),
        };
        let allocated = source.bytes.capacity();
        let rgba_len = destination_samples * 4;
        let output = if phase == Phase::MaskStorage { rgba_len } else { 0 };
        let minimum = allocated.checked_add(output)
            .and_then(|bytes| bytes.checked_add(STDIO_SEMIOIMAGE_DOCUMENT_SCHEMA.len() + size_of::<SemioImageFrame>()))
            .and_then(|bytes| bytes.checked_add(transfer_demand().capacity_bytes));
        if minimum.is_none_or(|bytes| bytes > maximum_bytes) {
            return Err((RasterPsdPlaneError::Capacity, source));
        }
        Ok(Self {
            source, rect, default_mask, rgba_len, limit: maximum_bytes, allocated,
            mask_rgba: Vec::new(), schema: String::new(), frames: Vec::new(), snapshot: None, phase,
        })
    }

    /// 🚦️ Reports a prepared source awaiting its original shared-image transfer.
    pub fn is_ready(&self) -> bool {
        self.phase == Phase::Ready
    }

    fn mask_turn_samples(&self) -> usize {
        ((self.rgba_len - self.mask_rgba.len()) / 4).min(MASK_TURN_SAMPLES)
    }

    /// 🧮️ Quotes the full bounded turn while allowing smaller grants to advance mask samples.
    pub fn next_work_units(&self) -> u64 {
        match self.phase {
            Phase::MaskSamples => self.mask_turn_samples() as u64,
            Phase::Ready => RasterImagePayload::owned_birth_work(),
            Phase::Stopped => 0,
            _ => 1,
        }
    }

    /// ⛽️ Quotes the next allocation, fixed metadata action, or bounded mask turn.
    pub fn next_demand(&self) -> RetirementDemand {
        let (copy_bytes, capacity_bytes) = match self.phase {
            Phase::MaskStorage => (size_of::<Vec<u8>>(), self.rgba_len),
            Phase::Schema => (STDIO_SEMIOIMAGE_DOCUMENT_SCHEMA.len(), STDIO_SEMIOIMAGE_DOCUMENT_SCHEMA.len()),
            Phase::FrameStorage => (size_of::<Vec<SemioImageFrame>>(), size_of::<SemioImageFrame>()),
            Phase::Snapshot => (size_of::<SemioImageSnapshot>() + size_of::<SemioImageFrame>(), 0),
            Phase::MaskSamples => (self.mask_turn_samples() * 5, 0),
            Phase::Ready => return transfer_demand(),
            Phase::Stopped => return RetirementDemand::default(),
        };
        RetirementDemand { copy_bytes, capacity_bytes, depth: 2, ..Default::default() }
    }

    /// ▶️ Advances one original allocation or a bounded run of positioned mask samples.
    pub fn advance(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, RasterPsdPlaneError> {
        match self.phase {
            Phase::Ready => return Ok(RetainedCloneProgress::default()),
            Phase::Stopped => return Err(RasterPsdPlaneError::Stopped),
            Phase::MaskSamples => return self.expand_mask(effect),
            _ => {}
        }
        let demand = self.next_demand();
        let grant = effect.grant();
        if grant.maximum_items == 0 || !retained_clone_grant_admits(grant, demand)
            || (demand.capacity_bytes != 0 && effect.actual().is_some()) || !effect.performed(1)? {
            return Ok(RetainedCloneProgress::default());
        }
        let capacity = match self.phase {
            Phase::MaskStorage => {
                self.mask_rgba.try_reserve_exact(self.rgba_len).map_err(|_| RasterPsdPlaneError::Capacity)?;
                self.phase = Phase::MaskSamples;
                self.mask_rgba.capacity()
            }
            Phase::Schema => {
                self.schema.try_reserve_exact(STDIO_SEMIOIMAGE_DOCUMENT_SCHEMA.len()).map_err(|_| RasterPsdPlaneError::Capacity)?;
                self.schema.push_str(STDIO_SEMIOIMAGE_DOCUMENT_SCHEMA);
                self.phase = Phase::FrameStorage;
                self.schema.capacity()
            }
            Phase::FrameStorage => {
                self.frames.try_reserve_exact(1).map_err(|_| RasterPsdPlaneError::Capacity)?;
                self.phase = Phase::Snapshot;
                self.frames.capacity() * size_of::<SemioImageFrame>()
            }
            Phase::Snapshot => {
                let rgba8 = match self.source.key.kind {
                    RasterPsdPlaneKind::Rgba => std::mem::take(&mut self.source.bytes),
                    RasterPsdPlaneKind::Mask => std::mem::take(&mut self.mask_rgba),
                };
                self.frames.push(SemioImageFrame { delay_ms: 0, rgba8 });
                self.snapshot = Some(SemioImageSnapshot {
                    schema: std::mem::take(&mut self.schema),
                    width: self.rect.width() as u32, height: self.rect.height() as u32,
                    colorspace: SemioColorspace::Rgba, bit_depth: 8,
                    frames: std::mem::take(&mut self.frames), icc: None, metadata: Vec::new(),
                });
                self.phase = Phase::Ready;
                0
            }
            _ => unreachable!("nonallocating PSD image step"),
        };
        if capacity != 0 {
            *effect.actual() = Some(capacity);
            let total = self.allocated.checked_add(capacity);
            if capacity > grant.maximum_capacity_bytes || total.is_none_or(|bytes| bytes > self.limit) {
                self.phase = Phase::Stopped;
                return Err(RasterPsdPlaneError::Capacity);
            }
            self.allocated = total.expect("checked retained allocation");
        }
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: capacity, ..Default::default() })
    }

    fn expand_mask(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, RasterPsdPlaneError> {
        let grant = effect.grant();
        let samples = self.mask_turn_samples().min(grant.maximum_items)
            .min(grant.maximum_copy_bytes / 5).min(usize::try_from(effect.remaining_work_units()?).unwrap_or(usize::MAX));
        if grant.maximum_depth < 2 || samples == 0 || !effect.performed(samples as u64)? {
            return Ok(RetainedCloneProgress::default());
        }
        let offset = self.mask_rgba.len() / 4;
        let mask = self.source.key.rect;
        let width = self.rect.width();
        let columns = mask.width();
        let height = mask.height();
        for index in offset..offset + samples {
            let x = i64::from(self.rect.left) + (index % width) as i64 - i64::from(mask.left);
            let y = i64::from(self.rect.top) + (index / width) as i64 - i64::from(mask.top);
            let value = if (0..columns as i64).contains(&x) && (0..height as i64).contains(&y) {
                self.source.bytes[y as usize * columns + x as usize]
            } else {
                self.default_mask
            };
            self.mask_rgba.extend_from_slice(&[value, value, value, 255]);
        }
        if self.mask_rgba.len() == self.rgba_len {
            self.phase = Phase::Schema;
        }
        Ok(RetainedCloneProgress { copied_items: samples, copied_bytes: samples * 5, ..Default::default() })
    }

    /// 📦️ Hands the original image payload to the caller under its normal Raster transfer grant.
    pub fn take(&mut self, effect: &mut RetainedAllocationEffect<'_>)
        -> Result<Option<(RasterPsdAsset, RetainedCloneProgress)>, RasterPsdPlaneError>
    {
        if self.phase == Phase::Stopped {
            return Err(RasterPsdPlaneError::Stopped);
        }
        if !self.is_ready() {
            return Err(RasterPsdPlaneError::Incomplete);
        }
        let demand = transfer_demand();
        if demand.capacity_bytes > self.limit - self.allocated {
            return Err(RasterPsdPlaneError::Capacity);
        }
        let grant = effect.grant();
        if grant.maximum_items == 0 || !retained_clone_grant_admits(grant, demand) {
            return Ok(None);
        }
        let Some((image, mut receipt)) = RasterImagePayload::from_owned_in(&mut self.snapshot, effect)? else {
            return Ok(None);
        };
        self.phase = Phase::Stopped;
        receipt.copied_bytes += TRANSFER_METADATA;
        Ok(Some((RasterPsdAsset { key: self.source.key, rect: self.rect, image }, receipt)))
    }

    /// 🛑️ Stops the private conversion and leaves all remaining owners available to retire.
    pub fn cancel(&mut self) {
        self.phase = Phase::Stopped;
    }
}

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;

#[path = "🪆️child/🦀️.rs"]
mod child;
pub use child::RasterPsdAssetChildWork;
