//! 🧾️ Bounded ready raster custody.

use super::{RasterDecodeMime, RASTER_FIFO_CAPACITY, RASTER_UPLOAD_KEY_BYTE_CAPACITY};
use semio_framework_value::{retirement::controlled::ControlledRetirement, RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, RetirementPollExit, SharedUtf8, ValueError, ValueRefusalKind};
use semio_framework_value_source_turn::OriginalSourceTurnIssuerIdentity;
use semio_ui_prepared::{RasterUploadDisposition, RasterUploadReceipt};
use std::{alloc::Layout, mem::size_of, ops::{Index, IndexMut, Range}, ptr::NonNull};

const PAGES: usize = 16;
pub const READY_RASTER_CAPACITY: usize = PAGES * RASTER_FIFO_CAPACITY;
pub const READY_RASTER_SCAN_WORK: u64 = READY_RASTER_CAPACITY as u64;
type Page = [Option<CachedRaster>; RASTER_FIFO_CAPACITY];

fn work_limit() -> ValueError {
    ValueError::literal(ValueRefusalKind::WorkLimit, "ready raster work exceeded the grant")
}

fn key_parts(key: &str) -> Option<(&str, &str, u64)> {
    if key.len() > RASTER_UPLOAD_KEY_BYTE_CAPACITY { return None; }
    let (metadata, stamp) = key.strip_prefix("canvas-image:")?.rsplit_once(':')?;
    let (length, names) = metadata.split_once(':')?;
    let decimal = |text: &str| {
        if text.is_empty() || text.starts_with('0') || !text.bytes().all(|byte| byte.is_ascii_digit()) { return None; }
        text.parse::<u64>().ok()
    };
    let (host, asset) = names.split_at_checked(usize::try_from(decimal(length)?).ok()?)?;
    (!asset.is_empty()).then_some((host, asset, decimal(stamp)?))
}

pub fn raster_key_has_stamp(key: &str, stamp: u64) -> bool {
    key_parts(key).is_some_and(|(_, _, actual)| actual == stamp)
}

pub fn raster_key_matches_parts(key: &str, host: &str, asset: &str) -> bool {
    key_parts(key).is_some_and(|(actual_host, actual_asset, _)| actual_host == host && actual_asset == asset)
}

pub struct CachedRaster {
    pub key: String,
    pub source: SharedUtf8,
    pub generation: u64,
    pub dimensions: (u32, u32),
    pub(crate) range: Range<usize>,
    pub(crate) mime: RasterDecodeMime,
    pub(crate) issuer: Option<OriginalSourceTurnIssuerIdentity>,
    pub(crate) receipt: RasterUploadReceipt,
}

impl CachedRaster {
    pub fn same_layer(&self, host: &str, asset: &str) -> bool { raster_key_matches_parts(&self.key, host, asset) }

    pub fn matches(&self, host: &str, asset: &str, source: &SharedUtf8, range: &Range<usize>, mime: RasterDecodeMime, generation: u64) -> bool {
        self.generation == generation && self.range == *range && self.mime == mime
            && self.source.same_allocation(source) && self.same_layer(host, asset)
    }

    pub fn disposition(&self) -> RasterUploadDisposition { self.receipt.disposition() }

    pub fn usable_by(&self, issuer: Option<OriginalSourceTurnIssuerIdentity>) -> bool {
        visibility(self.disposition(), self.issuer, issuer)
    }
}

fn visibility<T: Eq>(disposition: RasterUploadDisposition, owner: Option<T>, observer: Option<T>) -> bool {
    match disposition {
        RasterUploadDisposition::Presented => true,
        RasterUploadDisposition::Pending => owner.is_some() && owner == observer,
        RasterUploadDisposition::Retry => false,
    }
}

pub struct ReadyRetirement {
    key: ControlledRetirement<String>,
    source: ControlledRetirement<SharedUtf8>,
    receipt: Option<RasterUploadReceipt>,
}

impl ReadyRetirement {
    pub fn new(entry: CachedRaster) -> Self {
        Self { key: ControlledRetirement::retain(entry.key), source: ControlledRetirement::retain(entry.source), receipt: Some(entry.receipt) }
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.receipt.is_none() && self.key.terminal_is_empty() && self.source.terminal_is_empty()
    }

    pub fn next_demand(&self, body: usize) -> Result<(RetirementDemand, u64), ValueError> {
        if let Some(receipt) = &self.receipt {
            let mut demand = receipt.close_demand();
            demand.copy_bytes += size_of::<Option<RasterUploadReceipt>>();
            return Ok((demand, 2));
        }
        if !self.key.terminal_is_empty() {
            return Ok((self.key.next_demand(body)?, self.key.next_computational_work(body)?));
        }
        Ok((self.source.next_demand(body)?, self.source.next_computational_work(body)?))
    }

    pub fn close_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, RetirementPollExit> {
        if let Some(receipt) = &self.receipt {
            let mut demand = receipt.close_demand();
            let bytes = size_of::<Option<RasterUploadReceipt>>();
            demand.copy_bytes += bytes;
            if !effect.funds(demand, 2)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            if !effect.performed(1)? { return Err(work_limit().into()); }
            let mut grant = effect.grant();
            grant.maximum_copy_bytes -= bytes;
            let Some(mut progress) = self.receipt.as_mut().unwrap().close_step(&mut effect.nested(grant))?
                else { return Ok(RetainedCloneStep::Progress(Default::default())); };
            self.receipt = None;
            progress.copied_bytes += bytes;
            return Ok(RetainedCloneStep::Progress(progress));
        }
        if !self.key.terminal_is_empty() {
            return Ok(RetainedCloneStep::Progress(RetirementPollExit::resume(self.key.step(body, effect))?.progress()));
        }
        RetirementPollExit::resume(self.source.step(body, effect))
    }
}

#[derive(Default)]
pub struct ReadyRasterPages {
    pages: [Option<Box<Page>>; PAGES],
    empty: Option<CachedRaster>,
}

impl ReadyRasterPages {
    pub fn iter(&self) -> impl Iterator<Item = &Option<CachedRaster>> {
        (0..READY_RASTER_CAPACITY).map(|index| &self[index])
    }

    pub fn needs_page(&self) -> bool {
        self.pages.iter().any(Option::is_none)
            && self.pages.iter().flatten().all(|page| page.iter().all(Option::is_some))
    }

    pub fn birth_demand(&self) -> Option<RetirementDemand> {
        self.needs_page().then_some(RetirementDemand {
            copy_bytes: size_of::<Page>() + size_of::<Option<Box<Page>>>(),
            capacity_bytes: size_of::<Page>(), depth: 1, ..Default::default()
        })
    }

    /// 🌱️ Allocates and initializes one exact page only after reserving its retained effect.
    pub fn birth_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let Some(demand) = self.birth_demand() else { return Ok(RetainedCloneStep::Complete(Default::default())); };
        let work = RASTER_FIFO_CAPACITY as u64 + 1;
        if !effect.funds(demand, work)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if effect.actual().is_some() { return Err(ValueError::invariant("ready raster page allocation marker is occupied")); }
        if !effect.performed(work)? { return Err(work_limit()); }
        let layout = Layout::new::<Page>();
        *effect.actual() = Some(0);
        let raw = NonNull::new(unsafe { std::alloc::alloc(layout) }.cast::<Option<CachedRaster>>())
            .ok_or_else(|| ValueError::literal(ValueRefusalKind::AllocationFailed, "ready raster page allocation failed"))?;
        *effect.actual() = Some(layout.size());
        for index in 0..RASTER_FIFO_CAPACITY { unsafe { raw.as_ptr().add(index).write(None); } }
        let slot = self.pages.iter_mut().find(|page| page.is_none()).expect("ready page quoted an empty slot");
        *slot = Some(unsafe { Box::from_raw(raw.as_ptr().cast::<Page>()) });
        Ok(RetainedCloneStep::Progress(RetainedCloneProgress {
            copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: layout.size(), ..Default::default()
        }))
    }

    pub fn terminal_is_empty(&self) -> bool { self.pages.iter().all(Option::is_none) }

    pub fn close_demand(&self) -> Option<RetirementDemand> {
        (!self.terminal_is_empty()).then_some(RetirementDemand {
            copy_bytes: size_of::<Option<Box<Page>>>(), release_bytes: size_of::<Page>(), depth: 1, ..Default::default()
        })
    }

    pub fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let Some(demand) = self.close_demand() else { return Ok(RetainedCloneStep::Complete(Default::default())); };
        let work = (PAGES + RASTER_FIFO_CAPACITY + 1) as u64;
        if !effect.funds(demand, work)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(work)? { return Err(work_limit()); }
        let page = self.pages.iter_mut().rev().find(|page| page.is_some()).expect("ready page quote has a retained page");
        if page.as_ref().unwrap().iter().any(Option::is_some) {
            return Err(ValueError::invariant("ready raster page still owns cache entries"));
        }
        drop(page.take());
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() };
        Ok(if self.terminal_is_empty() { RetainedCloneStep::Complete(progress) } else { RetainedCloneStep::Progress(progress) })
    }
}

impl Index<usize> for ReadyRasterPages {
    type Output = Option<CachedRaster>;

    fn index(&self, index: usize) -> &Self::Output {
        self.pages[index / RASTER_FIFO_CAPACITY].as_ref()
            .map_or(&self.empty, |page| &page[index % RASTER_FIFO_CAPACITY])
    }
}

impl IndexMut<usize> for ReadyRasterPages {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.pages[index / RASTER_FIFO_CAPACITY].as_mut().expect("ready page must be funded before insertion")
            [index % RASTER_FIFO_CAPACITY]
    }
}

/// 🔑️ Lends only ready keys from the mounted source and its admitted generation.
pub struct ReadyCanvasRasterKeys<'a> {
    entries: [Option<(&'a str, &'a str)>; READY_RASTER_CAPACITY],
    count: usize,
}

impl<'a> ReadyCanvasRasterKeys<'a> {
    pub fn lend(pages: &'a ReadyRasterPages, host: &str, source: &SharedUtf8, generation: u64, rows: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Self, RetainedCloneProgress)>, ValueError> {
        let count = pages.pages.iter().filter(|page| page.is_some()).count() * RASTER_FIFO_CAPACITY;
        let key_extent = pages.pages.iter().flatten().flat_map(|page| page.iter()).flatten()
            .map(|entry| entry.key.len()).sum::<usize>();
        let work = (PAGES + count + 1 + key_extent * 3) as u64;
        let demand = RetirementDemand { copy_bytes: size_of::<Self>(), depth: 1, ..Default::default() };
        if !effect.funds(demand, work)? { return Ok(None); }
        if !effect.performed(work)? { return Err(work_limit()); }
        let issuer = effect.work_source_turn().map(|turn| turn.issuer());
        let mut keys = Self { entries: [None; READY_RASTER_CAPACITY], count: 0 };
        for entry in pages.pages.iter().flatten().flat_map(|page| page.iter()).flatten() {
            if keys.count == rows { break; }
            if entry.generation != generation || !entry.source.same_allocation(source) || !entry.usable_by(issuer) { continue; }
            if let Some((actual_host, asset, _)) = key_parts(&entry.key) {
                if actual_host == host {
                    keys.entries[keys.count] = Some((asset, entry.key.as_str()));
                    keys.count += 1;
                }
            }
        }
        Ok(Some((keys, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
    }

    pub fn get(&self, asset: &str) -> Option<&'a str> {
        self.entries[..self.count].iter().flatten().find_map(|(id, key)| (*id == asset).then_some(*key))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test]
    fn ready_key_visibility_requires_original_identity_and_upload_disposition() {
        let fixture: Value = serde_json::from_str(include_str!("🧪️tests/ready-cache.json")).unwrap();
        let row = &fixture["row"];
        let host = row["host"].as_str().unwrap();
        let asset = row["asset"].as_str().unwrap();
        let stamp = row["stamp"].as_u64().unwrap();
        let key = format!("canvas-image:{}:{host}{asset}:{stamp}", host.len());
        assert!(raster_key_has_stamp(&key, stamp));
        assert!(!raster_key_has_stamp(&key, stamp + 1));
        let source = SharedUtf8::from("identical raster source bytes");
        let alias = source.clone();
        let separate = SharedUtf8::from(source.as_str());
        assert!(!SharedUtf8::default().same_allocation(&SharedUtf8::default()));
        for law in fixture["cases"].as_array().unwrap() {
            let query = &law["request"];
            let disposition = match law["disposition"].as_str().unwrap() {
                "presented" => RasterUploadDisposition::Presented,
                "pending" => RasterUploadDisposition::Pending,
                "retry" => RasterUploadDisposition::Retry,
                other => panic!("unexpected upload state {other}"),
            };
            let actual = raster_key_matches_parts(&key, query["host"].as_str().unwrap(), query["asset"].as_str().unwrap())
                && source.same_allocation(if query["source"] == row["source"] { &alias } else { &separate })
                && query["generation"] == row["generation"]
                && visibility(disposition, row["issuer"].as_u64(), query["issuer"].as_u64());
            assert_eq!(actual, law["expected"].as_bool().unwrap(), "{}", law["name"]);
        }
    }
}
