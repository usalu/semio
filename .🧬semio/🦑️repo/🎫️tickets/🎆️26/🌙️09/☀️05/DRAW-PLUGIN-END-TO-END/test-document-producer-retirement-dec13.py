"""🧪 Exercise extracted staged cursor retirement and check all reset call sites."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile
import json,subprocess
p=Path(__file__).parent
g=p/"🗑️generated"
stage=g/"wgpu-document-producer-retirement-dec13.zip"
assert sha256(stage.read_bytes()).hexdigest()=="60eb8d41a921b9fa8f11d4de4155df8f710fd396528ef10e24fc3e9d2787eef6"
with ZipFile(stage) as z:
 m=json.loads(z.read("stage.json"))
 paths=list(m["bases"])
 def get(s):
  return z.read("tree/"+next(k for k in paths if k.endswith(s))).decode()
 doc=get("retained-document-consumer/🦀️.rs")
 panel=get("🪀️view-panels/🖼️chrome-frame-and-main-window/🦀️.rs")
 frame=get("🧊️renderer/🧾️frame-build/🦀️.rs")
 trait=doc.split("/// 🧹 Retires one source-facing document producer",1)[1].split("#[derive(Default)]",1)[0]
 methods=doc.split("impl UiDocumentFrameCursor {",1)[1].split("    /// ⏱️ Whether the last step",1)[0]
 assert panel.count("cursor.document_reset_pending = true;")==6
 assert "if cursor.document_reset_pending {" in panel
 assert "self.pending_advance = Some(phase);" in panel
 assert "cursor.pending_child_reset = true;" in panel
 assert "if !self.chrome.child.document.retirement_is_empty()" in frame
 code="\n".join("mod staged_%d {\n%s\n}"%(i,z.read("tree/"+k).decode()) for i,k in enumerate(paths))
 subprocess.run(["repo","tools","exec","--light","rustc","--","--edition=2024","-Zparse-crate-root-only","-"],input=code,text=True,check=True)
stub=r"""
extern crate self as semio_framework_job;
extern crate self as semio_framework_value;
use std::marker::PhantomData;
#[derive(Clone,Copy,Debug,Default)]
pub struct RetainedCloneProgress { pub copied_items:usize,pub released_bytes:usize }
pub enum InteractiveJobCloseStep { Complete{progress:RetainedCloneProgress},Pending{progress:RetainedCloneProgress},Blocked }
#[derive(Debug)] pub struct OriginalTurnFailure;
#[derive(Debug)] pub struct ValueError;
impl ValueError { pub fn invariant(_: &str)->Self{Self} }
impl OriginalTurnFailure {pub fn debit_original(_:ValueError,_:&mut StepContext<'_>)->Self{Self}}
pub struct StepContext<'a>{pub paid:bool,pub released:usize,marker:PhantomData<&'a ()>}
impl StepContext<'_>{
 pub fn charge_retirement_retained_item(&mut self,_:usize,_:usize,release:usize)->Result<bool,ValueError>{
  if !self.paid{return Ok(false)} self.paid=false;self.released+=release;Ok(true)
 }
}
"""
tests=r"""
#[derive(Default)] struct UiDocumentFrameCursor {producer:Option<Box<dyn UiDocumentProducerRetirement>>,phase:u8}
impl UiDocumentFrameCursor {
METHODS
}
struct Producer {done:bool, lie:bool}
impl UiDocumentProducerRetirement for Producer{
 fn terminal_is_empty(&self)->bool{self.done}
 fn close_original_step(&mut self,cx:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,OriginalTurnFailure>{
  if !cx.paid{return Ok(InteractiveJobCloseStep::Pending{progress:Default::default()})}
  cx.paid=false;self.done=!self.lie;Ok(InteractiveJobCloseStep::Complete{progress:Default::default()})
 }
}
fn context(paid:bool)->StepContext<'static>{StepContext{paid,released:0,marker:PhantomData}}
#[test] fn empty_reset_is_immediate(){let mut d=UiDocumentFrameCursor{phase:7,..Default::default()};assert!(d.reset_original_step(&mut context(false)).unwrap());assert_eq!(d.phase,0);}
#[test] fn owner_is_held_until_child_and_box_are_paid(){
 let mut d=UiDocumentFrameCursor{producer:Some(Box::new(Producer{done:false,lie:false})),phase:7};
 let mut cx=context(false);assert!(!d.reset_original_step(&mut cx).unwrap());assert!(!d.retirement_is_empty());
 cx.paid=true;assert!(!d.reset_original_step(&mut cx).unwrap());assert!(!d.retirement_is_empty());
 assert!(!d.reset_original_step(&mut cx).unwrap());assert!(!d.retirement_is_empty());
 cx.paid=true;assert!(!d.reset_original_step(&mut cx).unwrap());assert!(d.retirement_is_empty());assert_eq!(cx.released,std::mem::size_of::<Producer>());
 assert!(d.reset_original_step(&mut cx).unwrap());assert_eq!(d.phase,0);
}
#[test] fn false_completion_does_not_drop_owner(){
 let mut d=UiDocumentFrameCursor{producer:Some(Box::new(Producer{done:false,lie:true})),phase:1};
 assert!(d.close_original_step(&mut context(true)).is_err());assert!(!d.retirement_is_empty());
}
"""
harness=stub+"\n/// 🧹 Retires one source-facing document producer"+trait+tests.replace("METHODS",methods)
h=g/"document-producer-retirement-harness-dec13.rs"
binary=g/"document-producer-retirement-harness-dec13"
try:
 h.write_text(harness)
 subprocess.run(["repo","tools","exec","--light","rustc","--","--edition=2024","--test",str(h),"-o",str(binary)],check=True)
 subprocess.run([str(binary.resolve())],check=True)
finally:
 h.unlink(missing_ok=True);binary.unlink(missing_ok=True)
