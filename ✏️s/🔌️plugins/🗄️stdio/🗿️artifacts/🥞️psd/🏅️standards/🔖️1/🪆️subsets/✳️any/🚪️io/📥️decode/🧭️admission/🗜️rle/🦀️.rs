//! 🗜️ Caller-funded PSD/PSB PackBits merged-image owner.
use super::{PsdColorMode, PsdError, PsdOwnedAdmission, PsdRawImage, PsdVersion};
use super::super::row_counts::RowExtent;
use crate::compression::{unpack_bits_chunk_observed, PackBitsCursor};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use std::mem::size_of;

/// 📊️ Bounded composite framing and decode progress.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PsdRleOwnedProgress { pub phase: u8, pub row: usize, pub rows: usize, pub done: bool }

/// 📦️ Original PSD source, output and reusable row scratch under caller authority.
#[derive(semio_framework_value::RetireOwned)]
pub struct PsdRleOwnedJob {
    source: PsdOwnedAdmission, table: usize, data: usize, end: usize, count_bytes: usize,
    width: usize, height: usize, rows: usize, row: usize, extent: RowExtent,
    packed: usize, packed_end: usize, copied: usize, cursor: PackBitsCursor,
    pixels: Vec<u8>, scratch: Vec<u8>, phase: u8, faulted: bool, transferred: bool,
    last_items: usize, last_copy: usize, last_capacity: usize,
}
impl PsdRleOwnedJob {
    /// 🎟️ Takes a framed original source after fixed-work RGB PackBits admission.
    pub fn new(source: PsdOwnedAdmission) -> Result<Self, (PsdError, PsdOwnedAdmission)> {
        let checked = (|| -> Result<(usize, usize, usize, usize, usize, usize), PsdError> {
            if source.cancelled { return Err(PsdError::Cancelled) }
            if !source.composite_only || source.header.source_color_mode != PsdColorMode::Rgb || !(source.header.depth == 8 || source.header.depth == 16) || !(3..=4).contains(&source.header.channels) { return Err(PsdError::Malformed("the RLE RGB8 composite subset")) }
            let span = source.composite.ok_or(PsdError::Malformed("an unadmitted composite"))?;
            let resources = source.resources.ok_or(PsdError::Malformed("an unadmitted resource section"))?;
            if source.resource_at != resources.end - resources.start { return Err(PsdError::Malformed("unvalidated image resources")) }
            let prefix = source.bytes.get(span.start..span.start.saturating_add(2)).filter(|_| span.end - span.start >= 2).ok_or(PsdError::Truncated("the composite image"))?;
            let compression = u16::from_be_bytes([prefix[0], prefix[1]]); if compression != 1 { return Err(PsdError::UnsupportedCompression(compression)) }
            let width = source.header.width as usize; let height = source.header.height as usize;
            let pixels = width.checked_mul(height).ok_or(PsdError::Malformed("the composite extent"))?;
            let output = pixels.checked_mul(4).and_then(|bytes| bytes.checked_add(width * usize::from(source.header.depth / 8))).ok_or(PsdError::Malformed("the composite extent"))?;
            if output as u64 > source.maximum_decoded_bytes { return Err(PsdError::Limit { what: "decoded bytes", requested: output as u64, limit: source.maximum_decoded_bytes }) }
            let rows = height.checked_mul(usize::from(source.header.channels)).ok_or(PsdError::Malformed("the row count"))?;
            let count_bytes = if source.header.version == PsdVersion::Psb { 4 } else { 2 };
            let table = span.start + 2;
            let data = rows.checked_mul(count_bytes).and_then(|size| table.checked_add(size)).filter(|at| *at <= span.end).ok_or(PsdError::Truncated("the composite image"))?;
            Ok((table, data, span.end, count_bytes, width, height))
        })();
        let (table, data, end, count_bytes, width, height) = match checked { Ok(value) => value, Err(error) => return Err((error, source)) };
        let rows = height * usize::from(source.header.channels);
        Ok(Self { source, table, data, end, count_bytes, width, height, rows, row: 0, extent: RowExtent::default(), packed: data, packed_end: data, copied: 0, cursor: PackBitsCursor::default(), pixels: Vec::new(), scratch: Vec::new(), phase: 0, faulted: false, transferred: false, last_items: 0, last_copy: 0, last_capacity: 0 })
    }
    /// 📎️ Borrows the exact original encoded file.
    pub fn source_bytes(&self) -> &[u8] { self.source.bytes() }
    /// 📎️ Borrows private, potentially incomplete output.
    pub fn output(&self) -> &[u8] { &self.pixels }
    /// 📊️ Reports the current bounded phase and row.
    pub fn progress(&self) -> PsdRleOwnedProgress { PsdRleOwnedProgress { phase: self.phase, row: self.row, rows: self.rows, done: self.phase == 7 && !self.source.cancelled && !self.faulted && !self.transferred } }
    /// 📏️ Quotes the next indivisible copy, capacity and depth.
    pub fn next_demand(&self) -> RetirementDemand {
        if self.faulted || self.source.cancelled || self.transferred || self.phase == 7 { return Default::default() }
        let (copy_bytes, capacity_bytes) = match self.phase {
            0 => (size_of::<RowExtent>() + size_of::<usize>() + self.count_bytes, 0), 1 => (size_of::<Vec<u8>>(), self.width * self.height * 4),
            2 => (4, 0), 3 => (size_of::<Vec<u8>>(), self.width * usize::from(self.source.header.depth / 8)), 4 => (size_of::<PackBitsCursor>() + size_of::<Vec<u8>>() + size_of::<usize>() * 3, 0),
            5 => (size_of::<PackBitsCursor>() + size_of::<Vec<u8>>() + 1, 0), 6 => (1, 0), _ => (0, 0),
        };
        RetirementDemand { copy_bytes, capacity_bytes, depth: 1, ..Default::default() }
    }
    /// 🧾️ Reports the latest work's actual retained allocation even after failure.
    pub fn last_turn_progress(&self) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: self.last_items, copied_bytes: self.last_copy, retained_capacity_bytes: self.last_capacity, ..Default::default() } }
    fn count(&self, row: usize) -> usize {
        let at = self.table + row * self.count_bytes;
        self.source.bytes[at..at + self.count_bytes].iter().fold(0_usize, |value, byte| (value << 8) | usize::from(*byte))
    }
    /// ▶️ Performs only work admitted by the original effect and caller grant.
    pub fn advance(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<(PsdRleOwnedProgress, RetainedCloneProgress), PsdError> {
        self.last_items = 0; self.last_copy = 0; self.last_capacity = 0;
        if self.source.cancelled { return Err(PsdError::Cancelled) }
        if self.faulted || self.transferred { return Err(PsdError::Malformed("the RLE output owner")) }
        let demand = self.next_demand(); let grant = effect.grant();
        if self.progress().done || grant.maximum_items == 0 || !retained_clone_grant_admits(grant, demand) || effect.remaining_work_units().unwrap_or(0) == 0 { return Ok((self.progress(), self.last_turn_progress())) }
        if demand.capacity_bytes != 0 && effect.actual().is_some() { return Ok((self.progress(), self.last_turn_progress())) }
        if self.phase == 5 {
            let overhead = size_of::<PackBitsCursor>() + size_of::<Vec<u8>>();
            let budget = grant.maximum_items.min(grant.maximum_copy_bytes.saturating_sub(overhead)).min(effect.remaining_work_units().unwrap_or(0).min(256) as usize);
            if budget == 0 { return Ok((self.progress(), self.last_turn_progress())) }
            let mut observed = 0;
            let result = unpack_bits_chunk_observed(&self.source.bytes[self.packed..self.packed_end], self.width * usize::from(self.source.header.depth / 8), &mut self.scratch, &mut self.cursor, budget, &mut observed);
            let work = observed.max(1); self.last_items = work; self.last_copy = overhead + work;
            match effect.performed(work as u64) { Ok(true) => {}, _ => { self.faulted = true; return Err(PsdError::Malformed("the RLE work receipt")) } }
            match result { Ok((_, done)) => { if done { self.phase = 6; } }, Err(error) => { self.faulted = true; return Err(error) } }
            return Ok((self.progress(), self.last_turn_progress()))
        }
        let work = match self.phase {
            2 => ((self.width * self.height - self.pixels.len() / 4).min(grant.maximum_items).min(grant.maximum_copy_bytes / 4)).min(effect.remaining_work_units().unwrap_or(0).min(256) as usize),
            6 => (self.width - self.copied).min(grant.maximum_items).min(grant.maximum_copy_bytes).min(effect.remaining_work_units().unwrap_or(0).min(256) as usize),
            _ => 1,
        };
        if work == 0 || !effect.performed(work as u64).map_err(|_| PsdError::Malformed("the RLE work receipt"))? { return Ok((self.progress(), self.last_turn_progress())) }
        self.last_items = work; self.last_copy = if self.phase == 2 { work * 4 } else if self.phase == 6 { work } else { demand.copy_bytes };
        let result: Result<(), PsdError> = (|| {
            match self.phase {
                0 => { let count = self.count(self.row); self.extent.push(count as u64, self.width * usize::from(self.source.header.depth / 8)); self.row += 1; if self.row == self.rows { self.extent.validate(self.end - self.data, true)?; self.row = 0; self.phase = 1; } },
                1 => { self.pixels.try_reserve_exact(demand.capacity_bytes).map_err(|_| PsdError::Limit { what: "RLE output memory", requested: demand.capacity_bytes as u64, limit: 0 })?; self.last_capacity = self.pixels.capacity(); *effect.actual() = Some(self.last_capacity); if self.last_capacity > grant.maximum_capacity_bytes { return Err(PsdError::Limit { what: "RLE output capacity", requested: self.last_capacity as u64, limit: grant.maximum_capacity_bytes as u64 }) } self.phase = 2; },
                2 => { for _ in 0..work { self.pixels.extend_from_slice(&[0, 0, 0, 255]); } if self.pixels.len() == self.width * self.height * 4 { self.phase = 3; } },
                3 => { self.scratch.try_reserve_exact(demand.capacity_bytes).map_err(|_| PsdError::Limit { what: "RLE row memory", requested: demand.capacity_bytes as u64, limit: 0 })?; self.last_capacity = self.scratch.capacity(); *effect.actual() = Some(self.last_capacity); if self.last_capacity > grant.maximum_capacity_bytes { return Err(PsdError::Limit { what: "RLE row capacity", requested: self.last_capacity as u64, limit: grant.maximum_capacity_bytes as u64 }) } self.phase = 4; },
                4 => { self.packed_end = self.packed.checked_add(self.count(self.row)).filter(|end| *end <= self.end).ok_or(PsdError::Truncated("the composite image"))?; self.cursor = PackBitsCursor::default(); self.scratch.clear(); self.copied = 0; self.phase = 5; },
                6 => { let channel = self.row / self.height; let y = self.row % self.height; for index in self.copied..self.copied + work { let size = usize::from(self.source.header.depth / 8); let at = index * size; let value = if size == 1 { self.scratch[at] } else { let sample = u32::from(u16::from_be_bytes([self.scratch[at], self.scratch[at + 1]])); ((sample * 255 + 32767) / 65535) as u8 }; self.pixels[(y * self.width + index) * 4 + channel] = value; } self.copied += work; if self.copied == self.width { self.row += 1; self.packed = self.packed_end; self.phase = if self.row == self.rows { 7 } else { 4 }; } },
                _ => return Err(PsdError::Malformed("the RLE output phase")),
            }
            Ok(())
        })();
        if let Err(error) = result { self.faulted = true; return Err(error) }
        Ok((self.progress(), self.last_turn_progress()))
    }
    /// 🛑️ Cancels without releasing the original source or private allocations.
    pub fn cancel(&mut self) { self.source.cancel(); }
    /// 📤️ Transfers only a fully validated and decoded image under the original movement grant.
    pub fn take_result(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(PsdRawImage, RetainedCloneProgress)>, PsdError> {
        if self.source.cancelled { return Err(PsdError::Cancelled) }
        if !self.progress().done { return Err(PsdError::Malformed("an incomplete RLE composite")) }
        let grant = effect.grant(); let copy = size_of::<PsdRawImage>();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < copy || grant.maximum_depth == 0 || effect.remaining_work_units().unwrap_or(0) == 0 { return Ok(None) }
        if !effect.performed(1).map_err(|_| PsdError::Malformed("the RLE work receipt"))? { return Ok(None) }
        let image = PsdRawImage { width: self.width as u32, height: self.height as u32, pixels: std::mem::take(&mut self.pixels) }; self.transferred = true;
        Ok(Some((image, RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })))
    }
}
