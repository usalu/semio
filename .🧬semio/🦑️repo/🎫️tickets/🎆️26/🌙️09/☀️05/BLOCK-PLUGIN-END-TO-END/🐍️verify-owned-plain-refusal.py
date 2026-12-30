"""🧪 Compile live job-failure leaf with pinned dependencies and exercise its owned refusal."""
import json
from pathlib import Path
import subprocess
import tempfile

root=Path.cwd()
ticket=Path(__file__).parent
build=Path("/private/tmp/claude-501/s/068211072079/scratchpad/block-build-lane/b/debug/build")
fingerprint=build/"semio-framework-job-failure/ff17a0b09ce0f8f7/fingerprint/lib-semio_framework_job_failure.json"
index={}
for f in build.glob("*/*/fingerprint/lib-*.json"):
    try: index[int.from_bytes(bytes.fromhex(f.with_suffix("").read_text()),"little")]=f
    except (ValueError,FileNotFoundError): pass
def artifact(f):
    name=f.name.removeprefix("lib-").removesuffix(".json")
    lane=f.parent.parent
    files=[p for p in (lane/"out").glob(f"lib{name}-{lane.name}.*") if p.suffix in {".rlib",".dylib",".so",".dll"}]
    if len(files)!=1: raise RuntimeError(f"missing exact dependency: {f}")
    return files[0]
meta=json.loads(fingerprint.read_text())
deps={row[1]:index[row[3]] for row in meta["deps"] if row[1]!="build_script_build"}
generated=ticket/"🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="plain-failure-",dir=generated) as temp:
    out=Path(temp); links=out/"deps"; links.mkdir()
    for a in build.glob("*/*/out/*"):
        if a.suffix in {".rlib",".rmeta",".dylib",".so",".dll",".a"}:
            link=links/a.name
            if not link.exists(): link.symlink_to(a)
    lib=out/"libsemio_framework_job_failure.rlib"
    source=root/"🧰️framework/🔨️modules/🧵️job/⚠️failure/🦀️.rs"
    cmd=["rustc","--edition=2021","--crate-name","semio_framework_job_failure","--crate-type=rlib",str(source),"-L",f"dependency={links}","-C","metadata=plain_refusal_live"]
    for feature in json.loads(meta["features"]): cmd += ["--cfg",f'feature="{feature}"']
    for name,dep in deps.items():
        a=artifact(dep);cmd += ["--extern",f"{name}={a}"]
        if a.with_suffix(".rmeta").is_file():cmd += ["--extern",f"{name}={a.with_suffix('.rmeta')}"]
    subprocess.run([*cmd,"-o",str(lib)],check=True)
    test=r"""
use std::alloc::{GlobalAlloc,Layout,System};
use std::sync::atomic::{AtomicBool,AtomicUsize,Ordering};
struct Observe;
static ACTIVE:AtomicBool=AtomicBool::new(false);
static ALLOCATED:AtomicUsize=AtomicUsize::new(0);
static RELEASED:AtomicUsize=AtomicUsize::new(0);
unsafe impl GlobalAlloc for Observe {
 unsafe fn alloc(&self,layout:Layout)->*mut u8 {let p=unsafe{System.alloc(layout)};if ACTIVE.load(Ordering::Relaxed)&&!p.is_null(){ALLOCATED.fetch_add(layout.size(),Ordering::Relaxed);}p}
 unsafe fn dealloc(&self,p:*mut u8,layout:Layout){if ACTIVE.load(Ordering::Relaxed){RELEASED.fetch_add(layout.size(),Ordering::Relaxed);}unsafe{System.dealloc(p,layout)}}
}
#[global_allocator] static ALLOCATOR:Observe=Observe;
use semio_framework_job_failure::OriginalTurnFailure;
use semio_framework_diagnostic::{Fault,FaultOrigin};
use semio_framework_value_retained_clone::{RetainedCloneProgress,ValueError,ValueRefusalKind};
fn make()->Fault{let mut f=Fault::new(FaultOrigin::App,"fixture.source","original owned refusal");f.retryable=true;f}
#[test]
fn moves_plain_and_preserves_every_paid_and_combined_cause(){
 let variants=[("plain",0,0),("primary",1,0),("primary",2,0),("primary",3,0),("primary",4,0),("effects",1,0),("effects",2,0),("effects",3,0),("effects",4,0),("secondary",0,1),("secondary",0,2),("secondary",0,3)];
 let axis=|index|match index {1=>RetainedCloneProgress{copied_items:1,..Default::default()},2=>RetainedCloneProgress{copied_bytes:1,..Default::default()},3=>RetainedCloneProgress{retained_capacity_bytes:1,..Default::default()},4=>RetainedCloneProgress{released_bytes:1,..Default::default()},_=>Default::default()};
 for (kind,index,secondary) in variants {
  let progress=if kind=="primary"{axis(index)}else{Default::default()};
  let fault=make().with_retained_progress(progress);let pointer=fault.message.as_ptr();let code=fault.code.0.as_ptr();
  let mut failure=OriginalTurnFailure::from(fault);failure.effects=if kind=="effects"{axis(index)}else{Default::default()};
  match secondary {1=>failure.receipt_refusal=Some(ValueError::new(ValueRefusalKind::InvariantViolated,"receipt")),2=>failure.context_refusal=Some(ValueError::new(ValueRefusalKind::InvariantViolated,"context")),3=>failure.work_refusal=Some(ValueError::new(ValueRefusalKind::InvariantViolated,"work")),_=>{}}
  let secondary_pointer=failure.receipt_refusal.as_ref().or(failure.context_refusal.as_ref()).or(failure.work_refusal.as_ref()).map(|x|x.message.as_ptr());
  assert_eq!(failure.plain_refusal().is_some(),kind=="plain"||kind=="primary");
  ALLOCATED.store(0,Ordering::Relaxed);RELEASED.store(0,Ordering::Relaxed);ACTIVE.store(true,Ordering::Relaxed);
  let result=failure.into_plain_refusal();
  ACTIVE.store(false,Ordering::Relaxed);assert_eq!((ALLOCATED.load(Ordering::Relaxed),RELEASED.load(Ordering::Relaxed)),(0,0));
  match result{
   Ok(fault)=>{assert_eq!(kind,"plain");assert_eq!((fault.message.as_ptr(),fault.code.0.as_ptr()),(pointer,code));assert!(fault.retryable);}
   Err(failure)=>{assert_ne!(kind,"plain");let fault=failure.primary_fault().unwrap();assert_eq!((fault.message.as_ptr(),fault.code.0.as_ptr()),(pointer,code));assert_eq!(fault.retained_progress(),progress);assert_eq!(failure.effects,if kind=="effects"{axis(index)}else{Default::default()});assert_eq!(failure.receipt_refusal.as_ref().or(failure.context_refusal.as_ref()).or(failure.work_refusal.as_ref()).map(|x|x.message.as_ptr()),secondary_pointer);}
  }
 }
 let failure=OriginalTurnFailure::from(ValueError::new(ValueRefusalKind::InvalidValue,"non-fault"));let pointer=failure.primary_value().unwrap().message.as_ptr();let same=failure.into_plain_refusal().unwrap_err();assert_eq!(same.primary_value().unwrap().message.as_ptr(),pointer);
}
"""
    work=(root/"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🧵️retained-command-job/🦀️.rs").read_text()
    branch=work[work.index("                let step = match result {"):work.index("                if cx.retained_progress() == before")]
    test += "\nstruct Owner { fault: Option<Fault> }\nimpl Owner { fn reducer_fault(&mut self, f:Fault){self.fault=Some(f)} fn apply(&mut self,result:Result<(),OriginalTurnFailure>)->Result<Option<()>,OriginalTurnFailure>{\n"+branch+"\nOk(Some(step))} }\n"+r"""
#[test]
fn actual_work_failure_branch_transfers_only_unpaid_fault() {
 let fault=make();let pointer=fault.message.as_ptr();let mut owner=Owner{fault:None};
 assert!(owner.apply(Err(OriginalTurnFailure::from(fault))).unwrap().is_none());
 assert_eq!(owner.fault.as_ref().unwrap().message.as_ptr(),pointer);
 let paid=RetainedCloneProgress{retained_capacity_bytes:1,..Default::default()};
 let fault=make().with_retained_progress(paid);let pointer=fault.message.as_ptr();let mut failure=OriginalTurnFailure::from(fault);failure.effects=Default::default();
 let mut owner=Owner{fault:None};let returned=owner.apply(Err(failure)).unwrap_err();
 assert!(owner.fault.is_none());assert_eq!(returned.primary_fault().unwrap().message.as_ptr(),pointer);
 assert_eq!(returned.primary_fault().unwrap().retained_progress(),paid);
}
"""
    testfile=out/"test.rs";testfile.write_text(test)
    binary=out/"test"
    cmd=["rustc","--edition=2021","--test",str(testfile),"-L",f"dependency={links}","--extern",f"semio_framework_job_failure={lib}"]
    for name in ["semio_framework_diagnostic","semio_framework_value_retained_clone"]:
        a=artifact(deps[name]);cmd += ["--extern",f"{name}={a}"]
        if a.with_suffix(".rmeta").is_file():cmd += ["--extern",f"{name}={a.with_suffix('.rmeta')}"]
    subprocess.run([*cmd,"-o",str(binary)],check=True)
    subprocess.run([str(binary),"--nocapture","--test-threads=1"],check=True)
