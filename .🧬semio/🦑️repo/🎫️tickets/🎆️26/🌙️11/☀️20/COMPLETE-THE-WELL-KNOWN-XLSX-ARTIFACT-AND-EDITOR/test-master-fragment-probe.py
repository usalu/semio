from pathlib import Path
import subprocess,hashlib
t=Path(__file__).parent.resolve()
b=t/"🗑️generated"
source=(b/"master-formula-scope/fixture.rs").read_text()
source=source.replace("pub struct RetainedCloneRef<'a,T>{", "pub struct RetainedCloneRef<'a,T:?Sized>{")
source=source.replace("impl<T> Copy for RetainedCloneRef", "impl<T:?Sized> Copy for RetainedCloneRef")
source=source.replace("impl<T> Clone for RetainedCloneRef", "impl<T:?Sized> Clone for RetainedCloneRef")
source=source.replace("impl<'a,T> RetainedCloneRef", "impl<'a,T:?Sized> RetainedCloneRef")
source=source.replace("self.v as *const T as usize", "self.v as *const T as *const () as usize")
source=source.replace("impl<'a,T> retained_clone::RetainedCloneRef", "impl<'a,T:?Sized> retained_clone::RetainedCloneRef")
source=source.replace("pub fn projection_demand<U>()", "pub fn projection_demand<U:?Sized>()")
source=source.replace("pub fn project_paid<U,F>", "pub fn project_paid<U:?Sized,F>")
source += r"""
mod formula_output {
 use super::*;
 pub fn pending()->RetainedCloneStep{RetainedCloneStep::Progress(Default::default())}
 pub fn fund(effect:&mut RetainedAllocationEffect<'_>,d:RetirementDemand,work:u64)->Result<Option<RetainedCloneProgress>,ValueError>{
  if !retained_clone::retained_clone_grant_admits(effect.grant(),d)||effect.remaining_work_units()?<work{return Ok(None)}
  if !effect.performed(work)?{return Err(ValueError)}Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes}))
 }
}
#[path="__PROBE__"] mod master_fragment_probe;
#[test] fn exact_single_fragment_probe_and_loan() {
 use master_fragment_probe::{MasterFragmentProbe,FragmentStatus};
 let f=node("f",&[],vec![txt(""),node("ignored",&[],vec![txt("x")]),XmlNode::CData{text:"SUM(A1)".into()},txt("")]);
 let r=RetainedCloneRef::new(&f,7);let mut slot=None;
 assert!(matches!(MasterFragmentProbe::receive(r,&mut slot,&mut effect(0,5)).result.unwrap(),RetainedCloneStep::Progress(_)));
 MasterFragmentProbe::receive(r,&mut slot,&mut effect(1,5)).result.unwrap();let p=slot.as_mut().unwrap();
 assert_eq!(p.advance(r,&mut effect(0,5)).result.unwrap().0,FragmentStatus::Progress);
 let changed=RetainedCloneRef::new(&f,8);assert!(p.advance(changed,&mut effect(1,5)).result.is_err());
 for _ in 0..10{if p.advance(r,&mut effect(1,5)).result.unwrap().0==FragmentStatus::Single{break}}
 assert!(p.project(r,&mut effect(5,5)).result.unwrap().is_none());
 let loan=p.project(r,&mut effect(6,5)).result.unwrap().unwrap().0;assert_eq!(loan.get(),"SUM(A1)");
 let mut wrong=effect(8,5);wrong.dispatch=2;assert!(p.project(r,&mut wrong).result.is_err());
 MasterFragmentProbe::close(&mut slot,&mut effect(1,5)).result.unwrap();assert!(slot.is_none());
}
#[test] fn fragment_multipart_and_empty_fall_back(){
 use master_fragment_probe::{MasterFragmentProbe,FragmentStatus};
 for f in [node("f",&[],vec![txt("a"),txt("b")]),node("f",&[],vec![txt("")])] {
  let r=RetainedCloneRef::new(&f,7);let mut slot=None;MasterFragmentProbe::receive(r,&mut slot,&mut effect(1,5)).result.unwrap();let p=slot.as_mut().unwrap();let mut result=FragmentStatus::Progress;
  for _ in 0..10 {result=p.advance(r,&mut effect(1,5)).result.unwrap().0;if result!=FragmentStatus::Progress{break}}
  assert_eq!(result,FragmentStatus::Fallback);assert!(p.project(r,&mut effect(6,5)).result.is_err());
 }
}
"""
source=source.replace("__PROBE__",str(t/"master-fragment-probe.rs"))
out=b/"master-fragment-probe"
out.mkdir(parents=True,exist_ok=True)
(out/"fixture.rs").write_text(source)
rustc=next((Path.home()/".rustup/toolchains").glob("nightly*"))/"bin"/"rustc"
subprocess.run([str(rustc),"--edition=2021","--test",str(out/"fixture.rs"),"-o",str(out/"fixture")],check=True)
subprocess.run([str(out/"fixture"),"fragment"],check=True)
print("candidate sha256",hashlib.sha256((t/"master-fragment-probe.rs").read_bytes()).hexdigest())
