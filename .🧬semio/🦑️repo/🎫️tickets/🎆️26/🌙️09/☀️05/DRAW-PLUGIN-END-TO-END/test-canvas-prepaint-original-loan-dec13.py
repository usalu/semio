"""🧪 Exercise the actual staged pre-paint gate and verify the original caller wiring."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile
import json,subprocess
p=Path(__file__).parent
g=p/"🗑️generated"
stage=g/"wgpu-canvas-prepaint-original-loan-dec13.zip"
assert sha256(stage.read_bytes()).hexdigest()=="a852951ebe5e8a21ead8cada319ab9ebc7a51565e434ebcdfef1527bf8447961"
with ZipFile(stage) as z:
 m=json.loads(z.read("stage.json"));paths=list(m["bases"])
 def get(s):return z.read("tree/"+next(k for k in paths if k.endswith(s))).decode()
 doc=get("retained-document-consumer/🦀️.rs");host=get("scene-interaction/🦀️.rs")
 anchor="/// 🧭 Admits a managed scene before its retained painter may run."
 gate=anchor+host.split(anchor,1)[1].split("\nimpl semio_ui_wgpu_hosting::scene_slots::SceneHost",1)[0]
 assert "original_step: &mut *step," in doc and "producer: &mut cursor.producer," in doc
 assert doc.index("let grant = step.retained_grant();") < doc.index("original_step: &mut *step,") < doc.index("drop(scene_host);") < doc.index("step.consume_retained(receipt)")
 impl=host.split("impl semio_ui_wgpu_hosting::scene_slots::SceneHost",1)[1]
 assert impl.index("prepare_mounted_scene_slot(self.producer") < impl.index("return self.paint_slot_step(") < impl.index("effects.paint_slot(")
 code="\n".join("mod staged_%d {\n%s\n}"%(i,z.read("tree/"+k).decode()) for i,k in enumerate(paths))
 subprocess.run(["repo","tools","exec","--light","rustc","--","--edition=2024","-Zparse-crate-root-only","-"],input=code,text=True,check=True)
stub=r"""
extern crate self as semio_ui_wgpu_hosting;
extern crate self as semio_framework_job;
use std::marker::PhantomData;
pub struct StepContext<'a>{id:usize,yielded:bool,marker:PhantomData<&'a ()>}
impl StepContext<'_>{fn should_yield(&self)->bool{self.yielded}}
#[derive(Debug)] pub struct Failure;
pub mod scene_slots{
 use std::any::Any;
 pub struct SceneSlot<'a>{pub id:u32,pub marker:std::marker::PhantomData<&'a ()>}
 #[derive(Debug,PartialEq,Eq)] pub enum ScenePaintStep{Pending,Fault,Complete}
 #[derive(Default)] pub struct ScenePaintCursor{pub progress:u64}
 impl ScenePaintCursor{pub fn observe_external_progress(&mut self,n:u64)->Result<(),()>{if n<self.progress{return Err(())}self.progress=n;Ok(())}}
 #[derive(Default)] pub struct SceneFrameOutput{pub effect:Option<super::CanvasMountedFrameEffects>}
 impl SceneFrameOutput{pub fn get_mut<T:'static>(&mut self)->Option<&mut T>{(self.effect.as_mut()? as &mut dyn Any).downcast_mut()}}
}
pub struct CanvasMountedFrameEffects{pub id:u32}
impl CanvasMountedFrameEffects{fn matches(&self,slot:&scene_slots::SceneSlot<'_>)->bool{self.id==slot.id}}
pub mod retained_document_consumer{
 use super::*;
 pub enum UiDocumentProducerStep{Pending,Installed,Stale}
 pub enum UiDocumentProducerScope{Unmanaged,Managed,Stale}
 pub trait UiDocumentProducerRetirement:Send{
  fn scope(&self,slot:&scene_slots::SceneSlot<'_>,window_id:&str,window_generation:u64)->UiDocumentProducerScope;
  fn progress_witness(&self)->u64;
  fn prepare_original_step(&mut self,slot:&scene_slots::SceneSlot<'_>,output:&mut scene_slots::SceneFrameOutput,window_id:&str,window_generation:u64,cx:&mut StepContext<'_>)->Result<UiDocumentProducerStep,Failure>;
 }
}
"""
tests=r"""
use retained_document_consumer::{UiDocumentProducerRetirement,UiDocumentProducerScope,UiDocumentProducerStep};
use scene_slots::{SceneFrameOutput,ScenePaintStep,SceneSlot};
use std::sync::{Arc,Mutex};
struct Producer{managed:bool,mode:u8,seen:Arc<Mutex<Vec<usize>>>,progress:u64}
impl UiDocumentProducerRetirement for Producer{
 fn scope(&self,_:&SceneSlot<'_>,_:&str,_:u64)->UiDocumentProducerScope{if self.mode==3{UiDocumentProducerScope::Stale}else if self.managed{UiDocumentProducerScope::Managed}else{UiDocumentProducerScope::Unmanaged}}
 fn progress_witness(&self)->u64{self.progress}
 fn prepare_original_step(&mut self,s:&SceneSlot<'_>,out:&mut SceneFrameOutput,_:&str,_:u64,cx:&mut StepContext<'_>)->Result<UiDocumentProducerStep,Failure>{
  self.seen.lock().unwrap().push(cx as *mut _ as usize);if self.mode==1{self.progress+=1;}
  match self.mode{0=>Ok(UiDocumentProducerStep::Pending),1=>{out.effect=Some(CanvasMountedFrameEffects{id:s.id});Ok(UiDocumentProducerStep::Installed)},2=>Ok(UiDocumentProducerStep::Installed),_=>Err(Failure)}
 }
}
fn context()->StepContext<'static>{StepContext{id:11,yielded:false,marker:PhantomData}}
fn slot()->SceneSlot<'static>{SceneSlot{id:7,marker:PhantomData}}
#[test] fn unmanaged_preserves_ordinary_dispatch(){
 let mut empty=None;let mut cx=context();let mut out=SceneFrameOutput::default();
 assert_eq!(prepare_mounted_scene_slot(&mut empty,&slot(),&mut out,&mut scene_slots::ScenePaintCursor::default(),"w",1,&mut cx),None);
 let seen=Arc::new(Mutex::new(Vec::new()));let mut other=Some(Box::new(Producer{managed:false,mode:0,seen:seen.clone(),progress:0}) as Box<dyn UiDocumentProducerRetirement>);
 assert_eq!(prepare_mounted_scene_slot(&mut other,&slot(),&mut out,&mut scene_slots::ScenePaintCursor::default(),"w",1,&mut cx),None);assert!(seen.lock().unwrap().is_empty());
}
#[test] fn managed_waits_and_uses_same_original_context(){
 let seen=Arc::new(Mutex::new(Vec::new()));let mut producer=Some(Box::new(Producer{managed:true,mode:0,seen:seen.clone(),progress:0}) as Box<dyn UiDocumentProducerRetirement>);let mut cx=context();let ptr=&mut cx as *mut _ as usize;let mut out=SceneFrameOutput::default();
 assert_eq!(prepare_mounted_scene_slot(&mut producer,&slot(),&mut out,&mut scene_slots::ScenePaintCursor::default(),"w",1,&mut cx),Some(ScenePaintStep::Pending));assert!(out.effect.is_none());assert_eq!(seen.lock().unwrap().as_slice(),&[ptr]);
}
#[test] fn installation_yields_before_paint_and_false_install_faults(){
 for (mode,expected) in [(1,ScenePaintStep::Pending),(2,ScenePaintStep::Fault)]{
  let mut producer=Some(Box::new(Producer{managed:true,mode,seen:Arc::new(Mutex::new(Vec::new())),progress:0}) as Box<dyn UiDocumentProducerRetirement>);let mut out=SceneFrameOutput::default();
  assert_eq!(prepare_mounted_scene_slot(&mut producer,&slot(),&mut out,&mut scene_slots::ScenePaintCursor::default(),"w",1,&mut context()),Some(expected));
 }
}
#[test] fn yielded_turn_does_not_invoke_producer(){
 let seen=Arc::new(Mutex::new(Vec::new()));let mut producer=Some(Box::new(Producer{managed:true,mode:0,seen:seen.clone(),progress:0}) as Box<dyn UiDocumentProducerRetirement>);let mut cx=context();cx.yielded=true;
 assert_eq!(prepare_mounted_scene_slot(&mut producer,&slot(),&mut SceneFrameOutput::default(),&mut scene_slots::ScenePaintCursor::default(),"w",1,&mut cx),Some(ScenePaintStep::Pending));assert!(seen.lock().unwrap().is_empty());
}

#[test] fn stale_owner_faults_without_legacy_dispatch(){
 let seen=Arc::new(Mutex::new(Vec::new()));let mut producer=Some(Box::new(Producer{managed:true,mode:3,seen:seen.clone(),progress:0}) as Box<dyn UiDocumentProducerRetirement>);let mut cx=context();
 assert_eq!(prepare_mounted_scene_slot(&mut producer,&slot(),&mut SceneFrameOutput::default(),&mut scene_slots::ScenePaintCursor::default(),"w",1,&mut cx),Some(ScenePaintStep::Fault));assert!(seen.lock().unwrap().is_empty());
}
#[test] fn installation_advances_slot_progress(){
 let mut producer=Some(Box::new(Producer{managed:true,mode:1,seen:Arc::new(Mutex::new(Vec::new())),progress:0}) as Box<dyn UiDocumentProducerRetirement>);let mut c=scene_slots::ScenePaintCursor::default();
 assert_eq!(prepare_mounted_scene_slot(&mut producer,&slot(),&mut SceneFrameOutput::default(),&mut c,"w",1,&mut context()),Some(ScenePaintStep::Pending));assert_eq!(c.progress,1);
}
"""
h=g/"canvas-prepaint-original-gate-harness-dec13.rs";binary=g/"canvas-prepaint-original-gate-harness-dec13"
try:
 h.write_text(stub+"\n"+gate+"\n"+tests)
 subprocess.run(["repo","tools","exec","--light","rustc","--","--edition=2024","--test",str(h),"-o",str(binary)],check=True)
 subprocess.run([str(binary.resolve())],check=True)
finally:
 h.unlink(missing_ok=True);binary.unlink(missing_ok=True)
