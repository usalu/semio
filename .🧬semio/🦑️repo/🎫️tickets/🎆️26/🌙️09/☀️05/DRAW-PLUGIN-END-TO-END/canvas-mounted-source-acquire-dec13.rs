//! 📥 Copies separately witnessed mounted Canvas sources into private funded owners.

use std::{alloc::{Layout,alloc},mem::{ManuallyDrop,size_of}};
use semio_framework_job::RetainedCloneProgress;
use semio_framework_value::{RetainedAllocationEffect,ValueError};
use semio_ui_wgpu_hosting::scene_slots::{SceneSlot,SlotContent};

const CHUNK:usize=1024;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum CanvasSourceAcquireStep { Pending, Ready, Stale, Invalid, Closed }
#[derive(Clone,Copy,PartialEq,Eq)]
enum Phase { Copy,Ready,Closing,Closed }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum CanvasSourceLane { Base,Overlay,Raster }

/// 🪪 Names the candidate node and revision whose bytes were acquired.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct CanvasMountedSourceClaim {
    pub node:semio_ui_arena::NodeId,
    pub document:ui_contract::UiNodeId,
    pub window_generation:u64,
    pub document_generation:u64,
    pub component_generation:u64,
    pub content_revision:u64,
}

/// 🪪 Pins the mounted slot and its scene-content revision for the original frame session.
pub struct CanvasMountedSourceAcquire {
    node:semio_ui_arena::NodeId, document:ui_contract::UiNodeId, window_generation:u64,document_generation:u64,
    component_generation:u64,content_revision:u64,lengths:[Option<usize>;3],index:usize,
    active:ManuallyDrop<Option<Vec<u8>>>,outputs:ManuallyDrop<[Option<String>;3]>,phase:Phase,
}
fn sources<'a>(slot:&'a SceneSlot<'_>)->Option<[Option<&'a str>;3]>{
    let SlotContent::Scene(scene)=&slot.content else{return None};if scene.component_kind!=semio_ui_declaration::ui::SurfaceKind::Canvas2d{return None}let canvas=scene.canvas_2d.as_ref()?;
    Some([Some(canvas.layers_json.as_str()),canvas.overlay_layers_json.as_deref(),canvas.raster_sources_json.as_deref()])
}
fn pay(effect:&mut RetainedAllocationEffect<'_>,bytes:usize,work:u64)->Result<bool,ValueError>{let g=effect.grant();if g.maximum_items==0||g.maximum_copy_bytes<bytes||g.maximum_depth==0||effect.remaining_work_units()?<work{return Ok(false)}effect.performed(work)}
fn receipt(bytes:usize)->RetainedCloneProgress{RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}}

impl CanvasMountedSourceAcquire {
    pub fn ready_claim(&self)->Option<CanvasMountedSourceClaim>{
        (self.phase==Phase::Ready).then_some(CanvasMountedSourceClaim{node:self.node,document:self.document,window_generation:self.window_generation,document_generation:self.document_generation,component_generation:self.component_generation,content_revision:self.content_revision})
    }
    pub fn begin_original(slot:&SceneSlot<'_>,window_generation:u64,document_generation:u64,maximum_bytes:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(Self,RetainedCloneProgress)>,ValueError>{
        let Some(document)=slot.document_id else{return Ok(None)};let Some(source)=sources(slot)else{return Ok(None)};let lengths=source.map(|s|s.map(str::len));
        let Some(total)=lengths.into_iter().flatten().try_fold(0usize,usize::checked_add)else{return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::OwnershipLimit,"mounted source extent overflow"))};if total>maximum_bytes{return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::OwnershipLimit,"mounted source exceeds admitted limit"))}let bytes=size_of::<Self>();if !pay(effect,bytes,1)?{return Ok(None)}
        Ok(Some((Self{node:slot.node,document,window_generation,document_generation,component_generation:slot.component_generation,content_revision:slot.content_revision,lengths,index:0,active:ManuallyDrop::new(None),outputs:ManuallyDrop::new([None,None,None]),phase:Phase::Copy},receipt(bytes))))
    }
    fn current<'a>(&self,slot:&'a SceneSlot<'_>,window_generation:u64,document_generation:u64)->Option<[Option<&'a str>;3]>{
        if slot.node!=self.node||slot.document_id!=Some(self.document)||slot.component_generation!=self.component_generation||slot.content_revision!=self.content_revision||window_generation!=self.window_generation||document_generation!=self.document_generation{return None}
        let source=sources(slot)?;if source.map(|s|s.map(str::len))!=self.lengths{return None}Some(source)
    }
    pub fn step_original(&mut self,slot:&SceneSlot<'_>,window_generation:u64,document_generation:u64,effect:&mut RetainedAllocationEffect<'_>)->Result<(CanvasSourceAcquireStep,RetainedCloneProgress),ValueError>{
        use CanvasSourceAcquireStep as S;if self.phase==Phase::Ready{return Ok((S::Ready,Default::default()))}if self.phase!=Phase::Copy{return Ok((S::Closed,Default::default()))}
        let Some(source)=self.current(slot,window_generation,document_generation)else{return Ok((S::Stale,Default::default()))};
        let overhead=size_of::<Self>();if self.index==3{if !pay(effect,overhead,1)?{return Ok((S::Pending,Default::default()))}self.phase=Phase::Ready;return Ok((S::Pending,receipt(overhead)))}
        let Some(text)=source[self.index]else{if !pay(effect,overhead,1)?{return Ok((S::Pending,Default::default()))}self.index+=1;return Ok((S::Pending,receipt(overhead)))};
        if self.active.is_none(){let g=effect.grant();let len=text.len();if g.maximum_items==0||g.maximum_copy_bytes<overhead||g.maximum_capacity_bytes<len||g.maximum_depth==0||effect.actual().is_some()||!effect.performed(1)?{return Ok((S::Pending,Default::default()))}let mut buffer=Vec::new();if len!=0{let layout=Layout::array::<u8>(len).map_err(|_|ValueError::invariant("mounted source extent overflow"))?;let p=unsafe{alloc(layout)};*effect.actual()=Some(if p.is_null(){0}else{layout.size()});if p.is_null(){return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::AllocationFailed,"mounted source allocation refused").with_retained_progress(receipt(overhead)))}buffer=unsafe{Vec::from_raw_parts(p,0,len)}}*self.active=Some(buffer);return Ok((S::Pending,RetainedCloneProgress{retained_capacity_bytes:len,..receipt(overhead)}))}
        let buffer=self.active.as_mut().expect("mounted source buffer");let start=buffer.len();if start==text.len(){if !pay(effect,overhead,1)?{return Ok((S::Pending,Default::default()))}let buffer=self.active.take().expect("complete UTF-8 bytes");self.outputs[self.index]=Some(unsafe{String::from_utf8_unchecked(buffer)});self.index+=1;return Ok((S::Pending,receipt(overhead)))}
        if !text.is_char_boundary(start){return Ok((S::Stale,Default::default()))}let g=effect.grant();let available=g.maximum_copy_bytes.saturating_sub(overhead).min(CHUNK).min(usize::try_from(effect.remaining_work_units()?).unwrap_or(usize::MAX));let mut end=start.saturating_add(available).min(text.len());while end>start&&!text.is_char_boundary(end){end-=1}if end==start{return Ok((S::Pending,Default::default()))}let count=end-start;if !pay(effect,overhead+count,count as u64)?{return Ok((S::Pending,Default::default()))}buffer.extend_from_slice(&text.as_bytes()[start..end]);Ok((S::Pending,receipt(overhead+count)))
    }
    pub fn matches_original(&self,slot:&SceneSlot<'_>,window_generation:u64,document_generation:u64)->bool{self.current(slot,window_generation,document_generation).is_some()}
    pub fn take_original(&mut self,lane:CanvasSourceLane,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(String,RetainedCloneProgress)>,ValueError>{let index=match lane{CanvasSourceLane::Base=>0,CanvasSourceLane::Overlay=>1,CanvasSourceLane::Raster=>2};let bytes=size_of::<Self>()+size_of::<String>();if self.phase!=Phase::Ready||self.outputs[index].is_none()||!pay(effect,bytes,1)?{return Ok(None)}Ok(self.outputs[index].take().map(|value|(value,receipt(bytes))))}
    pub fn begin_close_original(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{if matches!(self.phase,Phase::Closing|Phase::Closed){return Ok(None)}let bytes=size_of::<Self>();if !pay(effect,bytes,1)?{return Ok(None)}self.phase=Phase::Closing;Ok(Some(receipt(bytes)))}
    pub fn close_step_original(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<(CanvasSourceAcquireStep,RetainedCloneProgress),ValueError>{
        use CanvasSourceAcquireStep as S;if self.phase==Phase::Closed{return Ok((S::Closed,Default::default()))}if self.phase!=Phase::Closing{return Err(ValueError::invariant("mounted source close not begun"))}
        let lane=self.outputs.iter().position(Option::is_some);let release=if let Some(i)=lane{self.outputs[i].as_ref().unwrap().capacity()}else{self.active.as_ref().map_or(0,Vec::capacity)};let bytes=size_of::<Self>()+size_of::<String>();let g=effect.grant();if g.maximum_release_bytes<release||!pay(effect,bytes,1)?{return Ok((S::Pending,Default::default()))}
        if let Some(i)=lane{drop(self.outputs[i].take())}else if self.active.is_some(){drop(self.active.take())}else{self.phase=Phase::Closed}
        Ok((S::Pending,RetainedCloneProgress{released_bytes:release,..receipt(bytes)}))
    }
}
impl Drop for CanvasMountedSourceAcquire{fn drop(&mut self){if self.phase!=Phase::Closed{assert!(std::thread::panicking(),"mounted source owner must close");return}unsafe{ManuallyDrop::drop(&mut self.active);ManuallyDrop::drop(&mut self.outputs);}}}
