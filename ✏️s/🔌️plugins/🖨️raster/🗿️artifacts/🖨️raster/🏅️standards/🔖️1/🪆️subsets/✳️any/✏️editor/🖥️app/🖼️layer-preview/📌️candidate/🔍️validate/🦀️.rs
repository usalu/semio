//! 🔍️ Bounded validation of one opaque visible Raster row against its original committed read.
use super::VisibleCandidate;
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use semio_plugin::__job::{OriginalTurnFailure, StepContext};
use semio_plugin::plugin_app_close_prelude::store::os_store::snapshot_read::SnapshotRead;
use semio_s_artifact_raster_raster_host::RasterLayerLocator;
use semio_s_artifact_raster_raster_model::{snapshot::RasterSnapshot, RasterImagePayload, RasterLayerNode, SemioImageSnapshot, raster_asset_image_ref};
use std::{cmp::Ordering, mem::size_of};

struct Locator(RasterLayerLocator);
semio_framework_value::artifact_retire_leaf!(Locator);
semio_framework_value::artifact_retire_leaf!(VisibleCandidate);

/// 🪪️ A validated original image alias and its complete committed row frontier.
#[derive(semio_framework_value::RetireOwned)]
pub struct ValidatedVisibleCandidate {
    pub frontier: VisibleCandidate,
    pub key: [u8; 128],
    pub key_len: usize,
    pub image: RasterImagePayload,
}

/// 🚦️ Reports a private bounded turn without exposing partial output.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValidationStep { Pending, Ready, Refused, Cancelled, Taken }

/// 🧵️ Holds only inline traversal state until the final funded image alias transfer.
#[derive(semio_framework_value::RetireOwned)]
pub struct VisibleCandidateValidation {
    candidate: VisibleCandidate,
    locator: Locator,
    key: [u8; 128],
    key_len: usize,
    offset: usize,
    lower: usize,
    upper: usize,
    found: usize,
    phase: u8,
    rejected: Option<RasterImagePayload>,
}

impl VisibleCandidateValidation {
    fn new(candidate: VisibleCandidate) -> Self {
        Self { candidate, locator: Locator(RasterLayerLocator::new()), key: [0; 128], key_len: 0, offset: 0, lower: 0, upper: 0, found: 0, phase: 0, rejected: None }
    }

    /// ⛽️ Quotes creation of the private inline validation owner.
    pub fn constructor_demand() -> RetirementDemand { RetirementDemand { copy_bytes: size_of::<Self>(), depth: 1, ..Default::default() } }

    /// 🏁️ Admits one private owner without touching the supplied address token.
    pub fn admit(candidate: VisibleCandidate, cx: &mut StepContext<'_>) -> Result<Option<Self>, OriginalTurnFailure> {
        let d = Self::constructor_demand();
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || !retained_clone_grant_admits(cx.retained_grant(), d) { return Ok(None); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        Ok(Some(Self::new(candidate)))
    }

    /// ⛽️ Quotes the next inline step or alias handoff.
    pub fn next_demand(&self) -> RetirementDemand {
        if self.phase >= 4 { return RetirementDemand::default(); }
        let copy = if self.phase == 3 { size_of::<ValidatedVisibleCandidate>() + size_of::<Option<ValidatedVisibleCandidate>>() + size_of::<RasterImagePayload>() } else if self.phase == 0 { size_of::<RasterLayerLocator>() + 128 } else { size_of::<usize>() * (9 + self.locator.0.depth) + 128 };
        RetirementDemand { copy_bytes: copy, depth: 2, ..Default::default() }
    }

    /// ⏱️ Quotes the frontier, bounded traversal and one locator unit.
    pub fn next_work_units(&self) -> u64 { if self.phase >= 4 { 0 } else { 41 + 2 * self.locator.0.depth as u64 + if self.phase == 0 { self.locator.0.path.len() as u64 } else { 0 } } }

    fn status(&self) -> ValidationStep { match self.phase { 3 => ValidationStep::Ready, 4 => ValidationStep::Refused, 5 => ValidationStep::Cancelled, 6 => ValidationStep::Taken, _ => ValidationStep::Pending } }

    /// 🚦️ Reports a privately validated candidate awaiting funded transfer.
    pub fn is_ready(&self) -> bool { self.phase == 3 }

    /// 🧹️ Reports whether cancellation or transfer left no owned image alias.
    pub fn terminal_is_empty(&self) -> bool { self.phase >= 4 && self.rejected.is_none() }

    /// 🛑️ Stops further work; a retained exceptional alias remains available to controlled retirement.
    pub fn cancel(&mut self) { if self.phase < 4 { self.phase = 5; } }

    fn paid(&self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let d = self.next_demand();
        let total = self.next_work_units();
        let fuel = total - u64::from(self.phase == 0);
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() < total || !retained_clone_grant_admits(cx.retained_grant(), d) { return Ok(false); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, ..Default::default() })?;
        cx.consume_fuel(fuel);
        Ok(true)
    }

    /// 🔐️ Checks the original read pointer, committed authority, and mounted incarnation.
    pub fn matches_source(&self, read: &SnapshotRead<RasterSnapshot>, incarnation: u64) -> bool {
        self.candidate.snapshot != 0 && self.candidate.row != 0 && incarnation == self.candidate.incarnation
            && read.try_get().is_some_and(|snapshot| snapshot as *const RasterSnapshot as usize == self.candidate.snapshot)
            && read.commit_authority_matches(self.candidate.generation, self.candidate.revision)
    }

    /// ▶️ Advances at most one locator action or one key comparison byte.
    pub fn step(&mut self, read: &SnapshotRead<RasterSnapshot>, incarnation: u64, cx: &mut StepContext<'_>) -> Result<ValidationStep, OriginalTurnFailure> {
        if self.phase >= 4 { return Ok(self.status()); }
        if !self.paid(cx)? { return Ok(ValidationStep::Pending); }
        if !self.matches_source(read, incarnation) { self.phase = 4; return Ok(self.status()); }
        if self.phase == 3 { return Ok(ValidationStep::Ready); }
        let snapshot = read.get();
        if self.phase == 0 {
            let row = self.candidate.row;
            if self.locator.0.step_where(snapshot, |node| node as *const RasterLayerNode as usize == row, cx).map_err(ValueError::invariant)? {
                let Some(address) = self.locator.0.found else { self.phase = 4; return Ok(self.status()) };
                let Some(RasterLayerNode::Pixel { image_key: Some(key), .. }) = RasterLayerLocator::node_at(snapshot, address) else { self.phase = 4; return Ok(self.status()) };
                if !(1..=128).contains(&key.len()) { self.phase = 4; return Ok(self.status()); }
                self.key_len = key.len(); self.phase = 1;
            }
            return Ok(self.status());
        }
        let address = self.locator.0.found.expect("validated row address");
        let Some(RasterLayerNode::Pixel { image_key: Some(key), .. }) = RasterLayerLocator::node_at(snapshot, address) else { self.phase = 4; return Ok(self.status()) };
        if key.len() != self.key_len { self.phase = 4; return Ok(self.status()); }
        if self.phase == 1 {
            self.key[self.offset] = key.as_bytes()[self.offset]; self.offset += 1;
            if self.offset == self.key_len { self.offset = 0; self.upper = snapshot.assets.len(); self.phase = 2; }
            return Ok(self.status());
        }
        if self.lower == self.upper { self.phase = 4; return Ok(self.status()); }
        let middle = self.lower + (self.upper - self.lower) / 2;
        let (other, _) = snapshot.assets.entry_at(middle).ok_or_else(|| ValueError::invariant("preview asset index changed"))?;
        let other = other.as_bytes();
        let order = if self.offset < self.key_len.min(other.len()) {
            let result = self.key[self.offset].cmp(&other[self.offset]);
            if result == Ordering::Equal { self.offset += 1; None } else { Some(result) }
        } else { Some(self.key_len.cmp(&other.len())) };
        if let Some(order) = order {
            self.offset = 0;
            match order { Ordering::Less => self.upper = middle, Ordering::Greater => self.lower = middle + 1, Ordering::Equal => { self.found = middle; self.phase = 3; } }
        }
        Ok(self.status())
    }

    /// 📥️ Transfers a ready result into a vacant caller-owned slot in the same funded turn.
    pub fn take_result_into(&mut self, read: &SnapshotRead<RasterSnapshot>, incarnation: u64, output: &mut Option<ValidatedVisibleCandidate>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if output.is_some() { return Ok(false); }
        let Some(result) = self.take_result(read, incarnation, cx)? else { return Ok(false) };
        *output = Some(result);
        Ok(true)
    }

    /// 📤️ Rechecks authority and transfers the exact local image alias under the caller's grant.
    pub fn take_result(&mut self, read: &SnapshotRead<RasterSnapshot>, incarnation: u64, cx: &mut StepContext<'_>) -> Result<Option<ValidatedVisibleCandidate>, OriginalTurnFailure> {
        let grant = cx.retained_grant();
        if self.phase != 3 || !self.paid(cx)? { return Ok(None); }
        if !self.matches_source(read, incarnation) { self.phase = 4; return Ok(None); }
        let snapshot = read.get();
        let Some((_, asset)) = snapshot.assets.entry_at(self.found) else { self.phase = 4; return Ok(None) };
        let Some(image) = raster_asset_image_ref(asset) else { self.phase = 4; return Ok(None) };
        if image.frames.is_empty() { self.phase = 4; return Ok(None); }
        let Some(alias) = asset.local_owner::<SemioImageSnapshot>() else { self.phase = 4; return Ok(None) };
        let same = std::ptr::eq(alias.as_ref(), image);
        let payload = match RasterImagePayload::from_shared(alias, grant).result {
            Ok((payload, _)) => payload,
            Err(_) => unreachable!("funded alias admission"),
        };
        if !same { self.rejected = Some(payload); self.phase = 4; return Ok(None); }
        self.phase = 6;
        Ok(Some(ValidatedVisibleCandidate { frontier: self.candidate, key: self.key, key_len: self.key_len, image: payload }))
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
