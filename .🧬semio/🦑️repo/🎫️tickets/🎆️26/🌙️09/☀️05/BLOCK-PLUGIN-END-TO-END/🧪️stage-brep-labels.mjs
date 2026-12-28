import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { createPatch, createTwoFilesPatch } from "diff";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = "✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep";
const parent = `${root}/🦀️.rs`, file = `${root}/🏷️labels/🦀️.rs`, tests = `${root}/🧪️tests/🦀️.rs`;
const fixture = `${root}/🧪️tests/🏷️labels.json`;
const original = readFileSync(parent, "utf8"), oldTests = readFileSync(tests, "utf8");
const anchor = '#[cfg(test)]\n#[path = "🧪️tests/🦀️.rs"]';
if (original.split(anchor).length !== 2) throw new Error("parent anchor changed");
const next = original.replace(anchor, '#[path = "🏷️labels/🦀️.rs"]\npub mod bounded_labels;\n\n' + anchor);
const source = `//! 🏷️ Funded persistent-label planning for the small planar BRep profile.
use super::SemioBrepSnapshot;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetirementDemand,ValueError,ValueRefusalKind};
use semio_framework_value::retained_clone::retained_clone_grant_admits;

pub const LABEL_SLOTS:usize=46;
pub const MAX_ID_BYTES:usize=256;
pub const MAX_STEP_WORK:u64=514;

/// 🪪️ Labels in vertex, edge, face, shell, solid source order.
#[derive(Clone,Debug,PartialEq,semio_framework_value::RetireOwned)]
pub struct LabelPlan { labels:[u64;LABEL_SLOTS], count:usize, next_label:u64, identity:usize, revision:u64, lengths:[usize;6] }
impl LabelPlan {
 pub fn labels(&self)->&[u64]{&self.labels[..self.count]}
 pub fn next_label(&self)->u64{self.next_label}
 pub fn matches(&self,source:&SemioBrepSnapshot,revision:u64)->bool{self.identity==source as *const SemioBrepSnapshot as usize&&self.revision==revision&&self.lengths==[source.vertices.len(),source.edges.len(),source.faces.len(),source.shells.len(),source.solids.len(),source.coedges.len()]}
}

/// 🧵️ Holds only fixed-size label state; snapshot bytes remain borrowed by each turn.
#[derive(semio_framework_value::RetireOwned)]
pub struct LabelWork { identity:usize, revision:u64, lengths:[usize;6], labels:[u64;LABEL_SLOTS], total:usize, index:usize, probe:usize, coedge:usize, high:u64, next:u64, phase:u8, cancelled:bool, taken:bool }

fn invalid(message:&'static str)->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,message)}
fn source_id<'a>(s:&'a SemioBrepSnapshot,mut index:usize)->Option<&'a str>{
 if index<s.vertices.len(){return Some(&s.vertices[index].id)}index-=s.vertices.len();
 if index<s.edges.len(){return Some(&s.edges[index].id)}index-=s.edges.len();
 if index<s.faces.len(){return Some(&s.faces[index].id)}index-=s.faces.len();
 if index<s.shells.len(){return Some(&s.shells[index].id)}index-=s.shells.len();
 s.solids.get(index).map(|row|row.id.as_str())
}
impl LabelWork {
 /// 🎟️ Checks constant-size profile limits without cloning or building native topology.
 pub fn start(source:&SemioBrepSnapshot,revision:u64)->Result<Self,ValueError>{
  if source.vertices.len()>16||source.edges.len()>24||source.faces.is_empty()||source.faces.len()>4||source.shells.len()>1||source.solids.len()>1||source.coedges.len()>96{return Err(invalid("BRep label profile is too large"))}
  let total=source.vertices.len()+source.edges.len()+source.faces.len()+source.shells.len()+source.solids.len();
  Ok(Self{identity:source as *const SemioBrepSnapshot as usize,revision,lengths:[source.vertices.len(),source.edges.len(),source.faces.len(),source.shells.len(),source.solids.len(),source.coedges.len()],labels:[0;LABEL_SLOTS],total,index:0,probe:0,coedge:0,high:source.next_label,next:0,phase:0,cancelled:false,taken:false})
 }
 /// 📏️ Quotes at most one label write; each source comparison inspects at most 256 bytes per ID.
 pub fn demand(&self)->RetirementDemand{if self.cancelled||self.phase==3{RetirementDemand::default()}else{RetirementDemand{copy_bytes:std::mem::size_of::<u64>(),depth:1,..Default::default()}}}
 /// ⏱️ Checks one pcurve, scans one ID, or compares/resolves one prior ID per funded turn.
 pub fn step(&mut self,source:&SemioBrepSnapshot,revision:u64,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{
  if self.identity!=source as *const SemioBrepSnapshot as usize||self.revision!=revision||self.lengths!=[source.vertices.len(),source.edges.len(),source.faces.len(),source.shells.len(),source.solids.len(),source.coedges.len()]{return Err(invalid("BRep label source changed"))}
  if self.cancelled||self.phase==3||effect.remaining_work_units()?<MAX_STEP_WORK||!retained_clone_grant_admits(effect.grant(),self.demand()){return Ok(Default::default())}
  if !effect.performed(MAX_STEP_WORK)?{return Ok(Default::default())}
  let mut copied=0;
  match self.phase {
   0=>{if let Some(row)=source.coedges.get(self.coedge){if row.pcurve.is_some(){return Err(invalid("BRep pcurves are not supported by this profile"))}self.coedge+=1}else{self.phase=1;self.index=0}},
   1=>{if self.index==self.total{self.phase=2;self.index=0;self.next=self.high}else{let id=source_id(source,self.index).ok_or_else(||invalid("BRep label source changed"))?;if id.is_empty()||id.len()>MAX_ID_BYTES{return Err(invalid("BRep label is empty or too long"))}if let Ok(n)=id.parse::<u64>(){self.high=self.high.max(n.checked_add(1).ok_or_else(||invalid("BRep numeric label overflows"))?)}self.index+=1}},
   2=>{if self.index==self.total{self.phase=3}else{let id=source_id(source,self.index).ok_or_else(||invalid("BRep label source changed"))?;if id.is_empty()||id.len()>MAX_ID_BYTES{return Err(invalid("BRep label is empty or too long"))}if self.probe<self.index{let old=source_id(source,self.probe).ok_or_else(||invalid("BRep label source changed"))?;if old.is_empty()||old.len()>MAX_ID_BYTES{return Err(invalid("BRep label is empty or too long"))}if old==id{self.labels[self.index]=self.labels[self.probe];copied=std::mem::size_of::<u64>();self.index+=1;self.probe=0}else{self.probe+=1}}else{let label=match id.parse::<u64>(){Ok(n)=>n,Err(_)=>{let n=self.next;self.next=self.next.checked_add(1).ok_or_else(||invalid("BRep label sequence overflows"))?;n}};self.labels[self.index]=label;copied=std::mem::size_of::<u64>();self.index+=1;self.probe=0}}},
   _=>return Err(invalid("BRep label phase changed"))
  }
  Ok(RetainedCloneProgress{copied_items:1,copied_bytes:copied,..Default::default()})
 }
 /// 🛑️ Cancels without publishing a partial plan.
 pub fn cancel(&mut self){self.cancelled=true}
 /// 📤️ Copies the completed fixed-size plan only after its full transfer is funded.
 pub fn take(&mut self,output:&mut Option<LabelPlan>,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{
  if self.cancelled||self.taken||self.phase!=3||output.is_some(){return Err(invalid("BRep label plan is not available"))}
  let d=RetirementDemand{copy_bytes:std::mem::size_of::<LabelPlan>(),depth:1,..Default::default()};
  if !retained_clone_grant_admits(effect.grant(),d)||!effect.performed(1)?{return Ok(Default::default())}
  *output=Some(LabelPlan{labels:self.labels,count:self.total,next_label:self.next,identity:self.identity,revision:self.revision,lengths:self.lengths});self.taken=true;
  Ok(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})
 }
 /// ✅️ True only after all IDs were resolved.
 pub fn ready(&self)->bool{self.phase==3&&!self.cancelled&&!self.taken}
}
`;
const testAddition = `
#[test]
fn bounded_label_plan_matches_native_conversion_and_cancels() {
    use super::bounded_labels::{LabelPlan,LabelWork,MAX_STEP_WORK};
    use semio_framework_value::{AuthoringWallet,RetainedCloneGrant,RetainedCloneProgress,RetainedWorkOutcome,RetainedWorkPoll};
    for snapshot in [triangle(),planar_solid_fixture("vertices").1] {
        let (body,_) = body_from_snapshot_with_face_ids(&snapshot).unwrap();
        let expected:Vec<u64> = body.vertices.iter().map(|(_,x)|x.label.0).chain(body.edges.iter().map(|(_,x)|x.label.0)).chain(body.faces.iter().map(|(_,x)|x.label.0)).chain(body.shells.iter().map(|(_,x)|x.label.0)).chain(body.solids.iter().map(|(_,x)|x.label.0)).collect();
        let mut job=LabelWork::start(&snapshot,7).unwrap();
        let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:std::mem::size_of::<LabelPlan>(),maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:1};
        let mut wallet=AuthoringWallet::new(grant,1_000_000);
        let(turn,_)=wallet.run_settled(grant,MAX_STEP_WORK,|effect|{let result=job.step(&snapshot,8,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();
        assert!(turn.result.is_err());assert!(!job.ready());
        let mut turns=0;
        while !job.ready(){
            let (turn,_)=wallet.run_settled(grant,MAX_STEP_WORK,|effect|{let result=job.step(&snapshot,7,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();
            assert!(turn.work<=u128::from(MAX_STEP_WORK));let receipt=turn.result.unwrap();assert!(receipt.fits(grant));wallet.post(receipt).unwrap();turns+=1;assert!(turns<10_000);
        }
        let mut result=None;
        let denied=RetainedCloneGrant{maximum_copy_bytes:std::mem::size_of::<LabelPlan>()-1,..grant};
        let(turn,_)=wallet.run_settled(denied,1,|effect|{let result=job.take(&mut result,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();
        assert_eq!(turn.result.unwrap(),RetainedCloneProgress::default());assert!(result.is_none());assert!(job.ready());
        let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=job.take(&mut result,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();
        wallet.post(turn.result.unwrap()).unwrap();let plan=result.take().unwrap();assert!(plan.matches(&snapshot,7));assert!(!plan.matches(&snapshot,8));assert_eq!(plan.labels(),expected.as_slice());assert_eq!(plan.next_label(),body.labels.next());
        let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=job.take(&mut result,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();assert!(turn.result.is_err());assert!(result.is_none());
        let mut cancelled=LabelWork::start(&snapshot,7).unwrap();cancelled.cancel();let mut absent=None;
        let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=cancelled.take(&mut absent,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();
        assert!(turn.result.is_err());assert!(absent.is_none());
    }
}

#[test]
fn bounded_label_plan_refuses_pcurve_before_building_topology() {
    use super::bounded_labels::{LabelWork,MAX_STEP_WORK};
    use semio_s_artifact_stdio_semio_brep_schema::schema::snapshot::BrepCurve2;
    use semio_framework_value::{AuthoringWallet,RetainedCloneGrant,RetainedWorkOutcome,RetainedWorkPoll};
    let (_,mut snapshot)=planar_solid_fixture("vertices");
    snapshot.coedges[0].pcurve=Some(BrepCurve2::Line{origin:Default::default(),direction:Default::default()});
    let mut job=LabelWork::start(&snapshot,1).unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:8,maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:1};
    let mut wallet=AuthoringWallet::new(grant,MAX_STEP_WORK);
    let(turn,_)=wallet.run_settled(grant,MAX_STEP_WORK,|effect|{let result=job.step(&snapshot,1,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();
    assert!(turn.result.is_err());assert!(!job.ready());
}

#[test]
fn bounded_label_plan_preserves_numeric_and_duplicate_identities() {
    use super::bounded_labels::{LabelPlan,LabelWork,MAX_STEP_WORK};
    use semio_framework_value::{AuthoringWallet,RetainedCloneGrant,RetainedWorkOutcome,RetainedWorkPoll};
    let fixture:serde_json::Value=serde_json::from_str(include_str!("🏷️labels.json")).unwrap();
    let ids=fixture["ids"].as_array().unwrap();let mut snapshot=triangle();snapshot.edges.truncate(2);
    snapshot.next_label=fixture["nextLabel"].as_u64().unwrap();
    for (row,id) in snapshot.vertices.iter_mut().zip(&ids[..3]){row.id=id.as_str().unwrap().into()}
    for (row,id) in snapshot.edges.iter_mut().zip(&ids[3..5]){row.id=id.as_str().unwrap().into()}
    snapshot.faces[0].id=ids[5].as_str().unwrap().into();
    let mut job=LabelWork::start(&snapshot,1).unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:std::mem::size_of::<LabelPlan>(),maximum_capacity_bytes:0,maximum_release_bytes:0,maximum_depth:1};
    let mut wallet=AuthoringWallet::new(grant,1_000_000);
    for _ in 0..10_000{if job.ready(){break}let(turn,_)=wallet.run_settled(grant,MAX_STEP_WORK,|effect|{let result=job.step(&snapshot,1,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();wallet.post(turn.result.unwrap()).unwrap();}
    assert!(job.ready());let mut output=None;
    let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=job.take(&mut output,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();wallet.post(turn.result.unwrap()).unwrap();
    let output=output.unwrap();let expected:Vec<u64>=serde_json::from_value(fixture["labels"].clone()).unwrap();assert_eq!(output.labels(),expected.as_slice());assert_eq!(output.next_label(),fixture["next"].as_u64().unwrap());
}
`;
const output = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated", "brep-labels.patch");
mkdirSync(dirname(output), { recursive: true });
const fixtureData = readFileSync(new URL("./🔣️brep-labels.fixture.json", import.meta.url), "utf8");
writeFileSync(output, createPatch(parent, original, next, "live", "proposed") + createPatch(tests, oldTests, oldTests + testAddition, "live", "proposed") + createTwoFilesPatch("/dev/null", file, "", source, "live", "proposed") + createTwoFilesPatch("/dev/null", fixture, "", fixtureData, "live", "proposed"));
console.log(`staged ${output}`);
