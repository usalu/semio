"""🧪 Exercise actual workbook Post equality wrapper and native-shaped lifecycle."""
from pathlib import Path
import runpy,subprocess,tempfile,shutil
ticket=Path(__file__).parent
base=runpy.run_path(str(ticket/"audit-xlsx-workbook-post-path.py"))
h=base["h"].split("fn main(){",1)[0]
h+=r'''
extern crate self as semio_framework_replication_retained;
extern crate self as semio_framework_value_native_storage;
pub struct NativeSeedTemplate<T>(std::marker::PhantomData<T>);impl<T> NativeSeedTemplate<T>{pub unsafe fn fields(_:usize,_:unsafe fn(*mut std::mem::MaybeUninit<T>,usize)->Option<usize>,_:unsafe fn(*mut std::mem::MaybeUninit<T>,usize)->bool)->Self{Self(std::marker::PhantomData)}}
extern crate self as semio_s_artifact_stdio_xlsx_base_replacement_equality;
pub struct RetainedCloneStep;pub struct RetainedCloneGrant;pub struct OriginalRetirementCloseLoan<'a>(std::marker::PhantomData<&'a()>);pub struct OriginalRetirementPoll;
pub mod retained{
 pub struct Reply<'a,T>(pub std::marker::PhantomData<&'a T>);pub struct Done<'a,T>(pub std::marker::PhantomData<&'a T>);
}
pub struct StoreReplacementEquality{equal:bool,ready:bool,closed:bool}
impl StoreReplacementEquality{
 pub fn receive_quote()->Result<(RetirementDemand,u64),ValueError>{Ok((RetirementDemand{copy_bytes:8,depth:1},2))}
 pub fn receive(left:RetainedCloneRef<XmlNode>,right:RetainedCloneRef<XmlNode>,out:&mut Option<Self>,effect:&mut RetainedAllocationEffect)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{effect.performed(2).unwrap();*out=Some(Self{equal:left.get()==right.get(),ready:false,closed:false});RetainedWorkOutcome{result:Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:8})),work:2}}
 pub fn advance_quote(&self,_:RetainedCloneRef<XmlNode>,_:RetainedCloneRef<XmlNode>,_:usize,_:u64)->Result<(RetirementDemand,u64),ValueError>{Ok((RetirementDemand{copy_bytes:1,depth:1},1))}
 pub fn advance_into<'r>(&mut self,_:RetainedCloneRef<XmlNode>,_:RetainedCloneRef<XmlNode>,_:usize,_:u64,_:&mut RetainedAllocationEffect,_:retained::Reply<'r,RetainedCloneStep>,_:bool)->Result<retained::Done<'r,RetainedCloneStep>,ValueError>{self.ready=true;Ok(retained::Done(std::marker::PhantomData))}
 pub fn ready(&self)->bool{self.ready}pub fn close_started(&self)->bool{self.closed}
 pub fn result_quote()->RetirementDemand{RetirementDemand{copy_bytes:1,depth:1}}
 pub fn result(&self,_:&mut RetainedAllocationEffect)->RetainedWorkOutcome<Option<(bool,RetainedCloneProgress)>>{RetainedWorkOutcome{result:Ok(Some((self.equal,Default::default()))),work:0}}
 pub fn begin_close_quote(&self)->RetirementDemand{RetirementDemand::default()}
 pub fn begin_close_work_demand(&self)->u64{1}
 pub fn begin_close_into<'r>(&mut self,_:&mut RetainedAllocationEffect,_:retained::Reply<'r,RetainedCloneStep>)->Result<retained::Done<'r,RetainedCloneStep>,ValueError>{self.closed=true;Ok(retained::Done(std::marker::PhantomData))}
 pub fn close_quote(&self,_:usize)->Result<(RetirementDemand,u64),ValueError>{Ok((RetirementDemand::default(),0))}
 pub fn requires_original_birth(&self)->bool{false}pub fn requires_original_control(&self)->bool{false}
 pub fn close_original_birth_step(&mut self,_:&mut OriginalRetirementCloseLoan,_:RetainedCloneGrant)->OriginalRetirementPoll{OriginalRetirementPoll}
 pub fn close_into<'r>(&mut self,_:Option<&mut OriginalRetirementCloseLoan>,_:usize,_:&mut RetainedAllocationEffect,_:retained::Reply<'r,RetainedCloneStep>,_:bool)->Result<retained::Done<'r,RetainedCloneStep>,ValueError>{Ok(retained::Done(std::marker::PhantomData))}
 pub fn terminal_is_empty(&self)->bool{self.closed}
}
#[path="SOURCE"] mod post_equality;
use post_equality::WorkbookPostEquality;
fn main(){
 let snapshot=Snapshot{part:Part{path:"a".into(),root:e("workbook",vec![a("xmlns",SML_NS)],vec![e("calcPr",vec![],vec![])])}};
 for different in [false,true]{
  let post=Snapshot{part:Part{path:"a".into(),root:e("workbook",vec![a("xmlns",SML_NS)],vec![e(if different{"other"}else{"calcPr"},vec![],vec![])])}};
  let before=rf(&snapshot,1);let postref=rf(&post,2);let workbook=WorkbookPart{index:0,part:rf(&snapshot.part,1),root:rf(&snapshot.part.root,1),issuer:7};
  let mut path=None;Q::receive(before,postref,&workbook,&mut path,&mut fx(2,7,Q::birth_demand().copy_bytes)).result.unwrap();
  let path=path.as_mut().unwrap();path.advance(before,postref,&workbook,&mut fx(2,7,Q::advance_demand().copy_bytes)).result.unwrap();
  let(d,w)=Q::roots_quote::<Snapshot>().unwrap();let(left,right,_)=path.project_roots(before,postref,&workbook,&mut fx(w,7,d.copy_bytes)).result.unwrap().unwrap();
  let mut eq=WorkbookPostEquality::default();let(d,w)=WorkbookPostEquality::birth_quote().unwrap();
  assert!(eq.receive(path,before,postref,&workbook,left,right,&mut fx(w-1,7,d.copy_bytes)).result.unwrap().is_none());
  eq.receive(path,before,postref,&workbook,left,right,&mut fx(w,7,d.copy_bytes)).result.unwrap();
  eq.advance_into(left,right,100,100,&mut fx(100,7,100),retained::Reply(std::marker::PhantomData),false).unwrap();
  assert_eq!(eq.result(&mut fx(1,7,100)).result.unwrap().unwrap().0,!different);
  eq.begin_close_into(&mut fx(1,7,100),retained::Reply(std::marker::PhantomData)).unwrap();
  let d=WorkbookPostEquality::finish_quote().copy_bytes;assert!(eq.finish(&mut fx(1,8,d)).result.is_err());
  eq.finish(&mut fx(1,7,d)).result.unwrap();assert!(eq.terminal_is_empty());
 }
}
'''.replace("SOURCE",str(next(Path("✏️s").rglob("🧳️workbook-commit/post-equality.rs")).resolve()))
with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated") as d:
 src=Path(d)/"law.rs";src.write_text(h)
 subprocess.run([shutil.which("rustc"),"--edition=2021","-A","warnings",str(src),"-o",str(Path(d)/"law")],check=True)
 subprocess.run([str(Path(d)/"law")],check=True)
print("actual Post equality wrapper passed equal/divergent, issuer, Work and ordered close")
