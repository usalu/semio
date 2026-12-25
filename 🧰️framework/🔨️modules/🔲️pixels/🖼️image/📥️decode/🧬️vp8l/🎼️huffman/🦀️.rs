//! 🎼️ Funded canonical VP8L prefix tables with bounded, allocation-free turns.
//! See [RFC 9649 §3.7.2.1](https://www.rfc-editor.org/rfc/rfc9649.html#section-3.7.2.1).
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError};
use std::mem::{size_of,MaybeUninit};

#[path = "🧾️description/🦀️.rs"]
pub mod description;
#[path = "📋️symbols.rs"]
pub mod symbols;
#[path = "📋️paged.rs"]
pub mod paged;
#[path = "📦️paged-owned.rs"]
pub mod paged_owned;
#[path = "🧾️dispatch/🦀️.rs"]
pub mod dispatch;
#[path = "🧾️simple/🦀️.rs"]
pub mod simple;
#[path = "🧾️normal/🦀️.rs"]
pub mod normal;

/// 🌲️ Supplies one exact ready canonical table and quotes any original paged lookup.
pub trait PrefixTable{
 fn ready(&self)->bool;fn alphabet_size(&self)->usize;fn active_symbols(&self)->usize;fn single_symbol(&self)->Option<u16>;
 fn prefix_demand(&self,code:u32,depth:usize)->Result<(RetirementDemand,u64,usize),ValueError>;
 fn prefix_paid(&self,code:u32,depth:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(Option<u16>,RetainedCloneProgress)>,ValueError>;
}
impl PrefixTable for Vp8lHuffman<'_>{
 fn ready(&self)->bool{Vp8lHuffman::ready(self)}fn alphabet_size(&self)->usize{Vp8lHuffman::alphabet_size(self)}fn active_symbols(&self)->usize{Vp8lHuffman::active_symbols(self)}fn single_symbol(&self)->Option<u16>{Vp8lHuffman::single_symbol(self)}
 fn prefix_demand(&self,_:u32,_:usize)->Result<(RetirementDemand,u64,usize),ValueError>{Ok((RetirementDemand::default(),0,0))}
 fn prefix_paid(&self,code:u32,depth:usize,_:&mut RetainedAllocationEffect<'_>)->Result<Option<(Option<u16>,RetainedCloneProgress)>,ValueError>{Ok(Some((self.prefix_symbol(code,depth),Default::default())))}
}
impl PrefixTable for paged::PagedCanonicalBuilder<'_>{
 fn ready(&self)->bool{paged::PagedCanonicalBuilder::ready(self)}fn alphabet_size(&self)->usize{paged::PagedCanonicalBuilder::alphabet_size(self)}fn active_symbols(&self)->usize{paged::PagedCanonicalBuilder::active_symbols(self)}fn single_symbol(&self)->Option<u16>{paged::PagedCanonicalBuilder::single_symbol(self)}
 fn prefix_demand(&self,code:u32,depth:usize)->Result<(RetirementDemand,u64,usize),ValueError>{paged::PagedCanonicalBuilder::prefix_demand(self,code,depth).map(|(d,w)|(d,w,1))}
 fn prefix_paid(&self,code:u32,depth:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(Option<u16>,RetainedCloneProgress)>,ValueError>{self.prefix(code,depth,false,effect)?.map_err(|_|ValueError::invariant("paged entropy tree unavailable"))}
}

pub const VP8L_MAX_SYMBOLS: usize = 2328;
const MAX_BITS: usize = 15;
const TURN_COPY: usize = 128;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HuffmanError { Cancelled, Alphabet, Length, Oversubscribed, Incomplete, NotReady, Empty, InvalidCode }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HuffmanBuildStatus { Progress, Ready, Invalid(HuffmanError) }
pub struct HuffmanBuildTurn { pub status: HuffmanBuildStatus, pub progress: RetainedCloneProgress }

#[derive(Clone,Copy)]
struct CanonicalCore{alphabet:usize,counts:[u16;16],first:[u32;16],start:[u16;16],next:[u16;16],index:usize,depth:usize,active:u16,sole:u16,slots:i32,code:u32,offset:u16,phase:u8,failure:Option<HuffmanError>}
impl CanonicalCore{
 fn new(alphabet:usize,phase:u8)->Self{Self{alphabet,counts:[0;16],first:[0;16],start:[0;16],next:[0;16],index:0,depth:1,active:0,sole:0,slots:1,code:0,offset:0,phase,failure:None}}
 fn ready(&self)->bool{self.phase==3&&self.failure.is_none()}
 fn placement(&self,lengths:&[u8])->Option<(usize,u16)>{if self.phase!=2||self.index>=lengths.len(){return None}let d=usize::from(lengths[self.index]);(d!=0).then(||(usize::from(self.next[d]),self.index as u16))}
 fn prefix_slot(&self,code:u32,depth:usize)->Option<usize>{if !self.ready()||depth>MAX_BITS{return None}let offset=code.checked_sub(self.first[depth])?;if offset>=u32::from(self.counts[depth]){return None}let slot=usize::from(self.start[depth]).checked_add(offset as usize)?;(slot<self.alphabet).then_some(slot)}
 fn advance_after_placement(&mut self,lengths:&[u8])->HuffmanBuildStatus{let mut status=HuffmanBuildStatus::Progress;match self.phase{
  0 if self.index<lengths.len()=>{let length=usize::from(lengths[self.index]);if length>MAX_BITS{self.failure=Some(HuffmanError::Length)}else if length!=0{self.counts[length]+=1;self.active+=1;self.sole=self.index as u16}self.index+=1},
  0=>{self.phase=1;self.index=0},
  1=>{let d=self.depth;self.slots=self.slots*2-i32::from(self.counts[d]);self.code=(self.code+u32::from(self.counts[d-1]))<<1;self.first[d]=self.code;self.start[d]=self.offset;self.next[d]=self.offset;self.offset+=self.counts[d];if self.slots<0{self.failure=Some(HuffmanError::Oversubscribed)}else if d==MAX_BITS{if self.active==1&&self.counts[1]!=1{self.failure=Some(HuffmanError::Incomplete)}else if self.active>1&&self.slots!=0{self.failure=Some(HuffmanError::Incomplete)}else{self.phase=2;self.index=0}}else{self.depth+=1}},
  2 if self.index<lengths.len()=>{let d=usize::from(lengths[self.index]);if d!=0{self.next[d]+=1}self.index+=1},
  2=>{self.phase=3;status=HuffmanBuildStatus::Ready},_=>unreachable!(),}
  if let Some(error)=self.failure{self.phase=3;status=HuffmanBuildStatus::Invalid(error)}status
 }
}

/// 🌳️ Pins the original length roster and builds one bounded entry per funded turn.
pub struct Vp8lHuffman<'a> {
    lengths: &'a [u8], core:CanonicalCore, ordered: [MaybeUninit<u16>; VP8L_MAX_SYMBOLS],
}
impl<'a> Vp8lHuffman<'a> {
    /// ⛽️ Quotes the fixed control-array initialization before symbol slots are staged.
    pub const fn admission_work_demand()->u64{32}
    /// 🎟️ Admits fixed table metadata and leaves symbol slots for bounded initialization.
    pub fn admit(lengths: &'a [u8], cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<(Self, RetainedCloneProgress)>, HuffmanError>, ValueError> {
        if cancelled { return Ok(Err(HuffmanError::Cancelled)); }
        if lengths.len() > VP8L_MAX_SYMBOLS { return Ok(Err(HuffmanError::Alphabet)); }
        let bytes = size_of::<Self>(); let grant = effect.grant();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < bytes || grant.maximum_depth < 1 || effect.remaining_work_units()? < Self::admission_work_demand() || !effect.performed(Self::admission_work_demand())? { return Ok(Ok(None)); }
        let state = Self { lengths, core:CanonicalCore::new(lengths.len(),4), ordered:[MaybeUninit::uninit();VP8L_MAX_SYMBOLS] };
        Ok(Ok(Some((state, RetainedCloneProgress { copied_items:1, copied_bytes:bytes, ..Default::default() }))))
    }
    /// 📦️ Transfers a completed table out of its roster lifetime after funding both slots.
    pub fn detach(input:&mut Option<Self>,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<(Vp8lHuffman<'static>,RetainedCloneProgress)>,HuffmanError>,ValueError>{
        if cancelled{return Ok(Err(HuffmanError::Cancelled));}
        if !input.as_ref().is_some_and(Self::ready){return Ok(Err(HuffmanError::NotReady));}
        let bytes=2*size_of::<Option<Self>>();let grant=effect.grant();
        if grant.maximum_items<2||grant.maximum_copy_bytes<bytes||grant.maximum_depth<1||effect.remaining_work_units()?<bytes as u64||!effect.performed(bytes as u64)?{return Ok(Ok(None));}
        let Self{lengths:_,core,ordered}=input.take().expect("ready Huffman table");
        let table=Vp8lHuffman{lengths:&[],core,ordered};
        Ok(Ok(Some((table,RetainedCloneProgress{copied_items:2,copied_bytes:bytes,..Default::default()}))))
    }
    pub fn ready(&self) -> bool { self.core.ready() }
    pub fn alphabet_size(&self) -> usize { self.core.alphabet }
    pub fn active_symbols(&self) -> usize { usize::from(self.core.active) }
    pub fn single_symbol(&self) -> Option<u16> { (self.core.active == 1).then_some(self.core.sole) }
    /// 🧷️ Ready tables initialize every alphabet slot before any canonical lookup.
    pub fn prefix_symbol(&self, code: u32, depth: usize) -> Option<u16> {let slot=self.core.prefix_slot(code,depth)?;Some(unsafe{self.ordered[slot].assume_init()})}
    /// ▶️ Counts, validates, or places at most one roster entry or one depth per turn.
    pub fn advance(&mut self, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<HuffmanBuildTurn>, HuffmanError>, ValueError> {
        self.advance_using(self.lengths,cancelled,effect)
    }
    pub fn admit_unbound(alphabet:usize,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<(Vp8lHuffman<'static>,RetainedCloneProgress)>,HuffmanError>,ValueError>{
        if alphabet>VP8L_MAX_SYMBOLS{return Ok(Err(HuffmanError::Alphabet));}
        match Vp8lHuffman::admit(&[],cancelled,effect)?{Ok(Some((mut table,progress)))=>{table.core.alphabet=alphabet;Ok(Ok(Some((table,progress))))},Ok(None)=>Ok(Ok(None)),Err(error)=>Ok(Err(error))}
    }
    pub fn advance_using(&mut self,lengths:&[u8],cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<HuffmanBuildTurn>,HuffmanError>,ValueError>{
        if cancelled{return Ok(Err(HuffmanError::Cancelled))}if self.core.phase==3{return Ok(Ok(None))}if lengths.len()!=self.core.alphabet{return Ok(Err(HuffmanError::Alphabet))}let grant=effect.grant();if grant.maximum_items<1||grant.maximum_copy_bytes<TURN_COPY||grant.maximum_depth<1{return Ok(Ok(None))}
        if self.core.phase==4{let remaining=effect.remaining_work_units()?;if remaining<2{return Ok(Ok(None))}let count=(self.core.alphabet-self.core.index).min(31).min(usize::try_from(remaining-1).unwrap_or(usize::MAX));let work=1+u64::try_from(count).map_err(|_|ValueError::invariant("Huffman initialization work overflow"))?;if !effect.performed(work)?{return Ok(Ok(None))}for slot in &mut self.ordered[self.core.index..self.core.index+count]{slot.write(0);}self.core.index+=count;if self.core.index==self.core.alphabet{self.core.index=0;self.core.phase=0}return Ok(Ok(Some(HuffmanBuildTurn{status:HuffmanBuildStatus::Progress,progress:RetainedCloneProgress{copied_items:1,copied_bytes:TURN_COPY,..Default::default()}})))}
        if effect.remaining_work_units()?<2||!effect.performed(2)?{return Ok(Ok(None))}if let Some((slot,symbol))=self.core.placement(lengths){self.ordered[slot].write(symbol);}let status=self.core.advance_after_placement(lengths);Ok(Ok(Some(HuffmanBuildTurn{status,progress:RetainedCloneProgress{copied_items:1,copied_bytes:TURN_COPY,..Default::default()}})))
    }
    /// 🔎️ Borrows the completed table; single-symbol tables return without consuming input.
    pub fn lookup(&self, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<(Vp8lHuffmanLookup<'_>, RetainedCloneProgress)>, HuffmanError>, ValueError> {
        if cancelled { return Ok(Err(HuffmanError::Cancelled)); }
        if !self.ready() { return Ok(Err(HuffmanError::NotReady)); }
        if self.core.active == 0 { return Ok(Err(HuffmanError::Empty)); }
        let grant = effect.grant(); let bytes = size_of::<Vp8lHuffmanLookup<'_>>();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < bytes || grant.maximum_depth < 1 || effect.remaining_work_units()? < 1 || !effect.performed(1)? { return Ok(Ok(None)); }
        let lookup = Vp8lHuffmanLookup { table:self, code:0, depth:0, result:if self.core.active == 1 { Some(self.core.sole) } else { None }, failed:false };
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
