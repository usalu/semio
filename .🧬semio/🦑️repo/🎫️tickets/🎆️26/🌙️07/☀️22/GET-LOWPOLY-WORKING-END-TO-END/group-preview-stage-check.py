from pathlib import Path
import csv
import json
import sqlite3

root = Path("🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖍️draw/🎮️execution/🧠️gpu-context-and-meshes")
fixture = root / "🧪️tests/group-preview-stage.csv"
db = sqlite3.connect(":memory:")
db.execute("create table stages (gesture text, sample text, instance text, alias text unique, unique(gesture,sample,instance))")
for gesture, sample, instance, alias, base, expected in csv.reader(fixture.open()):
    duplicate = db.execute("select 1 from stages where gesture=? and sample=? and instance=?", (gesture, sample, instance)).fetchone()
    conflict = db.execute("select 1 from stages where alias=?", (alias,)).fetchone()
    count = db.execute("select count(*) from stages").fetchone()[0]
    outcome = "duplicate" if duplicate else "alias" if conflict else "capacity" if count == 2 else "admit"
    assert outcome == expected
    if outcome == "admit": db.execute("insert into stages values(?,?,?,?)", (gesture, sample, instance, alias))

source = r'''
extern crate self as semio_framework_value;
extern crate self as semio_ui_prepared;
#[derive(Clone,Copy,PartialEq,Eq,Debug)] pub struct PreparedMeshPreviewIdentity { alias:u32, base:u32 }
impl PreparedMeshPreviewIdentity {pub fn key(&self)->&str{match self.alias {1=>"alias-1",2=>"alias-2",3=>"alias-3",_=>"alias-other"}} pub fn version(&self)->u64{1}}
pub struct PreparedMeshPreviewPage { bytes:[u8;1792] } impl PreparedMeshPreviewPage {pub const MAX_BATCH_PAGES:usize=8;}
struct RasterTextureWitness;
struct PreviewMeshGpu;
mod gpu_device {pub struct Submission;}
#[derive(Default)] pub struct PreparedMeshPreviewSequence;
#[derive(Clone,Copy)] pub enum PreparedMeshPreviewStatus { Pending{next_page:u64}, Sealed{next_page:u64}, Invalid{next_page:u64} }
pub struct PreparedMeshPreviewAcknowledger { identity:Option<PreparedMeshPreviewIdentity>, cancelled:bool, invalid:bool }
impl PreparedMeshPreviewAcknowledger {pub fn identity(&self)->Option<PreparedMeshPreviewIdentity>{self.identity} pub fn is_cancelled(&self)->bool{self.cancelled} pub fn status(&self)->PreparedMeshPreviewStatus{if self.invalid{PreparedMeshPreviewStatus::Invalid{next_page:0}}else{PreparedMeshPreviewStatus::Pending{next_page:0}}}}
#[derive(Default)] pub struct RetainedCloneProgress {pub copied_items:usize,pub copied_bytes:usize,pub retained_capacity_bytes:usize,pub released_bytes:usize}
#[derive(Default)] pub struct RetirementDemand {pub copy_bytes:usize,pub capacity_bytes:usize,pub release_bytes:usize,pub depth:usize}
pub enum ValueRefusalKind { WorkLimit, AllocationFailed }
#[derive(Debug)] pub struct ValueError; impl ValueError {pub fn literal(_:ValueRefusalKind,_:&str)->Self{Self} pub fn invariant(_:&str)->Self{Self}}
pub struct RetainedAllocationEffect<'a> {funded:bool,fail:bool,performed:usize,actual:Option<usize>,copy:usize,capacity:usize,release:usize,_p:std::marker::PhantomData<&'a ()>}
impl RetainedAllocationEffect<'_> {pub fn funds(&mut self,d:RetirementDemand,_:u64)->Result<bool,ValueError>{if self.fail{Err(ValueError)}else{Ok(self.funded&&d.copy_bytes<=self.copy&&d.capacity_bytes<=self.capacity&&d.release_bytes<=self.release)}} pub fn performed(&mut self,_:u64)->Result<bool,ValueError>{self.performed+=1;Ok(true)} pub fn actual(&mut self)->&mut Option<usize>{&mut self.actual}}
struct PreviewStage { identity:PreparedMeshPreviewIdentity, mesh:Option<PreviewMeshGpu>, sequence:PreparedMeshPreviewSequence, candidates:[Option<(RasterTextureWitness,u32,bool,PreparedMeshPreviewPage)>;8], candidate_len:usize, patch:usize, bytes:u64, handle:Option<PreparedMeshPreviewAcknowledger>, accepted:usize, last_used:Option<RasterTextureWitness>, drawn:Option<RasterTextureWitness>, protected:Option<RasterTextureWitness>, retirement_fence:Option<gpu_device::Submission>, fence_closed:bool }
'''
source += '#[path = ' + json.dumps(str((root / "group-preview-stage.rs").resolve()), ensure_ascii=False) + '] mod group;\n'
source += r'''
use group::*;
fn effect(funded:bool,fail:bool)->RetainedAllocationEffect<'static>{RetainedAllocationEffect{funded,fail,performed:0,actual:None,copy:usize::MAX,capacity:usize::MAX,release:usize::MAX,_p:std::marker::PhantomData}}
fn owner(alias:u32,base:u32)->(PreviewStage,PreparedMeshPreviewAcknowledger){let id=PreparedMeshPreviewIdentity{alias,base};(PreviewStage{identity:id,mesh:None,sequence:Default::default(),candidates:std::array::from_fn(|_|None),candidate_len:0,patch:0,bytes:0,handle:None,accepted:0,last_used:None,drawn:None,protected:None,retirement_fence:None,fence_closed:false},PreparedMeshPreviewAcknowledger{identity:Some(id),cancelled:false,invalid:false})}
fn key(instance:&str,gesture:u64,sample:u64,alias:u32,base:u32)->GroupPreviewStageKey{GroupPreviewStageKey::new(instance,gesture,sample,PreparedMeshPreviewIdentity{alias,base}).unwrap()}
'''
source += '#[test] fn neutral_fixture_admission() { let mut roster=GroupPreviewStageRoster::<2>::new().unwrap();let mut e=effect(true,false);for line in include_str!(' + json.dumps(str(fixture.resolve()), ensure_ascii=False) + r''').lines(){let f:Vec<_>=line.split(',').collect();let gesture=f[0].parse().unwrap();let sample=f[1].parse().unwrap();let alias=f[3].parse().unwrap();let base=f[4].parse().unwrap();let k=key(f[2],gesture,sample,alias,base);let (stage,receipt)=owner(alias,base);let outcome=match roster.admit(k,stage,receipt,&mut e).unwrap_or_else(|_|panic!("fault")) {GroupPreviewStageAdmission::Admitted(progress)=>{assert_eq!(progress.copied_items,1);"admit"},GroupPreviewStageAdmission::Refused{reason,..}=>match reason{GroupPreviewStageRefusal::Duplicate=>"duplicate",GroupPreviewStageRefusal::AliasConflict=>"alias",GroupPreviewStageRefusal::Capacity=>"capacity",_=>panic!("other refusal")},_=>panic!("blocked")};assert_eq!(outcome,f[5]);}assert_eq!(e.performed,5);}
#[test] fn denial_fault_and_exact_receipt_preserve_owners(){let mut roster=GroupPreviewStageRoster::<2>::new().unwrap();let k=key("a",1,7,1,10);let (stage,receipt)=owner(1,10);let mut zero=effect(false,false);let (stage,receipt)=match roster.admit(k,stage,receipt,&mut zero).unwrap_or_else(|_|panic!("fault")){GroupPreviewStageAdmission::Blocked{stage,receipt}=>(stage,receipt),_=>panic!("not blocked")};assert!(roster.is_empty());assert_eq!(stage.identity.alias,1);assert_eq!(zero.performed,0);let mut bad=effect(true,true);let f=match roster.admit(k,stage,receipt,&mut bad){Err(f)=>f,_=>panic!("missing fault")};assert_eq!(f.stage.identity.alias,1);let mut ready=effect(true,false);assert!(matches!(roster.admit(k,f.stage,f.receipt,&mut ready),Ok(GroupPreviewStageAdmission::Admitted(_))));let mut denied=effect(false,false);assert!(matches!(roster.take(&k,&mut denied).unwrap(),GroupPreviewStageTake::Blocked));assert_eq!(roster.get(&k).unwrap().identity.alias,1);let GroupPreviewStageTake::Taken{stage,progress}=roster.take(&k,&mut ready).unwrap() else {panic!("not taken")};assert_eq!(progress.copied_items,1);assert!(stage.handle.is_some());assert!(roster.is_empty());}
#[test] fn bounded_capacity_is_enforced(){assert!(GroupPreviewStageRoster::<0>::new().is_none());assert!(GroupPreviewStageRoster::<9>::new().is_none());}
#[test] fn empty_stable_shell_is_physically_funded_and_released(){let mut denied=effect(false,false);assert!(EmptyPreviewStageShell::reserve(&mut denied).unwrap().is_none());assert_eq!(denied.actual,None);let mut open=effect(true,false);open.copy=std::mem::size_of::<EmptyPreviewStageShell>();let (mut shell,progress)=EmptyPreviewStageShell::reserve(&mut open).unwrap().unwrap();assert_eq!(open.actual,Some(std::mem::size_of::<PreviewStage>()));assert_eq!(progress.retained_capacity_bytes,open.actual.unwrap());assert!(progress.copied_bytes<100);assert!(shell.close(&mut denied).unwrap().is_none());let mut close=effect(true,false);close.copy=std::mem::size_of::<EmptyPreviewStageShell>();let released=shell.close(&mut close).unwrap().unwrap();assert_eq!(released.released_bytes,progress.retained_capacity_bytes);assert!(shell.close(&mut close).unwrap().is_some());}
#[test] fn stable_shell_initializes_one_slot_per_turn_and_can_close_partially(){let mut open=effect(true,false);let (mut shell,_)=EmptyPreviewStageShell::reserve(&mut open).unwrap().unwrap();let mut denied=effect(false,false);assert!(shell.initialize_candidate_step(&mut denied).unwrap().is_none());let mut init=effect(true,false);init.copy=std::mem::size_of::<Option<(RasterTextureWitness,u32,bool,PreparedMeshPreviewPage)>>();for _ in 0..3{let p=shell.initialize_candidate_step(&mut init).unwrap().unwrap();assert_eq!(p.copied_items,1);assert!(p.copied_bytes<std::mem::size_of::<PreviewStage>());}assert_eq!(init.performed,3);let mut close=effect(true,false);assert!(shell.close(&mut close).unwrap().is_some());}
#[test] fn stable_shell_initializes_every_field_one_at_a_time(){let mut open=effect(true,false);let (mut shell,_)=EmptyPreviewStageShell::reserve(&mut open).unwrap().unwrap();let mut init=effect(true,false);init.copy=std::mem::size_of::<Option<(RasterTextureWitness,u32,bool,PreparedMeshPreviewPage)>>();for _ in 0..8{assert_eq!(shell.initialize_candidate_step(&mut init).unwrap().unwrap().copied_items,1);}let id=PreparedMeshPreviewIdentity{alias:1,base:10};for _ in 0..13{assert_eq!(shell.initialize_header_step(&id,&mut init).unwrap().unwrap().copied_items,1);}assert!(shell.initialized());let mut close=effect(true,false);assert!(shell.close(&mut close).unwrap().is_some());}
#[test] fn mismatched_cancelled_and_invalid_receipts_are_rejected(){for state in 0..3{let mut roster=GroupPreviewStageRoster::<1>::new().unwrap();let k=key("a",1,1,1,10);let (stage,mut receipt)=owner(1,10);match state{0=>receipt.identity=Some(PreparedMeshPreviewIdentity{alias:2,base:10}),1=>receipt.cancelled=true,_=>receipt.invalid=true};let mut e=effect(true,false);match roster.admit(k,stage,receipt,&mut e).unwrap_or_else(|_|panic!("fault")){GroupPreviewStageAdmission::Refused{reason:GroupPreviewStageRefusal::Receipt,stage,..}=>assert_eq!(stage.identity.alias,1),_=>panic!("not refused")};assert!(roster.is_empty());assert_eq!(e.performed,1);}}
'''
out = Path(__file__).parent / "🗑️generated"
out.mkdir(exist_ok=True)
(out / "group-preview-stage-check.rs").write_text(source)
print("SQLite fixture oracle passed; compiling production module by path")
