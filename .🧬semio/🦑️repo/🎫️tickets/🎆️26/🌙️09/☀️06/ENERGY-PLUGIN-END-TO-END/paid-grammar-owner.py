from pathlib import Path
import hashlib, json, os
root=Path.cwd()
stage=Path(__file__).parent/'🗑️generated/i'
base='🧰️framework/🔨️modules/🎒️pack/🔤️json/'
target=base+'🧱️core/📦️packages/🦀️rust/tests/source_custody_gap.rs'
fixture=base+'🧮️parser-and-grammar-cursor/🎟️work/🧪️tests/🧫️read-work.json'
body=r"""//! 🧪️ Current source-bound cursor lookahead and retirement blocker witness.
use semio_framework_pack_json_core::{JsonMemberPolicy,JsonReadLimits,JsonReadSource,JsonSourceCursor};
use semio_framework_value::{DslValue,RetainedCloneGrant,RetainedWorkOutcome,RetainedWorkPoll,ValueError};
use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;
use std::cell::Cell;
struct Source<'a>{bytes:&'a [u8],reads:Cell<usize>,quotes:Cell<usize>,lookup:u64}
impl JsonReadSource for Source<'_>{
 fn byte_len(&self)->usize{self.bytes.len()}
 fn byte_at(&self,index:usize)->Option<u8>{self.reads.set(self.reads.get()+1);self.bytes.get(index).copied()}
 fn byte_work_demand(&self,_:usize)->Result<u64,ValueError>{self.quotes.set(self.quotes.get()+1);Ok(self.lookup)}
}
#[test]
fn current_borrowed_cursor_reads_lookahead_before_cancellation_and_can_retire(){
 let law:serde_json::Value=serde_json::from_str(include_str!("@FIXTURE@")).unwrap();let text=law["lookahead"].as_str().unwrap();assert!(serde_json::from_str::<serde_json::Value>(text).is_ok());
 let source=Source{bytes:text.as_bytes(),reads:Cell::new(0),quotes:Cell::new(0),lookup:law["lookupWork"].as_u64().unwrap()};
 let limits=JsonReadLimits{maximum_bytes:u64::MAX,maximum_allocation_bytes:usize::MAX,maximum_depth:256,maximum_items:u64::MAX};let mut cursor=JsonSourceCursor::<_,DslValue>::new(&source,JsonMemberPolicy::Reject,limits).unwrap();
 let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:256};
 let mut bank=semio_framework_value_testing_admission::EffectBank::new(semio_framework_value_testing_admission::BankWallet::from_profile(&serde_json::json!({"items":1u64<<30,"copyBytes":1u64<<40,"capacityBytes":1u64<<40,"releaseBytes":1u64<<40,"depth":1u64<<20,"fuel":1u64<<60})));
 let mut accept=|_|true;let mut control=NativeDecodeControl::new_retained(&mut accept);let mut result=None;
 bank.run(grant,1<<20,|effect|{result=Some(cursor.step(1,&mut control,effect));RetainedWorkPoll::<(),ValueError>::Complete(RetainedWorkOutcome{result:Ok(()),work:effect.performed_work()})});assert_ne!(bank.take_admitted(),Some(false));assert!(result.unwrap().unwrap().is_none());
 source.reads.set(0);source.quotes.set(0);cursor.normal_step_demands().unwrap();assert_eq!(source.reads.get(),2);assert_eq!(source.quotes.get(),0);
 source.reads.set(0);let mut cancel=|_|false;let mut cancelled=NativeDecodeControl::new_retained(&mut cancel);let mut result=None;
 bank.run(grant,1<<20,|effect|{result=Some(cursor.step(1,&mut cancelled,effect));RetainedWorkPoll::<(),ValueError>::Complete(RetainedWorkOutcome{result:Ok(()),work:effect.performed_work()})});assert_ne!(bank.take_admitted(),Some(false));assert!(result.unwrap().is_err());assert_eq!(source.reads.get(),2);assert_eq!(source.quotes.get(),0);
 let mut slot=Some(cursor);let mut result=None;bank.run(grant,1<<20,|effect|{let step=slot.take().unwrap().into_retirement(effect);let work=step.work;result=Some(step);RetainedWorkPoll::<(),ValueError>::Complete(RetainedWorkOutcome{result:Ok(()),work})});assert_ne!(bank.take_admitted(),Some(false));let(owner,receipt)=result.unwrap().result.map_err(|(error,_)|error).unwrap();assert!(receipt.fits(grant));let mut owner=Some(owner);
 for _ in 0..1024{if owner.is_none(){break}let mut result=None;bank.run(grant,1<<20,|effect|{let step=semio_framework_value::close_factory_ticket(&mut owner,grant.maximum_copy_bytes,effect);let work=step.work;result=Some(step);RetainedWorkPoll::<(),ValueError>::Complete(RetainedWorkOutcome{result:Ok(()),work})});assert_ne!(bank.take_admitted(),Some(false));result.unwrap().result.unwrap();}assert!(owner.is_none());assert_eq!(source.bytes,text.as_bytes());
}
"""
body=body.replace('@FIXTURE@',os.path.relpath(fixture,Path(target).parent))
path=stage/'tree'/target
if (root/target).exists():raise ValueError('target exists')
if len(str(path.resolve()).encode('utf-16-le'))//2>256:raise ValueError('path exceeds 256 UTF-16 units')
path.parent.mkdir(parents=True,exist_ok=True);path.write_text(body)
print(json.dumps({'path':target,'sha256':hashlib.sha256(body.encode()).hexdigest(),'units':len(str(path.resolve()).encode('utf-16-le'))//2},ensure_ascii=False))
