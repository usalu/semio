//! 🔁️ Fixed-size directed-ring census before native topology reservation.
use super::{BrepSurface,SemioBrepSnapshot};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetirementDemand,ValueError,ValueRefusalKind};
use semio_framework_value::retained_clone::retained_clone_grant_admits;

/// ⛽️ Proposed ceiling for one fixed-size source scan; native measurement is required.
pub const CENSUS_WORK:u64=4096;
fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,"Unsupported or inconsistent BRep tetrahedron ring")}
fn text(x:&str)->bool{!x.is_empty()&&x.len()<=256}
fn find<'a>(ids:impl Iterator<Item=&'a str>,id:&str)->Result<usize,ValueError>{let mut found=None;for(i,x)in ids.enumerate(){if x==id{if found.is_some(){return Err(invalid())}found=Some(i)}}found.ok_or_else(invalid)}

/// 📍️ All indices refer to the unchanged source snapshot and preserve its original IDs.
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,semio_framework_value::RetireOwned)]
pub struct RingUse{pub source:u8,pub edge:u8,pub ring:u8,pub next:u8,pub prev:u8,pub mate:u8,pub start:u8,pub end:u8}
/// 📋️ Completed reservations with no native topology or owned heap values.
#[derive(Clone,Copy,Debug,PartialEq,Eq,semio_framework_value::RetireOwned)]
pub struct RingPlan{uses:[Option<RingUse>;12],source:usize,revision:u64}
impl RingPlan{
 /// 📋️ Borrows validated original use indices without permitting mutation.
 pub fn uses(&self)->&[Option<RingUse>;12]{&self.uses}
 /// 🔒️ Binds every source index to its original immutable snapshot revision.
 pub fn matches(&self,source:&SemioBrepSnapshot,revision:u64)->bool{self.source==std::ptr::from_ref(source) as usize&&self.revision==revision}
}
/// 🧵️ Holds partial fixed reservations; source revision must change on every source mutation.
#[derive(semio_framework_value::RetireOwned)]
pub struct RingCensus{source:usize,revision:u64,index:usize,preflight:usize,phase:u8,pos:usize,partial:RingUse,uses:[Option<RingUse>;12],cancelled:bool,taken:bool}
impl RingCensus{
 /// 🎟️ Starts only the four-face/six-edge/twelve-use profile.
 pub fn start(source:&SemioBrepSnapshot,revision:u64)->Result<Self,ValueError>{
  if source.vertices.len()!=4||source.edges.len()!=6||source.loops.len()!=4||source.faces.len()!=4||source.coedges.len()!=12{return Err(invalid())}
  Ok(Self{source:std::ptr::from_ref(source) as usize,revision,index:0,preflight:0,phase:0,pos:0,partial:RingUse::default(),uses:[None;12],cancelled:false,taken:false})
 }
 fn check(&self,source:&SemioBrepSnapshot,revision:u64)->Result<(),ValueError>{if self.source!=std::ptr::from_ref(source) as usize||self.revision!=revision||source.vertices.len()!=4||source.edges.len()!=6||source.loops.len()!=4||source.faces.len()!=4||source.coedges.len()!=12{return Err(invalid())}Ok(())}
 /// \u23F1\uFE0F Validates one bounded source row or one original-use relationship per funded turn.
 pub fn step(&mut self,source:&SemioBrepSnapshot,revision:u64,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{
  self.check(source,revision)?;if self.cancelled||self.taken{return Err(invalid())}if self.ready(){return Ok(Default::default())}
  let d=RetirementDemand{copy_bytes:std::mem::size_of::<RingUse>()+2*std::mem::size_of::<usize>()+1,depth:1,..Default::default()};
  if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<CENSUS_WORK{return Ok(Default::default())}if !effect.performed(CENSUS_WORK)?{return Ok(Default::default())}
  if self.phase==0{
   let i=self.preflight;
   if i<4{let v=&source.vertices[i];if !text(&v.id)||find(source.vertices.iter().map(|x|x.id.as_str()),&v.id)?!=i{return Err(invalid())}}
   else if i<10{let k=i-4;let e=&source.edges[k];if !text(&e.id)||!text(&e.start_vertex)||!text(&e.end_vertex)||find(source.edges.iter().map(|x|x.id.as_str()),&e.id)?!=k||source.vertices.iter().any(|v|v.id==e.id){return Err(invalid())}}
   else if i<14{let k=i-10;let r=&source.loops[k];if !text(&r.id)||r.edges.len()!=3||r.edges.iter().any(|e|!text(&e.edge))||find(source.loops.iter().map(|x|x.id.as_str()),&r.id)?!=k{return Err(invalid())}}
   else if i<18{let k=i-14;let f=&source.faces[k];if !text(&f.id)||!text(&f.outer_loop)||!f.inner_loops.is_empty()||!f.orientation||!matches!(&f.surface,BrepSurface::Plane{..})||find(source.faces.iter().map(|x|x.id.as_str()),&f.id)?!=k{return Err(invalid())}}
   else{let k=i-18;let c=&source.coedges[k];if !text(&c.id)||!text(&c.edge)||!text(&c.loop_id)||!text(&c.next)||!text(&c.prev)||c.pcurve.is_some()||find(source.coedges.iter().map(|x|x.id.as_str()),&c.id)?!=k{return Err(invalid())}}
   self.preflight+=1;if self.preflight==30{self.phase=1}
  }else{
   let row=&source.coedges[self.index];
   match self.phase{
    1=>{self.partial=RingUse{source:self.index as u8,..Default::default()};self.partial.edge=find(source.edges.iter().map(|x|x.id.as_str()),&row.edge)? as u8;self.phase=2},
    2=>{self.partial.ring=find(source.loops.iter().map(|x|x.id.as_str()),&row.loop_id)? as u8;self.phase=3},
    3=>{self.partial.next=find(source.coedges.iter().map(|x|x.id.as_str()),&row.next)? as u8;self.phase=4},
    4=>{self.partial.prev=find(source.coedges.iter().map(|x|x.id.as_str()),&row.prev)? as u8;self.phase=5},
    5=>{if source.faces.iter().filter(|f|f.outer_loop==row.loop_id).count()!=1{return Err(invalid())}let e=&source.edges[self.partial.edge as usize];let a=find(source.vertices.iter().map(|v|v.id.as_str()),&e.start_vertex)?;let b=find(source.vertices.iter().map(|v|v.id.as_str()),&e.end_vertex)?;if a==b{return Err(invalid())}self.partial.start=if row.forward{a as u8}else{b as u8};self.partial.end=if row.forward{b as u8}else{a as u8};self.phase=6},
    6=>{let cycle=&source.loops[self.partial.ring as usize].edges;let pos=cycle.iter().position(|x|x.edge==row.edge&&x.orientation==row.forward).ok_or_else(invalid)?;if cycle.iter().filter(|x|x.edge==row.edge&&x.orientation==row.forward).count()!=1{return Err(invalid())}let n=&source.coedges[self.partial.next as usize];let p=&source.coedges[self.partial.prev as usize];let ne=&cycle[(pos+1)%3];let pe=&cycle[(pos+2)%3];if n.loop_id!=row.loop_id||p.loop_id!=row.loop_id||n.prev!=row.id||p.next!=row.id||n.edge!=ne.edge||n.forward!=ne.orientation||p.edge!=pe.edge||p.forward!=pe.orientation{return Err(invalid())}self.pos=pos;self.phase=7},
    7=>{let e=&source.edges[self.partial.edge as usize];let n=&source.coedges[self.partial.next as usize];let next_edge=&source.edges[find(source.edges.iter().map(|x|x.id.as_str()),&n.edge)?];if (if row.forward{&e.end_vertex}else{&e.start_vertex})!=(if n.forward{&next_edge.start_vertex}else{&next_edge.end_vertex}){return Err(invalid())}self.phase=8},
    8=>{self.partial.mate=source.coedges.iter().enumerate().find(|(i,c)|*i!=self.index&&c.edge==row.edge).map(|(i,_)|i as u8).ok_or_else(invalid)?;self.phase=9},
    9=>{let mate=&source.coedges[self.partial.mate as usize];if source.coedges.iter().filter(|c|c.edge==row.edge).count()!=2||mate.forward==row.forward||mate.loop_id==row.loop_id{return Err(invalid())}self.uses[self.index]=Some(self.partial);self.index+=1;self.phase=if self.index==12{10}else{1}},
    _=>return Err(invalid()),
   }
  }
  Ok(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})
 }
 /// \u2705\uFE0F Every source row and all twelve uses were checked.
 pub fn ready(&self)->bool{!self.cancelled&&!self.taken&&self.phase==10}
 /// 🛑️ Keeps partial reservations private on cancellation.
 pub fn cancel(&mut self){self.cancelled=true}
 /// ✅️ The plan transfers only after every source use is validated.
 pub fn take(&mut self,source:&SemioBrepSnapshot,revision:u64,effect:&mut RetainedAllocationEffect<'_>)->Result<(Option<RingPlan>,RetainedCloneProgress),ValueError>{
  self.check(source,revision)?;if self.cancelled||self.taken||!self.ready(){return Err(invalid())}let d=RetirementDemand{copy_bytes:std::mem::size_of::<RingPlan>(),depth:1,..Default::default()};if !retained_clone_grant_admits(effect.grant(),d)||!effect.performed(1)?{return Ok((None,Default::default()))}self.taken=true;Ok((Some(RingPlan{uses:self.uses,source:self.source,revision:self.revision}),RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))
 }
}
