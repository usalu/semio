//! 🖼️ Private, source-bound preview work for one leased visible row.
use crate::candidate::validate::{ValidatedVisibleCandidate, ValidationStep, VisibleCandidateValidation};
use semio_framework_ui_row_thumbnail::IndexedWork;
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use semio_plugin::__job::{OriginalTurnFailure, StepContext};
use semio_plugin::plugin_app_close_prelude::store::os_store::snapshot_read::SnapshotRead;
use semio_s_artifact_raster_raster_editor_thumbnail_work::{RasterThumbnailReady, RasterThumbnailVersion, RasterThumbnailWork};
use semio_s_artifact_raster_raster_model::{snapshot::RasterSnapshot, RasterImagePayload};
use semio_ui_contract::UiText;
use std::{fmt::Write, mem::size_of};

/// 🚦️ Reports a private result without publishing it to the UI.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrivateStep { Pending, Ready, Refused }

/// 🧵️ Owns scan and encoder state until transfer or controlled retirement.
#[derive(semio_framework_value::RetireOwned)]
pub struct PrivateThumbnailWork {
    validator: VisibleCandidateValidation,
    candidate: Option<ValidatedVisibleCandidate>,
    unused: Option<RasterImagePayload>,
    scan: Option<RasterThumbnailWork>,
    ready: Option<RasterThumbnailReady>,
    encoder: Option<IndexedWork>,
    text: Option<UiText>,
    phase: u8,
}

impl PrivateThumbnailWork {
    /// 📏️ Quotes the private frame and original validation-owner transfer.
    pub fn constructor_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Self>() + size_of::<Option<VisibleCandidateValidation>>(), depth: 1, ..Default::default() }
    }
    /// 📥️ Transfers a previously funded validator only when the private frame is admitted.
    pub fn admit(validator: &mut Option<VisibleCandidateValidation>, cx: &mut StepContext<'_>) -> Result<Option<Self>, OriginalTurnFailure> {
        let demand = Self::constructor_demand();
        if validator.is_none() || cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() == 0 || !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(None); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        Ok(Some(Self { validator: validator.take().expect("admitted validator"), candidate: None, unused: None, scan: None, ready: None, encoder: None, text: None, phase: 0 }))
    }
    /// 📏️ Quotes the next selected private action without consuming it.
    pub fn next_demand(&self) -> RetirementDemand {
        match self.phase {
            0 if self.validator.is_ready() => RetirementDemand { copy_bytes: 1, depth: 1, ..Default::default() },
            0 => self.validator.next_demand(),
            1 if self.candidate.is_some() => RetirementDemand { copy_bytes: 1, depth: 1, ..Default::default() },
            1 => self.validator.next_demand(),
            2 => { let mut demand = RasterThumbnailWork::demands(); demand.copy_bytes += size_of::<Option<RasterThumbnailWork>>().max(size_of::<Option<RasterImagePayload>>()) + size_of::<RasterImagePayload>() + 1; demand },
            3 if self.scan.as_ref().is_some_and(RasterThumbnailWork::is_complete) => RetirementDemand { copy_bytes: 1, depth: 1, ..Default::default() },
            3 => RasterThumbnailWork::advance_demands(),
            4 => { let mut demand = RasterThumbnailWork::publish_demands(); demand.copy_bytes += size_of::<Option<RasterThumbnailReady>>() + 1; demand },
            5 => RetirementDemand { copy_bytes: size_of::<Option<IndexedWork>>() + 1, depth: 1, ..Default::default() },
            6 if self.encoder.as_ref().is_some_and(|encoder| encoder.result().is_some()) => RetirementDemand { copy_bytes: 1, depth: 1, ..Default::default() },
            6 => RetirementDemand { copy_bytes: 128, depth: 1, ..Default::default() },
            7 => RetirementDemand { copy_bytes: if self.text.is_none() { size_of::<Option<UiText>>() } else { 1 }, depth: 1, ..Default::default() },
            8 => RetirementDemand { copy_bytes: 2 * size_of::<Option<ValidatedVisibleCandidate>>() + 1, depth: 1, ..Default::default() },
            10 => RetirementDemand { copy_bytes: 2 * size_of::<Option<UiText>>() + 1, depth: 1, ..Default::default() },
            _ => Default::default(),
        }
    }
    /// ⛽️ Quotes the minimum work required for the selected action.
    pub fn next_work_units(&self) -> u64 {
        match self.phase { 0 if self.validator.is_ready() => 1, 0 => self.validator.next_work_units(), 1 if self.candidate.is_some() => 41, 1 => 40u64.saturating_add(self.validator.next_work_units()), 2 => 42, 3..=4 => 74, 5..=8 => 75, 10 => 41, _ => 0 }
    }

    /// 🛑️ Stops the private producer; the original owner must still retire all fields.
    pub fn cancel(&mut self) { self.validator.cancel(); self.phase = 9; }
    /// 🔐️ Checks the original leased Store authority before any transfer.
    pub fn matches_source(&self, read: &SnapshotRead<RasterSnapshot>, incarnation: u64) -> bool { self.validator.matches_source(read, incarnation) }
    /// ⏭️ Advances one admitted validation, scan, encoding, or text action.
    pub fn step(&mut self, read: &SnapshotRead<RasterSnapshot>, incarnation: u64, cx: &mut StepContext<'_>) -> Result<PrivateStep, OriginalTurnFailure> {
        if self.phase == 9 { return Ok(PrivateStep::Refused); }
        if cx.is_cancelled() || cx.should_yield() { return Ok(PrivateStep::Pending); }
        if self.phase == 0 {
            if self.validator.is_ready() {
                let demand = RetirementDemand { copy_bytes: 1, depth: 1, ..Default::default() };
                if cx.fuel_remaining() == 0 || !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(PrivateStep::Pending); }
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: 1, ..Default::default() })?; cx.consume_fuel(1); self.phase = 1;
                return Ok(PrivateStep::Pending);
            }
            return Ok(match self.validator.step(read, incarnation, cx)? { ValidationStep::Refused | ValidationStep::Cancelled => PrivateStep::Refused, _ => PrivateStep::Pending });
        }
        if cx.fuel_remaining() <= 40 { return Ok(PrivateStep::Pending); }
        cx.consume_fuel(40);
        if !self.matches_source(read, incarnation) { return Ok(PrivateStep::Refused); }
        if self.phase == 10 { return Ok(PrivateStep::Ready); }
        if self.phase == 1 {
            if self.candidate.is_some() {
                let demand = RetirementDemand { copy_bytes: 1, depth: 1, ..Default::default() };
                if cx.fuel_remaining() == 0 || !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(PrivateStep::Pending); }
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: 1, ..Default::default() })?; cx.consume_fuel(1); self.phase = 2;
            } else if !self.validator.take_result_into(read, incarnation, &mut self.candidate, cx)? && self.validator.terminal_is_empty() { return Ok(PrivateStep::Refused); }
            return Ok(PrivateStep::Pending);
        }
        let candidate = self.candidate.as_ref().ok_or_else(|| ValueError::invariant("private preview candidate disappeared"))?;
        let version = RasterThumbnailVersion { generation: candidate.frontier.generation, canonical_revision: candidate.frontier.revision };
        if (3..=8).contains(&self.phase) {
            let identity_work = if self.phase <= 4 { 33 } else { 34 };
            if cx.fuel_remaining() <= identity_work { return Ok(PrivateStep::Pending); }
            cx.consume_fuel(identity_work);
        }
        if self.phase == 2 {
            let base = RasterThumbnailWork::demands();
            let mut demand = base;
            demand.copy_bytes += size_of::<Option<RasterThumbnailWork>>().max(size_of::<Option<RasterImagePayload>>()) + size_of::<RasterImagePayload>() + 1;
            if cx.fuel_remaining() < 2 || !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(PrivateStep::Pending); }
            let image = candidate.image.clone();
            let turn = RasterThumbnailWork::admit(image, version, cx.retained_grant());
            let actual = match turn.result {
                Ok((scan, progress)) => { self.scan = Some(scan); self.phase = 3; progress.copied_bytes + size_of::<Option<RasterThumbnailWork>>() + size_of::<RasterImagePayload>() + 1 },
                Err(image) => { self.unused = Some(image); self.phase = 9; size_of::<Option<RasterImagePayload>>() + size_of::<RasterImagePayload>() + 1 },
            };
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: actual, ..Default::default() })?;
            cx.consume_work(turn.work); cx.consume_fuel(1);
            return Ok(if self.phase == 9 { PrivateStep::Refused } else { PrivateStep::Pending });
        }
        if self.phase == 3 {
            let scan = self.scan.as_mut().expect("admitted scan");
            if !scan.matches_source(version, candidate.image.image()) { return Ok(PrivateStep::Refused); }
            if scan.is_complete() {
                let demand = RetirementDemand { copy_bytes: 1, depth: 1, ..Default::default() };
                if cx.fuel_remaining() == 0 || !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(PrivateStep::Pending); }
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: 1, ..Default::default() })?; cx.consume_fuel(1); self.phase = 4;
                return Ok(PrivateStep::Pending);
            }
            let demand = RasterThumbnailWork::advance_demands();
            if !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(PrivateStep::Pending); }
            let budget = usize::try_from(cx.fuel_remaining()).unwrap_or(usize::MAX).min(4096);
            if budget == 0 { return Ok(PrivateStep::Pending); }
            let spent = scan.advance(budget);
            if spent != 0 { cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?; cx.consume_fuel(spent as u64); }
            return Ok(PrivateStep::Pending);
        }
        if self.phase == 4 {
            let mut demand = RasterThumbnailWork::publish_demands();
            demand.copy_bytes += size_of::<Option<RasterThumbnailReady>>() + 1;
            if cx.fuel_remaining() == 0 || !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(PrivateStep::Pending); }
            let turn = self.scan.as_mut().expect("admitted scan").take_if(version, candidate.image.image(), cx.retained_grant());
            cx.consume_work(turn.work);
            match turn.result { Ok(Some((ready, _))) => { self.ready = Some(ready); self.phase = 5; }, Ok(None) => return Ok(PrivateStep::Refused), Err(()) => return Ok(PrivateStep::Pending) }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
            return Ok(PrivateStep::Pending);
        }
        let ready = self.ready.as_ref().ok_or_else(|| ValueError::invariant("private preview cells disappeared"))?;
        if ready.version() != version || !std::ptr::eq(ready.image(), candidate.image.image()) { return Ok(PrivateStep::Refused); }
        if self.phase == 5 {
            let demand = RetirementDemand { copy_bytes: size_of::<Option<IndexedWork>>() + 1, depth: 1, ..Default::default() };
            if cx.fuel_remaining() == 0 || !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(PrivateStep::Pending); }
            self.encoder = Some(IndexedWork::default()); self.phase = 6;
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?; cx.consume_fuel(1);
            return Ok(PrivateStep::Pending);
        }
        let encoder = self.encoder.as_mut().expect("admitted encoder");
        if self.phase == 6 {
            if encoder.result().is_some() {
                let demand = RetirementDemand { copy_bytes: 1, depth: 1, ..Default::default() };
                if cx.fuel_remaining() == 0 || !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(PrivateStep::Pending); }
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: 1, ..Default::default() })?; cx.consume_fuel(1); self.phase = 7;
                return Ok(PrivateStep::Pending);
            }
            let demand = RetirementDemand { copy_bytes: 128, depth: 1, ..Default::default() };
            if !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(PrivateStep::Pending); }
            let budget = usize::try_from(cx.fuel_remaining()).unwrap_or(usize::MAX).min(cx.retained_grant().maximum_copy_bytes / demand.copy_bytes).min(4096);
            if budget == 0 { return Ok(PrivateStep::Pending); }
            let spent = encoder.advance(ready.cells(), budget);
            if spent == 0 && encoder.result().is_none() { return Ok(PrivateStep::Refused); }
            if spent != 0 { cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes * spent, ..Default::default() })?; cx.consume_fuel(spent as u64); }
            return Ok(PrivateStep::Pending);
        }
        if self.phase == 8 { return Ok(PrivateStep::Ready); }
        if !encoder.matches_source(ready.cells()) { return Ok(PrivateStep::Refused); }
        let Some(uri) = encoder.result() else { return Ok(PrivateStep::Refused) };
        let demand = RetirementDemand { copy_bytes: if self.text.is_none() { size_of::<Option<UiText>>() } else { 1 }, depth: 1, ..Default::default() };
        if cx.fuel_remaining() == 0 || !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(PrivateStep::Pending); }
        if self.text.is_none() { self.text = Some(UiText::default()); }
        else if let Some(text) = self.text.as_mut() {
            if text.len() < uri.len() { let at = text.len(); text.write_str(&uri[at..at + 1]).map_err(|_| ValueError::invariant("private indexed URI exceeds UI text"))?; }
            else { self.phase = 8; }
        }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?; cx.consume_fuel(1);
        Ok(if self.phase == 8 { PrivateStep::Ready } else { PrivateStep::Pending })
    }

    /// 📤️ Transfers each original output into an empty paid recipient on separate turns.
    pub fn take_output_into(&mut self, read: &SnapshotRead<RasterSnapshot>, incarnation: u64, candidate: &mut Option<ValidatedVisibleCandidate>, text: &mut Option<UiText>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.phase != 8 && self.phase != 10 { return Ok(false); }
        if self.phase == 8 && candidate.is_some() || self.phase == 10 && text.is_some() { return Ok(false); }
        let demand = self.next_demand();
        if cx.is_cancelled() || cx.should_yield() || cx.fuel_remaining() < 41 || !retained_clone_grant_admits(cx.retained_grant(), demand) { return Ok(false); }
        cx.consume_fuel(41);
        if !self.matches_source(read, incarnation) { return Ok(false); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
        if self.phase == 8 { *candidate = self.candidate.take(); self.phase = 10; Ok(false) }
        else { *text = self.text.take(); self.phase = 9; Ok(true) }
    }

}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
