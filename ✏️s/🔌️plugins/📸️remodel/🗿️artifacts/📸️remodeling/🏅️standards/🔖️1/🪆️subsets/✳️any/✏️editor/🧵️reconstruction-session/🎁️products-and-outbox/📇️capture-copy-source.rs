//! 🧷️ Copies frame identities in bounded paid turns from one immutable snapshot lease.
use super::CaptureSourceCursor;
use semio_framework_value::{close_factory_ticket, factory_ticket_demands, ErasedSnapshotRetirement, OriginalRetirementFailure, OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use semio_framework_value::retirement::arc_custody::ArcLease;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{CameraCapture, RemodelingSnapshot};
use std::mem::size_of;

fn invalid(message: &'static str) -> ValueError { ValueError::invariant(message) }
fn fixed(bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() } }
fn receipt(d: RetirementDemand) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, ..Default::default() } }

/// 📷️ Holds a frozen snapshot and the current frame's partially copied identity until paid close.
pub struct CaptureCopy {
    source: Option<ArcLease<RemodelingSnapshot>>,
    locator: Option<CaptureSourceCursor>,
    stream: Option<String>,
    asset: Option<String>,
    retirement: Option<Box<dyn ErasedSnapshotRetirement>>,
    entity: u64,
    maximum_text_bytes: usize,
    copied: usize,
    phase: u8,
    closing: bool,
    progress: RetainedCloneProgress,
}

impl CaptureCopy {
    /// 📏️ Quotes the moved original lease and resident owner placement.
    pub fn admit_demand() -> RetirementDemand { fixed(size_of::<Option<ArcLease<RemodelingSnapshot>>>() + size_of::<Option<Self>>()) }
    pub const fn admit_work_demand() -> u64 { 1 }
    /// 📥️ Moves an already paid Arc lease without duplicating it.
    pub fn admit(maximum_text_bytes: usize, source: &mut Option<ArcLease<RemodelingSnapshot>>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep> {
        let before = effect.performed_boundary();
        let result = (|| {
            if maximum_text_bytes == 0 || source.is_none() || output.is_some() { return Err(invalid("capture admission places changed")); }
            let d = Self::admit_demand();
            if !retained_clone_grant_admits(effect.grant(), d) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
            if !effect.performed(1)? { return Err(invalid("capture admission lost work")); }
            *output = Some(Self { source: source.take(), locator: None, stream: None, asset: None, retirement: None, entity: 0, maximum_text_bytes, copied: 0, phase: 0, closing: false, progress: Default::default() });
            Ok(RetainedCloneStep::Complete(receipt(d)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_since(before).expect("capture admission work") }
    }
    fn source(&self) -> Result<&RemodelingSnapshot, ValueError> { self.source.as_ref().ok_or_else(|| invalid("capture original source is absent"))?.get() }
    fn selected(&self) -> Result<&String, ValueError> {
        let original = self.source()?;
        let row = self.locator.as_ref().ok_or_else(|| invalid("capture locator is absent"))?.source(original)?.ok_or_else(|| invalid("captured frame is absent"))?;
        match self.phase { 2 | 3 => Ok(row.stream_id), 4 | 5 => Ok(row.asset_id), _ => Err(invalid("capture string phase changed")) }
    }
    /// 💤️ Indicates that another capture can be requested.
    pub fn idle(&self) -> bool { self.phase == 0 && !self.closing }
    /// ✅️ Indicates that the two copied original fields are ready.
    pub fn output_ready(&self) -> bool { self.phase == 6 && !self.closing }
    /// 🚫️ The original snapshot has no frame at the requested coordinate.
    pub fn source_missing(&self) -> bool { self.phase == 7 && !self.closing }
    /// 📏️ A source string alone exceeds the published operation envelope.
    pub fn source_too_large(&self) -> bool { self.phase == 8 && !self.closing }
    /// 📊️ The last completed physical work receipt.
    pub fn progress(&self) -> RetainedCloneProgress { self.progress }
    /// 📏️ Quotes placement of one fixed source locator.
    pub fn begin_demand() -> RetirementDemand { let mut d = CaptureSourceCursor::birth_demand(); d.copy_bytes += size_of::<u64>() + size_of::<usize>() + size_of::<u8>(); d }
    pub const fn begin_work_demand() -> u64 { 1 }
    /// 📍️ Starts lookup of the engine's exact packed stream/frame coordinate.
    pub fn begin(&mut self, entity: u64, row: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_boundary();
        let result = (|| {
            if !self.idle() || self.locator.is_some() || self.stream.is_some() || self.asset.is_some() { return Err(invalid("capture owner is not idle")); }
            self.source()?;
            let d = Self::begin_demand();
            if !retained_clone_grant_admits(effect.grant(), d) || effect.remaining_work_units()? < 1 { return Ok(None); }
            if !effect.performed(1)? { return Err(invalid("capture locator admission lost work")); }
            self.locator = Some(CaptureSourceCursor::new(self.source().expect("preflight retained capture source"), entity, row));
            self.entity = entity;
            self.copied = 0;
            self.phase = 1;
            Ok(Some(receipt(d)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_since(before).expect("capture begin work") }
    }
    fn chunk(&self, body: usize, maximum: u64) -> Result<usize, ValueError> {
        let text = self.selected()?;
        let rest = text.get(self.copied..).ok_or_else(|| invalid("capture prefix changed"))?;
        let mut take = rest.len().min(body.saturating_sub(size_of::<usize>())).min(usize::try_from(maximum).unwrap_or(usize::MAX));
        while !rest.is_char_boundary(take) { take -= 1; }
        Ok(if take == 0 { rest.chars().next().map_or(0, char::len_utf8) } else { take })
    }
    /// 📏️ Quotes one lookup or bounded UTF-8 copy action.
    pub fn next_demand(&self, body: usize, maximum: u64) -> Result<(RetirementDemand, u64), ValueError> {
        match self.phase {
            0 | 6 | 7 => Ok((RetirementDemand::default(), 0)),
            1 => {
                let mut d = self.locator.as_ref().ok_or_else(|| invalid("capture locator is absent"))?.demand();
                d.copy_bytes = d.copy_bytes.checked_add(size_of::<u8>()).ok_or_else(|| invalid("capture quote overflow"))?;
                Ok((d, 4))
            }
            2 | 4 => {
                let len = self.selected()?.len();
                if len > isize::MAX as usize { return Err(invalid("capture string exceeds addressable capacity")); }
                Ok((RetirementDemand { copy_bytes: size_of::<Option<String>>() + size_of::<u8>(), capacity_bytes: len, depth: 1, ..Default::default() }, 1))
            }
            3 | 5 => {
                let take = self.chunk(body, maximum)?;
                Ok((RetirementDemand { copy_bytes: take + size_of::<usize>() + size_of::<u8>(), depth: 1, ..Default::default() }, take.max(1) as u64))
            }
            _ => Err(invalid("capture phase changed")),
        }
    }
    /// ⏱️ Locates one frame or copies one bounded chunk under the actual Work and grant.
    pub fn step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<bool, ValueError> {
        if self.closing { return Err(invalid("capture owner is closing")); }
        if self.output_ready() || self.source_missing() { return Ok(true); }
        if self.idle() { return Err(invalid("capture locator has not begun")); }
        let (d, work) = self.next_demand(body, effect.remaining_work_units()?)?;
        if !retained_clone_grant_admits(effect.grant(), d) || effect.remaining_work_units()? < work { return Ok(false); }
        self.progress = Default::default();
        if self.phase == 1 {
            let Self { source, locator, maximum_text_bytes, .. } = &mut *self;
            let source = source.as_ref().ok_or_else(|| invalid("capture original source is absent"))?.get()?;
            let turn = locator.as_mut().ok_or_else(|| invalid("capture locator is absent"))?.advance(source, effect);
            let (found, progress) = turn.result?;
            let too_large = if found == Some(true) {
                if !effect.performed(3).map_err(|error| error.with_retained_progress(progress))? { return Err(invalid("capture source-size check lost work").with_retained_progress(progress)); }
                let row = locator.as_ref().ok_or_else(|| invalid("capture locator is absent").with_retained_progress(progress))?.source(source).map_err(|error| error.with_retained_progress(progress))?.ok_or_else(|| invalid("capture locator lost its selected frame").with_retained_progress(progress))?;
                row.stream_id.len().max(row.asset_id.len()) > *maximum_text_bytes
            } else { false };
            self.progress = progress;
            match found {
                Some(true) => { self.phase = if too_large { 8 } else { 2 }; self.progress.copied_bytes += size_of::<u8>(); if too_large { return Ok(true); } }
                Some(false) => { self.phase = 7; self.progress.copied_bytes += size_of::<u8>(); return Ok(true); }
                None => {}
            }
            return Ok(false);
        }
        if self.phase == 2 || self.phase == 4 {
            let len = self.selected()?.len();
            if effect.actual().is_some() { return Err(invalid("capture allocation marker is occupied")); }
            if !effect.performed(work)? { return Err(invalid("capture allocation lost work")); }
            let mut value = String::new();
            if len > 0 {
                *effect.actual() = Some(0);
                value.try_reserve_exact(len).map_err(|_| invalid("capture string allocation refused").with_retained_progress(Default::default()))?;
                *effect.actual() = Some(value.capacity());
            }
            let capacity = value.capacity();
            if self.phase == 2 { self.stream = Some(value); } else { self.asset = Some(value); }
            self.progress = RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, retained_capacity_bytes: capacity, ..Default::default() };
            if capacity > d.capacity_bytes { return Err(invalid("capture allocator exceeded its capacity quote").with_retained_progress(self.progress)); }
            self.phase += 1;
            return Ok(false);
        }
        let take = d.copy_bytes - size_of::<usize>() - size_of::<u8>();
        let text = self.selected()?;
        let part = text.get(self.copied..self.copied + take).ok_or_else(|| invalid("capture copied prefix changed"))?;
        let output = if self.phase == 3 { self.stream.as_ref() } else { self.asset.as_ref() }.ok_or_else(|| invalid("capture string owner is absent"))?;
        if output.capacity().saturating_sub(output.len()) < take { return Err(invalid("capture capacity changed")); }
        let end = self.copied + part.len() == text.len();
        if !effect.performed(work)? { return Err(invalid("capture copy lost work")); }
        let old = self.copied;
        {
            let Self { source, locator, stream, asset, phase, .. } = &mut *self;
            let original = source.as_ref().ok_or_else(|| invalid("capture original source is absent"))?.get()?;
            let row = locator.as_ref().ok_or_else(|| invalid("capture locator is absent"))?.source(original)?.ok_or_else(|| invalid("captured frame is absent"))?;
            let (text, output) = if *phase == 3 { (row.stream_id, stream) } else { (row.asset_id, asset) };
            output.as_mut().ok_or_else(|| invalid("capture string owner is absent"))?.push_str(&text[old..old + take]);
        }
        self.copied += take;
        self.progress = receipt(d);
        if end { self.copied = 0; if self.phase == 3 { self.phase = 4; } else { self.phase = 6; } }
        Ok(self.output_ready())
    }
    /// 📏️ Quotes moving the complete camera capture and retiring the fixed locator.
    pub fn take_demand() -> RetirementDemand { fixed(size_of::<Option<CameraCapture>>() + 2 * size_of::<Option<String>>() + size_of::<Option<CaptureSourceCursor>>() + size_of::<u8>()) }
    pub const fn take_work_demand() -> u64 { 1 }
    /// 📤️ Hands off both owned fields while retaining the same source for another capture.
    pub fn take(&mut self, output: &mut Option<CameraCapture>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let before = effect.performed_boundary();
        let result = (|| {
            if !self.output_ready() || output.is_some() || self.stream.is_none() || self.asset.is_none() { return Err(invalid("capture output is not ready")); }
            let d = Self::take_demand();
            if !retained_clone_grant_admits(effect.grant(), d) || effect.remaining_work_units()? < 1 { return Ok(None); }
            if !effect.performed(1)? { return Err(invalid("capture take lost work")); }
            *output = Some(CameraCapture { stream_id: self.stream.take().unwrap(), frame_index: self.entity as u32, asset_id: self.asset.take().unwrap() });
            self.locator = None;
            self.phase = 0;
            Ok(Some(receipt(d)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_since(before).expect("capture take work") }
    }
    /// 🧹️ Requests paid cancellation and source retirement.
    pub fn begin_close(&mut self) { self.closing = true; }
    pub fn close_started(&self) -> bool { self.closing }
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.source.is_none() && self.locator.is_none() && self.stream.is_none() && self.asset.is_none() && self.retirement.is_none() }
    /// 📏️ Quotes the next actual owner or ticket retirement.
    pub fn next_close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(ticket) = &self.retirement { return factory_ticket_demands(ticket, body); }
        if self.locator.is_some() { return Ok(fixed(size_of::<Option<CaptureSourceCursor>>())); }
        if let Some(value) = self.stream.as_ref().or(self.asset.as_ref()) { return semio_framework_value::retirement::controlled::controlled_retirement_birth_demand(value); }
        if let Some(value) = self.source.as_ref() { return semio_framework_value::retirement::controlled::controlled_retirement_birth_demand(value); }
        Ok(Default::default())
    }
    pub fn next_close_work_demand(&self, body: usize) -> Result<u64, ValueError> {
        if let Some(ticket) = &self.retirement { return Ok(ticket.next_computational_work(body)?.max(1)); }
        Ok(u64::from(self.locator.is_some() || self.stream.is_some() || self.asset.is_some() || self.source.is_some()))
    }
    /// 🪙️ Retires one locator, partial string, source lease or ticket under its real effect.
    pub fn close_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OriginalRetirementPoll {
        if !self.closing { return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(invalid("capture close was not begun").into()), work: 0 }); }
        if self.retirement.is_some() { return close_factory_ticket(&mut self.retirement, body, effect); }
        let before = effect.performed_boundary();
        let result = (|| -> Result<RetainedCloneStep, OriginalRetirementFailure> {
            if self.locator.is_some() {
                let d = self.next_close_demand(body)?;
                if !retained_clone_grant_admits(effect.grant(), d) || effect.remaining_work_units()? < 1 { return Ok(RetainedCloneStep::Progress(Default::default())); }
                if !effect.performed(1)? { return Err(invalid("capture locator close lost work").into()); }
                self.locator = None;
                return Ok(RetainedCloneStep::Progress(receipt(d)));
            }
            macro_rules! retire { ($field:ident) => { if self.$field.is_some() { let progress = semio_framework_value::retirement::admit_owned_retirement(&mut self.$field, effect).result?.map_or(Default::default(), |(owner, progress)| { self.retirement = Some(owner); progress }); return Ok(RetainedCloneStep::Progress(progress)); } }; }
            retire!(stream);
            retire!(asset);
            retire!(source);
            Ok(RetainedCloneStep::Complete(Default::default()))
        })();
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_since(before).expect("capture close work") })
    }
}
impl Drop for CaptureCopy {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "capture copy requires paid close"); }
}
