//! 🧱️ Funded Raw RGB8 layer channel materialization.
use super::{PsdColorMode, PsdError, PsdOwnedAdmission, PsdRect, PsdSourceLayerRecord, PsdSourceSpan, PsdVersion, Reader};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use std::mem::size_of;

/// 🎭️ Original signed mask bounds, flags and any decoded Raw mask plane.
#[derive(semio_framework_value::RetireOwned)]
pub struct PsdRawLayerMask { pub rect: PsdRect, pub default_color: u8, pub flags: u8, pub has_plane: bool, pub pixels: Vec<u8> }

/// 🧱️ One materialized Raw layer and its original source-backed metadata.
#[derive(semio_framework_value::RetireOwned)]
pub struct PsdRawLayer {
    source: PsdOwnedAdmission, pub rect: PsdRect, pub blend_key: [u8; 4], pub opacity: u8, pub clipping: u8, pub flags: u8,
    pub channels: PsdSourceSpan, pub extra: PsdSourceSpan, pub pixels: Vec<u8>, pub mask: Option<PsdRawLayerMask>,
}
impl PsdRawLayer {
    /// 📎️ Borrows the exact file that owns the channel and extra-data spans.
    pub fn source_bytes(&self) -> &[u8] { self.source.bytes() }
}

/// 📊️ Bounded single-layer source and output progress.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PsdRawLayerProgress { pub phase: u8, pub records: usize, pub channel: usize, pub copied: usize, pub done: bool }

/// 📦️ Original PSD source and private, caller-funded single-layer outputs.
#[derive(semio_framework_value::RetireOwned)]
pub struct PsdRawLayerOwnedJob {
    source: Option<PsdOwnedAdmission>, target: usize, seen: usize, preceding: usize,
    prior: Option<PsdSourceSpan>, prior_entry: usize, record: Option<PsdSourceLayerRecord>,
    channel_entry: usize, channel_at: usize, channels: [Option<PsdSourceSpan>; 5],
    width: usize, height: usize, mask_width: usize, mask_height: usize,
    pixels: Vec<u8>, mask: Option<PsdRawLayerMask>, copy_slot: usize, copied: usize,
    phase: u8, faulted: bool, transferred: bool, work_failure: Option<ValueError>,
    last_items: usize, last_copy: usize, last_capacity: usize,
}
impl PsdRawLayerOwnedJob {
    /// 🎟️ Takes an original source whose primary layer records are framed but unconsumed.
    pub fn new(source: PsdOwnedAdmission, target: usize) -> Result<Self, (PsdError, PsdOwnedAdmission)> {
        let check = (|| -> Result<(), PsdError> {
            if source.cancelled { return Err(PsdError::Cancelled) }
            if source.composite_only || source.header.source_color_mode != PsdColorMode::Rgb { return Err(PsdError::Malformed("the Raw RGB8 layer subset")) }
            if source.header.depth != 8 { return Err(PsdError::UnsupportedDepth(source.header.depth)) }
            let resources = source.resources.ok_or(PsdError::Malformed("an unadmitted resource section"))?;
            if source.resource_at != resources.end - resources.start { return Err(PsdError::Malformed("unvalidated image resources")) }
            let state = source.layer_state.as_ref().ok_or(PsdError::Malformed("unframed layer records"))?;
            if state.read != 0 || target >= state.count { return Err(PsdError::Malformed("the selected layer")) }
            Ok(())
        })();
        if let Err(error) = check { return Err((error, source)) }
        Ok(Self { source: Some(source), target, seen: 0, preceding: 0, prior: None, prior_entry: 0, record: None, channel_entry: 0, channel_at: 0, channels: [None; 5], width: 0, height: 0, mask_width: 0, mask_height: 0, pixels: Vec::new(), mask: None, copy_slot: 0, copied: 0, phase: 0, faulted: false, transferred: false, work_failure: None, last_items: 0, last_copy: 0, last_capacity: 0 })
    }
    /// 📎️ Borrows the original file retained by this job.
    pub fn source_bytes(&self) -> &[u8] { self.source.as_ref().map_or(&[], PsdOwnedAdmission::bytes) }
    /// 📎️ Borrows private, potentially incomplete RGBA bytes.
    pub fn output(&self) -> &[u8] { &self.pixels }
    /// 📊️ Reports bounded record, channel and sample progress.
    pub fn progress(&self) -> PsdRawLayerProgress { PsdRawLayerProgress { phase: self.phase, records: self.seen, channel: self.channel_entry, copied: self.copied, done: self.phase == 7 && !self.faulted && !self.transferred && self.source.as_ref().is_some_and(|source| !source.cancelled) } }
    fn entry_width(&self) -> usize { if self.source.as_ref().unwrap().header.version == PsdVersion::Psb { 10 } else { 6 } }
    fn entry(&self, span: PsdSourceSpan, index: usize) -> Result<(i16, usize), PsdError> {
        let width = self.entry_width(); let start = span.start.checked_add(index.checked_mul(width).ok_or(PsdError::Malformed("a layer channel table"))?).ok_or(PsdError::Malformed("a layer channel table"))?;
        let end = start.checked_add(width).filter(|end| *end <= span.end).ok_or(PsdError::Truncated("a layer channel table"))?;
        let row = &self.source.as_ref().unwrap().bytes[start..end]; let id = i16::from_be_bytes([row[0], row[1]]);
        let length = row[2..].iter().fold(0_u64, |value, byte| (value << 8) | u64::from(*byte));
        Ok((id, usize::try_from(length).map_err(|_| PsdError::Truncated("a layer channel"))?))
    }
    fn dimension(rect: PsdRect, maximum: u32) -> Result<(usize, usize), PsdError> {
        if rect.right < rect.left || rect.bottom < rect.top { return Err(PsdError::Malformed("a layer rectangle")) }
        let width = rect.width(); let height = rect.height();
        if width > maximum as usize || height > maximum as usize { return Err(PsdError::Limit { what: "layer side in pixels", requested: width.max(height) as u64, limit: u64::from(maximum) }) }
        Ok((width, height))
    }
    /// ⛽️ Quotes the next action's conservative parser or sample work.
    pub fn next_work_units(&self) -> u64 {
        if self.phase == 0 && self.prior.is_none() && self.source.as_ref().and_then(|source| source.layer_state.as_ref()).is_some_and(|state| state.read < state.count) { 1 + 59 * 59 } else { 1 }
    }
    /// 📏️ Quotes the next fixed parser action or output allocation/copy.
    pub fn next_demand(&self) -> RetirementDemand {
        if self.faulted || self.transferred || self.source.as_ref().is_none_or(|source| source.cancelled) || self.phase == 7 { return Default::default() }
        let (copy_bytes, capacity_bytes) = match self.phase {
            0 => (size_of::<PsdOwnedAdmission>() + size_of::<PsdSourceLayerRecord>() + 16, 0),
            1 => (size_of::<PsdRawLayerMask>() + 32, 0), 2 => (size_of::<PsdSourceSpan>() + self.entry_width() + 16, 0),
            3 => (size_of::<Vec<u8>>(), self.width * self.height * 4), 4 => (4, 0),
            5 => (size_of::<Vec<u8>>(), if self.channels[4].is_some() { self.mask_width * self.mask_height } else { 0 }),
            6 => { let size = if self.channels[self.copy_slot].is_none() { 0 } else if self.copy_slot == 4 { self.mask_width * self.mask_height } else { self.width * self.height }; (if size == 0 { size_of::<usize>() * 2 } else { 1 }, 0) }, _ => (0, 0),
        };
        RetirementDemand { copy_bytes, capacity_bytes, depth: 1, ..Default::default() }
    }
    /// 🧾️ Latest retained capacity and copy receipt, including failures.
    pub fn last_turn_progress(&self) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: self.last_items, copied_bytes: self.last_copy, retained_capacity_bytes: self.last_capacity, ..Default::default() } }
    fn remaining(&mut self, effect: &RetainedAllocationEffect<'_>) -> Result<u64, PsdError> { match effect.remaining_work_units() { Ok(work) => Ok(work), Err(error) => { self.work_failure = Some(error); self.faulted = true; Err(PsdError::Malformed("the layer work receipt")) } } }
    fn record_work(&mut self, effect: &mut RetainedAllocationEffect<'_>, work: u64) -> Result<bool, PsdError> { match effect.performed(work) { Ok(allowed) => Ok(allowed), Err(error) => { self.work_failure = Some(error); self.faulted = true; Err(PsdError::Malformed("the layer work receipt")) } } }
    /// ▶️ Advances one bounded parser action or a bounded sample chunk under original authority.
    pub fn advance(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<(PsdRawLayerProgress, RetainedCloneProgress), PsdError> { self.advance_while(effect, &mut || true) }
    /// ⏱️ Stops before the next record or sample when the caller's checkpoint closes.
    pub fn advance_while(&mut self, effect: &mut RetainedAllocationEffect<'_>, keep_going: &mut dyn FnMut() -> bool) -> Result<(PsdRawLayerProgress, RetainedCloneProgress), PsdError> {
        self.last_items = 0; self.last_copy = 0; self.last_capacity = 0;
        if self.source.as_ref().is_some_and(|source| source.cancelled) { return Err(PsdError::Cancelled) }
        if self.faulted || self.transferred || self.source.is_none() { return Err(PsdError::Malformed("the Raw layer owner")) }
        let demand = self.next_demand(); let grant = effect.grant(); let remaining = self.remaining(effect)?;
        if self.progress().done || grant.maximum_items == 0 || !retained_clone_grant_admits(grant, demand) || remaining == 0 || !keep_going() { return Ok((self.progress(), self.last_turn_progress())) }
        if demand.capacity_bytes != 0 && effect.actual().is_some() { return Ok((self.progress(), self.last_turn_progress())) }
        if self.phase == 4 {
            let limit = (self.width * self.height - self.pixels.len() / 4).min(grant.maximum_items).min(grant.maximum_copy_bytes / 4).min(remaining.min(256) as usize);
            while self.last_items < limit && keep_going() {
                if !self.record_work(effect, 1)? { break }
                self.pixels.extend_from_slice(&[0,0,0,255]); self.last_items += 1; self.last_copy += 4;
            }
            if self.pixels.len() == self.width * self.height * 4 { self.phase = 5; }
            return Ok((self.progress(), self.last_turn_progress()))
        }
        if self.phase == 6 {
            if let Some(span) = self.channels[self.copy_slot] {
                let size = if self.copy_slot == 4 { self.mask_width * self.mask_height } else { self.width * self.height };
                if size != 0 {
                    let limit = (size - self.copied).min(grant.maximum_items).min(grant.maximum_copy_bytes).min(remaining.min(256) as usize);
                    while self.last_items < limit && keep_going() {
                        if !self.record_work(effect, 1)? { break }
                        let value = self.source.as_ref().unwrap().bytes[span.start + self.copied];
                        if self.copy_slot == 4 { self.mask.as_mut().unwrap().pixels.push(value); } else { self.pixels[self.copied * 4 + self.copy_slot] = value; }
                        self.copied += 1; self.last_items += 1; self.last_copy += 1;
                    }
                    if self.copied == size { self.copy_slot += 1; self.copied = 0; if self.copy_slot == 5 { self.phase = 7; } }
                    return Ok((self.progress(), self.last_turn_progress()))
                }
            }
        }
        let work = if self.phase == 0 { self.next_work_units() } else { 1 };
        if work > remaining || !self.record_work(effect, work)? { return Ok((self.progress(), self.last_turn_progress())) }
        self.last_items = 1; self.last_copy = demand.copy_bytes;
        let result: Result<(), PsdError> = (|| {
            match self.phase {
                0 => {
                    if let Some(span) = self.prior {
                        let (_, length) = self.entry(span, self.prior_entry)?; self.preceding = self.preceding.checked_add(length).ok_or(PsdError::Malformed("layer channel extents"))?; self.prior_entry += 1;
                        if self.prior_entry == (span.end - span.start) / self.entry_width() { self.prior = None; self.prior_entry = 0; }
                    } else {
                        let source = self.source.as_mut().unwrap(); let state = source.layer_state.as_ref().unwrap();
                        if state.read == state.count {
                            let start = state.at.checked_add(self.preceding).filter(|at| *at <= state.end).ok_or(PsdError::Truncated("a layer channel"))?;
                            self.channel_at = start; self.phase = 1;
                        } else {
                            let turn = source.advance_layer_record(1).map_err(|failure| failure.error)?; let record = turn.record.ok_or(PsdError::Malformed("the selected layer"))?;
                            if self.seen < self.target && record.channels.start != record.channels.end { self.prior = Some(record.channels); }
                            if self.seen == self.target { self.record = Some(record); } self.seen += 1;
                        }
                    }
                },
                1 => {
                    let source = self.source.as_ref().unwrap(); let record = self.record.ok_or(PsdError::Malformed("the selected layer"))?;
                    let maximum = source.header.version.maximum_dimension(); (self.width, self.height) = Self::dimension(record.rect, maximum)?;
                    if self.width == 0 || self.height == 0 { return Err(PsdError::Malformed("an empty Raw layer")) }
                    let mut extra = Reader::new(&source.bytes[record.extra.start..record.extra.end], "a layer record"); let mut mask = extra.section(false, "a layer mask")?;
                    if mask.left() != 0 { if mask.left() < 18 { return Err(PsdError::Truncated("a layer mask")) } let rect = mask.rect()?; let default_color = mask.u8()?; let flags = mask.u8()?; (self.mask_width, self.mask_height) = Self::dimension(rect, maximum)?; self.mask = Some(PsdRawLayerMask { rect, default_color, flags, has_plane: false, pixels: Vec::new() }); }
                    extra.section(false, "the blending ranges")?; let name = usize::from(extra.u8()?); extra.take(name)?; extra.take((4 - (name + 1) % 4) % 4)?;
                    self.phase = 2;
                },
                2 => {
                    let record = self.record.unwrap(); let width = self.entry_width(); let count = (record.channels.end - record.channels.start) / width;
                    if self.channel_entry == count {
                        if self.channels[..3].iter().any(Option::is_none) { return Err(PsdError::Malformed("missing RGB layer channels")) }
                        let rgba = self.width.checked_mul(self.height).and_then(|n| n.checked_mul(4)).ok_or(PsdError::Malformed("the layer extent"))?;
                        let mask = if self.channels[4].is_some() { self.mask_width.checked_mul(self.mask_height).ok_or(PsdError::Malformed("the mask extent"))? } else { 0 };
                        let total = rgba.checked_add(mask).ok_or(PsdError::Malformed("the layer extent"))?; let limit = self.source.as_ref().unwrap().maximum_decoded_bytes;
                        if total as u64 > limit { return Err(PsdError::Limit { what: "decoded bytes", requested: total as u64, limit }) }
                        self.phase = 3;
                    } else {
                        let (id, length) = self.entry(record.channels, self.channel_entry)?; let slot = match id { 0..=2 => id as usize, -1 => 3, -2 => 4, _ => return Err(PsdError::Malformed("an unsupported layer channel")) };
                        if self.channels[slot].is_some() { return Err(PsdError::Malformed("a duplicated layer channel")) }
                        if slot == 4 && self.mask.is_none() { return Err(PsdError::Malformed("a mask channel without a mask")) }
                        if slot == 4 { self.mask.as_mut().unwrap().has_plane = true; }
                        let expected = if slot == 4 { self.mask_width.checked_mul(self.mask_height) } else { self.width.checked_mul(self.height) }.ok_or(PsdError::Malformed("the layer extent"))?;
                        let end = self.channel_at.checked_add(length).filter(|end| *end <= self.source.as_ref().unwrap().layer_state.as_ref().unwrap().end).ok_or(PsdError::Truncated("a layer channel"))?;
                        if length < 2 { return Err(PsdError::Truncated("a layer channel")) }
                        let source = self.source.as_ref().unwrap(); let code = u16::from_be_bytes([source.bytes[self.channel_at], source.bytes[self.channel_at+1]]);
                        if code != 0 { return Err(PsdError::UnsupportedCompression(code)) }
                        if length - 2 != expected { return Err(PsdError::Malformed("a Raw layer channel extent")) }
                        self.channels[slot] = Some(PsdSourceSpan { start: self.channel_at + 2, end }); self.channel_at = end; self.channel_entry += 1;
                    }
                },
                3 => {
                    self.pixels.try_reserve_exact(demand.capacity_bytes).map_err(|_| PsdError::Limit { what: "layer output memory", requested: demand.capacity_bytes as u64, limit: 0 })?;
                    self.last_capacity = self.pixels.capacity(); *effect.actual() = Some(self.last_capacity);
                    if self.last_capacity > grant.maximum_capacity_bytes || self.last_capacity as u64 > self.source.as_ref().unwrap().maximum_decoded_bytes { return Err(PsdError::Limit { what: "layer output capacity", requested: self.last_capacity as u64, limit: grant.maximum_capacity_bytes as u64 }) } self.phase = 4;
                },
                5 => {
                    if self.channels[4].is_some() && demand.capacity_bytes != 0 {
                        let limit = self.source.as_ref().unwrap().maximum_decoded_bytes; let retained = self.pixels.capacity() as u64;
                        if demand.capacity_bytes as u64 > limit.saturating_sub(retained) { return Err(PsdError::Limit { what: "mask output capacity", requested: retained.saturating_add(demand.capacity_bytes as u64), limit }) }
                        let mask = self.mask.as_mut().unwrap(); mask.pixels.try_reserve_exact(demand.capacity_bytes).map_err(|_| PsdError::Limit { what: "mask output memory", requested: demand.capacity_bytes as u64, limit: 0 })?;
                        self.last_capacity = mask.pixels.capacity(); *effect.actual() = Some(self.last_capacity);
                        let total = self.pixels.capacity().checked_add(self.last_capacity).ok_or(PsdError::Malformed("the layer extent"))?;
                        if self.last_capacity > grant.maximum_capacity_bytes || total as u64 > self.source.as_ref().unwrap().maximum_decoded_bytes { return Err(PsdError::Limit { what: "mask output capacity", requested: total as u64, limit: self.source.as_ref().unwrap().maximum_decoded_bytes }) }
                    }
                    self.phase = 6;
                },
                6 => { self.copy_slot += 1; self.copied = 0; if self.copy_slot == 5 { self.phase = 7; } },
                _ => return Err(PsdError::Malformed("the Raw layer phase")),
            }
            Ok(())
        })();
        if let Err(error) = result { self.faulted = true; return Err(error) }
        Ok((self.progress(), self.last_turn_progress()))
    }
    /// 🛑️ Cancels while retaining source and all partial outputs for controlled close.
    pub fn cancel(&mut self) { if let Some(source) = self.source.as_mut() { source.cancel(); } }
    /// 📤️ Moves the completed layer and the source that owns its metadata spans.
    pub fn take_result(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(PsdRawLayer, RetainedCloneProgress)>, PsdError> {
        if self.source.as_ref().is_some_and(|source| source.cancelled) { return Err(PsdError::Cancelled) }
        if !self.progress().done { return Err(PsdError::Malformed("an incomplete Raw layer")) }
        let copy = size_of::<PsdRawLayer>(); let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < copy || grant.maximum_depth == 0 || self.remaining(effect)? == 0 { return Ok(None) }
        if !self.record_work(effect, 1)? { return Ok(None) }
        let record = self.record.take().unwrap(); let layer = PsdRawLayer { source: self.source.take().unwrap(), rect: record.rect, blend_key: record.blend_key, opacity: record.opacity, clipping: record.clipping, flags: record.flags, channels: record.channels, extra: record.extra, pixels: std::mem::take(&mut self.pixels), mask: self.mask.take() }; self.transferred = true;
        Ok(Some((layer, RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })))
    }
}
