//! 🖼️ Moves native image records into Raster's ordered asset pages.
use super::{fixed, funded, paid, progress, RasterNativeAsset, RasterNativeImage, RasterNativeImageFrame};
use crate::{RasterAssetChild, RasterImageContentHash, RasterOwnedMap, RASTER_OWNED_MAP_CAPACITY};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_s_artifact_stdio_semio_image::schema::snapshot::{SemioImageFrame, SemioImageSnapshot};
use std::{cmp::Ordering, mem::size_of, sync::Arc};

const BODY_MAX: usize = 32768;

#[derive(semio_framework_value::RetireOwned)]
pub(super) struct AssetData {
    source: Vec<RasterNativeAsset>,
    current: Option<RasterNativeAsset>,
    frames: Vec<RasterNativeImageFrame>,
    image: Option<SemioImageSnapshot>,
}

impl AssetData {
    pub(super) fn new(source: Vec<RasterNativeAsset>) -> Self {
        Self { source, current: None, frames: Vec::new(), image: None }
    }
}

#[derive(Clone, Copy)]
enum Phase {
    ReverseAssets, Next, Key, StartImage, ReverseFrames, ReserveFrames,
    MoveFrame, ReleaseFrames, Hash, SealImage, Page, Insert, ReleaseAssets, Ready,
}

pub(super) struct AssetCursor {
    phase: Phase,
    position: usize,
    hash: RasterImageContentHash,
}

impl AssetCursor {
    pub(super) fn new() -> Self {
        Self { phase: Phase::ReverseAssets, position: 0, hash: RasterImageContentHash::new() }
    }

    pub(super) fn is_ready(&self) -> bool { matches!(self.phase, Phase::Ready) }

    pub(super) fn work(&self, available: u64) -> u64 {
        match self.phase {
            Phase::Ready => 0,
            Phase::Key | Phase::Hash => available.clamp(1, BODY_MAX as u64),
            Phase::Page | Phase::Insert => RASTER_OWNED_MAP_CAPACITY as u64,
            _ => 1,
        }
    }

    pub(super) fn demand(&self, data: &AssetData, assets: &RasterOwnedMap<RasterAssetChild>, body: usize) -> RetirementDemand {
        let header = size_of::<Phase>() + size_of::<usize>();
        match self.phase {
            Phase::ReverseAssets => fixed(header + 2 * size_of::<RasterNativeAsset>()),
            Phase::Next => fixed(header + size_of::<Option<RasterNativeAsset>>() + size_of::<Vec<RasterNativeAsset>>()),
            Phase::Key => fixed(header + body.saturating_sub(header).clamp(1, BODY_MAX)),
            Phase::StartImage => fixed(header + size_of::<Option<RasterNativeImage>>() + size_of::<Option<SemioImageSnapshot>>() + size_of::<Vec<RasterNativeImageFrame>>()),
            Phase::ReverseFrames => fixed(header + 2 * size_of::<RasterNativeImageFrame>()),
            Phase::ReserveFrames => RetirementDemand {
                capacity_bytes: data.frames.len() * size_of::<SemioImageFrame>(),
                ..fixed(header + size_of::<Vec<SemioImageFrame>>())
            },
            Phase::MoveFrame => fixed(header + size_of::<RasterNativeImageFrame>() + size_of::<SemioImageFrame>() + size_of::<Vec<SemioImageFrame>>() + size_of::<Vec<RasterNativeImageFrame>>()),
            Phase::ReleaseFrames => RetirementDemand { release_bytes: data.frames.capacity() * size_of::<RasterNativeImageFrame>(), ..fixed(header + size_of::<Vec<RasterNativeImageFrame>>()) },
            Phase::Hash => {
                let header = header + size_of::<RasterImageContentHash>();
                fixed(header + body.saturating_sub(header).clamp(1, BODY_MAX))
            }
            Phase::SealImage => RetirementDemand {
                capacity_bytes: semio_framework_value::shared_retirement_allocation_bytes::<SemioImageSnapshot>(),
                ..fixed(header + size_of::<RasterAssetChild>() + size_of::<Option<SemioImageSnapshot>>())
            },
            Phase::Page => RetirementDemand {
                capacity_bytes: if assets.append_page_required() { RasterOwnedMap::<RasterAssetChild>::conservative_page_credit_bytes() } else { 0 },
                ..fixed(header + size_of::<RasterOwnedMap<RasterAssetChild>>())
            },
            Phase::Insert => fixed(header + size_of::<Option<RasterNativeAsset>>() + size_of::<RasterOwnedMap<RasterAssetChild>>() + size_of::<(String, RasterAssetChild)>()),
            Phase::ReleaseAssets => RetirementDemand { release_bytes: data.source.capacity() * size_of::<RasterNativeAsset>(), ..fixed(header + size_of::<Vec<RasterNativeAsset>>()) },
            Phase::Ready => RetirementDemand::default(),
        }
    }

    pub(super) fn step(&mut self, data: &mut AssetData, assets: &mut RasterOwnedMap<RasterAssetChild>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        let demand = self.demand(data, assets, effect.grant().maximum_copy_bytes);
        let work = self.work(effect.remaining_work_units()?);
        if self.is_ready() || !funded(effect, demand, work)? {
            return Ok(RetainedCloneProgress::default());
        }
        let mut charged = progress(demand);
        match self.phase {
            Phase::ReverseAssets => {
                if data.source.len() > RASTER_OWNED_MAP_CAPACITY {
                    return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit, "Raster asset native map capacity"));
                }
                paid(effect, 1)?;
                reverse_step(&mut data.source, &mut self.position, &mut self.phase, Phase::Next);
            }
            Phase::Next => {
                paid(effect, 1)?;
                data.current = data.source.pop();
                self.phase = if data.current.is_some() { Phase::Key } else { Phase::ReleaseAssets };
            }
            Phase::Key => {
                let key = &data.current.as_ref().expect("Raster asset key is resident").key;
                let header = size_of::<Phase>() + size_of::<usize>();
                if let Some((previous, _)) = assets.entry_at(assets.len().saturating_sub(1)) {
                    let end = self.position.saturating_add((work as usize).min(demand.copy_bytes - header))
                        .min(key.len()).min(previous.len());
                    paid(effect, (end - self.position).max(1) as u64)?;
                    charged.copied_bytes = header + end - self.position;
                    match previous.as_bytes()[self.position..end].cmp(&key.as_bytes()[self.position..end]) {
                        Ordering::Less => self.phase = Phase::StartImage,
                        Ordering::Greater => return Err(key_order().with_retained_progress(charged)),
                        Ordering::Equal if end == key.len().min(previous.len()) => {
                            if previous.len() >= key.len() { return Err(key_order().with_retained_progress(charged)); }
                            self.phase = Phase::StartImage;
                        }
                        Ordering::Equal => self.position = end,
                    }
                } else {
                    paid(effect, 1)?;
                    charged.copied_bytes = header;
                    self.phase = Phase::StartImage;
                }
                if matches!(self.phase, Phase::StartImage) { self.position = 0; }
            }

            Phase::StartImage => {
                paid(effect, 1)?;
                let current = data.current.as_mut().expect("Raster asset is resident");
                if let Some(RasterNativeImage { schema, width, height, colorspace, bit_depth, frames, icc, metadata }) = current.image.take() {
                    data.image = Some(SemioImageSnapshot { schema, width, height, colorspace, bit_depth, frames: Vec::new(), icc: icc.map(|profile| profile.bytes), metadata });
                    data.frames = frames;
                    self.phase = Phase::ReverseFrames;
                } else {
                    self.phase = Phase::Page;
                }
            }
            Phase::ReverseFrames => {
                paid(effect, 1)?;
                reverse_step(&mut data.frames, &mut self.position, &mut self.phase, Phase::ReserveFrames);
            }
            Phase::ReserveFrames => {
                paid(effect, 1)?;
                let frames = &mut data.image.as_mut().expect("Raster image is resident").frames;
                if demand.capacity_bytes != 0 {
                    start_allocation(effect)?;
                    frames.try_reserve_exact(data.frames.len()).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "Raster image frame storage"))?;
                    charged.retained_capacity_bytes = frames.capacity() * size_of::<SemioImageFrame>();
                    *effect.actual() = Some(charged.retained_capacity_bytes);
                }
                self.phase = Phase::MoveFrame;
            }
            Phase::MoveFrame => {
                paid(effect, 1)?;
                if let Some(RasterNativeImageFrame { delay_ms, rgba8 }) = data.frames.pop() {
                    data.image.as_mut().expect("Raster image is resident").frames.push(SemioImageFrame { delay_ms, rgba8 });
                } else {
                    self.phase = Phase::ReleaseFrames;
                }
            }
            Phase::ReleaseFrames => {
                paid(effect, 1)?;
                drop(std::mem::take(&mut data.frames));
                self.phase = Phase::Hash;
            }
            Phase::Hash => {
                let header = size_of::<Phase>() + size_of::<usize>() + size_of::<RasterImageContentHash>();
                let count = (work as usize).min(demand.copy_bytes - header);
                let image = data.image.as_ref().expect("Raster image hash source is resident");
                let hash = self.hash.advance(image, count).map_err(invalid)?;
                paid(effect, hash.processed_bytes.max(1) as u64)?;
                charged.copied_bytes = header + hash.processed_bytes;
                if hash.done {
                    let digest = std::mem::take(&mut self.hash).finish().expect("Raster image digest is ready");
                    let child = &data.current.as_ref().expect("Raster content owner is resident").child;
                    if !super::matches_child_id(&child.child_id, digest) {
                        return Err(invalid("Raster image body does not match its child ID").with_retained_progress(charged));
                    }
                    self.phase = Phase::SealImage;
                }
            }
            Phase::SealImage => {
                paid(effect, 1)?;
                start_allocation(effect)?;
                let image = data.image.take().expect("Raster image is resident");
                let child = &mut data.current.as_mut().expect("Raster content owner is resident").child;
                child.set_local_owner(Arc::new(image));
                *effect.actual() = Some(demand.capacity_bytes);
                self.phase = Phase::Page;
            }
            Phase::Page => {
                paid(effect, work)?;
                if demand.capacity_bytes != 0 {
                    start_allocation(effect)?;
                    assets.admit_one_page().map_err(invalid)?;
                    *effect.actual() = Some(demand.capacity_bytes);
                }
                self.phase = Phase::Insert;
            }
            Phase::Insert => {
                paid(effect, work)?;
                let RasterNativeAsset { key, child, image } = data.current.take().expect("Raster asset is resident");
                debug_assert!(image.is_none());
                if let Err(rejected) = assets.append_prechecked(key, child) {
                    data.current = Some(RasterNativeAsset { key: rejected.key, child: rejected.value, image });
                    return Err(invalid(rejected.reason).with_retained_progress(charged));
                }
                self.phase = Phase::Next;
            }
            Phase::ReleaseAssets => {
                paid(effect, 1)?;
                drop(std::mem::take(&mut data.source));
                self.phase = Phase::Ready;
            }
            Phase::Ready => unreachable!(),
        }
        Ok(charged)
    }
}

fn reverse_step<T>(rows: &mut [T], index: &mut usize, phase: &mut Phase, next: Phase) {
    if *index < rows.len() / 2 {
        rows.swap(*index, rows.len() - *index - 1);
        *index += 1;
    } else {
        *index = 0;
        *phase = next;
    }
}

fn invalid(message: &'static str) -> ValueError {
    ValueError::literal(ValueRefusalKind::InvalidValue, message)
}

fn key_order() -> ValueError { invalid("Raster asset native key order") }

fn start_allocation(effect: &mut RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
    if effect.actual().is_some() { return Err(ValueError::invariant("Raster asset allocation marker is occupied")); }
    *effect.actual() = Some(0);
    Ok(())
}
