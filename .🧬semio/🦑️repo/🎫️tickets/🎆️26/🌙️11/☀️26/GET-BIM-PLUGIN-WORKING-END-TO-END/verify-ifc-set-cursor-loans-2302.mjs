import assert from "node:assert/strict";
import { readFileSync as read, writeFileSync as write, mkdtempSync as temp, rmSync as rm } from "node:fs";
import { join } from "node:path";
const g=join(import.meta.dir,"🗑️generated"),stage=join(g,"bim-build-2302"),inv=read(join(stage,"inventory.json"));
const hash=x=>new Bun.CryptoHasher("sha256").update(x).digest("hex");
assert.equal(hash(inv),"b0a03004cb25a6e229be8fce71775e76b5e74fc077561bf92c59c335e8073f76");
const [,,writer]=JSON.parse(inv).find(([p])=>p.endsWith("🏗️ifc/🧰️writer/🦀️.rs"));
const body=read(join(stage,"objects",writer),"utf8");assert.equal(hash(body),writer);
const lo=body.indexOf("fn paid_cursor_source<'a, T>("),hi=body.indexOf("\n}\n",lo);
assert.ok(lo>=0&&hi>lo);const loan=body.slice(lo,hi+3);
const from=body.indexOf("        let mut ids = [self.property_set_id, self.next_set_id, self.door_set_id, None, None, None, None, None];");
const to=body.indexOf("        if !cx.charge_work_units(9)",from);
assert.ok(from>=0&&to>from);const walk=body.slice(from,to);
const rs=`
mod semio_framework_value {
 #[derive(Debug,PartialEq,Eq)] pub struct ValueError(pub &'static str);
 impl ValueError { pub fn invariant(message:&'static str)->Self{Self(message)} }
 pub struct PagedList<T,const N:usize>(pub Vec<T>);
 pub struct Output<'a,T>{pub result:Result<Option<&'a T>,ValueError>}
 impl<T,const N:usize>PagedList<T,N>{
  pub fn len(&self)->usize{self.0.len()}
  pub fn get_source_work_demand(&self,_:usize)->Result<u64,ValueError>{Ok(2)}
  pub fn get_source_step(&self,i:usize,paid:u64)->Output<'_,T>{assert_eq!(paid,2);Output{result:Ok(self.0.get(i))}}
 }
}
mod semio_framework_job {
 pub struct StepContext<'a>{pub budget:&'a mut u64}
 impl StepContext<'_>{pub fn charge_work_units(&mut self,units:u64)->bool{if *self.budget<units{return false}*self.budget-=units;true}}
}
mod semio_os_kernel {pub type InferenceWorkFailure=crate::semio_framework_value::ValueError;}
${loan}
use semio_framework_value::{PagedList,ValueError};
use semio_framework_job::StepContext;
struct Set {id:Option<u64>}
type Slot=Option<PagedList<Set,1>>;
struct Model {property_set_id:Option<u64>, next_set_id:Option<u64>, door_set_id:Option<u64>, tail_set:Slot, roof_set:Slot, space_set:Slot, wall_set:Slot, window_set:Slot}
impl Model {
 fn declaration(&self,cx:&mut StepContext<'_>, output:&mut Option<[u64;8]>)->Result<bool,ValueError>{
${walk}
  *output=Some(ids);Ok(true)
 }
}
fn slot(id:u64)->Slot{Some(PagedList(vec![Set{id:Some(id)}]))}
fn main(){
 let mut model=Model{property_set_id:Some(1),next_set_id:Some(2),door_set_id:Some(3),tail_set:slot(4),roof_set:slot(5),space_set:slot(6),wall_set:slot(7),window_set:slot(8)};
 let mut output=None;
 for budget in 0..10{
  assert!(!model.declaration(&mut StepContext{budget:&mut budget.clone()},&mut output).unwrap());
  assert_eq!(output,None);
 }
 assert!(model.declaration(&mut StepContext{budget:&mut 10},&mut output).unwrap());
 assert_eq!(output,Some([1,2,3,4,5,6,7,8]));
 model.window_set=Some(PagedList(vec![]));
 assert!(model.declaration(&mut StepContext{budget:&mut 10},&mut output).is_err());
 assert_eq!(output,Some([1,2,3,4,5,6,7,8]));
 println!("denied budgets 0–9 preserve output, funded order is exact, empty slot fails closed");
}
`;
const dir=temp(join(g,"set-check-")),file=join(dir,"f.rs"),bin=join(dir,process.platform==="win32"?"f.exe":"f");
try{write(file,rs);const run=Bun.spawnSync(["rustc","--edition=2024",file,"-o",bin],{stdout:"inherit",stderr:"inherit"});assert.equal(run.exitCode,0);const check=Bun.spawnSync([bin],{stdout:"inherit",stderr:"inherit"});assert.equal(check.exitCode,0);}
finally{rm(dir,{force:true,recursive:true});}
