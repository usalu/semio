import assert from "node:assert/strict";
import { readFileSync as r, writeFileSync as w, mkdtempSync as temp, rmSync as rm } from "node:fs";
import { join } from "node:path";
const g=join(import.meta.dir,"🗑️generated"),stage=join(g,"bim-bootstrap-carrier-single-custody-2253-delta");
const sha=x=>new Bun.CryptoHasher("sha256").update(x).digest("hex");
const index=r(join(stage,"updates.json"));assert.equal(sha(index),"99ca42c3cba1c02f49ffb112eeb9e99f276b0f05389fea664ce126ecf6ede1fe");
const [[p,pre,,post]]=JSON.parse(index),b=r(join(stage,"objects",post));assert.equal(sha(b),post);assert.equal(sha(r(p)),pre);
const s=b.toString("utf8"),a=s.indexOf("pub struct OriginalIfcColdBootstrap {"),end=s.indexOf("\nimpl StagedExport {",a);
assert.ok(a>0&&end>a);
const bootstrap=s.slice(a,end),begin=s.indexOf("    fn begin_bootstrap("),finish=s.indexOf("\n    }",begin);
assert.ok(begin>0&&finish>begin);
assert.ok(!bootstrap.includes("writer: Option<"));
assert.ok(!bootstrap.includes("OriginalIfcExportCarrier::admit("));
const test=`
#![allow(dead_code,non_upper_case_globals)]
use std::mem::size_of;
#[derive(Debug,PartialEq,Eq)]
pub struct Fault(&'static str);
pub mod semio_os_kernel {
  pub type InferenceWorkFailure=crate::Fault;
  pub struct InferenceError;
  impl InferenceError{pub const Cancelled:crate::Fault=crate::Fault("cancelled");}
}
pub mod semio_framework_value {
  pub type ValueError=crate::Fault;
  impl ValueError {pub fn invariant(value:&'static str)->Self{Self(value)}}
  #[derive(Default)] pub struct RetirementDemand {pub copy_bytes:usize,pub depth:usize}
  pub mod retirement {pub mod controlled {
   pub struct ControlledRetirement<T>(pub T);
   impl<T> ControlledRetirement<T> {pub fn retain(value:T)->Self{Self(value)}}
  }}
}
pub mod semio_framework_job {
 pub struct StepContext<'a>{pub funded:bool,pub cancelled:bool,pub operation:u64,pub parent:usize,pub trace:&'a mut Vec<&'static str>}
 pub struct Parent(pub usize);
 impl Parent {pub fn source_identity(&self)->Result<usize,crate::Fault>{Ok(self.0)}}
 impl StepContext<'_>{
   pub fn operation(&self)->(u64,){(self.operation,)}
   pub fn generation(&self)->(u64,){(1,)}
   pub fn original_source_parent(&self)->Result<Parent,crate::Fault>{Ok(Parent(self.parent))}
   pub fn is_cancelled(&self)->bool{self.cancelled}
   pub fn charge_retained_item(&mut self,_:usize,_:usize,_:usize)->Result<bool,crate::Fault>{Ok(std::mem::take(&mut self.funded))}
   pub fn charge_retirement_retained_item(&mut self,a:usize,b:usize,c:usize)->Result<bool,crate::Fault>{self.charge_retained_item(a,b,c)}
 }
}
pub mod semio_s_artifact_bim_model_examples {pub mod standards {pub mod v1 {pub mod subsets {pub mod any {pub mod io {pub mod export {pub mod ifc {pub mod writer {pub use crate::Writer as OriginalIfcWriterStart;}}}}}}}}}
use semio_framework_job::StepContext;
use semio_framework_value::RetirementDemand;
#[derive(Clone,Copy,PartialEq,Eq,Debug)]pub enum Schema{Ifc4,Ifc2x3}
struct IfcSnapshotRead(u64);
impl IfcSnapshotRead {fn commit_authority_matches(&self,generation:u64,revision:[u8;32])->bool{generation==1&&revision==[7;32]}}
type IfcSourceBinding=u64;
pub struct Writer{phase:u8,schema:Schema}
impl Writer{
 fn new(schema:Schema,cx:&mut StepContext<'_>)->Result<Option<Self>,Fault>{
  if !cx.charge_retained_item(1,0,0)?{return Ok(None)}
  cx.trace.push("writer-born");Ok(Some(Self{phase:0,schema}))
 }
 fn emit(&mut self,phase:u8,label:&'static str,cx:&mut StepContext<'_>)->Result<bool,Fault>{
  assert_eq!(self.phase,phase);if !cx.charge_retained_item(1,0,0)?{return Ok(false)}
  self.phase+=1;cx.trace.push(label);Ok(true)
 }
 fn step(&mut self,cx:&mut StepContext<'_>)->Result<bool,Fault>{self.emit(0,"writer",cx)}
 fn bind_read_step(&mut self,_:&IfcSnapshotRead,_:[u8;32],cx:&mut StepContext<'_>)->Result<bool,Fault>{self.emit(1,"bind",cx)}
 fn origin_step(&mut self,_:&IfcSnapshotRead,cx:&mut StepContext<'_>)->Result<bool,Fault>{self.emit(2,"origin",cx)}
 fn axis_step(&mut self,_:&IfcSnapshotRead,cx:&mut StepContext<'_>)->Result<bool,Fault>{self.emit(3,"axis",cx)}
 fn north_step(&mut self,_:&IfcSnapshotRead,cx:&mut StepContext<'_>)->Result<bool,Fault>{self.emit(4,"north",cx)}
 fn context_step(&mut self,_:&IfcSnapshotRead,cx:&mut StepContext<'_>)->Result<bool,Fault>{self.emit(5,"context",cx)}
 fn subcontexts_step(&mut self,_:&IfcSnapshotRead,cx:&mut StepContext<'_>)->Result<bool,Fault>{self.emit(6,"subcontexts",cx)}
}
struct OriginalIfcExportCarrier{bootstrap:Option<Writer>,source:u64,operation:u64,generation:u64,parent:usize}
impl OriginalIfcExportCarrier{
 fn binding(r:&IfcSnapshotRead)->Result<u64,Fault>{Ok(r.0)}
 fn with_bootstrap(source:u64,operation:u64,generation:u64,parent:usize,bootstrap:Option<Writer>)->Self{Self{bootstrap,source,operation,generation,parent}}
${s.slice(begin,finish+6)}
 fn ready(&self,read:&IfcSnapshotRead,cx:&mut StepContext<'_>)->Result<bool,Fault>{
   assert_eq!((self.source,self.operation,self.generation,self.parent),(read.0,cx.operation,1,cx.parent));
   assert_eq!(self.bootstrap.as_ref().unwrap().phase,7);
   if self.bootstrap.as_ref().unwrap().schema!=Schema::Ifc4{return Err(Fault("schema"))}
   if !cx.charge_retained_item(1,0,0)?{return Ok(false)} cx.trace.push("ready");Ok(true)
 }
 fn selected_close_demand(&self,_:usize)->Result<RetirementDemand,Fault>{Ok(RetirementDemand{copy_bytes:1,depth:1})}
 fn close_slot(slot:&mut Option<Self>,_:&IfcSnapshotRead,cx:&mut StepContext<'_>)->Result<bool,Fault>{
  if !cx.charge_retirement_retained_item(1,0,0)?{return Ok(false);}
  let Some(owner)=slot.as_mut() else {return Ok(true)};
  if owner.bootstrap.take().is_some(){cx.trace.push("writer-retired");return Ok(false);}
  *slot=None;cx.trace.push("carrier-retired");Ok(true)
 }
}
struct StagedExport(OriginalIfcExportCarrier);
impl StagedExport{
 fn admit_original_carrier_with_transfer(read:&IfcSnapshotRead,carrier:&mut Option<OriginalIfcExportCarrier>,_:usize,cx:&mut StepContext<'_>)->Result<Option<Self>,Fault>{
  if !carrier.as_ref().unwrap().ready(read,cx)?{return Ok(None);}
  cx.trace.push("transfer");Ok(carrier.take().map(Self))
 }
}
${bootstrap}
fn main(){
 let r=IfcSnapshotRead(2);let mut log=Vec::new();
 fn turn<'a>(funded:bool,cancelled:bool,operation:u64,trace:&'a mut Vec<&'static str>)->StepContext<'a>{StepContext{funded,cancelled,operation,parent:3,trace}}
 let mut owner=Some(OriginalIfcColdBootstrap::new(&r,[7;32],Schema::Ifc4,&mut turn(true,false,9,&mut log)).unwrap().unwrap());
 let mut exact=None;
 for _ in 0..64{
   assert!(owner.as_mut().unwrap().step(&r,&mut turn(false,false,9,&mut log)).unwrap().is_none());
   if let Some(value)=owner.as_mut().unwrap().step(&r,&mut turn(true,false,9,&mut log)).unwrap(){exact=Some(value);break;}
 }
 assert!(exact.is_some());
 assert_eq!(log,["writer-born","writer","bind","origin","axis","north","context","subcontexts","ready","ready","transfer"]);
 assert_eq!(owner.as_mut().unwrap().step(&r,&mut turn(true,false,9,&mut log)).err(),Some(Fault("issued IFC bootstrap already transferred")));
 assert!(OriginalIfcColdBootstrap::close_slot(&mut owner,&r,&mut turn(true,true,9,&mut log)).unwrap());
 let mut owner=Some(OriginalIfcColdBootstrap::new(&r,[7;32],Schema::Ifc4,&mut turn(true,false,9,&mut log)).unwrap().unwrap());
 for _ in 0..3{assert!(owner.as_mut().unwrap().step(&r,&mut turn(true,false,9,&mut log)).unwrap().is_none());}
 assert_eq!(owner.as_mut().unwrap().step(&r,&mut turn(true,false,11,&mut log)).err(),Some(Fault("issued IFC bootstrap source changed")));
 assert_eq!(owner.as_mut().unwrap().step(&r,&mut turn(true,true,9,&mut log)).err(),Some(Fault("cancelled")));
 assert!(!OriginalIfcColdBootstrap::close_slot(&mut owner,&r,&mut turn(false,true,9,&mut log)).unwrap());
 for _ in 0..4{if OriginalIfcColdBootstrap::close_slot(&mut owner,&r,&mut turn(true,true,9,&mut log)).unwrap(){break;}}
 assert!(owner.is_none());
 assert_eq!(&log[log.len()-2..],["writer-retired","carrier-retired"]);
 println!("ordered bootstrap, denied turns, one transfer, changed authority, cancellation, writer-before-carrier retirement");
}
`;
const dir=temp(join(g,"cc-")),file=join(dir,"f.rs"),bin=join(dir,process.platform==="win32"?"f.exe":"f");
try{w(file,test);const build=Bun.spawnSync(["rustc","--edition=2024",file,"-o",bin],{stdout:"inherit",stderr:"inherit"});assert.equal(build.exitCode,0);const run=Bun.spawnSync([bin],{stdout:"inherit",stderr:"inherit"});assert.equal(run.exitCode,0);}finally{rm(dir,{force:true,recursive:true});}
