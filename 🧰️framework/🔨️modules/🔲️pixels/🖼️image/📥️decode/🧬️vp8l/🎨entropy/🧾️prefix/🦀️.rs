//! 🧾️ Funded VP8L color-cache and prefix-group header.
//! See [RFC 9649 §3.7](https://www.rfc-editor.org/rfc/rfc9649.html#section-3.7).
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,ValueError};
use std::mem::size_of;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum EntropyPrefixError { Cancelled, Bounds, Truncated, CacheBits }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct EntropyPrefix { pub cache_bits:u8, pub has_meta_image:bool, pub next_bit:usize }
pub struct EntropyPrefixTurn { pub progress:RetainedCloneProgress, pub outcome:Option<Result<EntropyPrefix,EntropyPrefixError>> }
/// 🧵️ Borrows one exact source range and reads at most one bit per funded turn.
pub struct EntropyPrefixCursor<'a> { source:&'a [u8], position:usize, end:usize, phase:u8, used:u8, cache:u8, outcome:Option<Result<EntropyPrefix,EntropyPrefixError>> }
#[derive(Clone,Copy)]
pub(crate) struct EntropyPrefixState { position:usize,end:usize,phase:u8,used:u8,cache:u8,outcome:Option<Result<EntropyPrefix,EntropyPrefixError>> }
impl EntropyPrefixState {
    pub(crate) fn capture(cursor:&EntropyPrefixCursor<'_>)->Self{Self{position:cursor.position,end:cursor.end,phase:cursor.phase,used:cursor.used,cache:cursor.cache,outcome:cursor.outcome}}
    pub(crate) fn bind(self,source:&[u8])->EntropyPrefixCursor<'_>{EntropyPrefixCursor{source,position:self.position,end:self.end,phase:self.phase,used:self.used,cache:self.cache,outcome:self.outcome}}
}
impl<'a> EntropyPrefixCursor<'a> {
    /// 🎟️ Pins the frontier following all transforms of a top-level image stream.
    pub fn admit(source:&'a [u8],start:usize,end:usize,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<(Self,RetainedCloneProgress)>,EntropyPrefixError>,ValueError>{
        if cancelled{return Ok(Err(EntropyPrefixError::Cancelled));}
        if start>end||source.len().checked_mul(8).is_none_or(|bits|end>bits){return Ok(Err(EntropyPrefixError::Bounds));}
        let bytes=size_of::<Self>();let grant=effect.grant();
        if grant.maximum_items<1||grant.maximum_copy_bytes<bytes||grant.maximum_depth<1||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(Ok(None));}
        Ok(Ok(Some((Self{source,position:start,end,phase:0,used:0,cache:0,outcome:None},RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))))
    }
    pub fn position_bits(&self)->usize{self.position}
    pub fn outcome(&self)->Option<Result<EntropyPrefix,EntropyPrefixError>>{self.outcome}
    /// ▶️ Pays one source-bit observation and transition; refusal leaves the frontier unchanged.
    pub fn advance(&mut self,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<EntropyPrefixTurn>,EntropyPrefixError>,ValueError>{
        if cancelled{return Ok(Err(EntropyPrefixError::Cancelled));}
        if self.outcome.is_some(){return Ok(Ok(None));}
        let bytes=size_of::<Self>();let grant=effect.grant();
        if grant.maximum_items<1||grant.maximum_copy_bytes<bytes||grant.maximum_depth<1||effect.remaining_work_units()?<2||!effect.performed(2)?{return Ok(Ok(None));}
        if self.position==self.end{self.outcome=Some(Err(EntropyPrefixError::Truncated));}else{
            let bit=u8::from(super::super::source_bit(self.source,self.position).expect("admitted entropy source"));self.position+=1;
            match self.phase{
                0=>self.phase=if bit==0{2}else{1},
                1=>{self.cache|=bit<<self.used;self.used+=1;if self.used==4{if !(1..=11).contains(&self.cache){self.outcome=Some(Err(EntropyPrefixError::CacheBits));}else{self.phase=2;}}},
                _=>self.outcome=Some(Ok(EntropyPrefix{cache_bits:self.cache,has_meta_image:bit!=0,next_bit:self.position})),
            }
        }
        Ok(Ok(Some(EntropyPrefixTurn{progress:RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()},outcome:self.outcome})))
    }
}

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;
