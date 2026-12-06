"""🧪 Compile and drive the actual workbook physical preflight composition."""
from pathlib import Path
import runpy
import subprocess
import tempfile
ticket=Path(__file__).parent
base=runpy.run_path(str(ticket/"audit-xlsx-workbook-root-authority.py"))
h=base["h"].split("fn main(){",1)[0]
equality_fixture=(ticket/"audit-xlsx-workbook-post-equality.py").read_text()
a=equality_fixture.index("pub struct StoreReplacementEquality")
b=equality_fixture.index('#[path="SOURCE"] mod post_equality;',a)
equality_stub=equality_fixture[a:b].replace("depth:1}","depth:1,..Default::default()}")

h=h.replace("mod sparse_swap{pub enum WorksheetChildrenTarget{Root{part:usize}}}","mod sparse_swap{pub enum WorksheetChildrenTarget{Root{part:usize}}pub trait WorksheetChildrenStorage{}}")
h=h.replace("pub copy_bytes:usize,pub depth:usize","pub copy_bytes:usize,pub depth:usize,pub capacity_bytes:usize,pub release_bytes:usize")
h=h.replace("RetirementDemand{copy_bytes:8,depth:1}","RetirementDemand{copy_bytes:8,depth:1,..Default::default()}")
h=h.replace("fn saturating_add(self,b:Self)->Self{", "fn checked_add(self,b:Self)->Result<Self,ValueError>{Ok(self.saturating_add(b))}fn saturating_add(self,b:Self)->Self{")
h+=r'''
extern crate self as semio_framework_replication_retained;
extern crate self as semio_s_artifact_stdio_xlsx_base_worksheet_edit;
extern crate self as semio_s_artifact_stdio_xlsx_base_replacement_equality;
extern crate self as semio_framework_value_native_storage;
extern crate self as semio_framework_value_native_cursor_backing;
pub struct NativeProjectionBacking<T>(std::marker::PhantomData<T>);impl<T> NativeProjectionBacking<T>{pub fn new_resident(_:NativeSeedTemplate<T>)->Self{Self(std::marker::PhantomData)}}
pub struct NativeSeedTemplate<T>{parts:usize,size:unsafe fn(*mut std::mem::MaybeUninit<T>,usize)->Option<usize>,write:unsafe fn(*mut std::mem::MaybeUninit<T>,usize)->bool}
impl<T> NativeSeedTemplate<T>{
 pub unsafe fn fields(parts:usize,size:unsafe fn(*mut std::mem::MaybeUninit<T>,usize)->Option<usize>,write:unsafe fn(*mut std::mem::MaybeUninit<T>,usize)->bool)->Self{Self{parts,size,write}}
 pub fn part_count(&self)->usize{self.parts}
 pub unsafe fn part_size(&self,p:*mut std::mem::MaybeUninit<T>,i:usize)->Option<usize>{unsafe{(self.size)(p,i)}}
 pub unsafe fn write_part(&self,p:*mut std::mem::MaybeUninit<T>,i:usize)->bool{unsafe{(self.write)(p,i)}}
}

pub struct OriginalRetirementCloseLoan<'a>(std::marker::PhantomData<&'a()>);pub struct OriginalRetirementPoll;pub struct RetainedCloneGrant;pub struct RetainedCloneStep;
pub mod native_decoding{pub struct OriginalConstructionPostProof<'a>(pub std::marker::PhantomData<&'a()>);}
#[derive(Clone,Copy)]pub struct RetainedDiffPreflightAdvance;
pub mod retained{
 pub struct Reply<'a,T>(pub std::marker::PhantomData<&'a T>);pub struct Done<'a,T>(pub std::marker::PhantomData<&'a T>);
}
pub mod sparse_diff_source{use super::*;pub trait SparseDiffSource{type Document;fn doc(&self)->&Self::Document;}pub struct SparseDiffModification;impl SparseDiffModification{pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:2,..Default::default()}}pub fn matches_issuer(&self,e:&RetainedAllocationEffect)->Result<bool,ValueError>{Ok(e.issuer==7)}pub fn retire(out:&mut Option<Self>,e:&mut RetainedAllocationEffect)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{e.performed(2).unwrap();*out=None;RetainedWorkOutcome{result:Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:2})),work:2}}}}
pub mod sparse_diff_frontier{
 use super::*;pub struct Flight;impl Flight{pub fn idle(&self)->bool{true}}
 pub struct Doc{pub ptr:Option<*const XmlDiff>}impl Doc{pub fn terminal_is_empty(&self)->bool{self.ptr.is_none()}pub fn borrow(&self)->Result<RetainedCloneRef<'_,XmlDiff>,ValueError>{let v=unsafe{&*self.ptr.ok_or(ValueError)?};Ok(rf(v,2))}}
 pub struct SparseDiffSourceFrontier{pub flight:Flight,pub document:Doc,pub witness:Option<sparse_diff_source::SparseDiffModification>}
 impl Default for SparseDiffSourceFrontier{fn default()->Self{Self{flight:Flight,document:Doc{ptr:None},witness:None}}}
 impl SparseDiffSourceFrontier{
  pub fn terminal_is_empty(&self)->bool{self.document.terminal_is_empty()&&self.witness.is_none()}
  pub fn demand<D:sparse_diff_source::SparseDiffSource<Document=XmlDiff>>(&self,_:RetainedCloneRef<D>)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{copy_bytes:1,..Default::default()})}
  pub fn work_demand<D:sparse_diff_source::SparseDiffSource<Document=XmlDiff>>(&self,_:RetainedCloneRef<D>)->Result<u64,ValueError>{Ok(1)}
  pub fn preflight_into<'r,D:sparse_diff_source::SparseDiffSource<Document=XmlDiff>>(&mut self,diff:RetainedCloneRef<D>,_:usize,_:u64,_:&mut RetainedAllocationEffect, _:retained::Reply<'r,RetainedDiffPreflightAdvance>,_:bool)->Result<retained::Done<'r,RetainedDiffPreflightAdvance>,ValueError>{self.document.ptr=Some(diff.get().doc());self.witness=Some(sparse_diff_source::SparseDiffModification);Ok(retained::Done(std::marker::PhantomData))}
 }
}
impl sparse_diff_source::SparseDiffSource for Diff{type Document=XmlDiff;fn doc(&self)->&XmlDiff{&self.doc}}
pub mod candidate_frontier{use super::*;#[derive(Default)]pub struct WorksheetCandidateFrontier;impl WorksheetCandidateFrontier{
pub fn seed_template()->NativeSeedTemplate<Self>{unsafe{NativeSeedTemplate::fields(1,|_,i|if i==0{Some(0)}else{None},|p,i|{if i!=0{return false}unsafe{p.cast::<Self>().write(Self)}true})}}
pub fn terminal_is_empty(&self)->bool{true}pub fn swap_application_demand(&self,_:bool)->Result<(RetirementDemand,u64),ValueError>{Err(ValueError)}pub fn set_swap_applied<S:sparse_swap::WorksheetChildrenStorage>(&mut self,_:&commit_sources::WorksheetCommitSources,_:bool,_:RetainedCloneRef<S>,_:&mut S,_:&mut RetainedAllocationEffect)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{RetainedWorkOutcome{result:Err(ValueError),work:0}}pub fn commit_post_pending(&self)->bool{false}pub fn acknowledge_commit_post<S:sparse_swap::WorksheetChildrenStorage>(&mut self,_:&commit_sources::WorksheetCommitSources,_:RetainedCloneRef<S>,_:&mut S,_:&native_decoding::OriginalConstructionPostProof,_:&mut RetainedAllocationEffect,_:bool)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{RetainedWorkOutcome{result:Err(ValueError),work:0}}pub fn physical_commit_quote(&self,_:&commit_sources::WorksheetCommitSources,_:usize,_:u64)->Result<(RetirementDemand,u64),ValueError>{Err(ValueError)}
pub fn physical_commit_control(&self)->Result<(bool,bool),ValueError>{Ok((false,false))}
pub fn physical_commit_original_birth(&mut self,_:&mut OriginalRetirementCloseLoan,_:RetainedCloneGrant)->OriginalRetirementPoll{OriginalRetirementPoll}
pub fn advance_physical_commit_into<'r,S:sparse_swap::WorksheetChildrenStorage>(&mut self,_:&commit_sources::WorksheetCommitSources,_:RetainedCloneRef<S>,_:&mut S,_:usize,_:u64,_:&mut RetainedAllocationEffect,_:retained::Reply<'r,RetainedCloneStep>,_:bool,_:Option<&mut OriginalRetirementCloseLoan>)->Result<retained::Done<'r,RetainedCloneStep>,ValueError>{Err(ValueError)}
pub fn commit_post_demand(&self)->Option<(RetirementDemand,u64)>{None}
pub fn swap_is_accepted(&self)->bool{false}}}
pub mod commit_sources{
 use super::*;use authored_insertion::BoundWorksheetEdit;
 pub struct WorksheetCommitSources{stage:u8,closing:bool}
 impl WorksheetCommitSources{
  pub fn begin_close_demand()->RetirementDemand{RetirementDemand{copy_bytes:8,..Default::default()}}
  pub fn begin_close(&mut self,e:&mut RetainedAllocationEffect)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{e.performed(2).unwrap();self.closing=true;RetainedWorkOutcome{result:Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:8})),work:2}}
  pub fn terminal_is_empty(&self)->bool{self.closing}
  pub fn retirement(&mut self,_:&RetainedAllocationEffect)->Result<Option<()>,ValueError>{Ok(None)}
  pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:8,..Default::default()}}
  pub fn receive(_:&BoundWorksheetEdit,out:&mut Option<Self>,e:&mut RetainedAllocationEffect)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{e.performed(2).unwrap();*out=Some(Self{stage:0,closing:false});RetainedWorkOutcome{result:Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:8})),work:2}}
  pub fn demand(&self,_:&BoundWorksheetEdit)->Result<Option<RetirementDemand>,ValueError>{Ok(Some(RetirementDemand{copy_bytes:8,..Default::default()}))}
  pub fn work_demand(&self,_:&BoundWorksheetEdit)->Result<u64,ValueError>{Ok(1)}
  pub fn admit(&mut self,_:&BoundWorksheetEdit,e:&mut RetainedAllocationEffect)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{e.performed(1).unwrap();self.stage+=1;RetainedWorkOutcome{result:Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:8})),work:1}}
 }
}
impl WorkbookPartStorage for Snapshot{type Part=Part;fn xml_part_at(&self,i:usize)->Option<&Part>{(i==0).then_some(&self.part)}}
'''.replace("impl WorkbookPartStorage for Snapshot{type Part=Part;fn xml_part_at(&self,i:usize)->Option<&Part>{(i==0).then_some(&self.part)}}","")
store=r'''
 #[derive(PartialEq,Eq)]pub enum WorkbookSourceStep{Progress,Ready}
 pub struct StoreWorkbookSource;
 impl StoreWorkbookSource{
  pub fn retire_demand(&self)->RetirementDemand{RetirementDemand{copy_bytes:8,..Default::default()}}
  pub fn retire(owner:&mut Option<Self>,e:&mut RetainedAllocationEffect)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{e.performed(1).unwrap();*owner=None;RetainedWorkOutcome{result:Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:8})),work:1}}
  pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:8,..Default::default()}}
  pub fn receive<S:WorkbookPartStorage>(_:RetainedCloneRef<S>,out:&mut Option<Self>,e:&mut RetainedAllocationEffect)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{e.performed(1).unwrap();*out=Some(Self);RetainedWorkOutcome{result:Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:8})),work:1}}
  pub fn quote<S:WorkbookPartStorage>(&self,_:RetainedCloneRef<S>,_:usize)->Result<(RetirementDemand,u64),ValueError>{Ok((RetirementDemand{copy_bytes:1,..Default::default()},1))}
  pub fn advance<S:WorkbookPartStorage>(&mut self,_:RetainedCloneRef<S>,_:usize,e:&mut RetainedAllocationEffect)->RetainedWorkOutcome<(WorkbookSourceStep,RetainedCloneProgress)>{e.performed(1).unwrap();RetainedWorkOutcome{result:Ok((WorkbookSourceStep::Ready,RetainedCloneProgress{copied_items:1,copied_bytes:1})),work:1}}
  pub fn projection_quote<S:WorkbookPartStorage>()->Result<(RetirementDemand,u64),ValueError>{Ok((RetirementDemand{copy_bytes:2,..Default::default()},1))}
  pub fn project<'a,S:WorkbookPartStorage>(&self,s:RetainedCloneRef<'a,S>,e:&mut RetainedAllocationEffect)->RetainedWorkOutcome<Option<(WorkbookPart<'a,S::Part>,RetainedCloneProgress)>>{e.performed(1).unwrap();let part=s.get().xml_part_at(0).unwrap();let root=part.root_element().unwrap();RetainedWorkOutcome{result:Ok(Some((WorkbookPart{index:0,part:rf(part,1),root:rf(root,1),issuer:7},RetainedCloneProgress{copied_items:1,copied_bytes:2}))),work:1}}
  pub fn with_quote_part<S:WorkbookPartStorage,R>(&self,s:RetainedCloneRef<'_,S>,f:impl for<'a> FnOnce(WorkbookPart<'a,S::Part>)->Result<R,ValueError>)->Result<R,ValueError>{let p=s.get().xml_part_at(0).unwrap();f(WorkbookPart{index:0,part:rf(p,1),root:rf(p.root_element().unwrap(),1),issuer:7})}
 }
'''
h=h.replace("pub mod workbook_source{","pub mod workbook_source{"+store,1)
h+=equality_stub+'\n'
h+='\n#[path="'+str(next(Path("✏️s").rglob("🧳️workbook-commit/🦀️.rs")).resolve())+'"] mod composition;\n'
h+=r'''
fn main(){
 let template=composition::WorkbookPhysicalCommit::seed_template();let mut place=std::mem::MaybeUninit::<composition::WorkbookPhysicalCommit>::uninit();
 for i in 0..template.part_count(){assert!(unsafe{template.part_size(&mut place,i)}.unwrap()<=4096);assert!(unsafe{template.write_part(&mut place,i)});}
 let seeded=unsafe{place.assume_init()};assert!(seeded.terminal_is_empty());drop(seeded);
 let snapshot=Snapshot{part:Part{path:"xl/book.xml".into(),root:e("workbook",vec![a("xmlns",SML_NS)],vec![e("calcPr",vec![],vec![])])}};
 let authored=diff("xl/book.xml",XmlChildrenDiff{removed:vec![0],..Default::default()});
 let snap=rf(&snapshot,1);let source=rf(&authored,2);
 for cut in 0..220 {
  let mut owner=composition::WorkbookPhysicalCommit::default();
  let reply=retained::Reply(std::marker::PhantomData);
  owner.source_into(source,1,1,&mut fx(10,7,10000),reply,false).unwrap();
  for _ in 0..cut {
   if owner.stage()==composition::WorkbookCommitStage::Candidate{assert!(owner.candidate_parts().is_some());break}
   let(d,w)=owner.quote(snap,source,1).unwrap();
   assert!(owner.advance(snap,source,1,&mut fx(w.saturating_sub(1),7,d.copy_bytes)).result.unwrap().is_none());
   owner.advance(snap,source,1,&mut fx(w,7,d.copy_bytes)).result.unwrap();
  }
  let cd=composition::WorkbookPhysicalCommit::begin_close_demand().copy_bytes;
  assert!(owner.begin_close(&mut fx(1,8,cd)).result.is_err());
  owner.begin_close(&mut fx(1,7,cd)).result.unwrap();
  let mut complete=false;
  for _ in 0..20 {match owner.close_stage().unwrap(){
   composition::WorkbookCloseStage::Complete=>{assert!(owner.terminal_is_empty());complete=true;break},
   composition::WorkbookCloseStage::Document=>{owner.document_for_close().unwrap().document.ptr=None},
   _=>{let(d,w)=owner.close_quote().unwrap();assert!(owner.close_local(&mut fx(w.saturating_sub(1),7,d.copy_bytes)).result.unwrap().is_none());owner.close_local(&mut fx(w,7,d.copy_bytes)).result.unwrap();}
  }}
  assert!(complete,"close stalled at cut {}",cut);
 }
 println!("actual workbook preflight and 220 ordered cancellation cuts passed");
}
'''
with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated") as d:
 src=Path(d)/"law.rs";src.write_text(h)
 subprocess.run(["repo","tools","exec","--light","rustc","--","--edition=2021","-A","warnings",str(src),"-o",str(Path(d)/"law")],check=True)
 subprocess.run([str(Path(d)/"law")],check=True)
