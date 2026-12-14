//! 📋️ Funded normal VP8L code-length token expansion into an exclusive roster.
//! See [RFC 9649 §3.7.2.1.2](https://www.rfc-editor.org/rfc/rfc9649.html#section-3.7.2.1.2).
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, ValueError};
use std::mem::size_of;
use super::super::{Vp8lHuffman, VP8L_MAX_SYMBOLS};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NormalRosterError { Cancelled, Bounds, MetaTree, Truncated, InvalidCode, RepeatOverflow }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NormalRosterSummary { pub end_bit: usize, pub written: usize, pub tokens: usize }
pub struct NormalRosterTurn { pub progress: RetainedCloneProgress, pub outcome: Option<Result<NormalRosterSummary, NormalRosterError>> }
/// 🧵️ Pins input, completed meta-tree and exclusive output for the whole resumable operation.
pub struct NormalRosterCursor<'s, 't, 'a, 'd> {
    source: &'s [u8], table: &'t Vp8lHuffman<'a>, destination: &'d mut [u8],
    position: usize, end: usize, clear: usize, output: usize, tokens_left: usize, tokens: usize,
    mode: u8, depth: usize, code: u32, previous: u8, value: u8, remaining: u16,
    extra_width: u8, extra_used: u8, extra: u16, base: u16,
    outcome: Option<Result<NormalRosterSummary, NormalRosterError>>,
}
#[derive(Clone,Copy)]
pub(crate) struct NormalRosterState { position:usize,end:usize,clear:usize,output:usize,tokens_left:usize,tokens:usize,mode:u8,depth:usize,code:u32,previous:u8,value:u8,remaining:u16,extra_width:u8,extra_used:u8,extra:u16,base:u16,outcome:Option<Result<NormalRosterSummary,NormalRosterError>> }
impl NormalRosterState {
    pub(crate) fn capture(cursor:&NormalRosterCursor<'_,'_,'_,'_>)->Self {Self{position:cursor.position,end:cursor.end,clear:cursor.clear,output:cursor.output,tokens_left:cursor.tokens_left,tokens:cursor.tokens,mode:cursor.mode,depth:cursor.depth,code:cursor.code,previous:cursor.previous,value:cursor.value,remaining:cursor.remaining,extra_width:cursor.extra_width,extra_used:cursor.extra_used,extra:cursor.extra,base:cursor.base,outcome:cursor.outcome}}
    pub(crate) fn bind<'s,'t,'a,'d>(self,source:&'s [u8],table:&'t Vp8lHuffman<'a>,destination:&'d mut [u8])->NormalRosterCursor<'s,'t,'a,'d>{NormalRosterCursor{source,table,destination,position:self.position,end:self.end,clear:self.clear,output:self.output,tokens_left:self.tokens_left,tokens:self.tokens,mode:self.mode,depth:self.depth,code:self.code,previous:self.previous,value:self.value,remaining:self.remaining,extra_width:self.extra_width,extra_used:self.extra_used,extra:self.extra,base:self.base,outcome:self.outcome}}
}
impl<'s, 't, 'a, 'd> NormalRosterCursor<'s, 't, 'a, 'd> {
    /// 🎟️ Admits exact source and destination custody after the normal prelude and meta-tree.
    pub fn admit(source: &'s [u8], start: usize, end: usize, table: &'t Vp8lHuffman<'a>, destination: &'d mut [u8], max_tokens: usize, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<(Self, RetainedCloneProgress)>, NormalRosterError>, ValueError> {
        if cancelled { return Ok(Err(NormalRosterError::Cancelled)); }
        if start > end || end / 8 > source.len() || (end / 8 == source.len() && end % 8 != 0) || destination.is_empty() || destination.len() > VP8L_MAX_SYMBOLS || max_tokens == 0 || max_tokens > destination.len() { return Ok(Err(NormalRosterError::Bounds)); }
        if !table.ready() || table.active == 0 || table.alphabet_size() != 19 { return Ok(Err(NormalRosterError::MetaTree)); }
        let bytes = size_of::<Self>(); let grant = effect.grant();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < bytes || grant.maximum_depth < 1 || effect.remaining_work_units()? < 1 || !effect.performed(1)? { return Ok(Ok(None)); }
        let cursor = Self { source, table, destination, position:start, end, clear:0, output:0, tokens_left:max_tokens, tokens:0, mode:0, depth:0, code:0, previous:8, value:0, remaining:0, extra_width:0, extra_used:0, extra:0, base:0, outcome:None };
        Ok(Ok(Some((cursor, RetainedCloneProgress { copied_items:1, copied_bytes:bytes, ..Default::default() }))))
    }
    pub fn outcome(&self) -> Option<Result<NormalRosterSummary, NormalRosterError>> { self.outcome }
    pub fn position_bits(&self) -> usize { self.position }
    fn token(&mut self, token: u16) {
        self.tokens_left -= 1; self.tokens += 1; self.code = 0; self.depth = 0;
        match token {
            0..=15 => { self.value = token as u8; if self.value != 0 { self.previous = self.value; } self.remaining = 1; self.mode = 4; },
            16 => { self.value = self.previous; self.extra_width = 2; self.base = 3; self.extra = 0; self.extra_used = 0; self.mode = 3; },
            17 => { self.value = 0; self.extra_width = 3; self.base = 3; self.extra = 0; self.extra_used = 0; self.mode = 3; },
            18 => { self.value = 0; self.extra_width = 7; self.base = 11; self.extra = 0; self.extra_used = 0; self.mode = 3; },
            _ => self.outcome = Some(Err(NormalRosterError::MetaTree)),
        }
    }
    /// ▶️ Pays one zero, source bit, token transition or output byte before mutation.
    pub fn advance(&mut self, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<NormalRosterTurn>, NormalRosterError>, ValueError> {
        if cancelled { return Ok(Err(NormalRosterError::Cancelled)); }
        if self.outcome.is_some() { return Ok(Ok(None)); }
        let bytes = size_of::<Self>() + 64; let grant = effect.grant();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < bytes || grant.maximum_depth < 1 || effect.remaining_work_units()? < 4 || !effect.performed(4)? { return Ok(Ok(None)); }
        match self.mode {
            0 if self.clear < self.destination.len() => { self.destination[self.clear] = 0; self.clear += 1; },
            0 => { self.mode = 1; },
            1 if self.tokens_left == 0 || self.output == self.destination.len() => { self.outcome = Some(Ok(NormalRosterSummary { end_bit:self.position, written:self.output, tokens:self.tokens })); },
            1 if self.table.active == 1 => { self.token(self.table.sole); },
            1 | 2 => {
                if self.position == self.end { self.outcome = Some(Err(NormalRosterError::Truncated)); }
                else {
                    let bit = super::super::super::source_bit(self.source, self.position).expect("admitted normal roster source");
                    self.position += 1; self.code = (self.code << 1) | u32::from(bit); self.depth += 1; self.mode = 2;
                    if let Some(token) = self.table.prefix_symbol(self.code, self.depth) { self.token(token); }
                    else if self.depth == 15 { self.outcome = Some(Err(NormalRosterError::InvalidCode)); }
                }
            },
            3 => {
                if self.position == self.end { self.outcome = Some(Err(NormalRosterError::Truncated)); }
                else {
                    let bit = super::super::super::source_bit(self.source, self.position).expect("admitted repeat source");
                    self.position += 1; self.extra |= u16::from(bit) << self.extra_used; self.extra_used += 1;
                    if self.extra_used == self.extra_width {
                        self.remaining = self.base + self.extra;
                        if usize::from(self.remaining) > self.destination.len() - self.output { self.outcome = Some(Err(NormalRosterError::RepeatOverflow)); }
                        else { self.mode = 4; }
                    }
                }
            },
            4 => { self.destination[self.output] = self.value; self.output += 1; self.remaining -= 1; if self.remaining == 0 { self.mode = 1; } },
            _ => unreachable!(),
        }
        Ok(Ok(Some(NormalRosterTurn { progress:RetainedCloneProgress { copied_items:1, copied_bytes:bytes, ..Default::default() }, outcome:self.outcome })))
    }
}

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;
