"""🧪 Type-check real cell control against shaped framework boundaries."""
from pathlib import Path
import runpy,subprocess,shutil,tempfile,os
ticket=Path(__file__).parent
os.environ["REFERENCE_HARNESS_EXTRACT_ONLY"]="1"
prior=runpy.run_path(str(ticket/"audit-xlsx-cell-driver.py"))
text=prior["text"].replace("#[path = \"cell-control.rs\"]\npub mod control;","")
control=next(prior["base"].rglob("🧮️reference-work/cell-control.rs")).read_text()
control=control[control.index("type Control="):]
stub=r"""
struct ControlBirth{value:Option<Shared>,published:bool}
struct ControlClose{first:Option<Shared>,last:Option<Shared>}
type Shared=Arc<Mutex<RevisionPollTurn>>;
impl ControlBirth {
 fn receive(_: &OriginalWorksheetRead,out:&mut Option<Self>,_:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{*out=Some(Self{value:None,published:false});Ok(true)}
 fn demand(&self)->Result<(RetirementDemand,u64),ValueError>{Ok((Default::default(),0))}
 fn step(&mut self,_:&OriginalWorksheetRead,_:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.value=Some(Arc::new(Mutex::new(RevisionPollTurn::default())));self.published=true;Ok(true)}
 fn take_output(&mut self,_:&OriginalWorksheetRead,_:&mut StepContext<'_>,out:&mut Option<Shared>)->Result<bool,OriginalTurnFailure>{*out=self.value.take();self.published=false;Ok(true)}
 fn take_output_for_close(&mut self,r:&OriginalWorksheetRead,c:&mut StepContext<'_>,out:&mut Option<Shared>)->Result<bool,OriginalTurnFailure>{self.take_output(r,c,out)}
 fn is_published(&self)->bool{self.published} fn is_empty(&self)->bool{self.value.is_none()}
 fn recovery_demand(&self)->RetirementDemand{Default::default()} fn output_demand()->RetirementDemand{Default::default()}
 fn recover_for_close(&mut self,_:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{Ok(false)}
 fn close_demand(&self)->Result<RetirementDemand,ValueError>{Ok(Default::default())}
 fn close_step(&mut self,_:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{Ok(false)}
}
fn clone_control_demand()->RetirementDemand{Default::default()}
fn clone_control(_:&ControlBirth,_:&OriginalWorksheetRead,value:&Shared,out:&mut Option<Shared>,_:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{*out=Some(Arc::clone(value));Ok(true)}
impl ControlClose{
 fn receive_demand()->RetirementDemand{Default::default()}
 fn receive(_:&mut ControlBirth,_:&OriginalWorksheetRead,first:&mut Option<Shared>,last:&mut Option<Shared>,out:&mut Option<Self>,_:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{let a=first.take();let b=last.take();assert!(a.is_some());if let Some(ref v)=b{assert!(Arc::ptr_eq(a.as_ref().unwrap(),v));}*out=Some(Self{first:a,last:b});Ok(true)}
 fn is_empty(&self)->bool{self.first.is_none()&&self.last.is_none()} fn demand(&self)->RetirementDemand{Default::default()}
 fn step(&mut self,_:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{if self.first.is_some(){drop(self.first.take())}else{drop(self.last.take())};Ok(self.is_empty())}
}
"""
module="pub mod control {use super::*;use super::birth::{CellRevisionBirth,CellFutureCandidate};use super::driver::CellRevisionDriver;"+stub+control+"}"
helper=prior["helper"]
assert text.count(helper)==1
text=text.replace(helper,module+helper)
law=r"""
fn cell_control_law<'a>(proof:&'a InsertionRevisionOutput,witness:&'a SingletonDestination,preview:&'a NumericPreview,owner:&'a Arc<XlsxSnapshot>,addresses:&'a InverseAddressCheck,authored:&'a ProvedArrayInverse,owners:&'a ArrayAnchorInverseOwners){
 use cell_revision::control::CellRevisionControl as C;
 let mut input=None;assert!(cell_revision::CellRevisionInput::receive(proof,witness,preview,owner,addresses,authored,owners,7,[8;32],&mut input,&mut cx(usize::MAX,0,0,false)).unwrap());
 let mut frame=None;assert!(C::receive(input.as_ref().unwrap(),&mut frame,&mut cx(usize::MAX,0,0,false)).unwrap());let f=frame.as_mut().unwrap();
 assert!(f.receive_birth(&mut cx(usize::MAX,0,0,false)).unwrap());assert!(f.advance_birth(&mut cx(usize::MAX,usize::MAX,0,false)).unwrap());assert!(f.take_original(&mut cx(usize::MAX,0,0,false)).unwrap());assert!(f.clone_alias(&mut cx(usize::MAX,0,0,false)).unwrap());
 let mut birth=cell_revision::birth::CellRevisionBirth::default();assert!(f.allocate_future(&mut birth,&input,&mut cx(usize::MAX,usize::MAX,0,false)).unwrap());assert!(f.publish_future(&mut birth,&mut input,&mut cx(usize::MAX,0,0,false)).unwrap());let mut candidate=None;assert!(birth.take_output(&mut candidate,&mut cx(usize::MAX,0,0,false)).unwrap());let mut driver=None;assert!(f.receive_driver(&mut candidate,&mut driver,&mut cx(usize::MAX,0,0,false)).unwrap());
 let mut result=None;for _ in 0..20000{let d=driver.as_mut().unwrap();let q=d.demand().unwrap();let mut turn=cx(q.copy_bytes,q.capacity_bytes,q.release_bytes,false);if matches!(d.step(&mut result,&mut turn).unwrap(),WorksheetRevisionStep::Complete){break}assert!(turn.work_charged<=1)}assert!(result.is_some());
 let d=driver.as_mut().unwrap();assert!(d.close_future(&result,&mut cx(usize::MAX,0,usize::MAX,true)).unwrap());assert!(f.return_alias(d,&mut cx(usize::MAX,0,0,true)).unwrap());assert!(cell_revision::driver::CellRevisionDriver::retire(&mut driver,&mut cx(usize::MAX,0,0,true)).unwrap());
 let mut cell=None;assert!(f.split_result(&mut result,&mut cell,&mut cx(usize::MAX,0,0,true)).unwrap());assert!(cell.as_ref().unwrap().authenticate(&cx(usize::MAX,0,0,false)).is_ok());assert!(cell_revision::CellRevisionOutput::close(&mut cell,&mut cx(usize::MAX,0,0,true)).unwrap());
 for _ in 0..20{if f.close_step(&mut cx(usize::MAX,0,usize::MAX,true)).unwrap(){break}}assert!(C::retire(&mut frame,&mut cx(usize::MAX,0,0,true)).unwrap());
}
"""
needle2="fn run_case(mode:u8){";assert text.count(needle2)==1;text=text.replace(needle2,law+needle2)
needle2="cell_driver_law(proof,&witness,&preview,&owner,&addresses,&authored,&owners,&live);";assert text.count(needle2)==1;text=text.replace(needle2,needle2+"cell_control_law(proof,&witness,&preview,&owner,&addresses,&authored,&owners);")
with tempfile.TemporaryDirectory(prefix="cell-control-",dir=ticket/"🗑️generated") as d:
 d=Path(d); src=d/"law.rs";exe=d/"law";src.write_text(text)
 subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(src),"-o",str(exe)],check=True,timeout=60)
 subprocess.run([str(exe)],check=True,timeout=30)
print("actual cell control type checked; existing cell driver laws passed against shaped issuer")
