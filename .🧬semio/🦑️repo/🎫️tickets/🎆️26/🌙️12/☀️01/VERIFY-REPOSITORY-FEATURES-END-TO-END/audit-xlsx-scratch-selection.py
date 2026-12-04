"""🧪 Exercise actual issued-read scratch selection with isolated source/effect stubs."""
from pathlib import Path
import runpy,subprocess,tempfile
p=Path(__file__).resolve().parent
prior=runpy.run_path(str(p/'audit-xlsx-scratch-funded.py'))
head=prior['head'][:prior['head'].index('#[path = ')]
head=head.replace('#[derive(Debug,Default)]pub struct RetirementDemand','#[derive(Debug,Default,Clone,Copy)]pub struct RetirementDemand')
base=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/💡️inferences/🧭️cell-address')
body=r"""
extern crate self as store;
pub mod os_store{pub mod snapshot_read{
 use std::sync::Arc;
 pub struct SnapshotRead<T>{pub owner:Arc<T>,pub lease:Option<(usize,u16,u64)>,pub generation:u64,pub revision:[u8;32]}
 impl<T> SnapshotRead<T>{pub fn get(&self)->&T{&self.owner}pub fn lease_identity(&self)->Option<(usize,u16,u64)>{self.lease}pub fn commit_authority_matches(&self,g:u64,r:[u8;32])->bool{self.generation==g&&self.revision==r}}
}}
#[path="GROWTH"] mod scratch_growth;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]enum WorksheetAddressStatus{NeedWorkbookBytes(usize),NeedWorksheetBytes(usize),NeedSharedStringBytes(usize),NeedFrames(usize),Complete}
type RevisionTreeFrame=u16;
struct XlsxSnapshot;
struct WorksheetAddressCursor{snapshot:Option<std::sync::Weak<XlsxSnapshot>>,closing:bool,workbook:Vec<u8>,worksheet:Vec<u8>,shared_strings:Vec<u8>,frames:Vec<u16>}
impl WorksheetAddressCursor{
 fn check_snapshot(&self,s:&XlsxSnapshot)->Result<(),&'static str>{if self.snapshot.as_ref().is_some_and(|x|std::ptr::eq(x.as_ptr(),s)){Ok(())}else{Err("changed")}}
 fn frames_required(&self,n:usize)->usize{if n<=self.frames.capacity(){n}else{n.max(self.frames.capacity().saturating_mul(2))}}
}
#[path="SELECTION"] mod selection;
use selection::{WorksheetScratchFailure,WorksheetScratchPhase,WorksheetScratchSelection};use os_store::snapshot_read::SnapshotRead;
fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:4096,maximum_capacity_bytes:4096,maximum_release_bytes:4096,maximum_depth:8}}
fn effect<'a>(g:RetainedCloneGrant,w:u64,a:&'a mut Option<usize>)->RetainedAllocationEffect<'a>{RetainedAllocationEffect{grant:g,actual:a,work:0,maximum:w}}
fn main(){
 let owner=std::sync::Arc::new(XlsxSnapshot);let mut cursor=WorksheetAddressCursor{snapshot:Some(std::sync::Arc::downgrade(&owner)),closing:false,workbook:Vec::new(),worksheet:Vec::new(),shared_strings:Vec::new(),frames:Vec::new()};
 let mut read=SnapshotRead{owner:owner.clone(),lease:Some((13,2,7)),generation:11,revision:[3;32]};let mut marker=None;let mut selected=None;
 let mut denied=effect(grant(),0,&mut marker);let no=WorksheetScratchSelection::capture(&cursor,&read,11,[3;32],WorksheetAddressStatus::NeedWorkbookBytes(8),&mut selected,&mut denied);assert_eq!(no.work,0);assert!(selected.is_none());
 let mut paid=effect(grant(),1,&mut marker);let yes=WorksheetScratchSelection::capture(&cursor,&read,11,[3;32],WorksheetAddressStatus::NeedWorkbookBytes(8),&mut selected,&mut paid);assert_eq!(yes.work,1);assert!(yes.result.is_ok());let bind=selected.as_ref().unwrap();let (target,demand)=bind.target();assert_eq!(bind.phase(&cursor,&read).unwrap(),WorksheetScratchPhase::Allocate);assert_eq!(target,WorksheetAddressStatus::NeedWorkbookBytes(8));assert_eq!(demand.capacity_bytes,8);
 let mut no=effect(grant(),0,&mut marker);assert_eq!(bind.validate(&cursor,&read,&mut no).work,0);
 let mut yes=effect(grant(),1,&mut marker);let valid=bind.validate(&cursor,&read,&mut yes);assert_eq!(valid.work,1);assert!(valid.result.unwrap());
 read.lease=Some((13,2,8));let mut yes=effect(grant(),1,&mut marker);assert!(!bind.validate(&cursor,&read,&mut yes).result.unwrap());read.lease=Some((13,2,7));read.generation=12;let mut yes=effect(grant(),1,&mut marker);assert!(!bind.validate(&cursor,&read,&mut yes).result.unwrap());read.generation=11;
 let mut no=effect(grant(),0,&mut marker);let denied=selected.as_mut().unwrap().allocate(&cursor,&read,&mut no);assert_eq!(denied.work,0);assert!(denied.result.is_ok());assert!(marker.is_none());
 let mut yes=effect(grant(),1,&mut marker);let allocated=selected.as_mut().unwrap().allocate(&cursor,&read,&mut yes);assert_eq!(allocated.work,1);assert!(allocated.result.is_ok());assert_eq!(marker,Some(8));marker=None;assert_eq!(selected.as_ref().unwrap().phase(&cursor,&read).unwrap(),WorksheetScratchPhase::Copy);
 let quote=selected.as_ref().unwrap().advance_demand(&cursor,&read).unwrap();let mut yes=effect(grant(),1,&mut marker);let copied=selected.as_mut().unwrap().advance(&cursor,&read,&mut yes);assert_eq!(copied.work,1);let progress=match copied.result.unwrap(){RetainedCloneStep::Progress(p)|RetainedCloneStep::Complete(p)=>p};assert_eq!(progress.copied_bytes,quote.copy_bytes);assert!(cursor.workbook.is_empty());
 let mut yes=effect(grant(),1,&mut marker);assert!(WorksheetScratchSelection::retire(&mut selected,&mut yes).result.is_err());assert!(selected.is_some());
 read.generation=12;cursor.closing=true;assert_eq!(selected.as_ref().unwrap().phase(&cursor,&read).unwrap(),WorksheetScratchPhase::CancelReplacement);let mut yes=effect(grant(),1,&mut marker);assert!(selected.as_mut().unwrap().advance(&cursor,&read,&mut yes).result.is_err());assert_eq!(yes.work,0);
 read.lease=Some((13,2,8));let mut yes=effect(grant(),1,&mut marker);assert!(selected.as_mut().unwrap().cancel(&cursor,&read,&mut yes).result.is_err());assert_eq!(yes.work,0);read.lease=Some((13,2,7));
 let mut no=effect(grant(),0,&mut marker);assert_eq!(selected.as_mut().unwrap().cancel(&cursor,&read,&mut no).work,0);let quote=selected.as_ref().unwrap().cancel_demand(&cursor,&read).unwrap();let mut yes=effect(grant(),1,&mut marker);let closed=selected.as_mut().unwrap().cancel(&cursor,&read,&mut yes);assert_eq!(closed.work,1);match closed.result.unwrap(){RetainedCloneStep::Complete(p)=>assert_eq!(p.released_bytes,quote.release_bytes),_=>panic!("expected release")};assert!(cursor.workbook.is_empty());
 let mut no=effect(grant(),0,&mut marker);assert_eq!(WorksheetScratchSelection::retire(&mut selected,&mut no).work,0);assert!(selected.is_some());let mut yes=effect(grant(),1,&mut marker);assert_eq!(WorksheetScratchSelection::retire(&mut selected,&mut yes).work,1);assert!(selected.is_none());assert_eq!(read.lease,Some((13,2,7)));
 cursor.closing=false;read.generation=11;
 for status in [WorksheetAddressStatus::NeedWorkbookBytes(8),WorksheetAddressStatus::NeedWorksheetBytes(8),WorksheetAddressStatus::NeedSharedStringBytes(8),WorksheetAddressStatus::NeedFrames(8)] {
  let mut selection=None;let mut turn=effect(grant(),1,&mut marker);assert!(WorksheetScratchSelection::capture(&cursor,&read,11,[3;32],status,&mut selection,&mut turn).result.is_ok());
  let mut turn=effect(grant(),1,&mut marker);assert_eq!(selection.as_mut().unwrap().allocate(&cursor,&read,&mut turn).work,1);assert!(marker.unwrap()>0);marker=None;
  let mut turn=effect(grant(),1,&mut marker);assert_eq!(selection.as_mut().unwrap().advance(&cursor,&read,&mut turn).work,1);
  let mut turn=effect(grant(),1,&mut marker);assert_eq!(selection.as_mut().unwrap().cancel(&cursor,&read,&mut turn).work,1);
  let mut turn=effect(grant(),1,&mut marker);assert_eq!(WorksheetScratchSelection::retire(&mut selection,&mut turn).work,1);assert!(selection.is_none());
 }
 cursor.workbook=vec![5,7,9];let original=cursor.workbook.as_ptr();
 for status in [WorksheetAddressStatus::NeedWorkbookBytes(8),WorksheetAddressStatus::NeedWorksheetBytes(3),WorksheetAddressStatus::NeedSharedStringBytes(3),WorksheetAddressStatus::NeedFrames(3)] {
  let count=if status==WorksheetAddressStatus::NeedWorkbookBytes(8){8}else{3};cursor.closing=false;read.generation=11;let mut selection=None;let mut turn=effect(grant(),1,&mut marker);assert!(WorksheetScratchSelection::capture(&cursor,&read,11,[3;32],status,&mut selection,&mut turn).result.is_ok());
  let mut turn=effect(grant(),1,&mut marker);assert_eq!(selection.as_mut().unwrap().allocate(&cursor,&read,&mut turn).work,1);marker=None;
  for _ in 0..count{let mut turn=effect(grant(),1,&mut marker);assert_eq!(selection.as_mut().unwrap().advance(&cursor,&read,&mut turn).work,1);}
  assert_eq!(selection.as_ref().unwrap().phase(&cursor,&read).unwrap(),WorksheetScratchPhase::Install);let quote=selection.as_ref().unwrap().finish_demand(&cursor,&read).unwrap();let mut less=grant();less.maximum_copy_bytes=quote.copy_bytes-1;let mut turn=effect(less,1,&mut marker);assert_eq!(selection.as_mut().unwrap().finish(&mut cursor,&read,&mut turn).work,0);
  let mut turn=effect(grant(),1,&mut marker);let installed=selection.as_mut().unwrap().finish(&mut cursor,&read,&mut turn);assert_eq!(installed.work,1);match installed.result.unwrap(){RetainedCloneStep::Complete(p)=>assert_eq!(p.copied_bytes,quote.copy_bytes),_=>panic!("expected swap")};if status==WorksheetAddressStatus::NeedWorkbookBytes(8){assert_ne!(cursor.workbook.as_ptr(),original);assert_eq!(cursor.workbook,[5,7,9,0,0,0,0,0]);}
  let mut turn=effect(grant(),1,&mut marker);assert!(WorksheetScratchSelection::retire(&mut selection,&mut turn).result.is_err());
  read.generation=12;cursor.closing=true;assert_eq!(selection.as_ref().unwrap().phase(&cursor,&read).unwrap(),WorksheetScratchPhase::RetireOriginal);let quote=selection.as_ref().unwrap().cancel_demand(&cursor,&read).unwrap();assert_eq!(quote.depth,1);if quote.release_bytes>0{let mut g=grant();g.maximum_release_bytes=quote.release_bytes-1;let mut turn=effect(g,1,&mut marker);assert_eq!(selection.as_mut().unwrap().cancel(&cursor,&read,&mut turn).work,0);}let mut turn=effect(grant(),0,&mut marker);assert_eq!(selection.as_mut().unwrap().cancel(&cursor,&read,&mut turn).work,0);let mut turn=effect(grant(),1,&mut marker);assert_eq!(selection.as_mut().unwrap().cancel(&cursor,&read,&mut turn).work,1);assert_eq!(selection.as_ref().unwrap().phase(&cursor,&read).unwrap(),WorksheetScratchPhase::RetireSelection);let mut turn=effect(grant(),1,&mut marker);assert_eq!(WorksheetScratchSelection::retire(&mut selection,&mut turn).work,1);assert!(selection.is_none());
 }
 let failure=WorksheetScratchFailure::Growth(scratch_growth::ScratchGrowthFailure::AllocationExtent{actual:17,copied_bytes:9});let(_,progress)=failure.into_value_and_progress();assert_eq!(progress.copied_items,1);assert_eq!(progress.retained_capacity_bytes,17);assert_eq!(progress.copied_bytes,9);
 println!("scratch selection: original lease/epoch, cursor, zero-work and paid retirement passed");
}
""".replace('GROWTH',str((base/'💾️scratch-growth/🦀️.rs').resolve())).replace('SELECTION',str((base/'💾️scratch-selection/🦀️.rs').resolve()))
gen=p/'🗑️generated';gen.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix='scratch-select-',dir=gen) as temp:
 src=Path(temp)/'law.rs';exe=Path(temp)/'law';src.write_text(head+body)
 subprocess.run(['rustc','--edition=2021','-Awarnings',str(src),'-o',str(exe)],check=True,timeout=60)
 subprocess.run([str(exe)],check=True,timeout=10)
