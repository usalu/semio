import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { createPatch, createTwoFilesPatch } from "diff";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
const root="✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep", parent=`${root}/🦀️.rs`, file=`${root}/🔁️ring-census/🦀️.rs`, tests=`${root}/🧪️tests/🦀️.rs`;
const original=readFileSync(parent,"utf8"), oldTests=readFileSync(tests,"utf8"), anchor='#[cfg(test)]\n#[path = "🧪️tests/🦀️.rs"]';
if(original.split(anchor).length!==2)throw Error("parent anchor changed");
const next=original.replace(anchor,'#[path = "🔁️ring-census/🦀️.rs"]\nmod bounded_ring_census;\n\n'+anchor);
const source=`//! 🔁️ Fixed-size directed-ring census before native topology reservation.
use super::{BrepSurface,SemioBrepSnapshot};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetirementDemand,ValueError,ValueRefusalKind};
use semio_framework_value::retained_clone::retained_clone_grant_admits;

/// ⛽️ Proposed ceiling for one fixed-size source scan; native measurement is required.
pub const CENSUS_WORK:u64=1_000_000;
fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,"Unsupported or inconsistent BRep tetrahedron ring")}
fn text(x:&str)->bool{!x.is_empty()&&x.len()<=256}
fn find<'a>(ids:impl Iterator<Item=&'a str>,id:&str)->Result<usize,ValueError>{let mut found=None;for(i,x)in ids.enumerate(){if x==id{if found.is_some(){return Err(invalid())}found=Some(i)}}found.ok_or_else(invalid)}

/// 📍️ All indices refer to the unchanged source snapshot and preserve its original IDs.
#[derive(Clone,Copy,Debug,PartialEq,Eq,semio_framework_value::RetireOwned)]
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
pub struct RingCensus{source:usize,revision:u64,index:usize,uses:[Option<RingUse>;12],cancelled:bool,taken:bool}
impl RingCensus{
 /// 🎟️ Starts only the four-face/six-edge/twelve-use profile.
 pub fn start(source:&SemioBrepSnapshot,revision:u64)->Result<Self,ValueError>{
  if source.vertices.len()!=4||source.edges.len()!=6||source.loops.len()!=4||source.faces.len()!=4||source.coedges.len()!=12{return Err(invalid())}
  Ok(Self{source:std::ptr::from_ref(source) as usize,revision,index:0,uses:[None;12],cancelled:false,taken:false})
 }
 fn check(&self,source:&SemioBrepSnapshot,revision:u64)->Result<(),ValueError>{if self.source!=std::ptr::from_ref(source) as usize||self.revision!=revision||source.vertices.len()!=4||source.edges.len()!=6||source.loops.len()!=4||source.faces.len()!=4||source.coedges.len()!=12{return Err(invalid())}Ok(())}
 /// ⏱️ Validates one original use and its bounded endpoint, ring and opposite-mate scans.
 pub fn step(&mut self,source:&SemioBrepSnapshot,revision:u64,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{
  self.check(source,revision)?;if self.cancelled||self.taken{return Err(invalid())}if self.index==12{return Ok(Default::default())}
  let d=RetirementDemand{copy_bytes:std::mem::size_of::<RingUse>(),depth:1,..Default::default()};
  if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<CENSUS_WORK{return Ok(Default::default())}if !effect.performed(CENSUS_WORK)?{return Ok(Default::default())}
  if source.vertices.iter().any(|v|!text(&v.id))||source.edges.iter().any(|e|!text(&e.id)||!text(&e.start_vertex)||!text(&e.end_vertex))||source.loops.iter().any(|r|!text(&r.id)||r.edges.len()!=3||r.edges.iter().any(|e|!text(&e.edge)))||source.faces.iter().any(|f|!text(&f.id)||!text(&f.outer_loop)||!f.inner_loops.is_empty()||!f.orientation||!matches!(&f.surface,BrepSurface::Plane{..}))||source.coedges.iter().any(|c|!text(&c.id)||!text(&c.edge)||!text(&c.loop_id)||!text(&c.next)||!text(&c.prev)||c.pcurve.is_some()){return Err(invalid())}
  for v in &source.vertices{find(source.vertices.iter().map(|x|x.id.as_str()),&v.id)?;}for e in &source.edges{find(source.edges.iter().map(|x|x.id.as_str()),&e.id)?;if source.vertices.iter().any(|v|v.id==e.id){return Err(invalid())}}
  for r in &source.loops{find(source.loops.iter().map(|x|x.id.as_str()),&r.id)?;}for f in &source.faces{find(source.faces.iter().map(|x|x.id.as_str()),&f.id)?;}for c in &source.coedges{find(source.coedges.iter().map(|x|x.id.as_str()),&c.id)?;}
  let row=&source.coedges[self.index];let edge=find(source.edges.iter().map(|x|x.id.as_str()),&row.edge)?;let ring=find(source.loops.iter().map(|x|x.id.as_str()),&row.loop_id)?;let next=find(source.coedges.iter().map(|x|x.id.as_str()),&row.next)?;let prev=find(source.coedges.iter().map(|x|x.id.as_str()),&row.prev)?;
  if source.faces.iter().filter(|f|f.outer_loop==row.loop_id).count()!=1{return Err(invalid())}
  let e=&source.edges[edge];let a=find(source.vertices.iter().map(|v|v.id.as_str()),&e.start_vertex)?;let b=find(source.vertices.iter().map(|v|v.id.as_str()),&e.end_vertex)?;if a==b{return Err(invalid())}
  let cycle=&source.loops[ring].edges;let pos=cycle.iter().position(|x|x.edge==row.edge&&x.orientation==row.forward).ok_or_else(invalid)?;if cycle.iter().filter(|x|x.edge==row.edge&&x.orientation==row.forward).count()!=1{return Err(invalid())}
  let n=&source.coedges[next];let p=&source.coedges[prev];let ne=&cycle[(pos+1)%3];let pe=&cycle[(pos+2)%3];
  if n.loop_id!=row.loop_id||p.loop_id!=row.loop_id||n.prev!=row.id||p.next!=row.id||n.edge!=ne.edge||n.forward!=ne.orientation||p.edge!=pe.edge||p.forward!=pe.orientation{return Err(invalid())}
  let next_edge=&source.edges[find(source.edges.iter().map(|x|x.id.as_str()),&n.edge)?];if (if row.forward{&e.end_vertex}else{&e.start_vertex})!=(if n.forward{&next_edge.start_vertex}else{&next_edge.end_vertex}){return Err(invalid())}
  let mate=source.coedges.iter().enumerate().find(|(i,c)|*i!=self.index&&c.edge==row.edge).map(|(i,_)|i).ok_or_else(invalid)?;
  if source.coedges.iter().filter(|c|c.edge==row.edge).count()!=2||source.coedges[mate].forward==row.forward||source.coedges[mate].loop_id==row.loop_id{return Err(invalid())}
  self.uses[self.index]=Some(RingUse{source:self.index as u8,edge:edge as u8,ring:ring as u8,next:next as u8,prev:prev as u8,mate:mate as u8,start:if row.forward{a as u8}else{b as u8},end:if row.forward{b as u8}else{a as u8}});self.index+=1;
  Ok(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})
 }
 /// 🛑️ Keeps partial reservations private on cancellation.
 pub fn cancel(&mut self){self.cancelled=true}
 /// ✅️ The plan transfers only after every source use is validated.
 pub fn take(&mut self,source:&SemioBrepSnapshot,revision:u64,effect:&mut RetainedAllocationEffect<'_>)->Result<(Option<RingPlan>,RetainedCloneProgress),ValueError>{
  self.check(source,revision)?;if self.cancelled||self.taken||self.index!=12{return Err(invalid())}let d=RetirementDemand{copy_bytes:std::mem::size_of::<RingPlan>(),depth:1,..Default::default()};if !retained_clone_grant_admits(effect.grant(),d)||!effect.performed(1)?{return Ok((None,Default::default()))}self.taken=true;Ok((Some(RingPlan{uses:self.uses,source:self.source,revision:self.revision}),RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))
 }
}
`;
const testAddition=`
#[test]
fn bounded_ring_census_preserves_source_uses_and_cancellation(){
 use super::bounded_ring_census::{RingCensus,RingPlan,CENSUS_WORK};
 use semio_framework_value::{AuthoringWallet,RetainedCloneGrant,RetainedWorkOutcome,RetainedWorkPoll};
 let (_,snapshot)=planar_solid_fixture("vertices");
 let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:std::mem::size_of::<RingPlan>(),maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:1};
 let mut wallet=AuthoringWallet::new(grant,1<<30);let mut work=RingCensus::start(&snapshot,4).unwrap();
 let(turn,_)=wallet.run_settled(grant,0,|effect|{let result=work.step(&snapshot,4,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();assert_eq!(turn.result.unwrap(),Default::default());
 for _ in 0..138{let(turn,_)=wallet.run_settled(grant,CENSUS_WORK,|effect|{let result=work.step(&snapshot,4,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();let receipt=turn.result.unwrap();assert!(receipt.fits(grant));wallet.post(receipt).unwrap();}assert!(work.ready());
 let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=work.take(&snapshot,4,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();let(plan,receipt)=turn.result.unwrap();wallet.post(receipt).unwrap();let plan=plan.unwrap();
 assert!(plan.matches(&snapshot,4));assert!(!plan.matches(&snapshot,5));for (i,item) in plan.uses().iter().enumerate(){let item=item.unwrap();let row=&snapshot.coedges[i];assert_eq!(item.source as usize,i);assert_eq!(snapshot.edges[item.edge as usize].id,row.edge);assert_eq!(snapshot.loops[item.ring as usize].id,row.loop_id);assert_eq!(snapshot.coedges[item.next as usize].id,row.next);assert_eq!(snapshot.coedges[item.prev as usize].id,row.prev);let mate=&snapshot.coedges[item.mate as usize];assert_eq!(mate.edge,row.edge);assert_ne!(mate.forward,row.forward);}
 for count in [0,1,29,30,31,60,137,138]{let mut work=RingCensus::start(&snapshot,4).unwrap();for _ in 0..count{let(turn,_)=wallet.run_settled(grant,CENSUS_WORK,|effect|{let result=work.step(&snapshot,4,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();wallet.post(turn.result.unwrap()).unwrap();}work.cancel();let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=work.take(&snapshot,4,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();assert!(turn.result.is_err());}
 let mut broken=snapshot.clone();broken.coedges[0].next="missing".into();let mut work=RingCensus::start(&broken,5).unwrap();let mut refused=false;for _ in 0..138{let(turn,_)=wallet.run_settled(grant,CENSUS_WORK,|effect|{let result=work.step(&broken,5,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();match turn.result{Ok(progress)=>wallet.post(progress).unwrap(),Err(_)=>{refused=true;break}}}assert!(refused);
}
`;
const output=join(dirname(fileURLToPath(import.meta.url)),"🗑️generated","brep-ring-census.patch");mkdirSync(dirname(output),{recursive:true});
writeFileSync(output,createPatch(parent,original,next,"live","proposed")+createPatch(tests,oldTests,oldTests+testAddition,"live","proposed")+createTwoFilesPatch("/dev/null",file,"",source,"live","proposed"));console.log(`staged ${output}`);
