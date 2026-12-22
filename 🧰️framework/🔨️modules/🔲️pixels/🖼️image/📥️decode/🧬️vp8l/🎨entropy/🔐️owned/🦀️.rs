//! 🔐️ Funded literal owner with five owned completed VP8L Huffman tables.
use std::mem::size_of;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,ValueError};
use super::{LiteralError,LiteralFeatures,LiteralTurn,Vp8lLiteralCursor};
use super::super::huffman::Vp8lHuffman;

#[derive(Clone,Copy)]
pub(super) struct LiteralState { position:usize,end:usize,width:u32,total:usize,emitted:usize,channel:u8,code:u32,depth:usize,pixel:[u8;4],complete:bool,failure:Option<LiteralError>,backref_symbol:Option<u16>,cache_bits:u8,cache_slot:Option<usize> }
impl LiteralState {
    pub(super) fn capture(cursor:&Vp8lLiteralCursor<'_,'_,'_>)->Self {Self{position:cursor.position,end:cursor.end,width:cursor.width,total:cursor.total,emitted:cursor.emitted,channel:cursor.channel,code:cursor.code,depth:cursor.depth,pixel:cursor.pixel,complete:cursor.complete,failure:cursor.failure,backref_symbol:cursor.backref_symbol,cache_bits:cursor.cache_bits,cache_slot:cursor.cache_slot}}
    pub(super) fn bind<'s,'t>(self,source:&'s [u8],trees:&'t [Vp8lHuffman<'static>;5])->Vp8lLiteralCursor<'s,'t,'static>{Vp8lLiteralCursor{source,trees:trees.each_ref(),position:self.position,end:self.end,width:self.width,total:self.total,emitted:self.emitted,channel:self.channel,code:self.code,depth:self.depth,pixel:self.pixel,complete:self.complete,failure:self.failure,backref_symbol:self.backref_symbol,cache_bits:self.cache_bits,cache_slot:self.cache_slot}}
    pub(super) fn complete(&self)->bool{self.complete}
    pub(super) fn position(&self)->usize{self.position}

}
impl LiteralState {
    pub(super) fn initial(position: usize, end: usize, width: u32, total: usize, cache_bits: u8) -> Self { Self { position, end, width, total, emitted: 0, channel: 0, code: 0, depth: 0, pixel: [0; 4], complete: false, failure: None, backref_symbol: None, cache_bits, cache_slot: None } }
    pub(super) fn failure(&self) -> Option<LiteralError> { self.failure }
    pub(super) fn backreference(&self) -> Option<(u16, usize, usize)> { self.backref_symbol.map(|symbol| (symbol, self.position, self.emitted)) }
    pub(super) fn backreference_extent(&self) -> Option<(u16, usize, usize, u32, usize, usize)> { self.backref_symbol.map(|symbol| (symbol, self.position, self.end, self.width, self.emitted, self.total)) }
    pub(super) fn take_backreference(&mut self) { self.backref_symbol = None; }
    pub(super) fn fresh_uncached(&self) -> bool { self.emitted == 0 && self.channel == 0 && self.depth == 0 && self.code == 0 && self.failure.is_none() && !self.complete && self.cache_bits == 0 }
    pub(super) fn total(&self) -> usize { self.total }
    pub(super) fn emitted(&self) -> usize { self.emitted }
    pub(super) fn resume_backreference(&mut self, end: usize, written: usize) -> Result<(), ValueError> {
        if self.failure != Some(LiteralError::BackReference) || self.backref_symbol.is_some() || end < self.position || end > self.end || written <= self.emitted || written > self.total { return Err(ValueError::invariant("paged VP8L backreference continuation changed")); }
        self.position = end; self.emitted = written; self.channel = 0; self.code = 0; self.depth = 0; self.failure = None; self.complete = written == self.total; Ok(())
    }
    pub(super) fn needs_bit(&self, trees: [&Vp8lHuffman<'_>; 5]) -> bool { self.channel < 4 && trees[usize::from(self.channel)].single_symbol().is_none() && self.position < self.end }
    fn accept_symbol(&mut self, symbol: u16) {
        self.code = 0; self.depth = 0;
        if self.channel == 0 && symbol >= 280 { self.cache_slot = Some(usize::from(symbol - 280)); self.failure = Some(LiteralError::ColorCache); return; }
        if self.channel == 0 && symbol >= 256 { self.backref_symbol = Some(symbol); self.failure = Some(LiteralError::BackReference); return; }
        let index = [1usize, 0, 2, 3][usize::from(self.channel)]; self.pixel[index] = symbol as u8; self.channel += 1;
    }
    pub(super) fn step(&mut self, bit: Option<bool>, trees: [&Vp8lHuffman<'_>; 5]) -> Option<[u8; 4]> {
        if self.channel == 4 { let pixel = self.pixel; self.emitted += 1; self.channel = 0; self.pixel = [0; 4]; if self.emitted == self.total { self.complete = true; } return Some(pixel); }
        let tree = trees[usize::from(self.channel)];
        if let Some(symbol) = tree.single_symbol() { self.accept_symbol(symbol); }
        else if let Some(bit) = bit { self.position += 1; self.code = (self.code << 1) | u32::from(bit); self.depth += 1; if let Some(symbol) = tree.prefix_symbol(self.code, self.depth) { self.accept_symbol(symbol); } else if self.depth == 15 { self.failure = Some(LiteralError::InvalidCode); } }
        else { self.failure = Some(LiteralError::Truncated); }
        None
    }
    pub(super) fn apply(self, cursor: &mut Vp8lLiteralCursor<'_, '_, '_>) {
        cursor.position = self.position; cursor.end = self.end; cursor.width = self.width; cursor.total = self.total; cursor.emitted = self.emitted; cursor.channel = self.channel; cursor.code = self.code; cursor.depth = self.depth; cursor.pixel = self.pixel; cursor.complete = self.complete; cursor.failure = self.failure; cursor.backref_symbol = self.backref_symbol; cursor.cache_bits = self.cache_bits; cursor.cache_slot = self.cache_slot;
    }
}

/// 🧵️ Holds completed trees by value and retains no references to its own fields.
pub struct OwnedVp8lLiteralCursor<'s> { source:&'s [u8], trees:[Vp8lHuffman<'static>;5], state:LiteralState }
impl<'s> OwnedVp8lLiteralCursor<'s> {
    /// 🎟️ Moves the exact five tables only after validation and complete transfer funding.
    pub fn admit(source:&'s [u8],start:usize,end:usize,input:&mut Option<[Vp8lHuffman<'static>;5]>,width:u32,height:u32,maximum_pixels:usize,features:LiteralFeatures,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<(Self,RetainedCloneProgress)>,LiteralError>,ValueError>{
        if cancelled{return Ok(Err(LiteralError::Cancelled));}if input.is_none(){return Ok(Err(LiteralError::Trees));}
        let bytes=size_of::<Option<[Vp8lHuffman<'static>;5]>>()+size_of::<Self>()+size_of::<Vp8lLiteralCursor<'_,'_,'_>>();let grant=effect.grant();
        if grant.maximum_items<3||grant.maximum_copy_bytes<bytes||grant.maximum_depth<1||effect.remaining_work_units()?<(bytes as u64)+1{return Ok(Ok(None));}
        let state={let refs=input.as_ref().unwrap().each_ref();match Vp8lLiteralCursor::admit(source,start,end,refs,width,height,maximum_pixels,features,false,effect)?{Ok(Some((cursor,_)))=>LiteralState::capture(&cursor),Ok(None)=>return Err(ValueError::invariant("funded owned literal admission stalled")),Err(error)=>return Ok(Err(error))}};
        if !effect.performed(bytes as u64)?{return Err(ValueError::invariant("funded owned literal transfer stalled"));}
        let owner=Self{source,trees:input.take().expect("validated Huffman tables"),state};
        Ok(Ok(Some((owner,RetainedCloneProgress{copied_items:3,copied_bytes:bytes,..Default::default()}))))
    }
    pub(super) fn split(self)->([Vp8lHuffman<'static>;5],LiteralState){(self.trees,self.state)}
    pub(super) fn view(&self)->Vp8lLiteralCursor<'s,'_,'static>{let s=self.state;Vp8lLiteralCursor{source:self.source,trees:self.trees.each_ref(),position:s.position,end:s.end,width:s.width,total:s.total,emitted:s.emitted,channel:s.channel,code:s.code,depth:s.depth,pixel:s.pixel,complete:s.complete,failure:s.failure,backref_symbol:s.backref_symbol,cache_bits:s.cache_bits,cache_slot:s.cache_slot}}
    pub(super) fn restore(&mut self,state:LiteralState){self.state=state;}
    pub(super) fn source(&self)->&'s [u8]{self.source}
    pub(super) fn distance_tree(&self)->&Vp8lHuffman<'static>{&self.trees[4]}
    pub fn position_bits(&self)->usize {self.state.position}
    pub fn failure(&self)->Option<LiteralError> {self.state.failure}
    pub fn complete(&self)->bool {self.state.complete}
    pub fn backreference(&self)->Option<(u16,usize,usize)> {self.state.backref_symbol.map(|symbol|(symbol,self.state.position,self.state.emitted))}
    /// 📤️ Returns owned trees and abandons any unfinished literal progress.
    pub fn take_tables(input:&mut Option<Self>,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<([Vp8lHuffman<'static>;5],RetainedCloneProgress)>,LiteralError>,ValueError>{
        if cancelled{return Ok(Err(LiteralError::Cancelled));}if input.is_none(){return Ok(Err(LiteralError::NotReady));}
        let bytes=size_of::<Option<Self>>()+size_of::<[Vp8lHuffman<'static>;5]>();let grant=effect.grant();
        if grant.maximum_items<2||grant.maximum_copy_bytes<bytes||grant.maximum_depth<1||effect.remaining_work_units()?<bytes as u64||!effect.performed(bytes as u64)?{return Ok(Ok(None));}
        let Self{trees,..}=input.take().expect("present literal owner");
        Ok(Ok(Some((trees,RetainedCloneProgress{copied_items:2,copied_bytes:bytes,..Default::default()}))))
    }
    /// ▶️ Pays one transient literal turn and records its resulting state without retaining table borrows.
    pub fn advance(&mut self,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<LiteralTurn>,LiteralError>,ValueError>{
        if cancelled{return Ok(Err(LiteralError::Cancelled));}if self.state.complete||self.state.failure.is_some(){return Ok(Ok(None));}
        let bytes=2*size_of::<LiteralState>()+size_of::<Vp8lLiteralCursor<'_,'_,'_>>()+64;let grant=effect.grant();
        if grant.maximum_items<2||grant.maximum_copy_bytes<bytes||grant.maximum_depth<1||effect.remaining_work_units()?<5||!effect.performed(1)?{return Ok(Ok(None));}
        let s=self.state;let mut cursor=Vp8lLiteralCursor{source:self.source,trees:self.trees.each_ref(),position:s.position,end:s.end,width:s.width,total:s.total,emitted:s.emitted,channel:s.channel,code:s.code,depth:s.depth,pixel:s.pixel,complete:s.complete,failure:s.failure,backref_symbol:s.backref_symbol,cache_bits:s.cache_bits,cache_slot:s.cache_slot};
        let mut turn=match cursor.advance(false,effect)?{Ok(Some(turn))=>turn,Ok(None)=>return Err(ValueError::invariant("funded owned literal turn stalled")),Err(error)=>return Ok(Err(error))};
        self.state=LiteralState::capture(&cursor);turn.progress.copied_items+=1;turn.progress.copied_bytes+=2*size_of::<LiteralState>();
        Ok(Ok(Some(turn)))
    }
}
