//! 📏️ Funded VP8L LZ77 length and distance command producer.
//! See [RFC 9649 §3.6.2.2](https://www.rfc-editor.org/rfc/rfc9649.html#section-3.6.2.2).
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, ValueError};
use std::mem::size_of;
use super::super::huffman::Vp8lHuffman;

const PLANE: [(i8,i8);120] = [
(0,1),(1,0),(1,1),(-1,1),(0,2),(2,0),(1,2),(-1,2),(2,1),(-2,1),(2,2),(-2,2),(0,3),(3,0),(1,3),(-1,3),(3,1),(-3,1),(2,3),(-2,3),(3,2),(-3,2),(0,4),(4,0),(1,4),(-1,4),(4,1),(-4,1),(3,3),(-3,3),(2,4),(-2,4),(4,2),(-4,2),(0,5),(3,4),(-3,4),(4,3),(-4,3),(5,0),(1,5),(-1,5),(5,1),(-5,1),(2,5),(-2,5),(5,2),(-5,2),(4,4),(-4,4),(3,5),(-3,5),(5,3),(-5,3),(0,6),(6,0),(1,6),(-1,6),(6,1),(-6,1),(2,6),(-2,6),(6,2),(-6,2),(4,5),(-4,5),(5,4),(-5,4),(3,6),(-3,6),(6,3),(-6,3),(0,7),(7,0),(1,7),(-1,7),(5,5),(-5,5),(7,1),(-7,1),(4,6),(-4,6),(6,4),(-6,4),(2,7),(-2,7),(7,2),(-7,2),(3,7),(-3,7),(7,3),(-7,3),(5,6),(-5,6),(6,5),(-6,5),(8,0),(4,7),(-4,7),(7,4),(-7,4),(8,1),(8,2),(6,6),(-6,6),(8,3),(5,7),(-5,7),(7,5),(-7,5),(8,4),(6,7),(-6,7),(7,6),(-7,6),(8,5),(7,7),(-7,7),(8,6),(8,7)];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackrefError { Cancelled, Bounds, DistanceTree, Truncated, InvalidCode, Distance, OutputLimit }
/// 📋️ Copy one pixel at a time in forward order so overlapping runs see newly written pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BackrefCommand { pub length: usize, pub distance: usize, pub end_bit: usize }
pub struct BackrefTurn { pub progress: RetainedCloneProgress, pub outcome: Option<Result<BackrefCommand, BackrefError>> }
fn extra_bits(prefix: u16) -> u8 { if prefix < 4 { 0 } else { ((prefix - 2) >> 1) as u8 } }
fn prefix_value(prefix: u16, extra: u32) -> u32 { if prefix < 4 { u32::from(prefix) + 1 } else { ((2 + u32::from(prefix & 1)) << extra_bits(prefix)) + extra + 1 } }
fn map_distance(code: u32, width: u32) -> usize {
    if code > 120 { return (code - 120) as usize; }
    let (x,y) = PLANE[(code - 1) as usize];
    (i64::from(x) + i64::from(y) * i64::from(width)).max(1) as usize
}
/// 🧵️ Holds the exact remaining bitstream and completed distance tree until command publication.
pub struct Vp8lBackrefCursor<'s,'t,'a> {
    source: &'s [u8], tree: &'t Vp8lHuffman<'a>, position: usize, end: usize,
    width: u32, written: usize, total: usize, length: u32, distance_code: u32,
    mode: u8, width_bits: u8, used: u8, extra: u32, prefix: u16, code: u32, depth: usize,
    outcome: Option<Result<BackrefCommand,BackrefError>>,
}
#[derive(Clone,Copy)]
pub(super) struct BackrefState { position:usize,end:usize,width:u32,written:usize,total:usize,length:u32,distance_code:u32,mode:u8,width_bits:u8,used:u8,extra:u32,prefix:u16,code:u32,depth:usize,outcome:Option<Result<BackrefCommand,BackrefError>> }
impl BackrefState {
    pub(super) fn capture(cursor:&Vp8lBackrefCursor<'_,'_,'_>)->Self {Self{position:cursor.position,end:cursor.end,width:cursor.width,written:cursor.written,total:cursor.total,length:cursor.length,distance_code:cursor.distance_code,mode:cursor.mode,width_bits:cursor.width_bits,used:cursor.used,extra:cursor.extra,prefix:cursor.prefix,code:cursor.code,depth:cursor.depth,outcome:cursor.outcome}}
    pub(super) fn bind<'s,'t,'a>(self,source:&'s [u8],tree:&'t Vp8lHuffman<'a>)->Vp8lBackrefCursor<'s,'t,'a>{Vp8lBackrefCursor{source,tree,position:self.position,end:self.end,width:self.width,written:self.written,total:self.total,length:self.length,distance_code:self.distance_code,mode:self.mode,width_bits:self.width_bits,used:self.used,extra:self.extra,prefix:self.prefix,code:self.code,depth:self.depth,outcome:self.outcome}}
}
impl BackrefState {
    fn needs_bit(&self, tree: &Vp8lHuffman<'_>) -> bool { self.mode != 3 && !(self.mode == 1 && tree.single_symbol().is_some()) && self.position < self.end }
    fn distance_prefix(&mut self, symbol: u16) {
        if symbol >= 40 { self.outcome = Some(Err(BackrefError::InvalidCode)); return; }
        self.prefix = symbol; self.width_bits = extra_bits(symbol); self.used = 0; self.extra = 0;
        if self.width_bits == 0 { self.distance_code = prefix_value(symbol, 0); self.mode = 3; } else { self.mode = 2; }
    }
    fn step(&mut self, bit: Option<bool>, tree: &Vp8lHuffman<'_>) {
        if self.mode == 3 { let distance = map_distance(self.distance_code, self.width); let length = self.length as usize; self.outcome = Some(if distance > self.written { Err(BackrefError::Distance) } else if length > self.total - self.written { Err(BackrefError::OutputLimit) } else { Ok(BackrefCommand { length, distance, end_bit: self.position }) }); }
        else if self.mode == 1 && tree.single_symbol().is_some() { self.distance_prefix(tree.single_symbol().unwrap()); }
        else if let Some(bit) = bit {
            self.position += 1;
            if self.mode == 1 { self.code = (self.code << 1) | u32::from(bit); self.depth += 1; if let Some(symbol) = tree.prefix_symbol(self.code, self.depth) { self.distance_prefix(symbol); } else if self.depth == 15 { self.outcome = Some(Err(BackrefError::InvalidCode)); } }
            else { self.extra |= u32::from(bit) << self.used; self.used += 1; if self.used == self.width_bits { if self.mode == 0 { self.length = prefix_value(self.prefix, self.extra); self.mode = 1; } else { self.distance_code = prefix_value(self.prefix, self.extra); self.mode = 3; } self.used = 0; self.extra = 0; } }
        } else { self.outcome = Some(Err(BackrefError::Truncated)); }
    }
}

impl<'s,'t,'a> Vp8lBackrefCursor<'s,'t,'a> {
    /// 🎟️ Binds the consumed green length symbol and caller-owned output frontier.
    /// The caller must take these values from the same authenticated literal source and retain output custody.
    fn admit(source: &'s [u8], start: usize, end: usize, tree: &'t Vp8lHuffman<'a>, green_symbol: u16, width: u32, written: usize, total: usize, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<(Self,RetainedCloneProgress)>,BackrefError>,ValueError> {
        if cancelled { return Ok(Err(BackrefError::Cancelled)); }
        if !(256..280).contains(&green_symbol) || width == 0 || width > 16384 || written == 0 || written > total || start > end || end / 8 > source.len() || (end / 8 == source.len() && end % 8 != 0) { return Ok(Err(BackrefError::Bounds)); }
        if !tree.ready() || tree.alphabet_size() != 40 || tree.active_symbols() == 0 { return Ok(Err(BackrefError::DistanceTree)); }
        let bytes = size_of::<Self>(); let grant = effect.grant();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < bytes || grant.maximum_depth < 1 || effect.remaining_work_units()? < 1 || !effect.performed(1)? { return Ok(Ok(None)); }
        let prefix = green_symbol - 256; let width_bits = extra_bits(prefix);
        let state = Self { source, tree, position:start, end, width, written, total, length:if width_bits == 0 { prefix_value(prefix,0) } else { 0 }, distance_code:0, mode:if width_bits == 0 {1} else {0}, width_bits, used:0, extra:0, prefix, code:0, depth:0, outcome:None };
        Ok(Ok(Some((state,RetainedCloneProgress { copied_items:1, copied_bytes:bytes, ..Default::default() }))))
    }
    /// 🔗️ Derives the source, tree, symbol and output frontier from one stopped literal owner.
    pub fn admit_from_literal(literal: &mut super::Vp8lLiteralCursor<'s,'t,'a>, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<(Self,RetainedCloneProgress)>,BackrefError>,ValueError> {
        if cancelled { return Ok(Err(BackrefError::Cancelled)); }
        let Some(symbol) = literal.backref_symbol else { return Ok(Err(BackrefError::Bounds)); };
        let marker = size_of::<Option<u16>>(); let grant = effect.grant();
        if grant.maximum_items < 2 || grant.maximum_copy_bytes < size_of::<Self>() + marker || grant.maximum_depth < 1 || effect.remaining_work_units()? < 2 || !effect.performed(1)? { return Ok(Ok(None)); }
        match Self::admit(literal.source, literal.position, literal.end, literal.trees[4], symbol, literal.width, literal.emitted, literal.total, false, effect)? {
            Ok(Some((cursor, mut progress))) => { literal.backref_symbol = None; progress.copied_items += 1; progress.copied_bytes += marker; Ok(Ok(Some((cursor,progress)))) },
            other => Ok(other),
        }
    }
    pub fn position_bits(&self) -> usize { self.position }
    pub fn outcome(&self) -> Option<Result<BackrefCommand,BackrefError>> { self.outcome }
    /// ▶️ Pays one source bit, singleton lookup or bounded command validation per turn.
    pub fn advance(&mut self, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<BackrefTurn>,BackrefError>,ValueError> {
        if cancelled { return Ok(Err(BackrefError::Cancelled)); }
        if self.outcome.is_some() { return Ok(Ok(None)); }
        let bytes = size_of::<Self>() + 64; let grant = effect.grant();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < bytes || grant.maximum_depth < 1 || effect.remaining_work_units()? < 4 || !effect.performed(4)? { return Ok(Ok(None)); }
        let mut state = BackrefState::capture(self);
        let bit = if state.needs_bit(self.tree) { super::super::source_bit(self.source, state.position) } else { None };
        state.step(bit, self.tree); *self = state.bind(self.source, self.tree);
        Ok(Ok(Some(BackrefTurn { progress:RetainedCloneProgress { copied_items:1, copied_bytes:bytes, ..Default::default() }, outcome:self.outcome })))
    }
}

/// 🧵️ Decodes a funded backreference from the exact paged literal source.
pub struct PagedVp8lBackrefCursor<'s, 't, 'a, const N: usize> { source: &'s semio_framework_value::paged::PagedBytes<N>, tree: &'t Vp8lHuffman<'a>, state: BackrefState }
impl<'s, 't, 'a, const N: usize> PagedVp8lBackrefCursor<'s, 't, 'a, N> {
    /// 🎟️ Moves only the stopped literal marker after admission is fully funded.
    pub fn admit_from_literal(literal: &mut super::PagedVp8lLiteralCursor<'s, 't, 'a, N>, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<(Self, RetainedCloneProgress)>, BackrefError>, ValueError> {
        if cancelled { return Ok(Err(BackrefError::Cancelled)); }
        let Some((symbol, start, end, width, written, total)) = literal.state.backreference_extent() else { return Ok(Err(BackrefError::Bounds)); };
        let tree = literal.trees[4];
        if !(256..280).contains(&symbol) || width == 0 || width > 16384 || written == 0 || written > total || start > end { return Ok(Err(BackrefError::Bounds)); }
        if !tree.ready() || tree.alphabet_size() != 40 || tree.active_symbols() == 0 { return Ok(Err(BackrefError::DistanceTree)); }
        let bytes = size_of::<Self>() + size_of::<Option<u16>>(); let grant = effect.grant();
        if grant.maximum_items < 2 || grant.maximum_copy_bytes < bytes || grant.maximum_depth < 1 || effect.remaining_work_units()? < 2 || !effect.performed(2)? { return Ok(Ok(None)); }
        let prefix = symbol - 256; let width_bits = extra_bits(prefix);
        let state = BackrefState { position: start, end, width, written, total, length: if width_bits == 0 { prefix_value(prefix, 0) } else { 0 }, distance_code: 0, mode: if width_bits == 0 { 1 } else { 0 }, width_bits, used: 0, extra: 0, prefix, code: 0, depth: 0, outcome: None };
        literal.state.take_backreference();
        Ok(Ok(Some((Self { source: literal.source, tree, state }, RetainedCloneProgress { copied_items: 2, copied_bytes: bytes, ..Default::default() }))))
    }
    pub fn position_bits(&self) -> usize { self.state.position }
    pub fn outcome(&self) -> Option<Result<BackrefCommand, BackrefError>> { self.state.outcome }
    /// 📏️ Quotes the original page path only for a bit-reading turn.
    pub fn demand(&self) -> Result<semio_framework_value::RetirementDemand, ValueError> {
        if self.state.outcome.is_some() { return Ok(Default::default()); }
        let depth = if self.state.needs_bit(self.tree) { self.source.byte_read_depth(self.state.position / 8)?.max(1) } else { 1 };
        Ok(semio_framework_value::RetirementDemand { copy_bytes: size_of::<Self>() + 64, depth, ..Default::default() })
    }
    /// ▶️ Pays one original page read, singleton symbol or command validation.
    pub fn advance(&mut self, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<BackrefTurn>, BackrefError>, ValueError> {
        use semio_framework_value::ByteReadSource;
        if cancelled { return Ok(Err(BackrefError::Cancelled)); }
        if self.state.outcome.is_some() { return Ok(Ok(None)); }
        let demand = self.demand()?; let grant = effect.grant();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_depth < demand.depth || effect.remaining_work_units()? < 4 || !effect.performed(4)? { return Ok(Ok(None)); }
        let bit = if self.state.needs_bit(self.tree) { let position = self.state.position; let byte = self.source.byte_at(position / 8).ok_or_else(|| ValueError::invariant("paged VP8L backreference source changed"))?; Some(((byte >> (position % 8)) & 1) != 0) } else { None };
        self.state.step(bit, self.tree);
        Ok(Ok(Some(BackrefTurn { progress: RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }, outcome: self.state.outcome })))
    }
}

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;
