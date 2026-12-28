import {readFileSync,writeFileSync,mkdirSync} from "node:fs";
import {createPatch,createTwoFilesPatch} from "diff";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
const root="✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep",parent=`${root}/🦀️.rs`,file=`${root}/🔗️ring-edges/🦀️.rs`,tests=`${root}/🧪️tests/🦀️.rs`,manifestPath="✏️s/🔌️plugins/🧱️block/🌉️hubs/📦️packages/🦀️rust/Cargo.toml";
const original=readFileSync(parent,"utf8"),oldTests=readFileSync(tests,"utf8"),manifest=readFileSync(manifestPath,"utf8"),anchor='#[cfg(test)]\n#[path = "🧪️tests/🦀️.rs"]';
if(original.split(anchor).length!==2||manifest.split('brep = ["dep:semio-os-channel"').length!==2||manifest.split('[dependencies]\n').length!==2)throw Error("owner anchors changed");
const next=original.replace(anchor,'#[path = "🔗️ring-edges/🦀️.rs"]\nmod bounded_ring_edges;\n\n'+anchor);
const dep='semio-framework-3d-brep-curve = { path = "../../../../../../🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/➰️curve/📦️packages/🦀️rust", optional = true }';
let manifestNext=manifest.replace('brep = ["dep:semio-os-channel"','brep = ["dep:semio-framework-3d-brep-curve", "dep:semio-os-channel"').replace('[dependencies]\n',`[dependencies]\n${dep}\n`);
const source=`//! 🔗️ Funded native curve and edge insertion for one authored triangular ring.
use super::{BrepCurve,SemioBrepSnapshot,bounded_assembly::AssemblyInput,bounded_line_range::{line_range,LINE_RANGE_WORK},bounded_ring_census::RingUse};
use semio_framework_3d_brep_curve::Curve3;
use semio_framework_3d_brep_representation::{arena::{Curve3Id,EdgeId},topology::{Edge,history::PersistentLabel}};
use semio_framework_3d_brep_tolerance::Tol;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetirementDemand,ValueError,ValueRefusalKind};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use semio_s_artifact_stdio_semio_brep_schema::schema::snapshot::body::brep_curve_to_native;

/// ⛽️ Proposed fixed scalar work quotes; native measurement is required.
pub const START_WORK:u64=8192;pub const VALIDATE_WORK:u64=2048;pub const DONOR_WORK:u64=128;
fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,"Unsupported or inconsistent BRep ring edge")}

/// 📦️ A private partial Body holding three real edges, not a closed ring or publishable Body.
#[derive(semio_framework_value::RetireOwned)]
pub struct RingEdgesOutput{input:AssemblyInput,edge_ids:[Option<EdgeId>;3],source_uses:[RingUse;3]}
impl RingEdgesOutput{
 /// 📍️ Borrows the three real arena identities in authored ring order.
 pub fn edge_ids(&self)->&[Option<EdgeId>;3]{&self.edge_ids}
 #[cfg(test)] pub(super) fn edge(&self,index:usize)->Option<&Edge>{self.input.vertices.body.edges.get(self.edge_ids.get(index).copied().flatten()?)}
 #[cfg(test)] pub(super) fn source_use(&self,index:usize)->Option<RingUse>{self.source_uses.get(index).copied()}
 /// 🧹️ Retains the Body until controlled retirement.
 pub fn detach_retirement(self)->semio_framework_value::retirement::controlled::ControlledRetirement<Self>{semio_framework_value::retirement::controlled::ControlledRetirement::new(self).unwrap_or_else(|_|panic!("ring edge retirement"))}
}
/// 🧵️ Holds partial Body, original curve/edge donors and identities across funded turns.
#[derive(semio_framework_value::RetireOwned)]
pub struct RingEdges{input:Option<AssemblyInput>,uses:[RingUse;3],edge_ids:[Option<EdgeId>;3],curve:Option<Curve3>,curve_id:Option<Curve3Id>,range:Option<(f64,f64)>,edge:Option<Edge>,index:usize,phase:u8,cancelled:bool,taken:bool}
impl RingEdges{
 /// 🎟️ Takes one positive-volume assembly only after selecting its actual first face ring.
 pub fn start(source:&SemioBrepSnapshot,revision:u64,input:&mut Option<AssemblyInput>,effect:&mut RetainedAllocationEffect<'_>)->Result<(Option<Self>,RetainedCloneProgress),ValueError>{
  if !input.as_ref().is_some_and(|x|x.vertices.labels.matches(source,revision)&&x.ring.matches(source,revision))||source.faces.len()!=4{return Err(invalid())}
  let d=RetirementDemand{copy_bytes:std::mem::size_of::<Self>(),depth:1,..Default::default()};if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<START_WORK{return Ok((None,Default::default()))}if !effect.performed(START_WORK)?{return Ok((None,Default::default()))}
  let x=input.as_ref().ok_or_else(invalid)?;let ring=source.loops.iter().position(|r|r.id==source.faces[0].outer_loop).ok_or_else(invalid)?;
  let a=x.ring.uses().iter().flatten().find(|u|u.ring as usize==ring).copied().ok_or_else(invalid)?;let b=x.ring.uses().get(a.next as usize).and_then(|u|*u).ok_or_else(invalid)?;let c=x.ring.uses().get(b.next as usize).and_then(|u|*u).ok_or_else(invalid)?;
  if b.ring as usize!=ring||c.ring as usize!=ring||c.next!=a.source{return Err(invalid())}
  Ok((Some(Self{input:input.take(),uses:[a,b,c],edge_ids:[None;3],curve:None,curve_id:None,range:None,edge:None,index:0,phase:0,cancelled:false,taken:false}),RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))
 }
 fn check(&self,source:&SemioBrepSnapshot,revision:u64)->Result<(),ValueError>{if !self.input.as_ref().is_some_and(|x|x.vertices.labels.matches(source,revision)&&x.ring.matches(source,revision)){return Err(invalid())}Ok(())}
 /// 📏️ Quotes the actual next arena backing or donor transfer.
 pub fn demand(&self,source:&SemioBrepSnapshot,revision:u64)->Result<(RetirementDemand,u64),ValueError>{
  self.check(source,revision)?;if self.cancelled||self.phase==5{return Ok((Default::default(),0))}let input=self.input.as_ref().ok_or_else(invalid)?;
  match self.phase{
   0=>Ok((RetirementDemand{copy_bytes:std::mem::size_of::<(f64,f64)>(),depth:1,..Default::default()},VALIDATE_WORK+LINE_RANGE_WORK)),
   1=>Ok((RetirementDemand{copy_bytes:std::mem::size_of::<Curve3>(),depth:1,..Default::default()},DONOR_WORK)),
   2=>{let(mut d,w)=input.vertices.body.curves3.fresh_insert_demand()?;d.copy_bytes=d.copy_bytes.checked_add(std::mem::size_of::<Curve3Id>()).ok_or_else(invalid)?;Ok((d,w.checked_add(1).ok_or_else(invalid)?))},
   3=>Ok((RetirementDemand{copy_bytes:std::mem::size_of::<Edge>(),depth:1,..Default::default()},DONOR_WORK)),
   4=>{let(mut d,w)=input.vertices.body.edges.fresh_insert_demand()?;d.copy_bytes=d.copy_bytes.checked_add(std::mem::size_of::<EdgeId>()).ok_or_else(invalid)?;Ok((d,w.checked_add(1).ok_or_else(invalid)?))},
   _=>Err(invalid())
  }
 }
 /// ⏱️ Advances one admitted validation, donor or original arena operation.
 pub fn step(&mut self,source:&SemioBrepSnapshot,revision:u64,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{
  self.check(source,revision)?;if self.cancelled{return Err(invalid())}if self.phase==5{return Ok(Default::default())}let(d,work)=self.demand(source,revision)?;if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<work{return Ok(Default::default())}
  let u=self.uses[self.index];let row=source.edges.get(u.edge as usize).ok_or_else(invalid)?;let use_row=source.coedges.get(u.source as usize).ok_or_else(invalid)?;let(a,b)=if use_row.forward{(u.start,u.end)}else{(u.end,u.start)};let start=&source.vertices.get(a as usize).ok_or_else(invalid)?.point;let end=&source.vertices.get(b as usize).ok_or_else(invalid)?.point;
  if self.phase==0{
   if !effect.performed(VALIDATE_WORK)?{return Ok(Default::default())}let BrepCurve::Line{origin,direction}=&row.curve else{return Err(invalid())};let v=[direction.x,direction.y,direction.z];let origin=[origin.x,origin.y,origin.z];let norm2=v.iter().map(|x|x*x).sum::<f64>();
   if !row.tol.is_finite()||row.tol<=0.0||!norm2.is_finite()||norm2<=f64::EPSILON{return Err(invalid())}
   for p in [start,end]{let o=[p.x-origin[0],p.y-origin[1],p.z-origin[2]];let cross=[o[1]*v[2]-o[2]*v[1],o[2]*v[0]-o[0]*v[2],o[0]*v[1]-o[1]*v[0]];let distance=cross.iter().map(|x|x*x).sum::<f64>().sqrt()/norm2.sqrt();let parameter=(0..3).map(|i|o[i]*v[i]).sum::<f64>()/norm2;if !distance.is_finite()||distance>row.tol||!parameter.is_finite()||parameter.abs()>=1e6{return Err(invalid())}}
   let Some(range)=line_range(&row.curve,start,end,false,effect)? else{return Ok(Default::default())};self.range=Some(range);self.phase=1;return Ok(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})
  }
  if self.phase==1{if !effect.performed(DONOR_WORK)?{return Ok(Default::default())}self.curve=Some(brep_curve_to_native(&row.curve));self.phase=2;return Ok(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})}
  if self.phase==3{let input=self.input.as_ref().ok_or_else(invalid)?;let v0=input.vertices.vertex_ids[a as usize].ok_or_else(invalid)?;let v1=input.vertices.vertex_ids[b as usize].ok_or_else(invalid)?;let label=*input.vertices.labels.labels().get(source.vertices.len()+u.edge as usize).ok_or_else(invalid)?;
   if !effect.performed(DONOR_WORK)?{return Ok(Default::default())}self.edge=Some(Edge{curve:self.curve_id.ok_or_else(invalid)?,range:self.range.ok_or_else(invalid)?,v0,v1,tol:Tol::new(row.tol),label:PersistentLabel(label)});self.phase=4;return Ok(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})}
  let input=self.input.as_mut().ok_or_else(invalid)?;
  if self.phase==2{let(id,mut receipt)=input.vertices.body.curves3.fresh_insert_effect(&mut self.curve,effect)?;if let Some(id)=id{if !effect.performed(1)?{return Err(invalid().with_retained_progress(receipt))}self.curve_id=Some(id);self.phase=3;receipt.copied_bytes=receipt.copied_bytes.saturating_add(std::mem::size_of::<Curve3Id>())}return Ok(receipt)}
  if self.phase==4{let(id,mut receipt)=input.vertices.body.edges.fresh_insert_effect(&mut self.edge,effect)?;if let Some(id)=id{if !effect.performed(1)?{return Err(invalid().with_retained_progress(receipt))}self.edge_ids[self.index]=Some(id);self.index+=1;self.curve_id=None;self.range=None;self.phase=if self.index==3{5}else{0};receipt.copied_bytes=receipt.copied_bytes.saturating_add(std::mem::size_of::<EdgeId>())}return Ok(receipt)}Err(invalid())
 }
 /// 🛑️ Keeps original arena pages and pending donors with the cancelling owner.
 pub fn cancel(&mut self){self.cancelled=true}
 #[cfg(test)] pub(super) fn completed_edges(&self)->usize{self.index}
 /// ✅️ The three inserted edge IDs are ready only after all arena transfers.
 pub fn ready(&self,source:&SemioBrepSnapshot,revision:u64)->bool{!self.cancelled&&!self.taken&&self.phase==5&&self.check(source,revision).is_ok()}
 /// 📤️ Transfers a private continuation owner, never a partial Body.
 pub fn take(&mut self,source:&SemioBrepSnapshot,revision:u64,effect:&mut RetainedAllocationEffect<'_>)->Result<(Option<RingEdgesOutput>,RetainedCloneProgress),ValueError>{
  if !self.ready(source,revision){return Err(invalid())}let d=RetirementDemand{copy_bytes:std::mem::size_of::<RingEdgesOutput>(),depth:1,..Default::default()};if !retained_clone_grant_admits(effect.grant(),d)||!effect.performed(1)?{return Ok((None,Default::default()))}self.taken=true;Ok((Some(RingEdgesOutput{input:self.input.take().ok_or_else(invalid)?,edge_ids:self.edge_ids,source_uses:self.uses}),RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))
 }
 /// 🧹️ Retires all partial original arena pages and unconsumed donors under finite grants.
 pub fn detach_retirement(self)->semio_framework_value::retirement::controlled::ControlledRetirement<Self>{semio_framework_value::retirement::controlled::ControlledRetirement::new(self).unwrap_or_else(|_|panic!("ring edge retirement"))}
}
`;
const testsAddition=`
fn ring_edge_assembly(snapshot:&SemioBrepSnapshot,revision:u64)->super::bounded_assembly::AssemblyInput{
 use super::bounded_assembly::{AssemblyWork,VOLUME_WORK};use semio_framework_value::{AuthoringWallet,RetainedCloneGrant,RetainedWorkOutcome,RetainedWorkPoll};
 let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:16<<20,maximum_capacity_bytes:16<<20,maximum_release_bytes:16<<20,maximum_depth:128};let mut wallet=AuthoringWallet::new(grant,1<<30);let(v,r)=assembly_phase_inputs(snapshot,revision);let(mut vertices,mut ring)=(Some(v),Some(r));
 let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=AssemblyWork::start(snapshot,revision,&mut vertices,&mut ring,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();let(work,receipt)=turn.result.unwrap();wallet.post(receipt).unwrap();let mut work=work.unwrap();
 for _ in 0..4{let(turn,_)=wallet.run_settled(grant,VOLUME_WORK,|effect|{let result=work.step(snapshot,revision,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();wallet.post(turn.result.unwrap()).unwrap();}
 let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=work.take(snapshot,revision,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();let(output,receipt)=turn.result.unwrap();wallet.post(receipt).unwrap();retire_vertex_phase_owner(work.detach_retirement());output.unwrap()
}

#[test]
fn funded_triangle_ring_edges_match_native_and_cancel(){
 use super::bounded_ring_edges::{RingEdges,START_WORK};use semio_framework_value::{AuthoringWallet,RetainedCloneGrant,RetainedWorkOutcome,RetainedWorkPoll};
 let (_,snapshot)=planar_solid_fixture("vertices");let(reference,_)=body_from_snapshot_with_face_ids(&snapshot).unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:16<<20,maximum_capacity_bytes:16<<20,maximum_release_bytes:16<<20,maximum_depth:128};let mut wallet=AuthoringWallet::new(grant,1<<30);
 let mut input=Some(ring_edge_assembly(&snapshot,12));let denied=RetainedCloneGrant{maximum_copy_bytes:0,..grant};let(turn,_)=wallet.run_settled(denied,START_WORK,|effect|{let result=RingEdges::start(&snapshot,12,&mut input,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();assert!(turn.result.unwrap().0.is_none());assert!(input.is_some());
 let(turn,_)=wallet.run_settled(grant,START_WORK,|effect|{let result=RingEdges::start(&snapshot,12,&mut input,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();let(work,receipt)=turn.result.unwrap();wallet.post(receipt).unwrap();let mut work=work.unwrap();assert!(input.is_none());
 for _ in 0..10_000{if work.ready(&snapshot,12){break}let(quote,budget)=work.demand(&snapshot,12).unwrap();assert!(quote.capacity_bytes<=grant.maximum_capacity_bytes);let(turn,_)=wallet.run_settled(grant,budget,|effect|{let result=work.step(&snapshot,12,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();assert!(turn.work<=u128::from(budget));let receipt=turn.result.unwrap();assert!(receipt.fits(grant));wallet.post(receipt).unwrap();}assert!(work.ready(&snapshot,12));
 let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=work.take(&snapshot,12,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();let(output,receipt)=turn.result.unwrap();wallet.post(receipt).unwrap();let output=output.unwrap();assert!(output.edge_ids().iter().all(Option::is_some));
 for i in 0..3{let source_use=output.source_use(i).unwrap();let expected=reference.edges.iter().nth(source_use.edge as usize).unwrap().1;assert_eq!(output.edge(i).unwrap(),expected);assert_eq!(snapshot.coedges[source_use.source as usize].edge,snapshot.edges[source_use.edge as usize].id);}
 retire_vertex_phase_owner(output.detach_retirement());retire_vertex_phase_owner(work.detach_retirement());
 let mut input=Some(ring_edge_assembly(&snapshot,12));let(turn,_)=wallet.run_settled(grant,START_WORK,|effect|{let result=RingEdges::start(&snapshot,12,&mut input,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();let(work,receipt)=turn.result.unwrap();wallet.post(receipt).unwrap();let mut work=work.unwrap();
 for _ in 0..1000{if work.completed_edges()>0{break}let(_,budget)=work.demand(&snapshot,12).unwrap();let(turn,_)=wallet.run_settled(grant,budget,|effect|{let result=work.step(&snapshot,12,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();wallet.post(turn.result.unwrap()).unwrap();}assert_eq!(work.completed_edges(),1);work.cancel();let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=work.take(&snapshot,12,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();assert!(turn.result.is_err());retire_vertex_phase_owner(work.detach_retirement());
}
`;
const output=join(dirname(fileURLToPath(import.meta.url)),"🗑️generated","brep-ring-edges.patch");mkdirSync(dirname(output),{recursive:true});
writeFileSync(output,createPatch(parent,original,next,"live","proposed")+createPatch(manifestPath,manifest,manifestNext,"live","proposed")+createPatch(tests,oldTests,oldTests+testsAddition,"live","proposed")+createTwoFilesPatch("/dev/null",file,"",source,"live","proposed"));console.log(`staged ${output}`);
