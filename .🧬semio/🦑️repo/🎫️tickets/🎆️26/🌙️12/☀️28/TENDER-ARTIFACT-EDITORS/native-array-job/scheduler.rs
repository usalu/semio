//! 🧪️ Drives exact PDF name backing through a real original-source job.
#[path = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/🪪️stream-roles/💰️funded-name-index.rs"]
mod production_index;
use production_index::{NameBacking,NameResult,PaidNameIndex};
use semio_framework_job::{default_now_us,Generation,OperationId,OriginalJobFixtureCaller,OriginalTurnFailure,StepContext};
use semio_framework_value_control_contract::{OriginalEffectReply,OriginalEffectReplyComplete,RetainedAllocationEffect,RetainedCloneGrant,RetainedCloneStep,RetirementDemand,ValueError};

fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1024,maximum_copy_bytes:65536,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:16}}
fn drive(cx:&mut StepContext<'_>,demand:RetirementDemand,f:impl for<'r> FnOnce(&mut RetainedAllocationEffect<'_>,OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>)->Result<(),OriginalTurnFailure>{
 cx.admit_supply(demand)?;let grant=cx.retained_grant();
 let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|{let mut reply=None;drop(f(effect,OriginalEffectReply::borrow(&mut reply)?)?);reply.take().ok_or_else(||ValueError::invariant("missing name backing reply"))?.map(|step|step.progress())})? else{return Ok(())};
 cx.consume_fuel(u64::try_from(work).map_err(|_|ValueError::invariant("name backing Work overflow"))?);let progress=result.map_err(|error|OriginalTurnFailure::debit_original(error,cx))?;cx.consume_retained(progress)?;Ok(())
}

#[test]
fn unicode_index_round_trips_under_original_job_and_closes(){
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(1802),Generation(1),grant(),default_now_us,u64::MAX,1<<20);caller.retain_dispatch().unwrap();let mut index=PaidNameIndex::new(8,64,512,16).unwrap();
 for _ in 0..10000{if index.backing.ready(){break}let(d,_)=index.backing.next().unwrap();caller.turn(grant(),|cx|drive(cx,d,|effect,reply|index.backing.step(effect,reply))).unwrap();}assert!(index.backing.ready());
 for expected in [NameResult::Added,NameResult::Duplicate]{
  caller.turn(grant(),|cx|drive(cx,PaidNameIndex::header_demand(),|effect,reply|index.begin(effect,reply))).unwrap();
  for scalar in "Aé".chars(){for _ in 0..8{let d=PaidNameIndex::byte_demand().unwrap();caller.turn(grant(),|cx|drive(cx,d,|effect,reply|index.push(scalar,effect,reply))).unwrap();if !index.scalar_pending(){break}}assert!(!index.scalar_pending());}
  caller.turn(grant(),|cx|drive(cx,PaidNameIndex::header_demand(),|effect,reply|index.finish(effect,reply))).unwrap();
  for _ in 0..1024{if index.result()!=NameResult::Pending{break}let d=PaidNameIndex::slot_demand().unwrap();caller.turn(grant(),|cx|drive(cx,d,|effect,reply|index.advance(effect,reply))).unwrap();}assert_eq!(index.result(),expected);
 }
 index.backing.begin_close();for _ in 0..10000{if index.backing.terminal_is_empty(){break}let(d,_)=index.backing.next().unwrap();caller.turn(grant(),|cx|cx.with_original_retirement(|cx|drive(cx,d,|effect,reply|index.backing.step(effect,reply)))).unwrap();}assert!(index.backing.terminal_is_empty());caller.retire(grant());
}

#[test]
fn exact_name_backing_runs_and_retires_on_original_job(){
 for cut in [1,usize::MAX]{
  let mut caller=OriginalJobFixtureCaller::admit(OperationId(1801),Generation(1),grant(),default_now_us,u64::MAX,1<<20);caller.retain_dispatch().unwrap();let mut backing=NameBacking::new(1024,16).unwrap();let mut turns=0;
  while !backing.ready()&&turns<cut{let(d,_)=backing.next().unwrap();caller.turn(grant(),|cx|drive(cx,d,|effect,reply|backing.step(effect,reply))).unwrap();turns+=1;assert!(turns<10000);}
  if cut!=usize::MAX{caller.cancel().cancel_now();}
  backing.begin_close();for _ in 0..10000{if backing.terminal_is_empty(){break}let(d,_)=backing.next().unwrap();caller.turn(grant(),|cx|cx.with_original_retirement(|cx|drive(cx,d,|effect,reply|backing.step(effect,reply)))).unwrap();}
  assert!(backing.terminal_is_empty());caller.retire(grant());
 }
}
