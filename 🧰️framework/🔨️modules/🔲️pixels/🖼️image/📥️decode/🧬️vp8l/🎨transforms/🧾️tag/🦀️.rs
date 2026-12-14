//! 🧾️ One funded VP8L transform tag with its exact bit frontier.
//! See [RFC 9649 §3.5](https://www.rfc-editor.org/rfc/rfc9649.html#section-3.5).
use std::mem::size_of;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, ValueError};

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum TransformTagError { Cancelled, Bounds, Truncated, Duplicate }

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
#[repr(u8)]
pub enum TransformKind { Predictor=0, Color=1, SubtractGreen=2, Index=3 }

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum TransformTag {
    End { next_bit:usize, seen:u8 },
    Transform { kind:TransformKind, next_bit:usize, seen:u8 },
}

pub struct TransformTagTurn {
    pub progress:RetainedCloneProgress,
    pub outcome:Option<Result<TransformTag,TransformTagError>>,
}

/// 🧵️ Borrows one exact immutable source until its single tag reaches a terminal frontier.
pub struct TransformTagCursor<'a> {
    source:&'a [u8], position:usize, end:usize, seen:u8, phase:u8, low:u8,
    outcome:Option<Result<TransformTag,TransformTagError>>,
}

#[derive(Clone,Copy)]
pub(crate) struct TransformTagState { position:usize,end:usize,seen:u8,phase:u8,low:u8,outcome:Option<Result<TransformTag,TransformTagError>> }
impl TransformTagState {
    pub(crate) fn capture(cursor:&TransformTagCursor<'_>)->Self{Self{position:cursor.position,end:cursor.end,seen:cursor.seen,phase:cursor.phase,low:cursor.low,outcome:cursor.outcome}}
    pub(crate) fn bind(self,source:&[u8])->TransformTagCursor<'_>{TransformTagCursor{source,position:self.position,end:self.end,seen:self.seen,phase:self.phase,low:self.low,outcome:self.outcome}}
}
impl<'a> TransformTagCursor<'a> {
    /// 🎟️ Admits a caller-authenticated bit range and already observed transform mask.
    pub fn admit(source:&'a [u8], start:usize, end:usize, seen:u8, cancelled:bool, effect:&mut RetainedAllocationEffect<'_>) -> Result<Result<Option<(Self,RetainedCloneProgress)>,TransformTagError>,ValueError> {
        if cancelled { return Ok(Err(TransformTagError::Cancelled)); }
        if seen & !15 != 0 || start > end || source.len().checked_mul(8).is_none_or(|bits| end > bits) { return Ok(Err(TransformTagError::Bounds)); }
        let bytes=size_of::<Self>();let grant=effect.grant();
        if grant.maximum_items<1 || grant.maximum_copy_bytes<bytes || grant.maximum_depth<1 || effect.remaining_work_units()?<1 || !effect.performed(1)? { return Ok(Ok(None)); }
        Ok(Ok(Some((Self{source,position:start,end,seen,phase:0,low:0,outcome:None},RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))))
    }
    pub fn position_bits(&self)->usize { self.position }
    pub fn outcome(&self)->Option<Result<TransformTag,TransformTagError>> { self.outcome }

    /// ▶️ Pays one source-bit observation and transition; denied and canceled turns are inert.
    pub fn advance(&mut self,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<TransformTagTurn>,TransformTagError>,ValueError>{
        if cancelled { return Ok(Err(TransformTagError::Cancelled)); }
        if self.outcome.is_some() { return Ok(Ok(None)); }
        let bytes=size_of::<Self>();let grant=effect.grant();
        if grant.maximum_items<1 || grant.maximum_copy_bytes<bytes || grant.maximum_depth<1 || effect.remaining_work_units()?<2 || !effect.performed(2)? { return Ok(Ok(None)); }
        if self.position == self.end { self.outcome=Some(Err(TransformTagError::Truncated)); }
        else {
            let bit=u8::from(super::source_bit(self.source,self.position).expect("admitted transform source"));
            self.position+=1;
            match self.phase {
                0 if bit==0 => self.outcome=Some(Ok(TransformTag::End{next_bit:self.position,seen:self.seen})),
                0 => self.phase=1,
                1 => {self.low=bit;self.phase=2;},
                _ => {
                    let tag=self.low|(bit<<1);let mask=1u8<<tag;
                    self.outcome=Some(if self.seen&mask!=0 {Err(TransformTagError::Duplicate)} else {
                        let kind=match tag {0=>TransformKind::Predictor,1=>TransformKind::Color,2=>TransformKind::SubtractGreen,_=>TransformKind::Index};
                        Ok(TransformTag::Transform{kind,next_bit:self.position,seen:self.seen|mask})
                    });
                },
            }
        }
        Ok(Ok(Some(TransformTagTurn{progress:RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()},outcome:self.outcome})))
    }
}

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;
