"""🧪 Exercise actual XLSX wire staging with independent framing and shaped Store effects."""
import json
import shutil
import subprocess
import tempfile
from pathlib import Path

ticket = Path(__file__).parent
xlsx = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx")
source = next(xlsx.rglob("array-creation-wire.rs")).read_text()
start = source.index("use semio_framework_value")
end = source.index("use std::mem::size_of;", start)
source = source[:start] + "use super::*;" + source[end:]
texts = ["Équipe 🧪", "AB12:AB16", "=SUM(A1:A5)" + " " * 130]


def write_length(length):
    out = bytearray()
    while length >= 128:
        out.append((length & 127) | 128)
        length >>= 7
    out.append(length)
    return bytes(out)


wire = bytes((0, 1, 2)) + b"".join(write_length(len(text.encode())) + text.encode() for text in texts)
fixture = f"const WIRE: &[u8] = &{list(wire)};\n"
for label, text in zip(("SHEET", "RANGE", "FORMULA"), texts):
    fixture += f"const {label}: &str = {json.dumps(text, ensure_ascii=False)};\n"
shape = r'''
#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct RetirementDemand{copy_bytes:usize,capacity_bytes:usize,release_bytes:usize,depth:usize}
#[derive(Clone, Copy, Default)]
struct RetainedCloneProgress{copied_items:usize,copied_bytes:usize,retained_capacity_bytes:usize,released_bytes:usize}
#[derive(Debug)]
struct ValueError(&'static str);
enum ValueRefusalKind{AllocationFailed,InvalidValue}
impl ValueError {
 fn invariant(s:&'static str)->Self{Self(s)}
 fn literal(_:ValueRefusalKind,s:&'static str)->Self{Self(s)}
 fn with_retained_progress(self,_:RetainedCloneProgress)->Self{self}
}
type OriginalTurnFailure=ValueError;
enum RetainedCloneStep{Progress(RetainedCloneProgress),Complete(RetainedCloneProgress)}
impl RetainedCloneStep{fn progress(self)->RetainedCloneProgress{match self{Self::Progress(p)|Self::Complete(p)=>p}}}
struct RetainedWorkOutcome{result:Result<RetainedCloneStep,ValueError>,work:u64}
enum RetainedWorkPoll{Complete(RetainedWorkOutcome)}
struct ByteReader<'a>(&'a [u8],usize);
impl<'a> ByteReader<'a>{
 fn new(bytes:&'a [u8])->Self{Self(bytes,0)}
 fn position(&self)->usize{self.1}
 fn read_varint_u64(&mut self)->Result<u64,()>{
  let mut result=0;
  for shift in (0..70).step_by(7) {
   let digit=*self.0.get(self.1).ok_or(())?;
   self.1+=1;
   if shift==63&&digit>1{return Err(());}
   result|=u64::from(digit&127)<<shift;
   if digit&128==0{return Ok(result);}
  }
  Err(())
 }
}
mod semio_os_kernel{pub mod pack_rt{pub const OP_BINARY_FORMAT:u8=1;}}
#[derive(PartialEq,Eq,Debug)]
enum XlsxEditorCommand{CreateArrayFormula{sheet_name:String,range:String,value:String}}
#[derive(PartialEq,Eq,Debug)]
enum SnapshotEditingCommand<C>{Native(C)}
#[derive(Clone,Copy)]
struct OriginalSourceBinding(u8);
impl OriginalSourceBinding {
 fn borrow(cx:&StepContext<'_>)->Self{Self(cx.identity)}
 fn matches(&self,cx:&StepContext<'_>)->bool{self.0==cx.identity}
}
struct Grant{maximum_capacity_bytes:usize,maximum_copy_bytes:usize}
struct Parent;
impl Parent{fn validate_borrowed_context(&self,_:&mut StepContext<'_>)->Result<(),ValueError>{Ok(())}}
struct StepContext<'a>{identity:u8,retiring:bool,deny:bool,refuse:bool,cap:usize,copy:usize,charged:usize,reserved:usize,released:usize,_lifetime:std::marker::PhantomData<&'a ()>}
impl StepContext<'_>{
 fn original_source_parent(&self)->Result<Parent,ValueError>{Ok(Parent)}
 fn original_retirement_active(&self)->bool{self.retiring}
 fn retained_grant(&self)->Grant{Grant{maximum_copy_bytes:self.copy,maximum_capacity_bytes:self.cap}}
}
struct Effect{spent:u64,cap:usize,actual:Option<usize>}
impl Effect {
 fn performed(&mut self,units:u64)->Result<bool,ValueError>{assert_eq!((self.spent,units),(0,1));self.spent=1;Ok(true)}
 fn performed_work(&self)->u64{self.spent}
 fn actual(&mut self)->&mut Option<usize>{&mut self.actual}
 fn grant(&self)->Grant{Grant{maximum_copy_bytes:usize::MAX,maximum_capacity_bytes:self.cap}}
}
fn run_work(cx:&mut StepContext<'_>,d:RetirementDemand,run:impl FnOnce(&mut Effect)->RetainedWorkOutcome)->Result<bool,ValueError>{
 if cx.retiring||cx.deny||cx.cap<d.capacity_bytes||cx.copy<d.copy_bytes{return Ok(false);}
 let mut effect=Effect{spent:0,cap:cx.cap,actual:None};
 let out=run(&mut effect);
 assert!(out.work<=1);
 if cx.refuse{return Err(ValueError::invariant("refused receipt"));}
 let step=out.result?;
 let complete=matches!(step,RetainedCloneStep::Complete(_));
 let p=step.progress();assert!(p.copied_bytes<=d.copy_bytes&&p.copied_items<=1);
 assert_eq!(effect.actual.unwrap_or(0),p.retained_capacity_bytes);
 cx.charged+=p.copied_items;
 cx.reserved+=p.retained_capacity_bytes;
 Ok(complete)
}
trait ErasedSnapshotRetirement{fn bytes(&self)->usize;}
impl ErasedSnapshotRetirement for String{fn bytes(&self)->usize{self.capacity()}}
fn artifact_retirement_owned_birth_demands(_: &Option<String>)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{copy_bytes:32,depth:1,..Default::default()})}
fn artifact_retirement_box_demands(child:&Box<dyn ErasedSnapshotRetirement>,_:usize)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{copy_bytes:16,release_bytes:child.bytes(),depth:1,..Default::default()})}
fn artifact_retirement_admit_owned(value:&mut Option<String>,output:&mut Option<Box<dyn ErasedSnapshotRetirement>>,effect:&mut Effect)->RetainedWorkOutcome {
 effect.performed(1).unwrap();
 *output=Some(Box::new(value.take().unwrap()));
 RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:32,..Default::default()})),work:1}
}
fn artifact_retirement_box_close_step(slot:&mut Option<Box<dyn ErasedSnapshotRetirement>>,_:usize,effect:&mut Effect)->RetainedWorkPoll{
 effect.performed(1).unwrap();
 let bytes=slot.take().unwrap().bytes();
 RetainedWorkPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:16,released_bytes:bytes,..Default::default()})),work:1})
}
struct CloseStep(RetainedCloneProgress);
impl CloseStep{fn progress(self)->RetainedCloneProgress{self.0}}
fn close_original_source_effect_step(cx:&mut StepContext<'_>,d:RetirementDemand,run:impl FnOnce(&mut Effect)->RetainedWorkPoll)->Result<CloseStep,ValueError>{
 if cx.deny||cx.copy<d.copy_bytes{return Ok(CloseStep(RetainedCloneProgress::default()));}
 let RetainedWorkPoll::Complete(out)=run(&mut Effect{spent:0,cap:cx.cap,actual:None});
 if cx.refuse{return Err(ValueError::invariant("refused close receipt"));}
 let p=out.result?.progress();
 assert_eq!(p.released_bytes,d.release_bytes);
 cx.released+=p.released_bytes;
 Ok(CloseStep(p))
}
fn context(retiring:bool)->StepContext<'static>{
 StepContext{identity:1,retiring,deny:false,refuse:false,cap:usize::MAX,copy:usize::MAX,charged:0,reserved:0,released:0,_lifetime:std::marker::PhantomData}
}
fn close(w:&mut wire::ArrayCreationWire)->usize{
 let mut cx=context(true);
 for _ in 0..15{
  if w.is_empty(){return cx.released;}
  cx.copy=w.close_demand(usize::MAX).unwrap().copy_bytes;
  w.close(&mut cx).unwrap();
 }
 panic!("wire retirement did not finish")
}
fn main(){
 use wire::ArrayCreationWire;
 let mut w=ArrayCreationWire::default();
 let mut read=context(false);
 let mut result=None;
 for _ in 0..200 {
  let d=w.demand(WIRE).unwrap();
  read.copy=d.copy_bytes;
  read.cap=d.capacity_bytes;
  let before=read.charged;
  result=w.receive(WIRE,1000,&mut read).unwrap();
  assert_eq!(read.charged-before,1);
  if result.is_some(){break;}
 }
 assert_eq!(result,Some(SnapshotEditingCommand::Native(XlsxEditorCommand::CreateArrayFormula{sheet_name:SHEET.into(),range:RANGE.into(),value:FORMULA.into()})));
 assert!(w.is_empty()&&!w.retains_source());
 for cut in 0..read.charged {
  let mut w=ArrayCreationWire::default();
  let mut read=context(false);
  for _ in 0..cut {
   let required=w.demand(WIRE).unwrap();
   read.copy=required.copy_bytes-1;
   let before=read.charged;
   assert!(w.receive(WIRE,1000,&mut read).unwrap().is_none());
   assert_eq!(before,read.charged);
   read.copy=usize::MAX;
   if required.capacity_bytes>0 {
    read.cap=required.capacity_bytes-1;
    assert!(w.receive(WIRE,1000,&mut read).unwrap().is_none());
    assert_eq!(before,read.charged);
   }
   read.cap=usize::MAX;
   assert!(w.receive(WIRE,1000,&mut read).unwrap().is_none());
  }
  assert_eq!(close(&mut w),read.reserved);
 }
 let mut w=ArrayCreationWire::default();
 let mut cx=context(false);
 assert!(w.receive(WIRE,WIRE.len()-1,&mut cx).is_err());
 assert!(w.receive(&[1,1,2],1000,&mut cx).is_err());
 assert!(w.receive(WIRE,1000,&mut cx).unwrap().is_none());
 assert!(w.demand(&WIRE.to_vec()).is_err());
 cx.identity=2;
 assert!(w.receive(WIRE,1000,&mut cx).is_err());
 let mut foreign=context(true);foreign.identity=2;assert!(w.close(&mut foreign).is_err());
 close(&mut w);
 for body in [&[0,1,2,1,0xc0,0,0][..],&[0,1,2,3,0xe2,0x82,0xff,0,0],&[0,1,2,0,0,0,7],&[0,1,2,0xff][..]] {
  let mut w=ArrayCreationWire::default();
  let mut cx=context(false);
  let mut rejected=false;
  for _ in 0..20 {
   if w.receive(body,1000,&mut cx).is_err(){rejected=true;break;}
  }
  assert!(rejected);
  assert_eq!(close(&mut w),cx.reserved);
 }
 let mut w=ArrayCreationWire::default();
 let mut cx=context(false);
 cx.refuse=true;
 assert!(w.receive(WIRE,1000,&mut cx).is_err());
 assert!(w.retains_source());
 assert!(w.receive(WIRE,1000,&mut cx).is_err());
 let mut denied=context(true);denied.refuse=true;
 assert!(w.close(&mut denied).is_err());
 assert!(w.retains_source());
 assert_eq!(close(&mut w),0);
 println!("Verified framed UTF-8 parity, short grants, original-wire authority, malformed input, and every funded cancellation cut.");
}
'''
with tempfile.TemporaryDirectory(prefix="creation-wire-", dir=ticket / "🗑️generated") as directory:
    root = Path(directory)
    shaped = root / "main.rs"
    binary = root / "law"
    shaped.write_text(shape + fixture + "\nmod wire {\n" + source + "\n}\n")
    subprocess.run([shutil.which("rustc"), "--edition=2024", "-Awarnings", str(shaped), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
