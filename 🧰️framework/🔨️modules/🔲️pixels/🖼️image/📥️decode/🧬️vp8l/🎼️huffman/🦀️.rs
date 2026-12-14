//! 🎼️ Funded canonical VP8L prefix tables with bounded, allocation-free turns.
//! See [RFC 9649 §3.7.2.1](https://www.rfc-editor.org/rfc/rfc9649.html#section-3.7.2.1).
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, ValueError};
use std::mem::size_of;

#[path = "🧾️description/🦀️.rs"]
pub mod description;
#[path = "🧾️dispatch/🦀️.rs"]
pub mod dispatch;
#[path = "🧾️simple/🦀️.rs"]
pub mod simple;
#[path = "🧾️normal/🦀️.rs"]
pub mod normal;

pub const VP8L_MAX_SYMBOLS: usize = 2328;
const MAX_BITS: usize = 15;
const TURN_COPY: usize = 128;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HuffmanError { Cancelled, Alphabet, Length, Oversubscribed, Incomplete, NotReady, Empty, InvalidCode }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HuffmanBuildStatus { Progress, Ready, Invalid(HuffmanError) }
pub struct HuffmanBuildTurn { pub status: HuffmanBuildStatus, pub progress: RetainedCloneProgress }

/// 🌳️ Pins the original length roster and builds one bounded entry per funded turn.
pub struct Vp8lHuffman<'a> {
    lengths: &'a [u8], alphabet:usize, counts: [u16; 16], first: [u32; 16], start: [u16; 16], next: [u16; 16],
    ordered: [u16; VP8L_MAX_SYMBOLS], index: usize, depth: usize, active: u16,
    sole: u16, slots: i32, code: u32, offset: u16, phase: u8, failure: Option<HuffmanError>,
}
impl<'a> Vp8lHuffman<'a> {
    /// 🎟️ Pays initialization of the entire fixed table before accepting custody.
    pub fn admit(lengths: &'a [u8], cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<(Self, RetainedCloneProgress)>, HuffmanError>, ValueError> {
        if cancelled { return Ok(Err(HuffmanError::Cancelled)); }
        if lengths.len() > VP8L_MAX_SYMBOLS { return Ok(Err(HuffmanError::Alphabet)); }
        let bytes = size_of::<Self>(); let grant = effect.grant();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < bytes || grant.maximum_depth < 1 || effect.remaining_work_units()? < bytes as u64 || !effect.performed(bytes as u64)? { return Ok(Ok(None)); }
        let state = Self { lengths, alphabet:lengths.len(), counts:[0;16], first:[0;16], start:[0;16], next:[0;16], ordered:[0;VP8L_MAX_SYMBOLS], index:0, depth:1, active:0, sole:0, slots:1, code:0, offset:0, phase:0, failure:None };
        Ok(Ok(Some((state, RetainedCloneProgress { copied_items:1, copied_bytes:bytes, ..Default::default() }))))
    }
    /// 📦️ Transfers a completed table out of its roster lifetime after funding both slots.
    pub fn detach(input:&mut Option<Self>,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<(Vp8lHuffman<'static>,RetainedCloneProgress)>,HuffmanError>,ValueError>{
        if cancelled{return Ok(Err(HuffmanError::Cancelled));}
        if !input.as_ref().is_some_and(Self::ready){return Ok(Err(HuffmanError::NotReady));}
        let bytes=2*size_of::<Option<Self>>();let grant=effect.grant();
        if grant.maximum_items<2||grant.maximum_copy_bytes<bytes||grant.maximum_depth<1||effect.remaining_work_units()?<bytes as u64||!effect.performed(bytes as u64)?{return Ok(Ok(None));}
        let Self{lengths:_,alphabet,counts,first,start,next,ordered,index,depth,active,sole,slots,code,offset,phase,failure}=input.take().expect("ready Huffman table");
        let table=Vp8lHuffman{lengths:&[],alphabet,counts,first,start,next,ordered,index,depth,active,sole,slots,code,offset,phase,failure};
        Ok(Ok(Some((table,RetainedCloneProgress{copied_items:2,copied_bytes:bytes,..Default::default()}))))
    }
    pub fn ready(&self) -> bool { self.phase == 3 && self.failure.is_none() }
    pub(super) fn alphabet_size(&self) -> usize { self.alphabet }
    pub(super) fn active_symbols(&self) -> usize { usize::from(self.active) }
    pub(super) fn single_symbol(&self) -> Option<u16> { (self.active == 1).then_some(self.sole) }
    pub(super) fn prefix_symbol(&self, code: u32, depth: usize) -> Option<u16> {
        let offset = code.checked_sub(self.first[depth])?;
        if offset >= u32::from(self.counts[depth]) { return None; }
        Some(self.ordered[usize::from(self.start[depth]) + offset as usize])
    }
    /// ▶️ Counts, validates, or places at most one roster entry or one depth per turn.
    pub fn advance(&mut self, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<HuffmanBuildTurn>, HuffmanError>, ValueError> {
        self.advance_using(self.lengths,cancelled,effect)
    }
    pub(crate) fn admit_unbound(alphabet:usize,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<(Vp8lHuffman<'static>,RetainedCloneProgress)>,HuffmanError>,ValueError>{
        if alphabet>VP8L_MAX_SYMBOLS{return Ok(Err(HuffmanError::Alphabet));}
        match Vp8lHuffman::admit(&[],cancelled,effect)?{Ok(Some((mut table,progress)))=>{table.alphabet=alphabet;Ok(Ok(Some((table,progress))))},Ok(None)=>Ok(Ok(None)),Err(error)=>Ok(Err(error))}
    }
    pub(crate) fn advance_using(&mut self,lengths:&[u8],cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<HuffmanBuildTurn>,HuffmanError>,ValueError>{
        if cancelled { return Ok(Err(HuffmanError::Cancelled)); }
        if self.phase == 3 { return Ok(Ok(None)); }
        if lengths.len()!=self.alphabet {return Ok(Err(HuffmanError::Alphabet));}
        let grant = effect.grant();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < TURN_COPY || grant.maximum_depth < 1 || effect.remaining_work_units()? < 2 || !effect.performed(2)? { return Ok(Ok(None)); }
        let mut status = HuffmanBuildStatus::Progress;
        match self.phase {
            0 if self.index < lengths.len() => {
                let length = usize::from(lengths[self.index]);
                if length > MAX_BITS { self.failure = Some(HuffmanError::Length); }
                else if length != 0 { self.counts[length] += 1; self.active += 1; self.sole = self.index as u16; }
                self.index += 1;
            },
            0 => { self.phase = 1; self.index = 0; },
            1 => {
                let d = self.depth;
                self.slots = self.slots * 2 - i32::from(self.counts[d]);
                self.code = (self.code + u32::from(self.counts[d - 1])) << 1;
                self.first[d] = self.code;
                self.start[d] = self.offset;
                self.next[d] = self.offset;
                self.offset += self.counts[d];
                if self.slots < 0 { self.failure = Some(HuffmanError::Oversubscribed); }
                else if d == MAX_BITS {
                    if self.active == 1 && self.counts[1] != 1 { self.failure = Some(HuffmanError::Incomplete); }
                    else if self.active > 1 && self.slots != 0 { self.failure = Some(HuffmanError::Incomplete); }
                    else { self.phase = 2; self.index = 0; }
                } else { self.depth += 1; }
            },
            2 if self.index < lengths.len() => {
                let d = usize::from(lengths[self.index]);
                if d != 0 { let slot = usize::from(self.next[d]); self.ordered[slot] = self.index as u16; self.next[d] += 1; }
                self.index += 1;
            },
            2 => { self.phase = 3; status = HuffmanBuildStatus::Ready; },
            _ => unreachable!(),
        }
        if let Some(error) = self.failure { self.phase = 3; status = HuffmanBuildStatus::Invalid(error); }
        Ok(Ok(Some(HuffmanBuildTurn { status, progress: RetainedCloneProgress { copied_items:1, copied_bytes:TURN_COPY, ..Default::default() } })))
    }
    /// 🔎️ Borrows the completed table; single-symbol tables return without consuming input.
    pub fn lookup(&self, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<(Vp8lHuffmanLookup<'_>, RetainedCloneProgress)>, HuffmanError>, ValueError> {
        if cancelled { return Ok(Err(HuffmanError::Cancelled)); }
        if !self.ready() { return Ok(Err(HuffmanError::NotReady)); }
        if self.active == 0 { return Ok(Err(HuffmanError::Empty)); }
        let grant = effect.grant(); let bytes = size_of::<Vp8lHuffmanLookup<'_>>();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < bytes || grant.maximum_depth < 1 || effect.remaining_work_units()? < 1 || !effect.performed(1)? { return Ok(Ok(None)); }
        let lookup = Vp8lHuffmanLookup { table:self, code:0, depth:0, result:if self.active == 1 { Some(self.sole) } else { None }, failed:false };
        Ok(Ok(Some((lookup, RetainedCloneProgress { copied_items:1, copied_bytes:bytes, ..Default::default() }))))
    }
}

/// 🧮️ Advances one already-funded stream bit; caller owns exact bit-source custody.
pub struct Vp8lHuffmanLookup<'a> { table: &'a Vp8lHuffman<'a>, code:u32, depth:usize, result:Option<u16>, failed:bool }
impl Vp8lHuffmanLookup<'_> {
    pub fn result(&self) -> Option<u16> { self.result }
    /// ⛽️ Pays one canonical prefix transition; the caller separately funds the source lookup.
    pub fn advance(&mut self, bit: bool, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<(Result<Option<u16>, HuffmanError>, RetainedCloneProgress)>, HuffmanError>, ValueError> {
        if cancelled { return Ok(Err(HuffmanError::Cancelled)); }
        if self.failed { return Ok(Err(HuffmanError::InvalidCode)); }
        if self.result.is_some() { return Ok(Ok(None)); }
        let grant = effect.grant();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < TURN_COPY || grant.maximum_depth < 1 || effect.remaining_work_units()? < 1 || !effect.performed(1)? { return Ok(Ok(None)); }
        self.code = (self.code << 1) | u32::from(bit); self.depth += 1;
        let d = self.depth;
        if let Some(symbol) = self.table.prefix_symbol(self.code, d) { self.result = Some(symbol); }
        else if d == MAX_BITS { self.failed = true; }
        let outcome = if self.failed { Err(HuffmanError::InvalidCode) } else { Ok(self.result) };
        Ok(Ok(Some((outcome, RetainedCloneProgress { copied_items:1, copied_bytes:TURN_COPY, ..Default::default() }))))
    }
}

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;
