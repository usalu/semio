import {readFileSync,writeFileSync,mkdirSync} from "node:fs";
import {parsePatch,createPatch} from "diff";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
const dir=dirname(fileURLToPath(import.meta.url));
const base=readFileSync(join(dir,"🗑️generated/brep-direct-glb.patch"),"utf8");
const target="✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep/🔺️direct-glb/🦀️.rs";
const matches=parsePatch(base).filter(p=>p.newFileName===target);
if(matches.length!==1||matches[0].oldFileName!=="/dev/null"||matches[0].hunks.length!==1)throw Error("direct GLB base patch changed");
const old=matches[0].hunks[0].lines.filter(line=>line.startsWith("+")).map(line=>line.slice(1)).join("\n")+"\n";
const anchor="/// 🧵️ Retains fixed-capacity GLB bytes and the original validated triangle plan.";
if(old.split(anchor).length!==2||old.includes("pub struct GlbVecTransfer"))throw Error("direct GLB output anchor changed");
const addition=String.raw`
/// 🫴️ Copies a completed fixed preview into one funded vector for the existing base64 encoder.
#[derive(semio_framework_value::RetireOwned)]
pub struct GlbVecTransfer { source: DirectGlbOutput, output: Option<Vec<u8>>, at: usize, reserved: bool, cancelled: bool, taken: bool }

impl GlbVecTransfer {
 /// 🎟️ Takes the completed preview only when the caller funds the complete owner move.
 pub fn start(source: &mut Option<DirectGlbOutput>, effect: &mut RetainedAllocationEffect<'_>) -> Result<(Option<Self>,RetainedCloneProgress),ValueError> {
  if source.is_none(){return Err(invalid())}
  let d=RetirementDemand{copy_bytes:2*std::mem::size_of::<DirectGlbOutput>()+std::mem::size_of::<Self>(),depth:1,..Default::default()};
  if !effect.funds(d,1)?{return Ok((None,Default::default()))}if !effect.performed(1)?{return Err(invalid())}
  Ok((Some(Self{source:source.take().ok_or_else(invalid)?,output:Some(Vec::new()),at:0,reserved:false,cancelled:false,taken:false}),RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))
 }
 /// 📏️ Quotes the next allocation, byte copy or final vector transfer.
 pub fn demand(&self)->RetirementDemand {
  if self.cancelled||self.taken{return RetirementDemand::default()}
  if !self.reserved{return RetirementDemand{copy_bytes:std::mem::size_of::<Vec<u8>>()+1,capacity_bytes:self.source.len,depth:1,..Default::default()}}
  if self.at<self.source.len{return RetirementDemand{copy_bytes:1+std::mem::size_of::<usize>(),depth:1,..Default::default()}}
  RetirementDemand{copy_bytes:2*std::mem::size_of::<Option<Vec<u8>>>(),depth:1,..Default::default()}
 }
 /// ⏭️ Reserves once or copies at most one byte, preserving both owners on refusal.
 pub fn step(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{
  if self.cancelled||self.taken{return Err(invalid())}if self.reserved&&self.at==self.source.len{return Ok(Default::default())}
  let d=self.demand();if !effect.funds(d,1)?{return Ok(Default::default())}if !effect.performed(1)?{return Err(invalid())}
  let output=self.output.as_mut().ok_or_else(invalid)?;
  if !self.reserved {
   *effect.actual()=Some(0);
   output.try_reserve_exact(self.source.len).map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"GLB vector reservation failed"))?;
   let actual=output.capacity();*effect.actual()=Some(actual);self.reserved=true;
   let progress=RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,retained_capacity_bytes:actual,..Default::default()};
   if actual>effect.grant().maximum_capacity_bytes{self.cancelled=true;return Err(ValueError::literal(ValueRefusalKind::OwnershipLimit,"GLB vector allocation exceeds grant").with_retained_progress(progress))}
   return Ok(progress)
  }
  if output.len()!=self.at||output.capacity()<self.source.len{return Err(invalid())}
  output.push(self.source.bytes[self.at]);self.at+=1;
  Ok(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()})
 }
 /// 🛑️ Withholds partial bytes and retains their allocation for retirement.
 pub fn cancel(&mut self){self.cancelled=true}
 /// ✅️ The whole source was copied and has not been cancelled or transferred.
 pub fn ready(&self)->bool{!self.cancelled&&!self.taken&&self.reserved&&self.at==self.source.len}
 /// 📤️ Transfers only the complete original byte sequence, once.
 pub fn take(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<(Option<Vec<u8>>,RetainedCloneProgress),ValueError>{
  if !self.ready(){return Err(invalid())}let d=self.demand();if !effect.funds(d,1)?{return Ok((None,Default::default()))}if !effect.performed(1)?{return Err(invalid())}self.taken=true;
  Ok((self.output.take(),RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))
 }
 /// ♻️ Returns the fixed source and any partial vector to the normal retained retirement owner.
 pub fn detach_retirement(self)->semio_framework_value::retirement::controlled::ControlledRetirement<Self>{semio_framework_value::retirement::controlled::ControlledRetirement::new(self).unwrap_or_else(|_|panic!("GLB transfer retirement"))}
}

`;
const tests=String.raw`
#[cfg(test)]
mod glb_transfer_tests {
 use super::*;
 use semio_framework_value::{AuthoringWallet,RetainedCloneGrant,RetainedWorkOutcome,RetainedWorkPoll};
 fn source()->DirectGlbOutput{let mut bytes=[0;GLB_CAP];bytes[..12].copy_from_slice(b"glTF\x02\0\0\0\x0c\0\0\0");DirectGlbOutput{bytes,len:12}}
 fn retire<T:semio_framework_value::RetireOwned>(mut owner:semio_framework_value::retirement::controlled::ControlledRetirement<T>){let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128};let mut wallet=AuthoringWallet::new(grant,1<<20);for _ in 0..100_000{if owner.terminal_is_empty(){return}let body=owner.next_demand(0).unwrap().copy_bytes;let(turn,_)=wallet.run_settled(grant,1<<20,|effect|owner.step(body,effect)).unwrap().unwrap();wallet.post(turn.result.unwrap().progress()).unwrap()}panic!("transfer retirement stalled")}
 #[test]
 fn funded_glb_transfer_denial_success_and_cancellation(){
  let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:128};let mut wallet=AuthoringWallet::new(grant,1<<20);let mut input=Some(source());
  let denied=RetainedCloneGrant{maximum_copy_bytes:0,..grant};let(turn,_)=wallet.run_settled(denied,1,|effect|{let result=GlbVecTransfer::start(&mut input,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();assert!(turn.result.unwrap().0.is_none());assert!(input.is_some());
  let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=GlbVecTransfer::start(&mut input,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();let(work,receipt)=turn.result.unwrap();wallet.post(receipt).unwrap();let mut work=work.unwrap();assert!(input.is_none());
  let denied=RetainedCloneGrant{maximum_capacity_bytes:0,..grant};let(turn,_)=wallet.run_settled(denied,1,|effect|{let result=work.step(effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();assert_eq!(turn.result.unwrap(),RetainedCloneProgress::default());
  while !work.ready(){let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=work.step(effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();wallet.post(turn.result.unwrap()).unwrap()}
  let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=work.take(effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();let(bytes,receipt)=turn.result.unwrap();wallet.post(receipt).unwrap();let bytes=bytes.unwrap();assert_eq!(bytes,b"glTF\x02\0\0\0\x0c\0\0\0");retire(semio_framework_value::retirement::controlled::ControlledRetirement::new(bytes).unwrap_or_else(|_|panic!("vector retirement")));retire(work.detach_retirement());
  let mut input=Some(source());let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=GlbVecTransfer::start(&mut input,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();let(mut work,receipt)=turn.result.unwrap();wallet.post(receipt).unwrap();let mut work=work.take().unwrap();let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=work.step(effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();wallet.post(turn.result.unwrap()).unwrap();work.cancel();assert!(!work.ready());let(turn,_)=wallet.run_settled(grant,1,|effect|{let result=work.take(effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result,work:effect.performed_work()})}).unwrap().unwrap();assert!(turn.result.is_err());retire(work.detach_retirement());
 }
}
`;
const next=old.replace(anchor,addition+anchor)+tests;
const out=join(dir,"🗑️generated/brep-glb-transfer.patch");mkdirSync(dirname(out),{recursive:true});writeFileSync(out,createPatch(target,old,next,"staged-direct-glb","proposed"));console.log(`staged ${out}`);
