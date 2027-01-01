//! 🖼️ Retained RGB8 primary-layer pixel and mask pages.
use semio_s_artifact_stdio_psd::{PsdColorMode,PsdError,PsdRect,PsdSourceSpan,PsdVersion};
use semio_s_artifact_stdio_psd_document_plan::PsdDocumentPlan;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetirementDemand,ValueError};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use std::mem::size_of;
#[path = "🗜️rle/🦀️.rs"]
mod rle;
use rle::RlePlane;
#[path = "🗜️zip/🦀️.rs"]
mod zip;
use zip::ZipPlane;
use semio_framework_deflate::{RetainedInflateCloseStep,RetainedInflateFundedError};
#[path = "✅️semantics/🦀️.rs"]
mod semantics;
pub use semantics::*;

const PAGE_PIXELS:usize=1024;
const TURN_PIXELS:usize=256;
#[derive(semio_framework_value::RetireOwned)]
enum Channel { Raw(PsdSourceSpan),Rle(RlePlane),Zip(ZipPlane) }
/// 🌓️ Identifies a colour or user-mask sample page.
#[derive(Clone,Copy,Debug,PartialEq,Eq,semio_framework_value::RetireOwned)]
pub enum PsdLayerPageKind { Pixels,Mask }
/// 🖼️ One paid page of straight RGBA8 or mask samples; `offset` counts pixels in `rect`, not bytes.
#[derive(semio_framework_value::RetireOwned)]
pub struct PsdLayerPage { pub layer:usize,pub kind:PsdLayerPageKind,pub rect:PsdRect,pub offset:usize,pub pixels:Vec<u8> }
/// 📊️ Reports the private layer cursor and page handoff.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct PsdRgb8DocumentProgress { pub layer:usize,pub phase:u8,pub offset:usize,pub plane:usize,pub plane_progress:usize,pub work:u64,pub page_ready:bool,pub done:bool }
/// 🌳️ One original plan and at most one private, funded RGB8 output page.
#[derive(semio_framework_value::RetireOwned)]
pub struct PsdRgb8DocumentCursor {
    plan:Option<PsdDocumentPlan>,validation_id:Option<usize>,layer:usize,entry:usize,channels:[Option<Channel>;5],
    rect:PsdRect,mask_rect:Option<PsdRect>,pixel_count:usize,mask_count:usize,offset:usize,kind:PsdLayerPageKind,
    page:Vec<u8>,scratch:Vec<u8>,page_start:usize,page_samples:usize,plane_slot:usize,plane_copied:usize,close_slot:usize,declared_bytes:usize,retained_capacity:usize,maximum_decoded_bytes:usize,
    phase:u8,faulted:bool,cancelled:bool,failure:Option<ValueError>,completed_work:u64,last_items:usize,last_copy:usize,last_capacity:usize,last_release:usize,
}
fn checked_rect(rect:PsdRect,maximum:u32,nonempty:bool)->Result<usize,PsdError> {
    if rect.right<rect.left || rect.bottom<rect.top { return Err(PsdError::Malformed("layer rectangle")) }
    let (width,height)=(rect.width(),rect.height());
    if width>maximum as usize || height>maximum as usize { return Err(PsdError::Limit { what:"layer side in pixels",requested:width.max(height) as u64,limit:maximum as u64 }) }
    if nonempty && (width==0 || height==0) { return Err(PsdError::Malformed("empty Raw layer")) }
    width.checked_mul(height).ok_or(PsdError::Malformed("layer extent"))
}
fn u32_at(bytes:&[u8],at:usize)->Result<u32,PsdError> { let value=bytes.get(at..at.checked_add(4).ok_or(PsdError::Malformed("layer extra"))?).ok_or(PsdError::Truncated("layer extra"))?;Ok(u32::from_be_bytes(value.try_into().unwrap())) }
fn i32_at(bytes:&[u8],at:usize)->Result<i32,PsdError> { Ok(u32_at(bytes,at)? as i32) }
fn mask_rect(extra:&[u8])->Result<Option<PsdRect>,PsdError> {
    let length=u32_at(extra,0)? as usize;let end=4_usize.checked_add(length).filter(|end|*end<=extra.len()).ok_or(PsdError::Truncated("layer mask"))?;
    let rect=if length==0 { None } else { if length<18 { return Err(PsdError::Truncated("layer mask")) }Some(PsdRect { top:i32_at(extra,4)?,left:i32_at(extra,8)?,bottom:i32_at(extra,12)?,right:i32_at(extra,16)? }) };
    let blending=u32_at(extra,end)? as usize;let at=end.checked_add(4).and_then(|n|n.checked_add(blending)).filter(|n|*n<extra.len()).ok_or(PsdError::Truncated("layer blending ranges"))?;
    let name=usize::from(extra[at]);let padded=(4-(name+1)%4)%4;at.checked_add(1).and_then(|n|n.checked_add(name)).and_then(|n|n.checked_add(padded)).filter(|n|*n<=extra.len()).ok_or(PsdError::Truncated("layer name"))?;
    Ok(rect)
}
impl PsdRgb8DocumentCursor {
    /// 📏️ Quotes the inline owner construction size.
    pub const fn construction_copy_bytes()->usize { size_of::<Self>() }
    /// 🎟️ Takes an unvalidated primary plan for private codec-level decoding.
    pub fn new_unvalidated(plan:PsdDocumentPlan,maximum_decoded_bytes:usize)->Result<Self,(PsdError,PsdDocumentPlan)> {
        let header=plan.header();if header.source_color_mode!=PsdColorMode::Rgb { return Err((PsdError::UnsupportedColorMode(header.source_color_mode.code()),plan)) }if header.depth!=8 { return Err((PsdError::UnsupportedDepth(header.depth),plan)) }Ok(Self::build(plan,None,maximum_decoded_bytes))
    }
    /// ✅️ Takes a complete semantic proof and its original primary plan.
    pub fn new_validated(validated:PsdValidatedPlan,maximum_decoded_bytes:usize)->Result<Self,(PsdError,PsdValidatedPlan)> {
        let header=validated.header();if header.source_color_mode!=PsdColorMode::Rgb { return Err((PsdError::UnsupportedColorMode(header.source_color_mode.code()),validated)) }if header.depth!=8 { return Err((PsdError::UnsupportedDepth(header.depth),validated)) }let (plan,id)=validated.into_parts();Ok(Self::build(plan,Some(id),maximum_decoded_bytes))
    }
    fn build(plan:PsdDocumentPlan,validation_id:Option<usize>,maximum_decoded_bytes:usize)->Self {
        Self { plan:Some(plan),validation_id,layer:0,entry:0,channels:std::array::from_fn(|_|None),rect:PsdRect { top:0,left:0,bottom:0,right:0 },mask_rect:None,pixel_count:0,mask_count:0,offset:0,kind:PsdLayerPageKind::Pixels,page:Vec::new(),scratch:Vec::new(),page_start:0,page_samples:0,plane_slot:0,plane_copied:0,close_slot:0,declared_bytes:0,retained_capacity:0,maximum_decoded_bytes,phase:0,faulted:false,cancelled:false,failure:None,completed_work:0,last_items:0,last_copy:0,last_capacity:0,last_release:0 }
    }
    /// 🧷️ Borrows the one original encoded allocation.
    pub fn source_bytes(&self)->&[u8] { self.plan.as_ref().map_or(&[],PsdDocumentPlan::source_bytes) }
    /// 📐️ Reads the document dimensions from its retained validated source plan.
    pub fn extent(&self) -> Option<(u32, u32)> {
        let header = self.plan.as_ref()?.header();
        Some((header.width, header.height))
    }
    /// 🔍️ Borrows the current private page, including incomplete pixels.
    pub fn page_bytes(&self)->&[u8] { &self.page }
    /// 🚦️ Reports bounded progress and whether a paid page can move.
    pub fn progress(&self)->PsdRgb8DocumentProgress { PsdRgb8DocumentProgress { layer:self.layer,phase:self.phase,offset:self.offset,plane:self.plane_slot,plane_progress:self.plane_copied,work:self.completed_work,page_ready:self.phase==4&&!self.faulted&&!self.cancelled,done:self.phase==6&&!self.faulted&&!self.cancelled } }
    fn count(&self)->usize { if self.kind==PsdLayerPageKind::Pixels { self.pixel_count } else { self.mask_count } }
    fn stride(&self)->usize { if self.kind==PsdLayerPageKind::Pixels { 4 } else { 1 } }
    /// 🧮️ Quotes the minimum work for the next indivisible action.
    pub fn next_work_units(&self)->u64 { if self.faulted||self.cancelled||matches!(self.phase,4|6|7) { 0 } else if self.phase==8 && (self.rle_step_ready()||self.zip_step_ready()) { 2 } else { 1 } }
    fn plane_done(&self)->bool { self.plane_copied==self.page_samples && match self.channels[self.plane_slot].as_ref() { Some(Channel::Rle(plane))=>!plane.needs_drain(),Some(Channel::Zip(plane))=>!plane.needs_drain(),_=>true } }
    fn rle_step_ready(&self)->bool { self.phase==8 && !self.plane_done() && self.scratch.capacity()!=0 && matches!(self.channels[self.plane_slot].as_ref(),Some(Channel::Rle(plane)) if plane.active()) }
    fn zip_step_ready(&self)->bool { self.phase==8 && !self.plane_done() && matches!(self.channels[self.plane_slot].as_ref(),Some(Channel::Zip(plane)) if plane.funding_demand().is_none()) }
    /// ⛽️ Quotes the next metadata action, page allocation or sample copy.
    pub fn next_demand(&self)->RetirementDemand {
        if self.faulted||self.cancelled||matches!(self.phase,4|6|7) { return Default::default() }
        if self.phase==8 && !self.plane_done() { if let Some(Channel::Zip(plane))=self.channels[self.plane_slot].as_ref() { if let Some((mut demand,_))=plane.funding_demand() { demand.depth=demand.depth.saturating_add(1);return demand }return RetirementDemand { copy_bytes:plane.copy_demand(),depth:2,..Default::default() } } }
        if self.phase==5 && self.close_slot<5 { if let Some(Channel::Zip(plane))=self.channels[self.close_slot].as_ref() { if !plane.terminal_empty() { let mut demand=plane.close_demand();demand.depth=demand.depth.saturating_add(1);return demand } } }
        let (copy_bytes,capacity_bytes)=match self.phase {
            0=>(size_of::<PsdDocumentPlan>()+size_of::<PsdRect>()*2+size_of::<[Option<Channel>;5]>()+32,0),1=>(size_of::<Channel>()+64,0),
            2 if self.offset<self.count()=>(size_of::<Vec<u8>>(),(self.count()-self.offset).min(PAGE_PIXELS)*self.stride()),
            2=>(size_of::<usize>()*2,0),3=>(self.stride(),0),5=>(size_of::<Channel>()+size_of::<usize>(),0),
            8 if self.channels[self.plane_slot].is_none() || self.plane_done()=>(size_of::<usize>()*2,0),
            8 if matches!(self.channels[self.plane_slot].as_ref(),Some(Channel::Raw(_)))=>(1,0),
            8 if self.scratch.capacity()==0=>(size_of::<Vec<u8>>(),1),
            8 if self.rle_step_ready()=>(size_of::<RlePlane>()+size_of::<Vec<u8>>()+2,0),
            8=>(size_of::<RlePlane>()+8,0),_ => (0,0),
        };RetirementDemand { copy_bytes,capacity_bytes,depth:2,..Default::default() }
    }
    /// 🧾️ Reports the last paid action, including allocation failure custody.
    pub fn last_turn_progress(&self)->RetainedCloneProgress { RetainedCloneProgress { copied_items:self.last_items,copied_bytes:self.last_copy,retained_capacity_bytes:self.last_capacity,released_bytes:self.last_release,..Default::default() } }
    fn remaining(&mut self,effect:&RetainedAllocationEffect<'_>)->Result<u64,PsdError> { match effect.remaining_work_units() { Ok(value)=>Ok(value),Err(error)=>{self.failure=Some(error);self.faulted=true;Err(PsdError::Malformed("RGB8 document work receipt"))} } }
    fn performed(&mut self,effect:&mut RetainedAllocationEffect<'_>,work:u64)->Result<bool,PsdError> { match effect.performed(work) { Ok(true)=>{let Some(total)=self.completed_work.checked_add(work) else {self.faulted=true;return Err(PsdError::Malformed("RGB8 document work total"))};self.completed_work=total;Ok(true)},Ok(false)=>Ok(false),Err(error)=>{self.failure=Some(error);self.faulted=true;Err(PsdError::Malformed("RGB8 document work receipt"))} } }
    /// ▶️ Advances one paid metadata action, allocation or bounded sample turn.
    pub fn advance(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<(PsdRgb8DocumentProgress,RetainedCloneProgress),PsdError> { self.advance_while(effect,&mut || true) }
    /// ⏱️ Stops before the next metadata action or sample when the checkpoint closes.
    pub fn advance_while(&mut self,effect:&mut RetainedAllocationEffect<'_>,keep_going:&mut dyn FnMut()->bool)->Result<(PsdRgb8DocumentProgress,RetainedCloneProgress),PsdError> {
        self.last_items=0;self.last_copy=0;self.last_capacity=0;self.last_release=0;if self.cancelled { return Err(PsdError::Cancelled) }if self.faulted { return Err(PsdError::Malformed("RGB8 document cursor")) }
        if matches!(self.phase,4|6|7) || !keep_going() { return Ok((self.progress(),self.last_turn_progress())) }
        let demand=self.next_demand();let grant=effect.grant();let remaining=self.remaining(effect)?;
        if grant.maximum_items==0 || !retained_clone_grant_admits(grant,demand) || remaining==0 || (demand.capacity_bytes!=0&&effect.actual().is_some()) { return Ok((self.progress(),self.last_turn_progress())) }
        if self.phase==3 {
            let stride=self.stride();let limit=(self.page_samples-self.page.len()/stride).min(grant.maximum_items).min(grant.maximum_copy_bytes/stride).min(remaining.min(TURN_PIXELS as u64) as usize);
            while self.last_items<limit && keep_going() { if !self.performed(effect,1)? { break }if self.kind==PsdLayerPageKind::Pixels { self.page.extend_from_slice(&[0,0,0,255]); }else { self.page.push(0); }self.last_items+=1;self.last_copy+=stride; }
            if self.page.len()==self.page_samples*stride { self.plane_slot=if self.kind==PsdLayerPageKind::Pixels { 0 }else { 4 };self.plane_copied=0;self.phase=8; }return Ok((self.progress(),self.last_turn_progress()))
        }
        if self.phase==8 {
            let slot=self.plane_slot;
            if self.channels[slot].is_none() || self.plane_done() { if !self.performed(effect,1)? { return Ok((self.progress(),self.last_turn_progress())) }self.last_items=1;self.last_copy=demand.copy_bytes;if self.kind==PsdLayerPageKind::Pixels && slot<3 { self.plane_slot+=1;self.plane_copied=0; }else { self.offset+=self.page_samples;self.phase=4; }return Ok((self.progress(),self.last_turn_progress())) }
            if let Some(Channel::Raw(span))=self.channels[slot].as_ref() {
                let span=*span;let limit=(self.page_samples-self.plane_copied).min(grant.maximum_items).min(grant.maximum_copy_bytes).min(remaining.min(TURN_PIXELS as u64) as usize);
                while self.last_items<limit && keep_going() { if !self.performed(effect,1)? { break }let byte=self.plan.as_ref().unwrap().source_bytes()[span.start+self.page_start+self.plane_copied];let target=if self.kind==PsdLayerPageKind::Pixels { self.plane_copied*4+slot }else { self.plane_copied };self.page[target]=byte;self.plane_copied+=1;self.last_items+=1;self.last_copy+=1; }return Ok((self.progress(),self.last_turn_progress()))
            }
            if matches!(self.channels[slot].as_ref(),Some(Channel::Zip(_))) {
                let funding=match self.channels[slot].as_ref() { Some(Channel::Zip(plane))=>plane.funding_demand(),_=>None };
                if let Some((needed,work))=funding {
                    if remaining<work { return Ok((self.progress(),self.last_turn_progress())) }let Some(total)=self.retained_capacity.checked_add(needed.capacity_bytes) else {self.faulted=true;return Err(PsdError::Malformed("document capacity"))};if total>self.maximum_decoded_bytes {self.faulted=true;return Err(PsdError::Limit { what:"inflate history capacity",requested:total as u64,limit:self.maximum_decoded_bytes as u64 })}
                    let turn=match self.channels[slot].as_mut() { Some(Channel::Zip(plane))=>plane.reserve(effect),_=>unreachable!() };let Some(completed)=u64::try_from(turn.work).ok().and_then(|work|self.completed_work.checked_add(work)) else {self.faulted=true;return Err(PsdError::Malformed("RGB8 document work total"))};self.completed_work=completed;
                    let receipt=match turn.result { Ok(receipt)=>receipt,Err(RetainedInflateFundedError::Allocation { progress,.. })=>{self.last_items=progress.copied_items;self.last_copy=progress.copied_bytes;self.last_capacity=progress.retained_capacity_bytes;self.retained_capacity=self.retained_capacity.saturating_add(self.last_capacity);self.faulted=true;return Err(PsdError::Limit { what:"inflate history capacity",requested:self.retained_capacity as u64,limit:self.maximum_decoded_bytes as u64 })},Err(RetainedInflateFundedError::Work(error))=>{self.failure=Some(error);self.faulted=true;return Err(PsdError::Malformed("inflate history work receipt"))} };
                    self.last_items=receipt.copied_items;self.last_copy=receipt.copied_bytes;self.last_capacity=receipt.retained_capacity_bytes;let Some(total)=self.retained_capacity.checked_add(self.last_capacity) else {self.faulted=true;return Err(PsdError::Malformed("document capacity"))};self.retained_capacity=total;if total>self.maximum_decoded_bytes {self.faulted=true;return Err(PsdError::Limit { what:"inflate history capacity",requested:total as u64,limit:self.maximum_decoded_bytes as u64 })}return Ok((self.progress(),self.last_turn_progress()))
                }
                if remaining<2 { return Ok((self.progress(),self.last_turn_progress())) }let source=self.plan.as_ref().unwrap().source_bytes();let (run,result)=match self.channels[slot].as_mut() {Some(Channel::Zip(plane))=>plane.step(source,grant.maximum_items,grant.maximum_copy_bytes,remaining,keep_going),_=>unreachable!()};let work=run.work+run.written as u64;self.last_items=run.actions;self.last_copy=run.copy_bytes;if work!=0 && !self.performed(effect,work)? {self.faulted=true;return Err(PsdError::Malformed("inflate work receipt"))}let byte=match result {Ok(value)=>value,Err(error)=>{self.faulted=true;return Err(error)}};if let Some(byte)=byte {if self.plane_copied>=self.page_samples {self.faulted=true;return Err(PsdError::Malformed("ZIP page extent"))}let target=if self.kind==PsdLayerPageKind::Pixels {self.plane_copied*4+slot}else{self.plane_copied};self.page[target]=byte;self.plane_copied+=1;}return Ok((self.progress(),self.last_turn_progress()))
            }
            if self.scratch.capacity()==0 { if !self.performed(effect,1)? { return Ok((self.progress(),self.last_turn_progress())) }self.last_items=1;self.last_copy=demand.copy_bytes;let result=self.scratch.try_reserve_exact(1).map_err(|_|PsdError::Limit { what:"PackBits scratch memory",requested:1,limit:0 });if let Err(error)=result { self.faulted=true;return Err(error) }self.last_capacity=self.scratch.capacity();*effect.actual()=Some(self.last_capacity);let Some(total)=self.retained_capacity.checked_add(self.last_capacity) else { self.faulted=true;return Err(PsdError::Malformed("document capacity")) };self.retained_capacity=total;if self.last_capacity>grant.maximum_capacity_bytes || self.retained_capacity>self.maximum_decoded_bytes { self.faulted=true;return Err(PsdError::Limit { what:"PackBits scratch capacity",requested:self.retained_capacity as u64,limit:self.maximum_decoded_bytes as u64 }) }return Ok((self.progress(),self.last_turn_progress())) }
            let active=matches!(self.channels[slot].as_ref(),Some(Channel::Rle(plane)) if plane.active());
            if !active { if !self.performed(effect,1)? { return Ok((self.progress(),self.last_turn_progress())) }self.last_items=1;self.last_copy=demand.copy_bytes;let source=self.plan.as_ref().unwrap().source_bytes();let result=match self.channels[slot].as_mut() { Some(Channel::Rle(plane))=>plane.start_row(source),_=>Err(PsdError::Malformed("PackBits channel")) };if let Err(error)=result { self.faulted=true;return Err(error) }return Ok((self.progress(),self.last_turn_progress())) }
            let overhead=size_of::<RlePlane>()+size_of::<Vec<u8>>();let limit=grant.maximum_items.min(grant.maximum_copy_bytes.saturating_sub(overhead)/2).min((remaining/2).min(128) as usize);
            while self.last_items<limit && keep_going() {
                if self.plane_done() { break }if !self.performed(effect,2)? { break }
                let source=self.plan.as_ref().unwrap().source_bytes();let result=match self.channels[slot].as_mut() { Some(Channel::Rle(plane))=>plane.step(source,&mut self.scratch),_=>Err(PsdError::Malformed("PackBits channel")) };
                self.last_items+=1;self.last_copy=overhead+self.last_items*2;let byte=match result { Ok(value)=>value,Err(error)=>{self.faulted=true;return Err(error)} };
                if let Some(byte)=byte { if self.plane_copied>=self.page_samples { self.faulted=true;return Err(PsdError::Malformed("PackBits page extent")) }let target=if self.kind==PsdLayerPageKind::Pixels { self.plane_copied*4+slot }else { self.plane_copied };self.page[target]=byte;self.plane_copied+=1; }self.scratch.clear();if matches!(self.channels[slot].as_ref(),Some(Channel::Rle(plane)) if !plane.active()) { break }
            }return Ok((self.progress(),self.last_turn_progress()))
        }
        if self.phase==5 && self.close_slot<5 {
            let needs_close=matches!(self.channels[self.close_slot].as_ref(),Some(Channel::Zip(plane)) if !plane.terminal_empty());
            if needs_close {let (step,work)=match self.channels[self.close_slot].as_mut() {Some(Channel::Zip(plane))=>{let step=plane.close_step(grant.maximum_items.min(remaining as usize),grant.maximum_release_bytes);(step,plane.close_work())},_=>unreachable!()};if work==0 {return Ok((self.progress(),self.last_turn_progress()))}if !self.performed(effect,work)? {self.faulted=true;return Err(PsdError::Malformed("inflate close work receipt"))}self.last_items=1;self.last_release=match step {RetainedInflateCloseStep::Complete=>0,RetainedInflateCloseStep::Pending { released_bytes,.. }=>released_bytes};let Some(total)=self.retained_capacity.checked_sub(self.last_release) else {self.faulted=true;return Err(PsdError::Malformed("inflate close capacity"))};self.retained_capacity=total;return Ok((self.progress(),self.last_turn_progress()))}
        }
        if !self.performed(effect,1)? { return Ok((self.progress(),self.last_turn_progress())) }self.last_items=1;self.last_copy=demand.copy_bytes;
        let result:Result<(),PsdError>=(|| { match self.phase {
            0 => { let plan=self.plan.as_ref().unwrap();if self.layer==plan.layer_count() { self.phase=6; }else { let layer=plan.layer(self.layer).ok_or(PsdError::Malformed("layer plan"))?;self.rect=layer.record.rect;self.pixel_count=checked_rect(self.rect,plan.header().version.maximum_dimension(),true)?;self.mask_rect=mask_rect(&plan.source_bytes()[layer.record.extra.start..layer.record.extra.end])?;self.mask_count=match self.mask_rect { Some(rect)=>checked_rect(rect,plan.header().version.maximum_dimension(),false)?,None=>0 };self.channels=std::array::from_fn(|_|None);self.entry=layer.channels_start;self.phase=1; } },
            1 => { let plan=self.plan.as_ref().unwrap();let layer=plan.layer(self.layer).ok_or(PsdError::Malformed("layer plan"))?;if self.entry==layer.channels_end {
                if self.channels[..3].iter().any(Option::is_none) { return Err(PsdError::Malformed("missing RGB layer channels")) }
                let pixels=self.pixel_count.checked_mul(4).ok_or(PsdError::Malformed("layer extent"))?;let mask=if self.channels[4].is_some() { self.mask_count } else { 0 };let total=pixels.checked_add(mask).and_then(|n|self.declared_bytes.checked_add(n)).ok_or(PsdError::Malformed("document output extent"))?;if total>self.maximum_decoded_bytes { return Err(PsdError::Limit { what:"document decoded bytes",requested:total as u64,limit:self.maximum_decoded_bytes as u64 }) }self.declared_bytes=total;self.kind=PsdLayerPageKind::Pixels;self.offset=0;self.phase=2;
            }else { let channel=plan.channel(self.entry).ok_or(PsdError::Malformed("channel plan"))?;let slot=match channel.id { 0..=2=>channel.id as usize,-1=>3,-2=>4,_=>return Err(PsdError::Malformed("unsupported layer channel")) };if self.channels[slot].is_some() { return Err(PsdError::Malformed("duplicate layer channel")) }if slot==4&&self.mask_rect.is_none() { return Err(PsdError::Malformed("mask channel without mask")) }let rect=if slot==4 { self.mask_rect.unwrap() }else { self.rect };let expected=if slot==4 { self.mask_count }else { self.pixel_count };let span=channel.span;let bytes=&plan.source_bytes()[span.start..span.end];if bytes.len()<2 { return Err(PsdError::Truncated("layer channel compression")) }let code=u16::from_be_bytes([bytes[0],bytes[1]]);let channel=match code { 0=>{if bytes.len()-2!=expected { return Err(PsdError::Malformed("Raw layer channel extent")) }Channel::Raw(PsdSourceSpan { start:span.start+2,end:span.end })},1=>Channel::Rle(RlePlane::new(span,rect.width(),rect.height(),if plan.header().version==PsdVersion::Psb { 4 }else { 2 })?),2|3=>Channel::Zip(ZipPlane::new(span,rect.width(),rect.height(),code==3,plan.source_bytes())?),other=>return Err(PsdError::UnsupportedCompression(other)) };self.channels[slot]=Some(channel);self.entry+=1; } },
            2 => { if self.offset==self.count() { if self.kind==PsdLayerPageKind::Pixels && self.channels[4].is_some() { self.kind=PsdLayerPageKind::Mask;self.offset=0; }else { self.close_slot=0;self.phase=5; } }else {
                let samples=(self.count()-self.offset).min(PAGE_PIXELS);let requested=samples*self.stride();self.page.try_reserve_exact(requested).map_err(|_|PsdError::Limit { what:"RGB8 output page memory",requested:requested as u64,limit:0 })?;self.last_capacity=self.page.capacity();*effect.actual()=Some(self.last_capacity);self.retained_capacity=self.retained_capacity.checked_add(self.last_capacity).ok_or(PsdError::Malformed("document capacity"))?;if self.last_capacity>grant.maximum_capacity_bytes || self.retained_capacity>self.maximum_decoded_bytes { return Err(PsdError::Limit { what:"RGB8 output page capacity",requested:self.retained_capacity as u64,limit:self.maximum_decoded_bytes as u64 }) }self.page_start=self.offset;self.page_samples=samples;self.phase=3; } },
            5 => { if self.close_slot<5 { self.channels[self.close_slot]=None;self.close_slot+=1; }else { self.layer+=1;self.phase=0; } },_=>return Err(PsdError::Malformed("RGB8 document phase")),
        }Ok(()) })();if let Err(error)=result { self.faulted=true;return Err(error) }Ok((self.progress(),self.last_turn_progress()))
    }
    /// 🌲️ Skips a validated group marker belonging to this exact semantic stream.
    pub fn skip_group(&mut self,event:&PsdSemanticLayer,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,PsdError> {
        if self.cancelled { return Err(PsdError::Cancelled) }if self.faulted||self.phase!=0 { return Err(PsdError::Malformed("group cursor phase")) }let id=self.validation_id.ok_or(PsdError::Malformed("unvalidated group marker"))?;if !event.belongs_to(id)||event.index()!=self.layer||event.kind()==PsdLayerKind::Pixel { return Err(PsdError::Malformed("foreign group marker")) }
        let copy=size_of::<PsdSemanticLayer>()+size_of::<usize>();let grant=effect.grant();if grant.maximum_items==0||grant.maximum_copy_bytes<copy||grant.maximum_depth<2||self.remaining(effect)?==0 { return Ok(None) }if !self.performed(effect,1)? { return Ok(None) }self.layer+=1;Ok(Some(RetainedCloneProgress { copied_items:1,copied_bytes:copy,..Default::default() }))
    }
    /// 📤️ Moves one complete page under the original movement grant.
    pub fn take_page(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(PsdLayerPage,RetainedCloneProgress)>,PsdError> {
        if self.cancelled { return Err(PsdError::Cancelled) }if !self.progress().page_ready { return Err(PsdError::Malformed("incomplete Raw page")) }let copy=size_of::<PsdLayerPage>();let grant=effect.grant();if grant.maximum_items==0 || grant.maximum_copy_bytes<copy || grant.maximum_depth<1 || self.remaining(effect)?==0 { return Ok(None) }if !self.performed(effect,1)? { return Ok(None) }
        let rect=if self.kind==PsdLayerPageKind::Pixels { self.rect } else { self.mask_rect.unwrap() };let page=PsdLayerPage { layer:self.layer,kind:self.kind,rect,offset:self.page_start,pixels:std::mem::take(&mut self.page) };self.page_samples=0;self.phase=2;Ok(Some((page,RetainedCloneProgress { copied_items:1,copied_bytes:copy,..Default::default() })))
    }
    /// 📦️ Moves the original plan only after all pages have been transferred.
    pub fn take_plan(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(PsdDocumentPlan,RetainedCloneProgress)>,PsdError> {
        if self.cancelled { return Err(PsdError::Cancelled) }if !self.progress().done { return Err(PsdError::Malformed("incomplete RGB8 document")) }let copy=size_of::<PsdDocumentPlan>();let grant=effect.grant();if grant.maximum_items==0 || grant.maximum_copy_bytes<copy || grant.maximum_depth<1 || self.remaining(effect)?==0 { return Ok(None) }if !self.performed(effect,1)? { return Ok(None) }let plan=self.plan.take().unwrap();self.phase=7;Ok(Some((plan,RetainedCloneProgress { copied_items:1,copied_bytes:copy,..Default::default() })))
    }
    /// 🛑️ Cancels while retaining the original plan and any private output page.
    pub fn cancel(&mut self) { self.cancelled=true; }
}
#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;
