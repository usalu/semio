import {readFileSync,writeFileSync,mkdirSync} from "node:fs";
import {createPatch,createTwoFilesPatch} from "diff";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
const root="✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep",parent=`${root}/🦀️.rs`,file=`${root}/🔺️direct-glb/🦀️.rs`,tests=`${root}/🧪️tests/🦀️.rs`,manifestPath="✏️s/🔌️plugins/🧱️block/🌉️hubs/📦️packages/🦀️rust/Cargo.toml";
const original=readFileSync(parent,"utf8"),oldTests=readFileSync(tests,"utf8"),manifest=readFileSync(manifestPath,"utf8"),anchor='#[cfg(test)]\n#[path = "🧪️tests/🦀️.rs"]';
if(original.split(anchor).length!==2||manifest.split('brep = ["dep:semio-os-channel"').length!==2||manifest.split('[dependencies]\n').length!==2)throw Error("owner anchors changed");
const next=original.replace(anchor,'#[path = "🔺️direct-glb/🦀️.rs"]\nmod bounded_direct_glb;\n\n'+anchor);
const dep='semio-framework-mesh-engine = { path = "../../../../../../🧰️framework/🔨️modules/🏗️mesh-engine/📦️packages/🦀️rust", optional = true }';
const manifestNext=manifest.replace('brep = ["dep:semio-os-channel"','brep = ["dep:semio-framework-mesh-engine", "dep:semio-os-channel"').replace('[dependencies]\n',`[dependencies]\n${dep}\n`);
const source=`//! 🔺️ Bounded derived triangle preview directly from a typed BRep snapshot.
use super::{BrepCurve,BrepSurface,Frame,SemioBrepSnapshot,Unit,bounded_labels::LabelPlan,bounded_ring_census::RingPlan};
use semio_framework_mesh_engine::io::binary::stream::{GlbCursor,GlbSource};
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetirementDemand,ValueError,ValueRefusalKind};
use semio_framework_value::retained_clone::retained_clone_grant_admits;

/// ⛽️ Proposed fixed work ceilings; native measurement is required.
pub const PLAN_WORK:u64=4096;pub const GLB_FRAME_WORK:u64=4096;pub const GLB_CAP:usize=8192;
fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,"Unsupported or invalid direct BRep preview")}
fn sub(a:[f64;3],b:[f64;3])->[f64;3]{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
fn cross(a:[f64;3],b:[f64;3])->[f64;3]{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
fn dot(a:[f64;3],b:[f64;3])->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
fn finite(a:[f64;3])->bool{a.iter().all(|x|x.is_finite())}

/// 📋️ Private validated triangle input; original labels and source stay owned separately.
#[derive(semio_framework_value::RetireOwned)]
pub struct TrianglePlan{labels:LabelPlan,ring:RingPlan,positions:[[[f32;3];3];4],normals:[[f32;3];4]}
/// 🧵️ Holds original source-bound plans while validating one face per turn.
#[derive(semio_framework_value::RetireOwned)]
pub struct TriangleWork{labels:Option<LabelPlan>,ring:Option<RingPlan>,positions:[[[f32;3];3];4],normals:[[f32;3];4],shell_checked:usize,face:usize,six_volume:f64,unit:u8,frame:u8,cancelled:bool,taken:bool}
impl TriangleWork{
 /// 🎟️ Consumes both bound plans only after fixed shell ownership checks and admission.
 pub fn start(source:&SemioBrepSnapshot,revision:u64,unit:Unit,frame:Frame,labels:&mut Option<LabelPlan>,ring:&mut Option<RingPlan>,effect:&mut RetainedAllocationEffect<'_>)->Result<(Option<Self>,RetainedCloneProgress),ValueError>{
  if !labels.as_ref().is_some_and(|x|x.matches(source,revision))||!ring.as_ref().is_some_and(|x|x.matches(source,revision))||source.vertices.len()!=4||source.edges.len()!=6||source.faces.len()!=4||source.shells.len()!=1||source.solids.len()!=1{return Err(invalid())}
  let d=RetirementDemand{copy_bytes:std::mem::size_of::<Self>(),depth:1,..Default::default()};if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<PLAN_WORK{return Ok((None,Default::default()))}if !effect.performed(PLAN_WORK)?{return Ok((None,Default::default()))}
  let shell=&source.shells[0];let solid=&source.solids[0];if shell.id.is_empty()||shell.id.len()>256||solid.id.is_empty()||solid.id.len()>256||shell.faces.len()!=4||solid.shells.len()!=1||solid.shells[0].is_void||solid.shells[0].shell!=shell.id{return Err(invalid())}
  let unit=match unit{Unit::Metre=>1,Unit::Millimetre=>2};let frame=match frame{Frame::YUp=>1,Frame::ZUp=>2};
  Ok((Some(Self{labels:labels.take(),ring:ring.take(),positions:[[[0.0;3];3];4],normals:[[0.0;3];4],shell_checked:0,face:0,six_volume:0.0,unit,frame,cancelled:false,taken:false}),RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))
 }
 fn check(&self,source:&SemioBrepSnapshot,revision:u64)->Result<(),ValueError>{if !self.labels.as_ref().is_some_and(|x|x.matches(source,revision))||!self.ring.as_ref().is_some_and(|x|x.matches(source,revision)){return Err(invalid())}Ok(())}
 /// ⏱️ Validates one planar triangle, its original straight edges and converted output.
 pub fn step(&mut self,source:&SemioBrepSnapshot,revision:u64,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{
  self.check(source,revision)?;if self.cancelled||self.taken{return Err(invalid())}if self.face==4{return Ok(Default::default())}
  let d=RetirementDemand{copy_bytes:std::mem::size_of::<[[f32;3];3]>()+std::mem::size_of::<[f32;3]>()+16,depth:1,..Default::default()};if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<PLAN_WORK{return Ok(Default::default())}if !effect.performed(PLAN_WORK)?{return Ok(Default::default())}
  if self.shell_checked<4{let face=&source.faces[self.shell_checked];if source.shells[0].faces.iter().filter(|x|x.face==face.id&&x.orientation).count()!=1{return Err(invalid())}self.shell_checked+=1;return Ok(RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<usize>(),..Default::default()})}
  let face=&source.faces[self.face];let BrepSurface::Plane{origin,normal}=&face.surface else{return Err(invalid())};if !face.orientation||!face.tol.is_finite()||face.tol<=0.0{return Err(invalid())}
  let plane=[origin.x,origin.y,origin.z];let n=[normal.x,normal.y,normal.z];let nlen=dot(n,n).sqrt();if !finite(plane)||!finite(n)||!nlen.is_finite()||nlen<=0.0{return Err(invalid())}
  let ring_index=source.loops.iter().position(|x|x.id==face.outer_loop).ok_or_else(invalid)?;let ring=self.ring.as_ref().ok_or_else(invalid)?;
  let a=ring.uses().iter().flatten().find(|x|x.ring as usize==ring_index).copied().ok_or_else(invalid)?;let b=ring.uses().get(a.next as usize).and_then(|x|*x).ok_or_else(invalid)?;let c=ring.uses().get(b.next as usize).and_then(|x|*x).ok_or_else(invalid)?;
  if b.ring as usize!=ring_index||c.ring as usize!=ring_index||c.next!=a.source||a.end!=b.start||b.end!=c.start||c.end!=a.start{return Err(invalid())}
  let point=|i:u8|->Result<[f64;3],ValueError>{let p=source.vertices.get(i as usize).ok_or_else(invalid)?.point;Ok([p.x,p.y,p.z])};let points=[point(a.start)?,point(b.start)?,point(c.start)?];
  for (j,u) in [a,b,c].iter().enumerate(){let row=source.edges.get(u.edge as usize).ok_or_else(invalid)?;let BrepCurve::Line{origin,direction}=&row.curve else{return Err(invalid())};if !row.tol.is_finite()||row.tol<=0.0{return Err(invalid())}let o=[origin.x,origin.y,origin.z];let v=[direction.x,direction.y,direction.z];let dd=dot(v,v);if !finite(o)||!finite(v)||!dd.is_finite()||dd<=f64::EPSILON{return Err(invalid())}for p in [points[j],points[(j+1)%3]]{let offset=sub(p,o);let distance=dot(cross(offset,v),cross(offset,v)).sqrt()/dd.sqrt();let t=dot(offset,v)/dd;if !finite(p)||!distance.is_finite()||distance>row.tol||!t.is_finite()||t.abs()>=1e6{return Err(invalid())}}}
  let plane_bound=face.tol*nlen;if !plane_bound.is_finite()||points.iter().any(|p|{let d=dot(sub(*p,plane),n);!d.is_finite()||d.abs()>plane_bound}){return Err(invalid())}let outward=cross(sub(points[1],points[0]),sub(points[2],points[0]));let orientation=dot(outward,n);if !finite(outward)||!orientation.is_finite()||orientation<=0.0{return Err(invalid())}
  let base=point(0)?;let six=self.six_volume+dot(sub(points[0],base),cross(sub(points[1],base),sub(points[2],base)));if !six.is_finite()||(self.face==3&&six<=0.0){return Err(invalid())}
  let scale=if self.unit==1{1.0}else{0.001};let mut converted=[[0.0f32;3];3];for(i,p)in points.iter().enumerate(){let xyz=if self.frame==1{[p[0],p[1],p[2]]}else{[p[0],p[2],-p[1]]};for j in 0..3{converted[i][j]=(xyz[j]*scale) as f32;if !converted[i][j].is_finite(){return Err(invalid())}}}
  let cv=|p:[f32;3]|[p[0] as f64,p[1] as f64,p[2] as f64];let out=cross(sub(cv(converted[1]),cv(converted[0])),sub(cv(converted[2]),cv(converted[0])));let len=dot(out,out).sqrt();if !len.is_finite()||len<=0.0{return Err(invalid())}let normal=[(out[0]/len)as f32,(out[1]/len)as f32,(out[2]/len)as f32];
  self.positions[self.face]=converted;self.normals[self.face]=normal;self.six_volume=six;self.face+=1;Ok(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})
 }
 /// 🛑️ Cancels without handing off any derived geometry.
 pub fn cancel(&mut self){self.cancelled=true}
 /// ✅️ All four source faces passed and have positive oriented volume.
 pub fn ready(&self,source:&SemioBrepSnapshot,revision:u64)->bool{!self.cancelled&&!self.taken&&self.face==4&&self.six_volume>0.0&&self.check(source,revision).is_ok()}
 /// 📤️ Transfers only the private fixed-size triangle plan.
 pub fn take(&mut self,source:&SemioBrepSnapshot,revision:u64,effect:&mut RetainedAllocationEffect<'_>)->Result<(Option<TrianglePlan>,RetainedCloneProgress),ValueError>{
  if !self.ready(source,revision){return Err(invalid())}let d=RetirementDemand{copy_bytes:std::mem::size_of::<TrianglePlan>(),depth:1,..Default::default()};if !retained_clone_grant_admits(effect.grant(),d)||!effect.performed(1)?{return Ok((None,Default::default()))}self.taken=true;Ok((Some(TrianglePlan{labels:self.labels.take().ok_or_else(invalid)?,ring:self.ring.take().ok_or_else(invalid)?,positions:self.positions,normals:self.normals}),RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))
 }
 /// 🧹️ Retires the retained source-bound plans under grants.
 pub fn detach_retirement(self)->semio_framework_value::retirement::controlled::ControlledRetirement<Self>{semio_framework_value::retirement::controlled::ControlledRetirement::new(self).unwrap_or_else(|_|panic!("triangle retirement"))}
}
impl TrianglePlan{fn matches(&self,s:&SemioBrepSnapshot,r:u64)->bool{self.labels.matches(s,r)&&self.ring.matches(s,r)}}
struct SnapshotGlbSource<'a>(&'a TrianglePlan);
impl GlbSource for SnapshotGlbSource<'_>{
 fn read_work(&self)->u64{64}fn valid_layout(&self)->bool{true}fn vertices(&self)->usize{12}fn indices(&self)->usize{12}fn has_normals(&self)->bool{true}
 fn position(&self,i:usize)->(Option<[f32;3]>,u64){(self.0.positions.get(i/3).and_then(|x|x.get(i%3)).copied(),64)}
 fn normal(&self,i:usize)->(Option<[f32;3]>,u64){(self.0.normals.get(i/3).copied(),64)}
 fn index(&self,i:usize)->(Option<u32>,u64){((i<12).then_some(i as u32),64)}
}
/// 🧵️ Retains an admitted GLB buffer and the original validated triangle plan.
#[derive(semio_framework_value::RetireOwned)]
pub struct DirectGlb{plan:Option<TrianglePlan>,cursor:GlbCursor,bytes:Option<Vec<u8>>,reserved:bool,complete:bool,cancelled:bool,taken:bool}
impl DirectGlb{
 /// 🎟️ Takes one validated plan and funds the fixed owner before cursor creation.
 pub fn start(source:&SemioBrepSnapshot,revision:u64,plan:&mut Option<TrianglePlan>,effect:&mut RetainedAllocationEffect<'_>)->Result<(Option<Self>,RetainedCloneProgress),ValueError>{
  if !plan.as_ref().is_some_and(|x|x.matches(source,revision)){return Err(invalid())}let d=RetirementDemand{copy_bytes:std::mem::size_of::<Self>(),depth:1,..Default::default()};if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<GLB_FRAME_WORK{return Ok((None,Default::default()))}if !effect.performed(GLB_FRAME_WORK)?{return Ok((None,Default::default()))}let cursor=GlbCursor::new(&SnapshotGlbSource(plan.as_ref().ok_or_else(invalid)?)).map_err(|_|invalid())?;Ok((Some(Self{plan:plan.take(),cursor,bytes:Some(Vec::new()),reserved:false,complete:false,cancelled:false,taken:false}),RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))
 }
 /// 📏️ Quotes the next stream byte and cursor work.
 pub fn demand(&self,source:&SemioBrepSnapshot,revision:u64)->Result<(RetirementDemand,u64),ValueError>{let p=self.plan.as_ref().ok_or_else(invalid)?;if !p.matches(source,revision){return Err(invalid())}if self.complete||self.cancelled{return Ok((Default::default(),0))}if !self.reserved{return Ok((RetirementDemand{copy_bytes:std::mem::size_of::<Vec<u8>>()+1,capacity_bytes:GLB_CAP,depth:1,..Default::default()},1))}let input=SnapshotGlbSource(p);Ok((RetirementDemand{copy_bytes:self.cursor.next_copy_demand().saturating_add(1+std::mem::size_of::<usize>()+std::mem::size_of::<bool>()),depth:1,..Default::default()},self.cursor.next_work_demand(&input)))}
 /// ⏱️ Emits at most one byte; exceeding the fixed cap refuses without publication.
 pub fn step(&mut self,source:&SemioBrepSnapshot,revision:u64,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{
  let(d,work)=self.demand(source,revision)?;if self.cancelled{return Err(invalid())}if self.complete{return Ok(Default::default())}if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<work{return Ok(Default::default())}
  if !self.reserved{if !effect.performed(1)?{return Err(invalid())}let bytes=self.bytes.as_mut().ok_or_else(invalid)?;*effect.actual()=Some(0);bytes.try_reserve_exact(GLB_CAP).map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"GLB buffer reservation failed"))?;let actual=bytes.capacity();*effect.actual()=Some(actual);self.reserved=true;let receipt=RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,retained_capacity_bytes:actual,..Default::default()};if actual>effect.grant().maximum_capacity_bytes{self.cancelled=true;return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"GLB allocation exceeds grant").with_retained_progress(receipt))}return Ok(receipt)}
  let mut byte=[0u8;1];let input=SnapshotGlbSource(self.plan.as_ref().ok_or_else(invalid)?);let local=1+std::mem::size_of::<usize>()+std::mem::size_of::<bool>();let turn=match self.cursor.advance(&input,&mut [],&mut byte,1,effect.grant().maximum_copy_bytes.saturating_sub(local),effect.grant().maximum_depth,work){Ok(t)=>t,Err(e)=>{if !effect.performed(e.work)?{return Err(invalid())}self.cancelled=true;return Err(invalid().with_retained_progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))}};
  if !effect.performed(turn.work)?{return Err(invalid())}let bytes=self.bytes.as_mut().ok_or_else(invalid)?;if self.cursor.total_bytes().is_some_and(|n|n>GLB_CAP)||(turn.written!=0&&bytes.len()>=GLB_CAP)||bytes.capacity()<GLB_CAP{self.cancelled=true;return Err(invalid().with_retained_progress(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))}if turn.written!=0{bytes.push(byte[0])}self.complete=turn.complete;Ok(RetainedCloneProgress{copied_items:1,copied_bytes:turn.copied_bytes+usize::from(turn.written!=0)*(1+std::mem::size_of::<usize>())+std::mem::size_of::<bool>(),..Default::default()})
 }
 /// 🛑️ Prevents partial bytes from being transferred.
 pub fn cancel(&mut self){self.cancelled=true}
 /// ✅️ The cursor completed and no cancellation or output transfer occurred.
 pub fn ready(&self,source:&SemioBrepSnapshot,revision:u64)->bool{!self.cancelled&&!self.taken&&self.complete&&self.plan.as_ref().is_some_and(|x|x.matches(source,revision))}
 /// 📤️ Hands off only the complete fixed-capacity derived GLB.
 pub fn take(&mut self,source:&SemioBrepSnapshot,revision:u64,effect:&mut RetainedAllocationEffect<'_>)->Result<(Option<Vec<u8>>,RetainedCloneProgress),ValueError>{
  if !self.plan.as_ref().is_some_and(|x|x.matches(source,revision))||!self.complete||self.cancelled||self.taken{return Err(invalid())}let d=RetirementDemand{copy_bytes:2*std::mem::size_of::<Option<Vec<u8>>>(),depth:1,..Default::default()};if !retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<1{return Ok((None,Default::default()))}if !effect.performed(1)?{return Ok((None,Default::default()))}self.taken=true;Ok((self.bytes.take(),RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))
 }
 /// 🧹️ Retires partial bytes and the source-bound plan under grants.
 pub fn detach_retirement(self)->semio_framework_value::retirement::controlled::ControlledRetirement<Self>{semio_framework_value::retirement::controlled::ControlledRetirement::new(self).unwrap_or_else(|_|panic!("direct GLB retirement"))}
}
`;
const testsAddition=`
fn direct_test_retire<T:semio_framework_value::RetireOwned>(mut owner:semio_framework_value::retirement::controlled::ControlledRetirement<T>){
 use semio_framework_value::{AuthoringWallet,RetainedCloneGrant};let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:16<<20,maximum_capacity_bytes:16<<20,maximum_release_bytes:16<<20,maximum_depth:128};let mut wallet=AuthoringWallet::new(grant,1<<30);
 for _ in 0..100_000{if owner.terminal_is_empty(){return}let body=owner.next_demand(0).unwrap().copy_bytes;let(turn,_)=wallet.run_settled(grant,1<<20,|effect|owner.step(body,effect)).unwrap().unwrap();let receipt=turn.result.unwrap();assert!(receipt.progress().fits(grant));wallet.post(receipt.progress()).unwrap()}panic!("direct owner retirement stalled")
}
fn direct_source_plans(source:&SemioBrepSnapshot,revision:u64)->(super::bounded_labels::LabelPlan,super::bounded_ring_census::RingPlan){
 use super::bounded_labels::{LabelPlan,LabelWork,MAX_STEP_WORK};use super::bounded_ring_census::{RingCensus,CENSUS_WORK};use semio_framework_value::{AuthoringWallet,RetainedCloneGrant,RetainedWorkOutcome,RetainedWorkPoll};
 let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:16<<20,maximum_capacity_bytes:16<<20,maximum_release_bytes:16<<20,maximum_depth:128};let mut wallet=AuthoringWallet::new(grant,1<<30);let mut labels=LabelWork::start(source,revision).unwrap();
 for _ in 0..10_000{if labels.ready(){break}let(turn,_)=wallet.run_settled(grant,MAX_STEP_WORK,|effect|{let result=labels.step(source,revision,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();wallet.post(turn.result.unwrap()).unwrap()}assert!(labels.ready());let mut output:Option<LabelPlan>=None;
 let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=labels.take(&mut output,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();wallet.post(turn.result.unwrap()).unwrap();direct_test_retire(semio_framework_value::retirement::controlled::ControlledRetirement::new(labels).unwrap_or_else(|_|panic!("direct labels retirement")));let mut ring=RingCensus::start(source,revision).unwrap();
 for _ in 0..138{let(turn,_)=wallet.run_settled(grant,CENSUS_WORK,|effect|{let result=ring.step(source,revision,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();wallet.post(turn.result.unwrap()).unwrap()}assert!(ring.ready());
 let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=ring.take(source,revision,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();let(plan,receipt)=turn.result.unwrap();wallet.post(receipt).unwrap();(output.unwrap(),plan.unwrap())
}
fn direct_triangle_plan(source:&SemioBrepSnapshot,revision:u64)->super::bounded_direct_glb::TrianglePlan{
 use super::bounded_direct_glb::{TriangleWork,PLAN_WORK};use semio_framework_value::{AuthoringWallet,RetainedCloneGrant,RetainedWorkOutcome,RetainedWorkPoll};
 let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:16<<20,maximum_capacity_bytes:16<<20,maximum_release_bytes:16<<20,maximum_depth:128};let mut wallet=AuthoringWallet::new(grant,1<<30);let(l,r)=direct_source_plans(source,revision);let(mut labels,mut ring)=(Some(l),Some(r));
 let(turn,_)=wallet.run_settled(grant,PLAN_WORK,|effect|{let result=TriangleWork::start(source,revision,Unit::Millimetre,Frame::ZUp,&mut labels,&mut ring,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();let(work,receipt)=turn.result.unwrap();wallet.post(receipt).unwrap();let mut work=work.unwrap();
 for _ in 0..8{let(turn,_)=wallet.run_settled(grant,PLAN_WORK,|effect|{let result=work.step(source,revision,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();wallet.post(turn.result.unwrap()).unwrap()}assert!(work.ready(source,revision));
 let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=work.take(source,revision,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();let(plan,receipt)=turn.result.unwrap();wallet.post(receipt).unwrap();direct_test_retire(work.detach_retirement());plan.unwrap()
}
#[test]
fn funded_direct_tetra_glb_preserves_winding_and_cancels(){
 use super::bounded_direct_glb::{DirectGlb,GLB_FRAME_WORK};use semio_framework_value::{AuthoringWallet,RetainedCloneGrant,RetainedWorkOutcome,RetainedWorkPoll};
 let (fixture,snapshot)=planar_solid_fixture("vertices");let original=snapshot.clone();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:16<<20,maximum_capacity_bytes:16<<20,maximum_release_bytes:16<<20,maximum_depth:128};let mut wallet=AuthoringWallet::new(grant,1<<30);
 let mut plan=Some(direct_triangle_plan(&snapshot,7));let denied=RetainedCloneGrant{maximum_copy_bytes:0,..grant};let(turn,_)=wallet.run_settled(denied,GLB_FRAME_WORK,|effect|{let result=DirectGlb::start(&snapshot,7,&mut plan,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();assert!(turn.result.unwrap().0.is_none());assert!(plan.is_some());
 let(turn,_)=wallet.run_settled(grant,GLB_FRAME_WORK,|effect|{let result=DirectGlb::start(&snapshot,7,&mut plan,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();let(job,receipt)=turn.result.unwrap();wallet.post(receipt).unwrap();let mut job=job.unwrap();assert!(plan.is_none());
 for _ in 0..100_000{if job.ready(&snapshot,7){break}let(d,work)=job.demand(&snapshot,7).unwrap();assert!(d.copy_bytes<=grant.maximum_copy_bytes);let(turn,_)=wallet.run_settled(grant,work,|effect|{let result=job.step(&snapshot,7,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();let receipt=turn.result.unwrap();assert!(receipt.fits(grant));wallet.post(receipt).unwrap()}assert!(job.ready(&snapshot,7));
 let(turn,_)=wallet.run_settled(grant,GLB_FRAME_WORK,|effect|{let result=job.take(&snapshot,7,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();let(output,receipt)=turn.result.unwrap();wallet.post(receipt).unwrap();let output=output.unwrap();let gltf=gltf::Gltf::from_slice(&output).unwrap();let primitive=gltf.meshes().next().unwrap().primitives().next().unwrap();let reader=primitive.reader(|buffer|match buffer.source(){gltf::buffer::Source::Bin=>gltf.blob.as_deref(),gltf::buffer::Source::Uri(_)=>None});
 let points:Vec<[f32;3]>=reader.read_positions().unwrap().collect();let normals:Vec<[f32;3]>=reader.read_normals().unwrap().collect();let indices:Vec<u32>=reader.read_indices().unwrap().into_u32().collect();assert_eq!((points.len(),indices.len()),(12,12));
 let expected:Vec<[f64;3]>=serde_json::from_value(fixture["expected"]["previewVerticesMetresYUp"].clone()).unwrap();for target in expected{assert!(points.iter().any(|point|(0..3).all(|axis|(f64::from(point[axis])-target[axis]).abs()<1e-8)))}
 for tri in indices.chunks_exact(3){let [a,b,c]=[tri[0],tri[1],tri[2]].map(|i|points[i as usize]);let u=[b[0]-a[0],b[1]-a[1],b[2]-a[2]];let v=[c[0]-a[0],c[1]-a[1],c[2]-a[2]];let cross=[u[1]*v[2]-u[2]*v[1],u[2]*v[0]-u[0]*v[2],u[0]*v[1]-u[1]*v[0]];assert!((0..3).map(|i|cross[i]*normals[tri[0] as usize][i]).sum::<f32>()>0.0)}assert_eq!(snapshot,original);direct_test_retire(semio_framework_value::retirement::controlled::ControlledRetirement::new(output).unwrap_or_else(|_|panic!("GLB retirement")));direct_test_retire(job.detach_retirement());
 let mut plan=Some(direct_triangle_plan(&snapshot,7));let(turn,_)=wallet.run_settled(grant,GLB_FRAME_WORK,|effect|{let result=DirectGlb::start(&snapshot,7,&mut plan,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();let(job,receipt)=turn.result.unwrap();wallet.post(receipt).unwrap();let mut job=job.unwrap();for _ in 0..30{let(_,work)=job.demand(&snapshot,7).unwrap();let(turn,_)=wallet.run_settled(grant,work,|effect|{let result=job.step(&snapshot,7,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();wallet.post(turn.result.unwrap()).unwrap()}job.cancel();let(turn,_)=wallet.run_settled(grant,GLB_FRAME_WORK,|effect|{let result=job.take(&snapshot,7,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();assert!(turn.result.is_err());direct_test_retire(job.detach_retirement());
}
#[test]
fn funded_direct_tetra_refuses_curved_edge(){
 use super::bounded_direct_glb::{TriangleWork,PLAN_WORK};use semio_framework_value::{AuthoringWallet,RetainedCloneGrant,RetainedWorkOutcome,RetainedWorkPoll};let(_,mut snapshot)=planar_solid_fixture("vertices");snapshot.edges[0].curve=BrepCurve::Circle{center:SemioPoint3{x:0.0,y:0.0,z:0.0},axis:SemioPoint3{x:0.0,y:0.0,z:1.0},radius:1.0};let(l,r)=direct_source_plans(&snapshot,9);let(mut labels,mut ring)=(Some(l),Some(r));let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:16<<20,maximum_capacity_bytes:16<<20,maximum_release_bytes:16<<20,maximum_depth:128};let mut wallet=AuthoringWallet::new(grant,1<<30);
 let(turn,_)=wallet.run_settled(grant,PLAN_WORK,|effect|{let result=TriangleWork::start(&snapshot,9,Unit::Millimetre,Frame::ZUp,&mut labels,&mut ring,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();let(work,receipt)=turn.result.unwrap();wallet.post(receipt).unwrap();let mut work=work.unwrap();for _ in 0..4{let(turn,_)=wallet.run_settled(grant,PLAN_WORK,|effect|{let result=work.step(&snapshot,9,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();wallet.post(turn.result.unwrap()).unwrap()}let(turn,_)=wallet.run_settled(grant,PLAN_WORK,|effect|{let result=work.step(&snapshot,9,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();assert!(turn.result.is_err());assert!(!work.ready(&snapshot,9));direct_test_retire(work.detach_retirement());
}
#[test]
fn funded_direct_tetra_refuses_trim_before_output(){
 use super::bounded_labels::{LabelWork,MAX_STEP_WORK};use semio_framework_value::{AuthoringWallet,RetainedCloneGrant,RetainedWorkOutcome,RetainedWorkPoll};let(_,mut snapshot)=planar_solid_fixture("vertices");snapshot.coedges[0].pcurve=Some(semio_s_artifact_stdio_semio_brep_schema::schema::snapshot::BrepCurve2::Line{origin:semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2{x:0.0,y:0.0},direction:semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2{x:1.0,y:0.0}});let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:16<<20,maximum_capacity_bytes:16<<20,maximum_release_bytes:16<<20,maximum_depth:128};let mut wallet=AuthoringWallet::new(grant,1<<30);let mut work=LabelWork::start(&snapshot,9).unwrap();
 let(turn,_)=wallet.run_settled(grant,MAX_STEP_WORK,|effect|{let result=work.step(&snapshot,9,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();assert!(turn.result.is_err());assert!(!work.ready());direct_test_retire(semio_framework_value::retirement::controlled::ControlledRetirement::new(work).unwrap_or_else(|_|panic!("trim refusal retirement")));
}
`;
const output=join(dirname(fileURLToPath(import.meta.url)),"🗑️generated","brep-direct-glb.patch");mkdirSync(dirname(output),{recursive:true});
writeFileSync(output,createPatch(parent,original,next,"live","proposed")+createPatch(manifestPath,manifest,manifestNext,"live","proposed")+createPatch(tests,oldTests,oldTests+testsAddition,"live","proposed")+createTwoFilesPatch("/dev/null",file,"",source,"live","proposed"));console.log(`staged ${output}`);
