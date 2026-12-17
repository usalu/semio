import assert from "node:assert/strict";
import { join } from "node:path";
const generated=join(import.meta.dir,"🗑️generated");
const source=await Bun.file("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🔄️full-operation/🦀️.rs").text();
const pump=source.match(/^\s*let pumped = [\s\S]*?^        }\)\);/m)?.[0];
assert(pump?.includes("session.pump_one_for_interactive_turn"),"exact mounted worker pump missing");
const rust=`
use std::cell::Cell;
struct Cx { observed: bool, source_cancelled: bool }
impl Cx {
 fn is_cancelled(&self)->bool { self.observed||self.source_cancelled }
 fn with_observed_original_cancellation<T>(&mut self,f:impl FnOnce(&mut Self)->T)->T { let old=self.observed;self.observed=true;let out=f(self);self.observed=old;out }
 fn with_retained_loan<T>(&mut self,_:(),f:impl FnOnce(&mut Self)->T)->T { f(self) }
 fn with_original_work_loan<T>(&mut self,_:u64,_:u64,f:impl FnOnce(&mut Self)->T)->T { f(self) }
}
struct Session { seen: Cell<bool> }
impl Session { fn pump_one_for_interactive_turn(&self,cx:&mut Cx)->bool { self.seen.set(cx.is_cancelled()); true } }
struct Operation { user_cancel_requested: bool }
impl Operation {
 fn run(&self,cx:&mut Cx,session:&Session)->bool {
  let producer=();let step_fuel=1;let step_deadline_us=1;
  ${pump}
  pumped
 }
}
fn main(){
 let operation=Operation{user_cancel_requested:true};let session=Session{seen:Cell::new(false)};
 let mut cx=Cx{observed:false,source_cancelled:false};assert!(operation.run(&mut cx,&session));
 assert!(session.seen.get(),"cancelled child must reach its worker callback");
 assert!(!cx.is_cancelled(),"operation cancellation must not leak into sibling work");
}
`;
const rs=join(generated,"cancel-worker-handoff-law.rs"), bin=join(generated,process.platform==="win32"?"cancel-worker-handoff-law.exe":"cancel-worker-handoff-law");
await Bun.write(rs,rust);
const cc=Bun.spawn([process.env.RASTER_TEST_RUSTC!,rs,"-o",bin],{stdout:"inherit",stderr:"inherit"});
assert.equal(await cc.exited,0,"extracted worker pump fixture must compile");
process.exitCode=await Bun.spawn([bin],{stdout:"inherit",stderr:"inherit"}).exited;
