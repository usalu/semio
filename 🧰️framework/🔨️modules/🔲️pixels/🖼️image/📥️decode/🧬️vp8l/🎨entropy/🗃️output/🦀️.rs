//! 🗃️ Funded exclusive VP8L output custody and forward overlapping copy.
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, ValueError};
use std::mem::size_of;
use super::{LiteralError, Vp8lLiteralCursor};
use super::backref::{BackrefError, Vp8lBackrefCursor};
use super::cache::{ColorCache, ColorCacheError};

#[path = "📄️paged.rs"]
pub mod paged;
#[path = "🧳️workspace/🦀️.rs"]
pub mod workspace;
#[path = "🔐️owned/🦀️.rs"]
pub mod owned;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutputError { Cancelled, Mismatch, Literal(LiteralError), Backref(BackrefError), Cache(ColorCacheError) }
pub struct OutputTurn { pub progress: RetainedCloneProgress, pub written: usize, pub complete: bool, pub failure: Option<OutputError> }
/// 🔐️ Exclusively pins one literal owner and its exact caller-owned pixel buffer.
pub struct Vp8lOutputStore<'l,'s,'t,'a,'d,'c,'b> {
    literal: &'l mut Vp8lLiteralCursor<'s,'t,'a>, destination: &'d mut [[u8;4]],
    written: usize, backref: Option<Vp8lBackrefCursor<'s,'t,'a>>,
    copy_remaining: usize, copy_distance: usize, copy_end_bit: usize, failure: Option<OutputError>,
    subtract_green_position: Option<usize>, cache:Option<&'c mut ColorCache<'b>>, cache_pending:bool,
}
impl<'l,'s,'t,'a,'d,'c,'b> Vp8lOutputStore<'l,'s,'t,'a,'d,'c,'b> {
    /// 🎟️ Binds a fresh literal owner to the full exact output extent without allocating pixels.
    pub fn admit(literal: &'l mut Vp8lLiteralCursor<'s,'t,'a>, destination: &'d mut [[u8;4]], cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<(Self,RetainedCloneProgress)>,OutputError>,ValueError> {
        Self::admit_inner(literal,destination,None,cancelled,effect)
    }
    /// 🎟️ Binds a ready cache with the exact alphabet selected by the entropy stream.
    pub fn admit_cached(literal:&'l mut Vp8lLiteralCursor<'s,'t,'a>,destination:&'d mut [[u8;4]],cache:&'c mut ColorCache<'b>,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<(Self,RetainedCloneProgress)>,OutputError>,ValueError> {
        Self::admit_inner(literal,destination,Some(cache),cancelled,effect)
    }
    fn admit_inner(literal:&'l mut Vp8lLiteralCursor<'s,'t,'a>,destination:&'d mut [[u8;4]],cache:Option<&'c mut ColorCache<'b>>,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<(Self,RetainedCloneProgress)>,OutputError>,ValueError> {
        if cancelled { return Ok(Err(OutputError::Cancelled)); }
        if destination.len() != literal.total || literal.emitted != 0 || literal.channel != 0 || literal.depth != 0 || literal.code != 0 || literal.failure.is_some() || literal.complete || match &cache {Some(cache)=>!cache.fresh() || cache.bits()!=literal.cache_bits,None=>literal.cache_bits!=0} { return Ok(Err(OutputError::Mismatch)); }
        let bytes = size_of::<Self>(); let grant = effect.grant();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < bytes || grant.maximum_depth < 1 || effect.remaining_work_units()? < 1 || !effect.performed(1)? { return Ok(Ok(None)); }
        let owner = Self { literal, destination, written:0, backref:None, copy_remaining:0, copy_distance:0, copy_end_bit:0, failure:None, subtract_green_position:None, cache, cache_pending:false };
        Ok(Ok(Some((owner,RetainedCloneProgress { copied_items:1, copied_bytes:bytes, ..Default::default() }))))
    }
    pub fn written_pixels(&self) -> usize { self.written }
    pub fn position_bits(&self) -> usize { self.literal.position }
    fn reconstruction_complete(&self) -> bool { self.literal.complete && self.written == self.destination.len() && !self.cache_pending && self.failure.is_none() }
    pub fn complete(&self) -> bool { self.reconstruction_complete() && self.subtract_green_position.is_none_or(|position| position == self.destination.len()) }
    /// 🎟️ Selects one post-reconstruction inverse without touching the raster on refusal.
    pub fn begin_subtract_green(&mut self, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<RetainedCloneProgress>,OutputError>,ValueError> {
        if cancelled { return Ok(Err(OutputError::Cancelled)); }
        if !self.reconstruction_complete() || self.subtract_green_position.is_some() { return Ok(Err(OutputError::Mismatch)); }
        let bytes = size_of::<Option<usize>>(); let grant = effect.grant();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < bytes || grant.maximum_depth < 1 || effect.remaining_work_units()? < 1 || !effect.performed(1)? { return Ok(Ok(None)); }
        self.subtract_green_position = Some(0);
        Ok(Ok(Some(RetainedCloneProgress { copied_items:1, copied_bytes:bytes, ..Default::default() })))
    }
    /// ▶️ Pays and applies one inverse pixel, keeping the completed prefix across turns.
    pub fn advance_subtract_green(&mut self, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<OutputTurn>,OutputError>,ValueError> {
        if cancelled { return Ok(Err(OutputError::Cancelled)); }
        let Some(position) = self.subtract_green_position else { return Ok(Err(OutputError::Mismatch)); };
        if position == self.destination.len() { return Ok(Ok(None)); }
        let bytes = size_of::<Option<usize>>() + size_of::<[u8;4]>(); let grant = effect.grant();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < bytes || grant.maximum_depth < 1 || effect.remaining_work_units()? < 4 || !effect.performed(4)? { return Ok(Ok(None)); }
        super::super::subtract_green::inverse(&mut self.destination[position]);
        self.subtract_green_position = Some(position + 1);
        Ok(Ok(Some(OutputTurn { progress:RetainedCloneProgress { copied_items:1, copied_bytes:bytes, ..Default::default() }, written:position + 1, complete:self.complete(), failure:None })))
    }
    pub fn failure(&self) -> Option<OutputError> { self.failure }
    fn own_bytes() -> usize { size_of::<Self>() + size_of::<Vp8lLiteralCursor<'s,'t,'a>>() + 8 }
    /// ▶️ Pays one bounded child turn, literal write, or forward copy before mutating custody.
    pub fn advance(&mut self, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<OutputTurn>,OutputError>,ValueError> {
        if cancelled { return Ok(Err(OutputError::Cancelled)); }
        if self.reconstruction_complete() || self.failure.is_some() { return Ok(Ok(None)); }
        let own = Self::own_bytes(); let grant = effect.grant();
        let (items, bytes, work) = if self.cache_pending { (3,own + size_of::<ColorCache<'_>>() + size_of::<[u8;4]>(),4) }
            else if self.literal.failure == Some(LiteralError::ColorCache) { (2,own + size_of::<[u8;4]>(),4) }
            else if self.copy_remaining != 0 || self.literal.channel == 4 { (1,own,5) }
            else if self.backref.is_some() { (2,own + size_of::<Vp8lBackrefCursor<'s,'t,'a>>() + 64,5) }
            else if self.literal.failure == Some(LiteralError::BackReference) { (3,own + size_of::<Vp8lBackrefCursor<'s,'t,'a>>() + size_of::<Option<u16>>(),3) }
            else { (2,own + size_of::<Vp8lLiteralCursor<'s,'t,'a>>() + 64,5) };
        if grant.maximum_items < items || grant.maximum_copy_bytes < bytes || grant.maximum_depth < 1 || effect.remaining_work_units()? < work { return Ok(Ok(None)); }
        let mut progress = RetainedCloneProgress { copied_items:1, copied_bytes:own, ..Default::default() };
        if self.cache_pending {
            if !effect.performed(1)? { return Ok(Ok(None)); }
            let cache=self.cache.as_mut().expect("cache pending requires cache");
            match cache.insert(self.destination[self.written-1],false,effect)? {
                Ok(Some((_,child))) => {self.cache_pending=false;progress.copied_items+=child.copied_items;progress.copied_bytes+=child.copied_bytes;},
                Ok(None) => return Err(ValueError::invariant("funded VP8L cache insertion stalled")),
                Err(error) => self.failure=Some(OutputError::Cache(error)),
            }
        } else if self.literal.failure == Some(LiteralError::ColorCache) {
            if !effect.performed(1)? { return Ok(Ok(None)); }
            let cache=self.cache.as_ref().expect("cache symbol requires cache");
            match cache.lookup(self.literal.cache_slot.expect("cache symbol index"),false,effect)? {
                Ok(Some((pixel,child))) => {self.literal.pixel=pixel;self.literal.channel=4;self.literal.cache_slot=None;self.literal.failure=None;progress.copied_items+=child.copied_items;progress.copied_bytes+=child.copied_bytes;},
                Ok(None) => return Err(ValueError::invariant("funded VP8L cache lookup stalled")),
                Err(error) => self.failure=Some(OutputError::Cache(error)),
            }
        } else if self.copy_remaining != 0 {
            if !effect.performed(5)? { return Ok(Ok(None)); }
            let pixel = self.destination[self.written - self.copy_distance];
            self.destination[self.written] = pixel; self.written += 1; self.copy_remaining -= 1; self.cache_pending=self.cache.is_some();
            if self.copy_remaining == 0 {
                self.literal.position = self.copy_end_bit; self.literal.emitted = self.written; self.literal.channel = 0;
                self.literal.code = 0; self.literal.depth = 0; self.literal.failure = None; self.literal.complete = self.written == self.literal.total;
            }
        } else if self.backref.is_some() {
            if !effect.performed(1)? { return Ok(Ok(None)); }
            let child = self.backref.as_mut().unwrap().advance(false,effect)?;
            match child {
                Ok(Some(turn)) => {
                    progress.copied_items += turn.progress.copied_items; progress.copied_bytes += turn.progress.copied_bytes;
                    if let Some(result) = turn.outcome {
                        match result {
                            Ok(command) => { self.copy_remaining = command.length; self.copy_distance = command.distance; self.copy_end_bit = command.end_bit; },
                            Err(error) => { self.failure = Some(OutputError::Backref(error)); },
                        }
                        self.backref = None;
                    }
                },
                Ok(None) => return Err(ValueError::invariant("funded VP8L backreference turn stalled")),
                Err(error) => { self.failure = Some(OutputError::Backref(error)); },
            }
        } else if self.literal.failure == Some(LiteralError::BackReference) {
            if !effect.performed(1)? { return Ok(Ok(None)); }
            match Vp8lBackrefCursor::admit_from_literal(self.literal,false,effect)? {
                Ok(Some((child,child_progress))) => { self.backref = Some(child); progress.copied_items += child_progress.copied_items; progress.copied_bytes += child_progress.copied_bytes; },
                Ok(None) => return Err(ValueError::invariant("funded VP8L backreference admission stalled")),
                Err(error) => { self.failure = Some(OutputError::Backref(error)); },
            }
        } else if self.literal.channel == 4 {
            if !effect.performed(5)? { return Ok(Ok(None)); }
            if self.written != self.literal.emitted || self.written >= self.destination.len() { self.failure = Some(OutputError::Mismatch); }
            else {
                self.destination[self.written] = self.literal.pixel; self.written += 1; self.literal.emitted += 1; self.cache_pending=self.cache.is_some();
                self.literal.channel = 0; self.literal.pixel = [0;4];
                if self.written == self.literal.total { self.literal.complete = true; }
            }
        } else {
            if !effect.performed(1)? { return Ok(Ok(None)); }
            match self.literal.advance(false,effect)? {
                Ok(Some(turn)) => {
                    progress.copied_items += turn.progress.copied_items; progress.copied_bytes += turn.progress.copied_bytes;
                    if turn.pixel.is_some() { self.failure = Some(OutputError::Mismatch); }
                    else if let Some(error) = turn.failure { if error != LiteralError::BackReference && error != LiteralError::ColorCache { self.failure = Some(OutputError::Literal(error)); } }
                },
                Ok(None) => return Err(ValueError::invariant("funded VP8L literal turn stalled")),
                Err(error) => { self.failure = Some(OutputError::Literal(error)); },
            }
        }
        Ok(Ok(Some(OutputTurn { progress, written:self.written, complete:self.complete(), failure:self.failure })))
    }
}

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;
