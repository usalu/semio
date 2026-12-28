import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { createPatch, createTwoFilesPatch } from "diff";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = "✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep";
const parent = `${root}/🦀️.rs`, file = `${root}/📍️vertices/🦀️.rs`, tests = `${root}/🧪️tests/🦀️.rs`;
const manifestPath = "✏️s/🔌️plugins/🧱️block/🌉️hubs/📦️packages/🦀️rust/Cargo.toml";
const original = readFileSync(parent, "utf8"), oldTests = readFileSync(tests, "utf8"), manifest = readFileSync(manifestPath, "utf8");
const anchor = '#[cfg(test)]\n#[path = "🧪️tests/🦀️.rs"]';
if (original.split(anchor).length !== 2) throw new Error("parent anchor changed");
const next = original.replace(anchor, '#[path = "📍️vertices/🦀️.rs"]\nmod bounded_vertices;\n\n' + anchor);
if (manifest.split('brep = ["dep:semio-os-channel"').length !== 2 || manifest.split('[dependencies]\n').length !== 2) throw new Error("manifest anchor changed");
let nextManifest = manifest.replace('brep = ["dep:semio-os-channel"', 'brep = ["dep:semio-framework-3d-brep-vector", "dep:semio-framework-3d-brep-tolerance", "dep:semio-os-channel"');
nextManifest = nextManifest.replace('[dependencies]\n', '[dependencies]\nsemio-framework-3d-brep-vector = { path = "../../../../../../🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/➡️vector/📦️packages/🦀️rust", optional = true }\nsemio-framework-3d-brep-tolerance = { path = "../../../../../../🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/📏️tolerance/📦️packages/🦀️rust", optional = true }\n');
const source = `//! 📍️ Funded first native arena phase for the bounded planar BRep profile.
use super::{SemioBrepSnapshot,bounded_labels::LabelPlan};
use semio_framework_3d_brep_representation::{arena::VertexId,topology::{Body,Vertex,history::{LabelSource,PersistentLabel}}};
use semio_framework_3d_brep_tolerance::Tol;
use semio_framework_3d_brep_vector::Pnt3;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetirementDemand,ValueError,ValueRefusalKind};
use semio_framework_value::retained_clone::retained_clone_grant_admits;

fn invalid(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,message)}

/// 📦️ A partial native Body and exact source labels for the next topology phase.
#[derive(semio_framework_value::RetireOwned)]
pub struct VertexPhaseOutput { pub body:Body, pub labels:LabelPlan, pub vertex_ids:[Option<VertexId>;16], pub count:usize }

/// 🧵️ Owns all partial arena pages until transfer or controlled cancellation.
#[derive(semio_framework_value::RetireOwned)]
pub struct VertexWork { body:Option<Body>, labels:Option<LabelPlan>, pending:Option<Vertex>, ids:[Option<VertexId>;16], index:usize, cancelled:bool, taken:bool }
impl VertexWork {
 /// 📏️ Quotes the fixed body/ID frame before taking the label plan.
 pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:std::mem::size_of::<Self>(),depth:1,..Default::default()}}
 /// 🎟️ Transfers the matching label plan only after its fixed frame is funded.
 pub fn start(source:&SemioBrepSnapshot,revision:u64,labels:&mut Option<LabelPlan>,effect:&mut RetainedAllocationEffect<'_>)->Result<(Option<Self>,RetainedCloneProgress),ValueError>{
  if !labels.as_ref().is_some_and(|labels|labels.matches(source,revision))||source.vertices.len()>16{return Err(invalid("BRep vertex source or label plan changed"))}
  let demand=Self::birth_demand();if !retained_clone_grant_admits(effect.grant(),demand)||!effect.performed(1)?{return Ok((None,Default::default()))}
  let labels=labels.take().expect("validated label plan");let mut body=Body::new();body.labels=LabelSource::from_next(labels.next_label());
  Ok((Some(Self{body:Some(body),labels:Some(labels),pending:None,ids:[None;16],index:0,cancelled:false,taken:false}),RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
 }
 fn check(&self,source:&SemioBrepSnapshot,revision:u64)->Result<(),ValueError>{if !self.labels.as_ref().is_some_and(|labels|labels.matches(source,revision)){return Err(invalid("BRep vertex source changed"))}Ok(())}
 /// 📏️ Quotes the next arena backing reservation or one original vertex transfer.
 pub fn demand(&self,source:&SemioBrepSnapshot,revision:u64)->Result<RetirementDemand,ValueError>{
  self.check(source,revision)?;if self.cancelled||self.index==source.vertices.len(){return Ok(Default::default())}
  if self.pending.is_none(){return Ok(RetirementDemand{copy_bytes:std::mem::size_of::<Vertex>(),depth:1,..Default::default()})}
  let arena=&self.body.as_ref().ok_or_else(||invalid("BRep vertex body is absent"))?.vertices;
  let (mut demand,_)=arena.fresh_insert_demand()?;demand.copy_bytes=demand.copy_bytes.checked_add(std::mem::size_of::<VertexId>()).ok_or_else(||ValueError::invariant("BRep vertex quote overflow"))?;Ok(demand)
 }
 /// ⛽️ Quotes the selected original arena path and fixed vertex-ID update.
 pub fn work_demand(&self,source:&SemioBrepSnapshot,revision:u64)->Result<u64,ValueError>{self.check(source,revision)?;if self.cancelled||self.index==source.vertices.len(){return Ok(0)}if self.pending.is_none(){return Ok(1)}self.body.as_ref().ok_or_else(||invalid("BRep vertex body is absent"))?.vertices.fresh_insert_demand()?.1.checked_add(1).ok_or_else(||ValueError::invariant("BRep vertex work quote overflow"))}
 /// ⏱️ Prepares one original vertex, reserves one page, or inserts one original donor.
 pub fn step(&mut self,source:&SemioBrepSnapshot,revision:u64,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{
  self.check(source,revision)?;if self.cancelled||self.index==source.vertices.len(){return Ok(Default::default())}
  let grant=effect.grant();let demand=self.demand(source,revision)?;let work=self.work_demand(source,revision)?;
  if !retained_clone_grant_admits(grant,demand)||effect.remaining_work_units()?<work{return Ok(Default::default())}
  if self.pending.is_none(){
   let row=&source.vertices[self.index];if ![row.point.x,row.point.y,row.point.z,row.tol].iter().all(|value|value.is_finite())||row.tol<=0.0{return Err(invalid("BRep vertex must be finite with positive tolerance"))}
   let label=self.labels.as_ref().and_then(|labels|labels.labels().get(self.index)).copied().ok_or_else(||invalid("BRep vertex label is absent"))?;
   if !effect.performed(1)?{return Ok(Default::default())}
   self.pending=Some(Vertex{position:Pnt3{x:row.point.x,y:row.point.y,z:row.point.z},tol:Tol::new(row.tol),label:PersistentLabel(label)});
   return Ok(RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<Vertex>(),..Default::default()});
  }
  let body=self.body.as_mut().ok_or_else(||invalid("BRep vertex body is absent"))?;
  let(id,mut receipt)=body.vertices.fresh_insert_effect(&mut self.pending,effect)?;
  if let Some(id)=id{if !effect.performed(1)?{return Err(ValueError::invariant("BRep vertex ID work was not admitted").with_retained_progress(receipt))}self.ids[self.index]=Some(id);self.index+=1;receipt.copied_bytes=receipt.copied_bytes.saturating_add(std::mem::size_of::<VertexId>());}
  if !receipt.fits(grant){return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"BRep vertex transfer exceeded grant").with_retained_progress(receipt))}Ok(receipt)
 }
 /// 🛑️ Prevents partial body transfer while retaining every page for controlled retirement.
 pub fn cancel(&mut self){self.cancelled=true}
 /// 📍️ Number of vertices already owned by the partial body.
 pub fn count(&self)->usize{self.index}
 /// ✅️ The vertex phase may transfer only after every source vertex was inserted.
 pub fn ready(&self,source:&SemioBrepSnapshot,revision:u64)->bool{!self.cancelled&&!self.taken&&self.body.is_some()&&self.check(source,revision).is_ok()&&self.index==source.vertices.len()}
 /// 📤️ Transfers the original partially constructed body only to the next topology owner.
 pub fn take(&mut self,source:&SemioBrepSnapshot,revision:u64,output:&mut Option<VertexPhaseOutput>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{
  if !self.ready(source,revision)||output.is_some(){return Err(invalid("BRep vertex phase is not available"))}
  let demand=RetirementDemand{copy_bytes:std::mem::size_of::<VertexPhaseOutput>(),depth:1,..Default::default()};
  if !retained_clone_grant_admits(effect.grant(),demand)||!effect.performed(1)?{return Ok(Default::default())}
  *output=Some(VertexPhaseOutput{body:self.body.take().expect("validated body"),labels:self.labels.take().expect("validated labels"),vertex_ids:self.ids,count:self.index});self.taken=true;
  Ok(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})
 }
 /// 🧹️ Retains every partial native page until the caller funds its typed retirement.
 pub fn detach_retirement(self)->semio_framework_value::retirement::controlled::ControlledRetirement<Self>{semio_framework_value::retirement::controlled::ControlledRetirement::new(self).unwrap_or_else(|_|panic!("BRep vertex retirement"))}
}
`;
const testAddition = `
fn vertex_phase_label_plan(snapshot:&SemioBrepSnapshot,revision:u64)->super::bounded_labels::LabelPlan{
    use super::bounded_labels::{LabelPlan,LabelWork,MAX_STEP_WORK};
    use semio_framework_value::{AuthoringWallet,RetainedCloneGrant,RetainedWorkOutcome,RetainedWorkPoll};
    let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:std::mem::size_of::<LabelPlan>(),maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:1};
    let mut wallet=AuthoringWallet::new(grant,1_000_000);let mut work=LabelWork::start(snapshot,revision).unwrap();
    for _ in 0..10_000{if work.ready(){break}let(turn,_)=wallet.run_settled(grant,MAX_STEP_WORK,|effect|{let result=work.step(snapshot,revision,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();wallet.post(turn.result.unwrap()).unwrap();}
    assert!(work.ready());let mut output=None;
    let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=work.take(&mut output,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();wallet.post(turn.result.unwrap()).unwrap();output.unwrap()
}

fn retire_vertex_phase_owner<T:semio_framework_value::RetireOwned>(mut owner:semio_framework_value::retirement::controlled::ControlledRetirement<T>){
    use semio_framework_value::{AuthoringWallet,RetainedCloneGrant};
    let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:16<<20,maximum_capacity_bytes:16<<20,maximum_release_bytes:16<<20,maximum_depth:128};let mut wallet=AuthoringWallet::new(grant,1<<30);
    for _ in 0..100_000{if owner.terminal_is_empty(){return}let body=owner.next_demand(0).unwrap().copy_bytes;let(turn,_)=wallet.run_settled(grant,1<<20,|effect|owner.step(body,effect)).unwrap().unwrap();let receipt=turn.result.unwrap();assert!(receipt.progress().fits(grant));wallet.post(receipt.progress()).unwrap();}panic!("vertex owner retirement stalled")
}

#[test]
fn funded_vertex_phase_matches_native_tetrahedron_and_cancels() {
    use super::bounded_vertices::{VertexPhaseOutput,VertexWork};
    use semio_framework_value::{AuthoringWallet,RetainedCloneGrant,RetainedWorkOutcome,RetainedWorkPoll};
    let (_,snapshot)=planar_solid_fixture("vertices");let (reference,_)=body_from_snapshot_with_face_ids(&snapshot).unwrap();
    let mut labels=Some(vertex_phase_label_plan(&snapshot,7));
    let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:16<<20,maximum_capacity_bytes:16<<20,maximum_release_bytes:16<<20,maximum_depth:128};let mut wallet=AuthoringWallet::new(grant,1<<30);
    let denied=RetainedCloneGrant{maximum_copy_bytes:0,..grant};
    let(turn,_)=wallet.run_settled(denied,1,|effect|{let result=VertexWork::start(&snapshot,7,&mut labels,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();
    let (none,receipt)=turn.result.unwrap();assert!(none.is_none());assert_eq!(receipt,Default::default());assert!(labels.is_some());
    let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=VertexWork::start(&snapshot,7,&mut labels,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();
    let (work,receipt)=turn.result.unwrap();wallet.post(receipt).unwrap();let mut work=work.unwrap();assert!(labels.is_none());
    let first=work.demand(&snapshot,7).unwrap();assert!(first.copy_bytes>0);
    let denied=RetainedCloneGrant{maximum_copy_bytes:0,..grant};
    let(turn,_)=wallet.run_settled(denied,1,|effect|{let result=work.step(&snapshot,7,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();
    assert_eq!(turn.result.unwrap(),Default::default());assert_eq!(work.count(),0);
    for _ in 0..10_000{if work.ready(&snapshot,7){break}let quote=work.demand(&snapshot,7).unwrap();let budget=work.work_demand(&snapshot,7).unwrap();assert!(quote.capacity_bytes<=grant.maximum_capacity_bytes);let(turn,_)=wallet.run_settled(grant,budget,|effect|{let result=work.step(&snapshot,7,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();assert!(turn.work<=u128::from(budget));let receipt=turn.result.unwrap();assert!(receipt.fits(grant));wallet.post(receipt).unwrap();}
    assert!(work.ready(&snapshot,7));let mut output=None;
    let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=work.take(&snapshot,7,&mut output,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();wallet.post(turn.result.unwrap()).unwrap();
    let output:VertexPhaseOutput=output.unwrap();assert_eq!(output.count,snapshot.vertices.len());
    assert_eq!(output.body.vertices.iter().map(|(_,v)|v).collect::<Vec<_>>(),reference.vertices.iter().map(|(_,v)|v).collect::<Vec<_>>());
    assert_eq!(output.body.labels.next(),reference.labels.next());for id in output.vertex_ids[..output.count].iter().flatten(){assert!(output.body.vertices.get(*id).is_some());}
    retire_vertex_phase_owner(work.detach_retirement());retire_vertex_phase_owner(semio_framework_value::retirement::controlled::ControlledRetirement::new(output).unwrap_or_else(|_|panic!("vertex output retirement")));

    let mut labels=Some(vertex_phase_label_plan(&snapshot,7));
    let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=VertexWork::start(&snapshot,7,&mut labels,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();let(work,receipt)=turn.result.unwrap();wallet.post(receipt).unwrap();let mut work=work.unwrap();
    for _ in 0..100{if work.count()>0{break}let budget=work.work_demand(&snapshot,7).unwrap();let(turn,_)=wallet.run_settled(grant,budget,|effect|{let result=work.step(&snapshot,7,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();wallet.post(turn.result.unwrap()).unwrap();}assert!(work.count()>0);work.cancel();let mut absent=None;
    let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=work.take(&snapshot,7,&mut absent,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();assert!(turn.result.is_err());assert!(absent.is_none());retire_vertex_phase_owner(work.detach_retirement());
}
`;
const output = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated", "brep-vertices.patch");
mkdirSync(dirname(output), { recursive: true });
writeFileSync(output, createPatch(parent, original, next, "live", "proposed") + createPatch(manifestPath, manifest, nextManifest, "live", "proposed") + createPatch(tests, oldTests, oldTests + testAddition, "live", "proposed") + createTwoFilesPatch("/dev/null", file, "", source, "live", "proposed"));
console.log(`staged ${output}`);
