//! 🎞️ Funded RIFF-to-entropy prelude for simple lossless WebP.
#[path = "♻️retire-one/🦀️.rs"]
pub(crate) mod retire_one;
#[path = "🧳️owned-decoder/🦀️.rs"]
pub mod owned_decoder;
#[path = "🌳️tables/🦀️.rs"]
pub mod tables;
#[path = "🏗️allocation/🦀️.rs"]
pub mod allocation;
#[path = "📤️rgba/🦀️.rs"]
pub mod rgba;
#[path = "📥️owned-prelude/🦀️.rs"]
pub mod owned_prelude;
#[path = "🧬decoder/🦀️.rs"]
pub mod decoder;
use std::mem::size_of;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,ValueError};
use crate::{Vp8lHeader,Vp8lHeaderCursor,Vp8lHeaderError,container::{WebpLosslessCursor,ContainerError},transform_tag::{TransformTagCursor,TransformTag,TransformKind,TransformTagError},entropy::prefix::{EntropyPrefixCursor,EntropyPrefixError}};

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum WebpPreludeError { Cancelled, MissingSource, Container(ContainerError), Header(Vp8lHeaderError), Transform(TransformTagError), Entropy(EntropyPrefixError), UnsupportedTransform, MetaGroups, BitLimit }
/// 🧾️ Describes the exact borrowed stream and frontier after all supported prelude stages.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct WebpPrelude<'a> { pub payload:&'a [u8], pub header:Vp8lHeader, pub cache_bits:u8, pub subtract_green:bool, pub next_bit:usize }
pub struct WebpPreludeTurn<'a> { pub progress:RetainedCloneProgress, pub outcome:Option<Result<WebpPrelude<'a>,WebpPreludeError>> }
enum Phase<'a> { StartContainer, Container(WebpLosslessCursor<'a>), StartHeader, Header(Vp8lHeaderCursor<'a>), StartTag, Tag(TransformTagCursor<'a>), StartPrefix, Prefix(EntropyPrefixCursor<'a>), Done }
/// 🧵️ Keeps the container, payload and prelude frontier under one funded owner.
pub struct WebpPreludeJob<'a> { source:&'a [u8], payload:Option<&'a [u8]>, maximum_pixels:u64, header:Option<Vp8lHeader>, seen:u8, next:usize, end:usize, phase:Phase<'a>, outcome:Option<Result<WebpPrelude<'a>,WebpPreludeError>> }
/// 🧾️ Owned-source prelude result expressed as offsets into the retained encoded bytes.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct OwnedWebpPreludeResult{pub header:Vp8lHeader,pub cache_bits:u8,pub subtract_green:bool,pub next_bit:usize,pub payload_start:usize,pub payload_end:usize}
#[derive(Clone,Copy)]
enum PreludePhaseState{StartContainer,Container(crate::container::ContainerState),StartHeader,Header(crate::HeaderState),StartTag,Tag(crate::transform_tag::TransformTagState),StartPrefix,Prefix(crate::entropy::prefix::EntropyPrefixState),Done}
#[derive(Clone,Copy)]
pub(crate) struct PreludeState{payload:Option<(usize,usize)>,maximum_pixels:u64,header:Option<Vp8lHeader>,seen:u8,next:usize,end:usize,phase:PreludePhaseState,outcome:Option<Result<OwnedWebpPreludeResult,WebpPreludeError>>}
impl PreludeState{
    pub(crate) fn initial(maximum_pixels:u64)->Self{Self{payload:None,maximum_pixels,header:None,seen:0,next:0,end:0,phase:PreludePhaseState::StartContainer,outcome:None}}
    pub(crate) fn outcome(&self)->Option<Result<OwnedWebpPreludeResult,WebpPreludeError>>{self.outcome}
    pub(crate) fn capture(job:&WebpPreludeJob<'_>)->Self{
        let payload=job.payload.map(|p|(20,20+p.len()));
        let phase=match &job.phase{Phase::StartContainer=>PreludePhaseState::StartContainer,Phase::Container(c)=>PreludePhaseState::Container(crate::container::ContainerState::capture(c)),Phase::StartHeader=>PreludePhaseState::StartHeader,Phase::Header(c)=>PreludePhaseState::Header(crate::HeaderState::capture(c)),Phase::StartTag=>PreludePhaseState::StartTag,Phase::Tag(c)=>PreludePhaseState::Tag(crate::transform_tag::TransformTagState::capture(c)),Phase::StartPrefix=>PreludePhaseState::StartPrefix,Phase::Prefix(c)=>PreludePhaseState::Prefix(crate::entropy::prefix::EntropyPrefixState::capture(c)),Phase::Done=>PreludePhaseState::Done};
        let outcome=job.outcome.map(|result|result.map(|value|OwnedWebpPreludeResult{header:value.header,cache_bits:value.cache_bits,subtract_green:value.subtract_green,next_bit:value.next_bit,payload_start:20,payload_end:20+value.payload.len()}));
        Self{payload,maximum_pixels:job.maximum_pixels,header:job.header,seen:job.seen,next:job.next,end:job.end,phase,outcome}
    }
    pub(crate) fn bind<'a>(self,source:&'a [u8])->WebpPreludeJob<'a>{
        let payload=self.payload.map(|(start,end)|&source[start..end]);
        let phase=match self.phase{PreludePhaseState::StartContainer=>Phase::StartContainer,PreludePhaseState::Container(s)=>Phase::Container(s.bind(source)),PreludePhaseState::StartHeader=>Phase::StartHeader,PreludePhaseState::Header(s)=>Phase::Header(s.bind(payload.expect("bound payload"))),PreludePhaseState::StartTag=>Phase::StartTag,PreludePhaseState::Tag(s)=>Phase::Tag(s.bind(payload.expect("bound payload"))),PreludePhaseState::StartPrefix=>Phase::StartPrefix,PreludePhaseState::Prefix(s)=>Phase::Prefix(s.bind(payload.expect("bound payload"))),PreludePhaseState::Done=>Phase::Done};
        let outcome=self.outcome.map(|result|result.map(|value|WebpPrelude{payload:&source[value.payload_start..value.payload_end],header:value.header,cache_bits:value.cache_bits,subtract_green:value.subtract_green,next_bit:value.next_bit}));
        WebpPreludeJob{source,payload,maximum_pixels:self.maximum_pixels,header:self.header,seen:self.seen,next:self.next,end:self.end,phase,outcome}
    }
}
impl<'a> WebpPreludeJob<'a> {
    /// 🎟️ Pins the entire RIFF input without reading or copying it.
    pub fn admit(source:&'a [u8],maximum_pixels:u64,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<(Self,RetainedCloneProgress)>,WebpPreludeError>,ValueError>{
        if cancelled{return Ok(Err(WebpPreludeError::Cancelled));}
        let bytes=size_of::<Self>();let grant=effect.grant();if grant.maximum_items<1||grant.maximum_copy_bytes<bytes||grant.maximum_depth<1||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(Ok(None));}
        Ok(Ok(Some((Self{source,payload:None,maximum_pixels,header:None,seen:0,next:0,end:0,phase:Phase::StartContainer,outcome:None},RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))))
    }
    pub fn outcome(&self)->Option<Result<WebpPrelude<'a>,WebpPreludeError>>{self.outcome}
    pub fn frontier(&self)->(u8,usize){match &self.phase{Phase::StartContainer=>(0,0),Phase::Container(c)=>(1,c.position()),Phase::StartHeader=>(2,0),Phase::Header(c)=>(3,usize::from(c.position_bits())),Phase::StartTag=>(4,self.next),Phase::Tag(c)=>(5,c.position_bits()),Phase::StartPrefix=>(6,self.next),Phase::Prefix(c)=>(7,c.position_bits()),Phase::Done=>(8,self.next)}}
    /// ▶️ Pays one child admission or advance and retains its exact frontier on refusal.
    pub fn advance(&mut self,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<WebpPreludeTurn<'a>>,WebpPreludeError>,ValueError>{
        if cancelled{return Ok(Err(WebpPreludeError::Cancelled));}if self.outcome.is_some(){return Ok(Ok(None));}
        let own=size_of::<Self>();let grant=effect.grant();let bytes=own+256;
        if grant.maximum_items<2||grant.maximum_copy_bytes<bytes||grant.maximum_depth<1||effect.remaining_work_units()?<5||!effect.performed(1)?{return Ok(Ok(None));}
        let mut progress=RetainedCloneProgress{copied_items:1,copied_bytes:own,..Default::default()};let mut next_phase=None;let mut result=None;
        match &mut self.phase {
            Phase::StartContainer=>match WebpLosslessCursor::admit(self.source,false,effect)?{Ok(Some((cursor,p)))=>{progress.copied_items+=p.copied_items;progress.copied_bytes+=p.copied_bytes;next_phase=Some(Phase::Container(cursor));},Ok(None)=>return Err(ValueError::invariant("funded RIFF admission stalled")),Err(e)=>result=Some(Err(WebpPreludeError::Container(e)))},
            Phase::Container(cursor)=>match cursor.advance(false,effect)?{Ok(Some(turn))=>{progress.copied_items+=turn.progress.copied_items;progress.copied_bytes+=turn.progress.copied_bytes;if let Some(outcome)=turn.outcome{match outcome{Ok(_)=>{let payload=cursor.payload().expect("completed RIFF").expect("valid RIFF");if let Some(end)=payload.len().checked_mul(8){self.payload=Some(payload);self.end=end;next_phase=Some(Phase::StartHeader);}else{result=Some(Err(WebpPreludeError::BitLimit));}},Err(e)=>result=Some(Err(WebpPreludeError::Container(e)))}}},Ok(None)=>return Err(ValueError::invariant("funded RIFF turn stalled")),Err(e)=>result=Some(Err(WebpPreludeError::Container(e)))},
            Phase::StartHeader=>match Vp8lHeaderCursor::admit(self.payload.expect("RIFF payload"),self.maximum_pixels,false,effect)?{Ok(Some((cursor,p)))=>{progress.copied_items+=p.copied_items;progress.copied_bytes+=p.copied_bytes;next_phase=Some(Phase::Header(cursor));},Ok(None)=>return Err(ValueError::invariant("funded header admission stalled")),Err(e)=>result=Some(Err(WebpPreludeError::Header(e)))},
            Phase::Header(cursor)=>match cursor.advance(false,effect)?{Ok(Some(turn))=>{progress.copied_items+=turn.progress.copied_items;progress.copied_bytes+=turn.progress.copied_bytes;if let Some(outcome)=turn.outcome{match outcome{Ok(header)=>{self.header=Some(header);self.next=usize::from(cursor.position_bits());next_phase=Some(Phase::StartTag);},Err(e)=>result=Some(Err(WebpPreludeError::Header(e)))}}},Ok(None)=>return Err(ValueError::invariant("funded header turn stalled")),Err(e)=>result=Some(Err(WebpPreludeError::Header(e)))},
            Phase::StartTag=>match TransformTagCursor::admit(self.payload.expect("RIFF payload"),self.next,self.end,self.seen,false,effect)?{Ok(Some((cursor,p)))=>{progress.copied_items+=p.copied_items;progress.copied_bytes+=p.copied_bytes;next_phase=Some(Phase::Tag(cursor));},Ok(None)=>return Err(ValueError::invariant("funded transform admission stalled")),Err(e)=>result=Some(Err(WebpPreludeError::Transform(e)))},
            Phase::Tag(cursor)=>match cursor.advance(false,effect)?{Ok(Some(turn))=>{progress.copied_items+=turn.progress.copied_items;progress.copied_bytes+=turn.progress.copied_bytes;if let Some(outcome)=turn.outcome{match outcome{Ok(TransformTag::End{next_bit,seen})=>{self.next=next_bit;self.seen=seen;next_phase=Some(Phase::StartPrefix);},Ok(TransformTag::Transform{kind:TransformKind::SubtractGreen,next_bit,seen})=>{self.next=next_bit;self.seen=seen;next_phase=Some(Phase::StartTag);},Ok(_)=>result=Some(Err(WebpPreludeError::UnsupportedTransform)),Err(e)=>result=Some(Err(WebpPreludeError::Transform(e)))}}},Ok(None)=>return Err(ValueError::invariant("funded transform turn stalled")),Err(e)=>result=Some(Err(WebpPreludeError::Transform(e)))},
            Phase::StartPrefix=>match EntropyPrefixCursor::admit(self.payload.expect("RIFF payload"),self.next,self.end,false,effect)?{Ok(Some((cursor,p)))=>{progress.copied_items+=p.copied_items;progress.copied_bytes+=p.copied_bytes;next_phase=Some(Phase::Prefix(cursor));},Ok(None)=>return Err(ValueError::invariant("funded entropy admission stalled")),Err(e)=>result=Some(Err(WebpPreludeError::Entropy(e)))},
            Phase::Prefix(cursor)=>match cursor.advance(false,effect)?{Ok(Some(turn))=>{progress.copied_items+=turn.progress.copied_items;progress.copied_bytes+=turn.progress.copied_bytes;if let Some(outcome)=turn.outcome{match outcome{Ok(prefix) if !prefix.has_meta_image=>{self.next=prefix.next_bit;result=Some(Ok(WebpPrelude{payload:self.payload.expect("RIFF payload"),header:self.header.expect("VP8L header"),cache_bits:prefix.cache_bits,subtract_green:self.seen&4!=0,next_bit:self.next}));},Ok(_)=>result=Some(Err(WebpPreludeError::MetaGroups)),Err(e)=>result=Some(Err(WebpPreludeError::Entropy(e)))}}},Ok(None)=>return Err(ValueError::invariant("funded entropy turn stalled")),Err(e)=>result=Some(Err(WebpPreludeError::Entropy(e)))},
            Phase::Done=>unreachable!(),
        }
        if let Some(phase)=next_phase{self.phase=phase;}if let Some(outcome)=result{self.outcome=Some(outcome);self.phase=Phase::Done;}
        Ok(Ok(Some(WebpPreludeTurn{progress,outcome:self.outcome})))
    }
}

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;
