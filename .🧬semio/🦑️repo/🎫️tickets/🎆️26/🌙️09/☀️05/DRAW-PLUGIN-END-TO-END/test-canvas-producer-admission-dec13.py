"""🧪 Exercise the actual staged funded producer admission."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile
import json,subprocess
p=Path(__file__).parent;g=p/"🗑️generated"
stage=g/"wgpu-canvas-prepaint-original-loan-dec13.zip"
assert sha256(stage.read_bytes()).hexdigest()=="a852951ebe5e8a21ead8cada319ab9ebc7a51565e434ebcdfef1527bf8447961"
with ZipFile(stage) as z:
 m=json.loads(z.read("stage.json"));k=next(k for k in m["bases"] if k.endswith("retained-document-consumer/🦀️.rs"));s=z.read("tree/"+k).decode()
 anchor="    /// 📥 Admits the already-funded producer while preserving the original owner on refusal."
 method=anchor+s.split(anchor,1)[1].split("    /// 🧹 Whether no pre-install producer remains",1)[0]
stub=r"""
extern crate self as semio_framework_job;
extern crate self as semio_framework_value;
use std::marker::PhantomData;
#[derive(Clone,Copy,Debug,Default)]pub struct RetainedCloneProgress{pub copied_items:usize,pub copied_bytes:usize}
#[derive(Clone,Copy)]pub struct Grant{pub maximum_items:usize,pub maximum_copy_bytes:usize,pub maximum_depth:usize}
#[derive(Debug)]pub struct ValueError;
pub struct RetainedAllocationEffect<'a>{pub grant:Grant,pub allow:bool,pub calls:usize,marker:PhantomData<&'a ()>}
impl RetainedAllocationEffect<'_>{fn grant(&self)->Grant{self.grant}fn performed(&mut self,_:u64)->Result<bool,ValueError>{self.calls+=1;Ok(self.allow)}}
trait UiDocumentProducerRetirement:Send{}
struct Producer;impl UiDocumentProducerRetirement for Producer{}
#[derive(Default)]struct UiDocumentFrameCursor{producer:Option<Box<dyn UiDocumentProducerRetirement>>}
impl UiDocumentFrameCursor{
METHOD
}
fn owner()->Option<Box<dyn UiDocumentProducerRetirement>>{Some(Box::new(Producer))}
fn effect(items:usize,bytes:usize,allow:bool)->RetainedAllocationEffect<'static>{RetainedAllocationEffect{grant:Grant{maximum_items:items,maximum_copy_bytes:bytes,maximum_depth:1},allow,calls:0,marker:PhantomData}}
#[test]fn deny_keeps_original_owner(){
 let mut d=UiDocumentFrameCursor::default();let mut original=owner();let mut e=effect(0,usize::MAX,true);
 assert!(d.install_producer(&mut original,&mut e).unwrap().is_none());assert!(original.is_some());assert!(d.producer.is_none());assert_eq!(e.calls,0);
}
#[test]fn no_performed_work_keeps_owner(){
 let mut d=UiDocumentFrameCursor::default();let mut original=owner();let mut e=effect(1,usize::MAX,false);
 assert!(d.install_producer(&mut original,&mut e).unwrap().is_none());assert!(original.is_some());assert_eq!(e.calls,1);
}
#[test]fn paid_move_reports_the_single_transfer(){
 let mut d=UiDocumentFrameCursor::default();let mut original=owner();let mut e=effect(1,usize::MAX,true);
 let r=d.install_producer(&mut original,&mut e).unwrap().unwrap();assert!(original.is_none());assert!(d.producer.is_some());assert_eq!(r.copied_items,1);assert_eq!(r.copied_bytes,std::mem::size_of::<Option<Box<dyn UiDocumentProducerRetirement>>>());assert_eq!(e.calls,1);
 let mut other=owner();assert!(d.install_producer(&mut other,&mut e).unwrap().is_none());assert!(other.is_some());assert_eq!(e.calls,1);
}
""".replace("METHOD",method)
h=g/"canvas-producer-admission-harness-dec13.rs";binary=g/"canvas-producer-admission-harness-dec13"
try:
 h.write_text(stub)
 subprocess.run(["repo","tools","exec","--light","rustc","--","--edition=2024","--test",str(h),"-o",str(binary)],check=True)
 subprocess.run([str(binary.resolve())],check=True)
finally:h.unlink(missing_ok=True);binary.unlink(missing_ok=True)
