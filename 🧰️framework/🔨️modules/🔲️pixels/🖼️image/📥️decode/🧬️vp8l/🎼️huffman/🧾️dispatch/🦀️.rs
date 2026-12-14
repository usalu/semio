//! 🧾️ Paid discriminator for one VP8L prefix-code description.
//! See [RFC 9649 §3.7.2.1](https://www.rfc-editor.org/rfc/rfc9649.html#section-3.7.2.1).
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,ValueError};
use std::mem::size_of;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum DispatchError { Cancelled, Bounds, Truncated }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum PrefixKind { Normal, Simple }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct PrefixDispatch { pub kind:PrefixKind, pub next_bit:usize }
pub struct DispatchTurn { pub progress:RetainedCloneProgress, pub outcome:Result<PrefixDispatch,DispatchError> }
/// 🧵️ Holds the exact immutable input and accepts only one funded observation.
pub struct PrefixDispatchCursor<'a> { source:&'a [u8], position:usize, end:usize, outcome:Option<Result<PrefixDispatch,DispatchError>> }
#[derive(Clone,Copy)]
pub(crate) struct PrefixDispatchState{position:usize,end:usize,outcome:Option<Result<PrefixDispatch,DispatchError>>}
impl PrefixDispatchState{pub(crate) fn capture(c:&PrefixDispatchCursor<'_>)->Self{Self{position:c.position,end:c.end,outcome:c.outcome}}pub(crate) fn bind(self,source:&[u8])->PrefixDispatchCursor<'_>{PrefixDispatchCursor{source,position:self.position,end:self.end,outcome:self.outcome}}}
impl<'a> PrefixDispatchCursor<'a>{
    /// 🎟️ Pins a bounded source range without reading its discriminator.
    pub fn admit(source:&'a [u8],start:usize,end:usize,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<(Self,RetainedCloneProgress)>,DispatchError>,ValueError>{
        if cancelled{return Ok(Err(DispatchError::Cancelled));}if start>end||source.len().checked_mul(8).is_none_or(|n|end>n){return Ok(Err(DispatchError::Bounds));}
        let bytes=size_of::<Self>();let grant=effect.grant();if grant.maximum_items<1||grant.maximum_copy_bytes<bytes||grant.maximum_depth<1||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(Ok(None));}
        Ok(Ok(Some((Self{source,position:start,end,outcome:None},RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))))
    }
    pub fn position_bits(&self)->usize{self.position}
    pub fn outcome(&self)->Option<Result<PrefixDispatch,DispatchError>>{self.outcome}
    /// ▶️ Pays for the source bit and handoff; refusal and cancellation leave it unchanged.
    pub fn advance(&mut self,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<DispatchTurn>,DispatchError>,ValueError>{
        if cancelled{return Ok(Err(DispatchError::Cancelled));}if self.outcome.is_some(){return Ok(Ok(None));}
        let bytes=size_of::<Self>();let grant=effect.grant();if grant.maximum_items<1||grant.maximum_copy_bytes<bytes||grant.maximum_depth<1||effect.remaining_work_units()?<2||!effect.performed(2)?{return Ok(Ok(None));}
        let result=if self.position==self.end{Err(DispatchError::Truncated)}else{let bit=super::super::source_bit(self.source,self.position).expect("admitted prefix source");self.position+=1;Ok(PrefixDispatch{kind:if bit{PrefixKind::Simple}else{PrefixKind::Normal},next_bit:self.position})};self.outcome=Some(result);
        Ok(Ok(Some(DispatchTurn{progress:RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()},outcome:result})))
    }
}

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;
