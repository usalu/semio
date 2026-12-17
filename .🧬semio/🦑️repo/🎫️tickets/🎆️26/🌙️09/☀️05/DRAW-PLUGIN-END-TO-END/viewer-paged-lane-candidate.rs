//! 🚚 Ticket-only funded, owned Canvas2d lane resource preparation.
use std::fmt::{self,Write};
use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress};
use semio_s_artifact_draw_drawing_scene::identity::SceneIdentity;
use crate::window_resource::{WindowResource,WINDOW_RESOURCE_MAX_BYTES};

const OFFSET:u64=0xcbf2_9ce4_8422_2325;
const PRIME:u64=0x0000_0100_0000_01b3;
const KEY_MAX:usize=192;
const QUANTUM:usize=1024;
#[derive(Clone,Copy)]
pub struct Stamp{pub source:SceneIdentity,pub build:u64}
impl Stamp{fn matches(self,other:Self)->bool{self.build!=0&&self.build==other.build&&self.source.matches(other.source)}}
/// 🧩 Exact interval and address of one immutable lane segment.
pub struct Segment{pub start:usize,pub end:usize,pub resource:WindowResource}
/// 🧺 Owns a funded immutable lane and previously funded segment capacity.
pub struct LanePages{lane:String,window:String,surface:String,key:String,stamp:Stamp,segments:Vec<Segment>,start:usize,at:usize,end:usize,whole:u64,part:u64}
pub struct PreparedLane{pub lane:String,pub window:String,pub surface:String,pub key:String,pub stamp:Stamp,pub segments:Vec<Segment>,pub digest:u64}
struct FixedKey{bytes:[u8;256],len:usize}
impl Write for FixedKey{fn write_str(&mut self,s:&str)->fmt::Result{let end=self.len.checked_add(s.len()).ok_or(fmt::Error)?;if end>self.bytes.len(){return Err(fmt::Error)}self.bytes[self.len..end].copy_from_slice(s.as_bytes());self.len=end;Ok(())}}
impl LanePages{
 /// 🎟️ Consumes previously funded owners without cloning or growing them.
 pub fn admit(lane:String,window:String,surface:String,key:String,stamp:Stamp,segments:Vec<Segment>,grant:RetainedCloneGrant)->Result<(Self,RetainedCloneProgress),(String,String,String,String,Vec<Segment>)>{
  let valid=stamp.source.matches(stamp.source)&&stamp.build!=0&&!window.is_empty()&&!surface.is_empty()&&!key.is_empty()&&window.len().saturating_add(surface.len()).saturating_add(key.len())<=KEY_MAX&&segments.is_empty()&&grant.maximum_items>0&&grant.maximum_depth>0&&grant.maximum_copy_bytes>=std::mem::size_of::<Self>();
  if !valid{return Err((lane,window,surface,key,segments))}
  let mut end=lane.len().min(WINDOW_RESOURCE_MAX_BYTES);while !lane.is_char_boundary(end){end-=1}
  Ok((Self{lane,window,surface,key,stamp,segments,start:0,at:0,end,whole:OFFSET,part:OFFSET},RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<Self>(),..Default::default()}))
 }
 /// ▶️ Pays at most 1024 byte folds, or one segment publication, per call.
 pub fn step(&mut self,current:Stamp,units:usize,grant:RetainedCloneGrant)->Result<RetainedCloneProgress,()>{
  if !self.stamp.matches(current){return Err(())}
  if units==0||grant.maximum_items==0||grant.maximum_depth==0{return Ok(Default::default())}
  let bytes=std::mem::size_of::<usize>()+2*std::mem::size_of::<u64>();
  if grant.maximum_copy_bytes<bytes{return Ok(Default::default())}
  if self.at<self.end{
   let count=units.min(QUANTUM).min(self.end-self.at);
   for byte in &self.lane.as_bytes()[self.at..self.at+count]{self.whole=(self.whole^u64::from(*byte)).wrapping_mul(PRIME);self.part=(self.part^u64::from(*byte)).wrapping_mul(PRIME)}
   self.at+=count;return Ok(RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()})
  }
  if self.start==self.lane.len(){return Ok(Default::default())}
  if self.segments.len()==self.segments.capacity()||grant.maximum_copy_bytes<bytes+std::mem::size_of::<Segment>(){return Ok(Default::default())}
  let mut key=FixedKey{bytes:[0;256],len:0};
  write!(&mut key,"{}/{}/{}",self.surface,self.key,self.segments.len()).map_err(|_|())?;
  let key=std::str::from_utf8(&key.bytes[..key.len]).map_err(|_|())?;
  let resource=WindowResource{owner:WindowResource::owner_digest(&self.window,key),digest:self.part,bytes:(self.end-self.start) as u32};
  self.segments.push(Segment{start:self.start,end:self.end,resource});
  self.start=self.end;self.at=self.start;self.part=OFFSET;
  self.end=self.start.saturating_add(WINDOW_RESOURCE_MAX_BYTES).min(self.lane.len());while !self.lane.is_char_boundary(self.end){self.end-=1}
  Ok(RetainedCloneProgress{copied_items:1,copied_bytes:bytes+std::mem::size_of::<Segment>(),..Default::default()})
 }
 /// 📦 No partial lane escapes; the caller owns the old payload until this completes.
 pub fn finish(self,current:Stamp,grant:RetainedCloneGrant)->Result<(PreparedLane,RetainedCloneProgress),Self>{
  let bytes=std::mem::size_of::<PreparedLane>();
  if !self.stamp.matches(current)||self.start!=self.lane.len()||grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<bytes{return Err(self)}
  Ok((PreparedLane{lane:self.lane,window:self.window,surface:self.surface,key:self.key,stamp:self.stamp,segments:self.segments,digest:self.whole},RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))
 }
}
