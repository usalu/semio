//! 🌱️ A named empty Drawing is assembled under bounded original ownership.
use super::DrawingSnapshot;
use crate::{DrawingArtboard, DRAWING_DOCUMENT_SCHEMA};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError};

/// 🪆️ Owns the exact name and partially assembled Drawing until transfer or retirement.
#[derive(semio_framework_value::RetireOwned)]
pub struct MinimalDrawingBirth { id: String, snapshot: Option<DrawingSnapshot>, phase: u8 }

impl MinimalDrawingBirth {
    /// 🌱️ Starts a nonallocating minimal Drawing with no layers and the supplied page dimensions.
    pub fn new(id: String, width: f64, height: f64) -> Result<Self, (ValueError, String)> {
        if id.is_empty() || id.len() > semio_framework_value::paged::PAGED_UTF8_CHUNK_BYTES || !width.is_finite() || !height.is_finite() || width <= 0.0 || height <= 0.0 { return Err((ValueError::invariant("minimal Drawing requires an identity and positive finite artboard"), id)); }
        Ok(Self { id, snapshot: Some(DrawingSnapshot { schema: Default::default(), id: Default::default(), title: None, layers: Default::default(), assets: Default::default(), artboard: Some(DrawingArtboard { width, height }) }), phase: 0 })
    }
    fn current(&self) -> Result<(&semio_framework_value::paged::PagedUtf8<{usize::MAX}>, &str), ValueError> {
        let snapshot = self.snapshot.as_ref().ok_or_else(|| ValueError::invariant("minimal Drawing snapshot is absent"))?;
        Ok(match self.phase { 0 => (&snapshot.schema, DRAWING_DOCUMENT_SCHEMA), 1 => (&snapshot.id, &self.id), _ => return Err(ValueError::invariant("minimal Drawing producer is complete")) })
    }
    fn chunk<'a>(field: &semio_framework_value::paged::PagedUtf8<{usize::MAX}>, source: &'a str) -> Result<&'a str, ValueError> {
        let start = field.len();
        if start > source.len() || !source.is_char_boundary(start) { return Err(ValueError::invariant("minimal Drawing text frontier changed")); }
        let mut end = start.saturating_add(semio_framework_value::paged::PAGED_UTF8_CHUNK_BYTES).min(source.len());
        while !source.is_char_boundary(end) { end -= 1; }
        Ok(&source[start..end])
    }
    /// 📏️ Quotes the next text chunk and its actual page frontier.
    pub fn next_demand(&self) -> Result<RetirementDemand, ValueError> {
        if self.ready() { return Ok(Default::default()); }
        let (field, source) = self.current()?;
        let chunk = Self::chunk(field, source)?;
        if chunk.is_empty() { return Ok(RetirementDemand { copy_bytes: 1, depth: 1, ..Default::default() }); }
        let reserved = field.chunks.has_reserved_slot();
        let page = if reserved { 0 } else { field.chunks.next_allocation_bytes().map_err(ValueError::from)? };
        let copied = if reserved { 0 } else { field.chunks.next_reserve_copy_byte_demand().map_err(ValueError::from)? };
        let depth = if reserved { 1 } else { field.chunks.next_reserve_depth_demand().map_err(ValueError::from)?.max(1) };
        let capacity_bytes = page.checked_add(chunk.len()).ok_or_else(|| ValueError::invariant("minimal Drawing text quote overflow"))?;
        let copy_bytes = copied.checked_add(chunk.len()).ok_or_else(|| ValueError::invariant("minimal Drawing copy quote overflow"))?;
        Ok(RetirementDemand { copy_bytes, capacity_bytes, depth, ..Default::default() })
    }
    pub fn ready(&self) -> bool { self.phase == 2 && self.snapshot.is_some() }
    /// ⏩️ Appends one original UTF-8 chunk and retains all partial allocation on refusal.
    pub fn advance(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if self.ready() { return Ok(Default::default()); }
        let demand = self.next_demand()?;
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand) { return Ok(Default::default()); }
        let phase = self.phase;
        let source = if phase == 0 { DRAWING_DOCUMENT_SCHEMA } else { self.id.as_str() };
        let snapshot = self.snapshot.as_mut().ok_or_else(|| ValueError::invariant("minimal Drawing snapshot is absent"))?;
        let field = if phase == 0 { &mut snapshot.schema } else { &mut snapshot.id };
        let chunk = Self::chunk(field, source)?;
        let work = u64::try_from(chunk.len()).unwrap_or(u64::MAX).saturating_add(1);
        if !effect.performed(work)? { return Ok(Default::default()); }
        if chunk.is_empty() { self.phase += 1; return Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: 1, ..Default::default() }); }
        let mut observer = |_| true;
        let mut control = semio_framework_value::NativeDecodeControl::new(demand.capacity_bytes, &mut observer);
        let result = field.try_push_str_controlled(chunk, &mut control);
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: control.owned_bytes(), ..Default::default() };
        result.map_err(|error| error.with_retained_progress(progress))?;
        Ok(progress)
    }
    /// 🫳️ Moves the completed exact snapshot into an empty caller-owned slot.
    pub fn take(&mut self, output: &mut Option<DrawingSnapshot>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if !self.ready() || output.is_some() { return Err(ValueError::invariant("minimal Drawing transfer requires a ready snapshot and empty output")); }
        let demand = RetirementDemand { copy_bytes: 2 * std::mem::size_of::<Option<DrawingSnapshot>>(), depth: 1, ..Default::default() };
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1)? { return Ok(Default::default()); }
        *output = self.snapshot.take();
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
    }
}
