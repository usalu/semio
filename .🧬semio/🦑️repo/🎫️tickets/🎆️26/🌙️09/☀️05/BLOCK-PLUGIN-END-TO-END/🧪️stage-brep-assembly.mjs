import {readFileSync,writeFileSync,mkdirSync} from "node:fs";
import {createPatch,createTwoFilesPatch} from "diff";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
const root="✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep",parent=`${root}/🦀️.rs`,file=`${root}/🧩️assembly/🦀️.rs`,tests=`${root}/🧪️tests/🦀️.rs`;
const original=readFileSync(parent,"utf8"),oldTests=readFileSync(tests,"utf8"),anchor='#[cfg(test)]\n#[path = "🧪️tests/🦀️.rs"]';
if(original.split(anchor).length!==2)throw Error("parent anchor changed");
const next=original.replace(anchor,'#[path = "🧩️assembly/🦀️.rs"]\nmod bounded_assembly;\n\n'+anchor);
const source=`//! 🧩️ Exclusive partial Body ownership and positive-volume preflight.
use super::{SemioBrepSnapshot,bounded_ring_census::RingPlan,bounded_vertices::VertexPhaseOutput};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetirementDemand,ValueError,ValueRefusalKind};
use semio_framework_value::retained_clone::retained_clone_grant_admits;

/// ⛽️ Proposed ceiling for one face; native measurement is required.
pub const VOLUME_WORK:u64=4096;
fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,"Unsupported, inverted or unstable BRep assembly")}

/// 📦️ A private partial Body and validated census, not a closed or publishable Body.
#[derive(semio_framework_value::RetireOwned)]
pub struct AssemblyInput{pub(super) vertices:VertexPhaseOutput,pub(super) ring:RingPlan,six_volume:f64}
impl AssemblyInput{
 /// 📏️ Returns six times the positive source-unit signed volume.
 pub fn six_volume(&self)->f64{self.six_volume}
 /// 🧹️ Retains the partial Body until paid retirement.
 pub fn detach_retirement(self)->semio_framework_value::retirement::controlled::ControlledRetirement<Self>{semio_framework_value::retirement::controlled::ControlledRetirement::new(self).unwrap_or_else(|_|panic!("assembly retirement"))}
}
/// 🧵️ Holds the existing original arenas exclusively during bounded preflight.
#[derive(semio_framework_value::RetireOwned)]
pub struct AssemblyWork{vertices:Option<VertexPhaseOutput>,ring:Option<RingPlan>,face:usize,six_volume:f64,cancelled:bool,taken:bool}
impl AssemblyWork{
 /// 📏️ Quotes the fixed owner transfer; this does not allocate or copy any arena storage.
 pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:std::mem::size_of::<Self>(),depth:1,..Default::default()}}
 /// 🎟️ Takes both owners atomically only from the same immutable source revision.
 pub fn start(source:&SemioBrepSnapshot,revision:u64,vertices:&mut Option<VertexPhaseOutput>,ring:&mut Option<RingPlan>,effect:&mut RetainedAllocationEffect<'_>)->Result<(Option<Self>,RetainedCloneProgress),ValueError>{
  if !vertices.as_ref().is_some_and(|x|x.labels.matches(source,revision)&&x.count==4)||!ring.as_ref().is_some_and(|x|x.matches(source,revision))||source.vertices.len()!=4||source.faces.len()!=4{return Err(invalid())}
  let d=Self::birth_demand();if !retained_clone_grant_admits(effect.grant(),d)||!effect.performed(1)?{return Ok((None,Default::default()))}
  Ok((Some(Self{vertices:vertices.take(),ring:ring.take(),face:0,six_volume:0.0,cancelled:false,taken:false}),RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))
 }
 fn check(&self,source:&SemioBrepSnapshot,revision:u64)->Result<(),ValueError>{if !self.vertices.as_ref().is_some_and(|x|x.labels.matches(source,revision))||!self.ring.as_ref().is_some_and(|x|x.matches(source,revision)){return Err(invalid())}Ok(())}
 /// ⏱️ Adds one original oriented triangular face under a bounded turn.
 pub fn step(&mut self,source:&SemioBrepSnapshot,revision:u64,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{
  self.check(source,revision)?;if self.cancelled||self.taken{return Err(invalid())}if self.face==4{return Ok(Default::default())}
  let d=RetirementDemand{copy_bytes:std::mem::size_of::<f64>()+std::mem::size_of::<usize>(),depth:1,..Default::default()};
  if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<VOLUME_WORK{return Ok(Default::default())}if !effect.performed(VOLUME_WORK)?{return Ok(Default::default())}
  let ring_index=source.loops.iter().position(|x|x.id==source.faces[self.face].outer_loop).ok_or_else(invalid)?;let plan=self.ring.as_ref().ok_or_else(invalid)?;
  let a=plan.uses().iter().flatten().find(|x|x.ring as usize==ring_index).copied().ok_or_else(invalid)?;
  let b=plan.uses().get(a.next as usize).and_then(|x|*x).ok_or_else(invalid)?;let c=plan.uses().get(b.next as usize).and_then(|x|*x).ok_or_else(invalid)?;
  if b.ring as usize!=ring_index||c.ring as usize!=ring_index||c.next!=a.source||a.end!=b.start||b.end!=c.start||c.end!=a.start{return Err(invalid())}
  let point=|i:u8|->Result<[f64;3],ValueError>{let p=source.vertices.get(i as usize).ok_or_else(invalid)?.point;Ok([p.x,p.y,p.z])};let base=point(0)?;let sub=|p:[f64;3]|[p[0]-base[0],p[1]-base[1],p[2]-base[2]];
  let x=sub(point(a.start)?);let y=sub(point(b.start)?);let z=sub(point(c.start)?);
  if !x.iter().chain(y.iter()).chain(z.iter()).all(|v|v.is_finite()){return Err(invalid())}
  let contribution=x[0]*(y[1]*z[2]-y[2]*z[1])+x[1]*(y[2]*z[0]-y[0]*z[2])+x[2]*(y[0]*z[1]-y[1]*z[0]);let total=self.six_volume+contribution;
  if !total.is_finite()||(self.face==3&&total<=0.0){return Err(invalid())}self.six_volume=total;self.face+=1;
  Ok(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})
 }
 /// 🛑️ Keeps both owners private until paid retirement.
 pub fn cancel(&mut self){self.cancelled=true}
 /// ✅️ True only for a complete strictly positive preflight.
 pub fn ready(&self,source:&SemioBrepSnapshot,revision:u64)->bool{!self.cancelled&&!self.taken&&self.face==4&&self.six_volume>0.0&&self.check(source,revision).is_ok()}
 /// 📤️ Transfers only the private pre-assembly owner, never a partial Body.
 pub fn take(&mut self,source:&SemioBrepSnapshot,revision:u64,effect:&mut RetainedAllocationEffect<'_>)->Result<(Option<AssemblyInput>,RetainedCloneProgress),ValueError>{
  if !self.ready(source,revision){return Err(invalid())}let d=RetirementDemand{copy_bytes:std::mem::size_of::<AssemblyInput>(),depth:1,..Default::default()};if !retained_clone_grant_admits(effect.grant(),d)||!effect.performed(1)?{return Ok((None,Default::default()))}
  self.taken=true;Ok((Some(AssemblyInput{vertices:self.vertices.take().ok_or_else(invalid)?,ring:self.ring.take().ok_or_else(invalid)?,six_volume:self.six_volume}),RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))
 }
 /// 🧹️ Retires all partial native arena pages under a caller's finite grant.
 pub fn detach_retirement(self)->semio_framework_value::retirement::controlled::ControlledRetirement<Self>{semio_framework_value::retirement::controlled::ControlledRetirement::new(self).unwrap_or_else(|_|panic!("assembly retirement"))}
}
`;
const testsAddition=`
fn assembly_phase_inputs(snapshot:&SemioBrepSnapshot,revision:u64)->(super::bounded_vertices::VertexPhaseOutput,super::bounded_ring_census::RingPlan){
 use super::bounded_vertices::VertexWork;use super::bounded_ring_census::{RingCensus,CENSUS_WORK};
 use semio_framework_value::{AuthoringWallet,RetainedCloneGrant,RetainedWorkOutcome,RetainedWorkPoll};
 let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:16<<20,maximum_capacity_bytes:16<<20,maximum_release_bytes:16<<20,maximum_depth:128};let mut wallet=AuthoringWallet::new(grant,1<<30);
 let mut labels=Some(vertex_phase_label_plan(snapshot,revision));let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=VertexWork::start(snapshot,revision,&mut labels,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();let(work,receipt)=turn.result.unwrap();wallet.post(receipt).unwrap();let mut vertices=work.unwrap();
 for _ in 0..10_000{if vertices.ready(snapshot,revision){break}let budget=vertices.work_demand(snapshot,revision).unwrap();let(turn,_)=wallet.run_settled(grant,budget,|effect|{let result=vertices.step(snapshot,revision,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();wallet.post(turn.result.unwrap()).unwrap();}assert!(vertices.ready(snapshot,revision));
 let mut output=None;let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=vertices.take(snapshot,revision,&mut output,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();wallet.post(turn.result.unwrap()).unwrap();retire_vertex_phase_owner(vertices.detach_retirement());
 let mut census=RingCensus::start(snapshot,revision).unwrap();for _ in 0..12{let(turn,_)=wallet.run_settled(grant,CENSUS_WORK,|effect|{let result=census.step(snapshot,revision,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();wallet.post(turn.result.unwrap()).unwrap();}
 let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=census.take(snapshot,revision,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();let(plan,receipt)=turn.result.unwrap();wallet.post(receipt).unwrap();(output.unwrap(),plan.unwrap())
}

#[test]
fn bounded_assembly_positive_volume_and_failure_atomic_ownership(){
 use super::bounded_assembly::{AssemblyWork,VOLUME_WORK};use semio_framework_value::{AuthoringWallet,RetainedCloneGrant,RetainedWorkOutcome,RetainedWorkPoll};
 let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:16<<20,maximum_capacity_bytes:16<<20,maximum_release_bytes:16<<20,maximum_depth:128};let mut wallet=AuthoringWallet::new(grant,1<<30);
 for (field,success) in [("vertices",true),("coplanarVertices",false)]{
  let (_,snapshot)=planar_solid_fixture(field);let(v,r)=assembly_phase_inputs(&snapshot,12);let(mut vertices,mut ring)=(Some(v),Some(r));
  let denied=RetainedCloneGrant{maximum_copy_bytes:0,..grant};let(turn,_)=wallet.run_settled(denied,1,|effect|{let result=AssemblyWork::start(&snapshot,12,&mut vertices,&mut ring,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();assert!(turn.result.unwrap().0.is_none());assert!(vertices.is_some()&&ring.is_some());
  let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=AssemblyWork::start(&snapshot,12,&mut vertices,&mut ring,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();let(work,receipt)=turn.result.unwrap();wallet.post(receipt).unwrap();let mut work=work.unwrap();assert!(vertices.is_none()&&ring.is_none());
  for i in 0..4{let(turn,_)=wallet.run_settled(grant,VOLUME_WORK,|effect|{let result=work.step(&snapshot,12,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();if !success&&i==3{assert!(turn.result.is_err());break}wallet.post(turn.result.unwrap()).unwrap();}
  if success{assert!(work.ready(&snapshot,12));let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=work.take(&snapshot,12,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();let(output,receipt)=turn.result.unwrap();wallet.post(receipt).unwrap();let output=output.unwrap();assert_eq!(output.six_volume(),24.0);retire_vertex_phase_owner(output.detach_retirement());}else{assert!(!work.ready(&snapshot,12));}
  retire_vertex_phase_owner(work.detach_retirement());
 }
 let (_,snapshot)=planar_solid_fixture("vertices");let(v,r)=assembly_phase_inputs(&snapshot,12);let(mut vertices,mut ring)=(Some(v),Some(r));let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=AssemblyWork::start(&snapshot,12,&mut vertices,&mut ring,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();let(work,receipt)=turn.result.unwrap();wallet.post(receipt).unwrap();let mut work=work.unwrap();work.cancel();let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=work.take(&snapshot,12,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();assert!(turn.result.is_err());retire_vertex_phase_owner(work.detach_retirement());
}
`;
const output=join(dirname(fileURLToPath(import.meta.url)),"🗑️generated","brep-assembly.patch");mkdirSync(dirname(output),{recursive:true});
writeFileSync(output,createPatch(parent,original,next,"live","proposed")+createPatch(tests,oldTests,oldTests+testsAddition,"live","proposed")+createTwoFilesPatch("/dev/null",file,"",source,"live","proposed"));console.log(`staged ${output}`);
