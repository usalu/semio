//! 🎨 Funded VP8L color cache with caller-owned storage.
//! See [RFC 9649 §3.6.2.3](https://www.rfc-editor.org/rfc/rfc9649.html#section-3.6.2.3).
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,ValueError};
use std::mem::size_of;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ColorCacheError { Cancelled, Bounds, NotReady }

/// 🗃️ Exclusively borrows cache slots and clears them incrementally before use.
pub struct ColorCache<'a> { slots:&'a mut [[u8;4]], bits:u8, initialized:usize, fresh:bool }
#[derive(Clone,Copy)]
pub(super) struct ColorCacheState{bits:u8,initialized:usize,fresh:bool}
impl ColorCacheState{
    pub(super) fn new(bits:u8)->Self{Self{bits,initialized:0,fresh:true}}
    pub(super) fn capture(cache:&ColorCache<'_>)->Self{Self{bits:cache.bits,initialized:cache.initialized,fresh:cache.fresh}}
    pub(super) fn bind(self,slots:&mut [[u8;4]])->ColorCache<'_>{ColorCache{slots,bits:self.bits,initialized:self.initialized,fresh:self.fresh}}
    pub(super) fn initialized(&self)->usize{self.initialized}
}
impl<'a> ColorCache<'a> {
    /// 🎟️ Binds exactly 2^bits caller-owned slots without copying or clearing them.
    pub fn admit(slots:&'a mut [[u8;4]],bits:u8,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<(Self,RetainedCloneProgress)>,ColorCacheError>,ValueError>{
        if cancelled{return Ok(Err(ColorCacheError::Cancelled));}
        if !(1..=11).contains(&bits) || slots.len()!=1usize<<bits{return Ok(Err(ColorCacheError::Bounds));}
        let bytes=size_of::<Self>();let grant=effect.grant();
        if grant.maximum_items<1 || grant.maximum_copy_bytes<bytes || grant.maximum_depth<1 || effect.remaining_work_units()?<1 || !effect.performed(1)?{return Ok(Ok(None));}
        Ok(Ok(Some((Self{slots,bits,initialized:0,fresh:true},RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))))
    }
    pub fn bits(&self)->u8 {self.bits}
    pub fn initialized(&self)->usize {self.initialized}
    pub fn ready(&self)->bool {self.initialized==self.slots.len()}
    pub fn fresh(&self)->bool {self.ready() && self.fresh}
    /// 🧹️ Clears one entry and advances its paid initialization frontier.
    pub fn initialize(&mut self,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<RetainedCloneProgress>,ColorCacheError>,ValueError>{
        if cancelled{return Ok(Err(ColorCacheError::Cancelled));} if self.ready(){return Ok(Ok(None));}
        let bytes=size_of::<Self>()+size_of::<[u8;4]>();let grant=effect.grant();
        if grant.maximum_items<2 || grant.maximum_copy_bytes<bytes || grant.maximum_depth<1 || effect.remaining_work_units()?<2 || !effect.performed(2)?{return Ok(Ok(None));}
        self.slots[self.initialized]=[0;4];self.initialized+=1;
        Ok(Ok(Some(RetainedCloneProgress{copied_items:2,copied_bytes:bytes,..Default::default()})))
    }
    /// 📥️ Inserts one encoded-domain RGBA pixel, replacing any earlier color in its hash slot.
    pub fn insert(&mut self,pixel:[u8;4],cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<(usize,RetainedCloneProgress)>,ColorCacheError>,ValueError>{
        if cancelled{return Ok(Err(ColorCacheError::Cancelled));} if !self.ready(){return Ok(Err(ColorCacheError::NotReady));}
        let bytes=size_of::<Self>()+size_of::<[u8;4]>();let grant=effect.grant();
        if grant.maximum_items<2 || grant.maximum_copy_bytes<bytes || grant.maximum_depth<1 || effect.remaining_work_units()?<3 || !effect.performed(3)?{return Ok(Ok(None));}
        let color=u32::from_be_bytes([pixel[3],pixel[0],pixel[1],pixel[2]]);
        let slot=(color.wrapping_mul(0x1e35a7bd)>>(32-self.bits)) as usize;
        self.slots[slot]=pixel;self.fresh=false;
        Ok(Ok(Some((slot,RetainedCloneProgress{copied_items:2,copied_bytes:bytes,..Default::default()}))))
    }
    /// 📤️ Copies the pixel at an encoded cache index without altering the cache.
    pub fn lookup(&self,slot:usize,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<([u8;4],RetainedCloneProgress)>,ColorCacheError>,ValueError>{
        if cancelled{return Ok(Err(ColorCacheError::Cancelled));} if !self.ready(){return Ok(Err(ColorCacheError::NotReady));} if slot>=self.slots.len(){return Ok(Err(ColorCacheError::Bounds));}
        let bytes=size_of::<[u8;4]>();let grant=effect.grant();
        if grant.maximum_items<1 || grant.maximum_copy_bytes<bytes || grant.maximum_depth<1 || effect.remaining_work_units()?<2 || !effect.performed(2)?{return Ok(Ok(None));}
        Ok(Ok(Some((self.slots[slot],RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))))
    }
}

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;
