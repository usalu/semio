//! 🎟️ Native numerical laws keep one actual lower caller, decoder and finite source stock.
use super::*;
use semio_framework_job::{drive_step,InteractiveStage,OriginalJobDecodeOwner,OriginalJobFixtureCaller,OriginalJobReturn,OriginalJobReturnOrigin,OperationId};
pub const STOCK:RetainedCloneGrant=RetainedCloneGrant{maximum_items:1<<28,maximum_copy_bytes:1<<30,maximum_capacity_bytes:1<<30,maximum_release_bytes:1<<30,maximum_depth:4096};
/// 🗓️ Finite source stock of one whole-year run: a 12 month single-zone run charges about 1.6 GB of copies, beyond [`STOCK`]. Nothing is replenished.
pub fn run_stock()->RetainedCloneGrant{RetainedCloneGrant{maximum_copy_bytes:1_usize.checked_shl(36).unwrap_or(usize::MAX),maximum_items:1<<30,..STOCK}}
pub struct OriginalEnergyCaller{caller:OriginalJobFixtureCaller,decoder:OriginalJobDecodeOwner,origin:OriginalJobReturnOrigin}
impl OriginalEnergyCaller{
 pub fn new(operation:OperationId,generation:Generation)->Self{Self{caller:OriginalJobFixtureCaller::admit(operation,generation,STOCK,default_now_us,u64::MAX,1<<28),decoder:OriginalJobDecodeOwner::empty(),origin:OriginalJobReturnOrigin::empty()}}
 pub fn funded(operation:OperationId,generation:Generation,stock:RetainedCloneGrant,fuel:u64)->Self{Self{caller:OriginalJobFixtureCaller::admit(operation,generation,stock,default_now_us,u64::MAX,fuel),decoder:OriginalJobDecodeOwner::empty(),origin:OriginalJobReturnOrigin::empty()}}
 pub fn cancel(&self){self.caller.cancel().cancel_now();}
 /// 🏡️ Admits the receiving place of [`InteractiveJob::step`] outcomes; a caller cancelled before its first step needs it prepared first.
 pub fn prepare_return(&mut self){for _ in 0..4096{let origin=&mut self.origin;if self.caller.turn_with_decoder(ENERGY_BATCH_GRANT,&mut self.decoder,|cx|origin.admit(cx)).expect("original receiving place admission"){return}}panic!("original receiving place remained pending")}
 /// 🎟️ One production [`InteractiveJob::step`] turn under this caller, lending the outcome to `project` and receiving it into the caller's own place.
 pub fn step_job<R>(&mut self,job:&mut EnergyJob,grant:RetainedCloneGrant,fuel:u64,deadline:u64,project:impl FnOnce(Option<&JobOutcomeBorrow<'_>>)->R)->Result<R,OriginalTurnFailure>{
  for turn in 0..4096{if self.origin.outcome().is_none(){break}let origin=&mut self.origin;if self.caller.turn_with_decoder(ENERGY_BATCH_GRANT,&mut self.decoder,|cx|origin.acknowledge_outcome(cx))?{break}assert!(turn<4095,"original outcome acknowledgement remained pending");}
  for _ in 0..4096{let origin=&mut self.origin;if !matches!(self.caller.turn_with_decoder(ENERGY_BATCH_GRANT,&mut self.decoder,|cx|origin.admit(cx)),Ok(false)){break}}
  let origin=&mut self.origin;
  self.caller.turn_with_decoder(grant,&mut self.decoder,|cx|{
   let mut returned=OriginalJobReturn::Preparing;
   if origin.admit(cx)?{let receiver=origin.receiver()?;let output=&mut returned;cx.with_original_work_loan(fuel,deadline,move|cx|{let mut verdict=None;*output=drive_step(job,cx,receiver,"energy.numerical-law",InteractiveStage::InteractiveStep,&mut verdict)?;Ok(())})?;}
   match returned{
    OriginalJobReturn::Preparing|OriginalJobReturn::Pending=>Ok(project(None)),
    OriginalJobReturn::Outcome(reply)=>{let projected=project(reply.original());let mut input=Some(reply.into_descriptor());assert!(origin.receive_outcome(cx,&mut input)?,"original outcome receipt remained pending");Ok(projected)}
    OriginalJobReturn::Continuation(value)=>{let mut input=Some(value);assert!(origin.receive_continuation(cx,&mut input)?);panic!("original Energy step refused: {:?}",origin.continuation().expect("received original continuation").view().callback)}
   }
  })
 }
 pub fn turn<R>(&mut self,grant:RetainedCloneGrant,fuel:u64,deadline:u64,run:impl FnOnce(&mut StepContext<'_>)->Result<R,OriginalTurnFailure>)->Result<R,OriginalTurnFailure>{self.caller.turn_with_decoder(grant,&mut self.decoder,|cx|{let mut output=None;cx.with_original_work_loan(fuel,deadline,|cx|{output=Some(run(cx)?);Ok(())})?;Ok(output.unwrap())})}
 pub fn close_job(&mut self,job:&mut EnergyJob){job.begin_close();for _ in 0..1_000_000{if job.terminal_is_empty(){return}self.turn(ENERGY_BATCH_GRANT,64,u64::MAX,|cx|cx.with_original_retirement(|cx|job.close_step(cx))).expect("same original Energy numerical close");}panic!("finite Energy numerical close remained pending")}
 pub fn close_packet(&mut self,packet:&mut EnergyWirePacket){for _ in 0..1_000_000{if packet.terminal_is_empty(){return}self.turn(ENERGY_BATCH_GRANT,64,u64::MAX,|cx|{let demand=packet.retirement_demands()?;crate::retirement::energy_effect_step(cx,demand,|effect|packet.close_step(effect))?;Ok(())}).expect("same original Energy packet close");}panic!("finite Energy packet close remained pending")}
 pub fn acknowledge(&mut self,job:&mut EnergyJob,lease:&mut Option<EnergyWireLease>,kind:EnergyWireKind){let copied_bytes=std::mem::size_of::<Option<EnergyWireLease>>();for _ in 0..4096{if lease.is_none(){return}self.turn(ENERGY_BATCH_GRANT,1,u64::MAX,|cx|{if cx.retained_grant().maximum_copy_bytes<copied_bytes||cx.retained_grant().maximum_items==0||cx.should_yield(){return Ok(())}let original=lease.take().unwrap();let result=match kind{EnergyWireKind::Checkpoint=>job.ack_checkpoint_packet(original),EnergyWireKind::Commit=>job.ack_commit_packet(original),EnergyWireKind::Fault=>job.ack_fault_packet(original),_=>unreachable!()};if let Err(original)=result{*lease=Some(original);return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"native ACK retained same rejected lease").into())}cx.consume_fuel(1);cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes,..Default::default()})?;Ok(())}).expect("native original ACK keeps its exact lease on refusal");}panic!("native original ACK remained pending")}
 pub fn finish(mut self){for _ in 0..1_000_000{if self.origin.terminal_is_empty(){break}let origin=&mut self.origin;self.caller.turn(STOCK,|cx|origin.close_step(cx)).expect("same original receiving place close");}assert!(self.origin.terminal_is_empty());for _ in 0..4096{if self.decoder.terminal_is_empty(){break}self.caller.turn(STOCK,|cx|{let demand=self.decoder.retirement_demands(cx.retained_grant().maximum_copy_bytes)?;self.decoder.close_on_source(cx)?;Ok(())}).expect("same original Energy decoder close");}assert!(self.decoder.terminal_is_empty());self.caller.retire(STOCK);}
}
/// 🧪️ Explicit native fixture input is preborn; the actual batch receiver and numerical steps use its persistent original source.
pub fn run_preborn(model:Model,config:SimulationConfig)->Result<Results,Error>{run_preborn_job(Engine::job(model,config).unwrap_or_else(|_|panic!("native numerical fixture input exceeds its authored admission policy")))}
pub fn run_preborn_job(job:EnergyJob)->Result<Results,Error>{
 let mut original=OriginalEnergyCaller::funded(job.operation.operation,job.operation.generation,run_stock(),1<<34);let mut candidate=Some(job);let mut batch=None;
 for _ in 0..4096{if original.turn(ENERGY_BATCH_GRANT,64,u64::MAX,|cx|EnergyBatchRun::admit(&mut candidate,&mut batch,cx)).expect("native batch preserves actual original slots and complete admission failure"){break}}

 let mut batch=batch.unwrap();let mut result=None;let mut terminal=None;
 for _ in 0..100_000_000{let seen=original.turn(ENERGY_BATCH_GRANT,32,u64::MAX,|cx|{let mut seen=batch.step(cx)?;for _ in 1..32{if cx.should_yield()||matches!(seen,EnergyRun::Complete|EnergyRun::Fault|EnergyRun::Cancelled){break}seen=batch.step(cx)?;}Ok(seen)}).expect("native batch original turn preserves whole failure");if matches!(seen,EnergyRun::Complete|EnergyRun::Fault|EnergyRun::Cancelled){terminal=Some(seen);break}}
 let terminal=terminal.expect("native batch reaches a terminal outcome under finite original stock");if terminal==EnergyRun::Complete{for _ in 0..4096{if original.turn(ENERGY_BATCH_GRANT,64,u64::MAX,|cx|batch.take_results(&mut result,cx)).expect("native batch original result transfer"){break}}}
 batch.begin_close();for _ in 0..10_000_000{if batch.terminal_is_empty(){break}original.turn(ENERGY_BATCH_GRANT,64,u64::MAX,|cx|cx.with_original_retirement(|cx|batch.close_step(cx))).expect("native batch same source close");}assert!(batch.terminal_is_empty());drop(batch);original.finish();
 match terminal{EnergyRun::Complete=>result.ok_or_else(||Error::severe("native batch completed without its original typed result")),EnergyRun::Cancelled=>Err(Error::severe("native batch cancelled")),_=>Err(Error::severe("native batch numerical fault"))}
}

/// 🏭️ A native law prepares its explicit cold input before admitting the actual execution caller.
pub fn run_preborn_factory(prepare:impl FnOnce(Operation)->EnergyJob)->Result<Results,Error>{run_preborn_job(prepare(Operation::new(allocate_operation_id(),RevisionId(0),Generation(0),0)))}
