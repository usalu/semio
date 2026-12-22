from pathlib import Path
import os
import subprocess

ticket = Path(__file__).resolve().parent
root = Path(__file__).resolve().parents[7]
cache = root / ".cache/b/r/m/u/l/p983de/prototype/build"
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
source = (ticket / "glb-job-type-harness.rs").read_text()
old = "pub struct ArtifactOutputChunks; semio_framework_value::artifact_retire_leaf!(ArtifactOutputChunks);"
new = "pub struct ArtifactOutputChunks { pub bytes: Vec<u8> } semio_framework_value::artifact_retire_struct!(ArtifactOutputChunks { bytes });"
assert old in source
source = source.replace(old, new, 1)
start = source.index("pub struct Session;\n")
end = source.index("pub struct ModuleApp;", start)
source = source[:start] + r'''
pub struct Session { pub kernel:Brep }
impl Session {
 pub fn certified_solid_depth(&self,h:&str)->Result<usize,ValueError>{self.kernel.certified_solid_depth(h)}
 pub fn plan_glb_export(&self,h:&str,t:f64)->Result<NativeGlbExport,ValueError>{NativeGlbExport::plan(&self.kernel,h,t)}
 pub fn glb_export_demand(&self,h:&str,e:&NativeGlbExport,c:usize)->Result<RetirementDemand,ValueError>{e.demand(&self.kernel,h,c)}
 pub fn step_glb_export(&self,h:&str,e:&mut NativeGlbExport,o:&mut [u8],f:&mut RetainedAllocationEffect<'_>)->Result<(bool,RetainedCloneProgress),ValueError>{e.step(&self.kernel,h,o,f)}
}
pub struct ModuleGeometryOwner {pub preview:Option<PreviewCache>,pub preview_phase:u8,pub active_preview_key:String,pub session:Session}
pub struct ArtifactInstanceOperationOwnerHandle(std::rc::Rc<std::cell::RefCell<ModuleGeometryOwner>>);
impl ArtifactInstanceOperationOwnerHandle {
 pub fn with_mut<T:'static,R>(&self,f:impl FnOnce(&mut T)->Result<R,Fault>)->Result<R,Fault>{let mut owner=self.0.borrow_mut();let any=&mut *owner as &mut dyn std::any::Any;f(any.downcast_mut::<T>().ok_or(Fault)?)}
}
''' + source[end:]
source += r'''
fn main() {
    use semio_framework_job::{OperationId,Generation,StepBudget,StepContext,root_cancel_token};
    use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress};
    fn case(warm:usize, cancelled:bool) {
    let stock = RetainedCloneGrant { maximum_items:65536, maximum_copy_bytes:1<<24, maximum_capacity_bytes:1<<24, maximum_release_bytes:1<<24, maximum_depth:4096 };
    let handle="a".repeat(64);
    let owner=ModuleGeometryOwner { preview:Some(PreviewCache {key:"current".into(),handles:vec![("shape".into(),handle)]}),preview_phase:3,active_preview_key:"current".into(),session:Session {kernel:Brep {body:Body {edges:EdgeStore,curves3:CurveStore}}} };
    let mut job=glb_preview::PreviewGlbWork::new(ArtifactInstanceOperationOwnerHandle(std::rc::Rc::new(std::cell::RefCell::new(owner))));
    let mut chunks=Some(app::ArtifactOutputChunks { bytes:vec![7;4096] });
    let mut sequence=0; let mut progress=RetainedCloneProgress::default();
    {
        let mut cx=StepContext::new(OperationId(91),Generation(3),StepBudget::new(1<<20,u64::MAX,stock),root_cancel_token(),||Some(1),&mut sequence,&mut progress);
        assert!(job.receive_original_output_chunks(&mut chunks,&mut cx).unwrap());
        assert!(chunks.is_none());
        for _ in 0..warm { job.step(&ArtifactCommandInputs(std::marker::PhantomData),&mut cx).unwrap(); }
    }
    let cancel=root_cancel_token(); if cancelled {cancel.cancel_now();}
    job.begin_close();
    let mut cx=StepContext::new(OperationId(91),Generation(3),StepBudget::new(1<<20,u64::MAX,stock),cancel,||Some(1),&mut sequence,&mut progress);
    let before=cx.retained_progress().released_bytes;
    for _ in 0..65536 {
        if job.terminal_is_empty() { break; }
        job.close_step(&mut cx).unwrap();
    }
    assert!(job.terminal_is_empty(), "cancellation retires the actual worker's owned sink");
    assert!(cx.retained_progress().released_bytes-before >= if warm==0 {4096} else {4096+262144}, "original sink and reserved payload allocations are funded through retirement");
    }
    for warm in [0,30] {for cancelled in [false,true] {case(warm,cancelled);}}
    println!("actual GLB worker cancellation and abandonment drained retained sink and payload owners");
}
'''
program = generated / "glb-cancel.rs"
binary = generated / "glb-cancel"
program.write_text(source)
search = [p for p in cache.glob("*/*/out") if p.is_dir()]
arguments = [os.environ.get("RUSTC", "rustc"), "--edition=2021", "-Awarnings"]
arguments += [part for path in search for part in ("-L", "dependency=" + str(path))]
for crate, unit in [("semio_framework_value", "semio-framework-value/ab0091d135dee6ee"), ("semio_framework_job", "semio-framework-job/9cf29866d2e49db8")]:
    directory = cache / unit / "out"
    suffix = unit.split("/")[1]
    arguments += [part for extension in ("rmeta", "rlib") for part in ("--extern", f"{crate}={directory}/lib{crate}-{suffix}.{extension}")]
subprocess.run([*arguments, str(program), "-o", str(binary)], check=True, timeout=60)
subprocess.run([str(binary)], check=True, timeout=60)
