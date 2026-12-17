//! 🧵️ A registered stepped job outlives its stock tenure: the guest admits a succession while the job runs, keeps the job's Source identity and funds, finishes bitwise as an unrenewed run would, and still refuses a succession while an output is held.
use super::OriginalActorGuestEntry;
use semio_framework_actor::{OriginalActorSuccession,OriginalJobBudget,OriginalJobOutputState,OriginalJobSource,OriginalJobStep,RetainedTurnInput,retained_turn::OriginalActorTurnWork};
use semio_framework_job::{OriginalTurnFailure,StepContext};
use semio_framework_value::{RetainedCloneGrant,RetainedCloneProgress,ValueError,ValueRefusalKind,retirement::controlled::ControlledRetirement};
use semio_plugin_abi::actor_input_wire::ActorInputWire;
use semio_plugin_reactor_jobs::{BoundedJob,BoundedJobFactory,IoRunControl,SqliteSnapshotControl,abi,admit_original_job,close_original,original_job_admission_demands,original_job_identity,register_bounded_job_kind};
use crate::admitted_input::{admit,take,take_succession,AdmissionPolicy};
use std::cell::RefCell;
const KIND:&str="ws32.page-accumulator";
const JOB:u64=5;
const PAGE:usize=4096;
const PAGES:u64=20000;
const OPERATION:u64=7;
fn clock()->Option<u64>{Some(1)}
fn roomy(copy:usize)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:copy,maximum_capacity_bytes:1<<26,maximum_release_bytes:1<<26,maximum_depth:4096}}
/// 🧮️ The independent oracle of the job: a rolling hash over `PAGES` pages of `PAGE` bytes each.
fn oracle(seed:u8)->Vec<u8>{let mut total=0u64;for step in 0..PAGES{for index in 0..PAGE as u64{total=total.wrapping_mul(1099511628211).wrapping_add((u64::from(seed)^(step*31)^index)as u8 as u64)}}total.to_le_bytes().to_vec()}
type Held=(Vec<u8>,Option<Vec<u8>>);
/// 📒️ One stepped body that copies one page of stock per micro step and answers its hash once.
struct Accumulator{source:Option<Held>,closing:Option<ControlledRetirement<Held>>,seed:u8,step:u64,total:u64,never:bool}
impl BoundedJob for Accumulator{
 fn step(&mut self,_:&mut IoRunControl<'_,'_>,_:&mut SqliteSnapshotControl<'_>,cx:&mut StepContext<'_>)->Result<OriginalJobStep,OriginalTurnFailure>{
  let grant=cx.retained_grant();if cx.should_yield()||self.never||grant.maximum_items==0||grant.maximum_depth==0||grant.maximum_copy_bytes<PAGE||grant.maximum_capacity_bytes<PAGE{return Ok(OriginalJobStep::Running(None))}
  for index in 0..PAGE as u64{self.total=self.total.wrapping_mul(1099511628211).wrapping_add((u64::from(self.seed)^(self.step*31)^index)as u8 as u64)}
  self.step+=1;
  if self.step<PAGES{cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:PAGE,..Default::default()})?;return Ok(OriginalJobStep::Running(None))}
  let bytes=self.total.to_le_bytes().to_vec();cx.consume_retained(RetainedCloneProgress{copied_items:1,copied_bytes:PAGE,retained_capacity_bytes:bytes.capacity(),..Default::default()})?;Ok(OriginalJobStep::Done(bytes))
 }
 fn close_step(&mut self,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{close_original(&mut self.source,&mut self.closing,cx)}
 fn retirement_demands(&self,copy:usize)->Result<semio_framework_value::RetirementDemand,ValueError>{if let Some(owner)=&self.closing{return Ok(owner.selected_demand(copy)?)}if let Some(source)=&self.source{return Ok(semio_framework_value::retirement::retirement_cursor_birth_demand(source)?)}Ok(semio_framework_value::RetirementDemand{depth:1,..Default::default()})}
 fn cancel(&mut self){self.never=true}
 fn checkpoint(&self)->Option<Vec<u8>>{None}
 fn replay_input(&self)->Option<&[u8]>{self.source.as_ref().map(|source|source.0.as_slice())}
 fn terminal_drop_is_shallow(&self)->bool{self.source.is_none()&&self.closing.is_none()}
}
fn demands(_:u64,input:&Option<Vec<u8>>,restored:&Option<Vec<u8>>,_:&StepContext<'_>)->Result<RetainedCloneGrant,ValueError>{original_job_admission_demands::<Accumulator>(input,restored)}
fn birth(_:u64,input:&mut Option<Vec<u8>>,restored:&mut Option<Vec<u8>>,cx:&mut StepContext<'_>)->Result<Option<Box<dyn BoundedJob>>,ValueError>{admit_original_job(input,restored,cx,|input,restored|Accumulator{seed:input[0],source:Some((input,restored)),closing:None,step:0,total:0,never:false})}
/// 🛠️ The guest's call sequence on the real entry, slot, registry and job body: each method is one export crossing of `exports`, paid from the stock the previous receipt left.
struct Guest{entry:OriginalActorGuestEntry,input:RetainedTurnInput,stock:RetainedCloneGrant,fuel:u64,slot:RefCell<Option<Vec<u8>>>,copied:usize}
impl Guest{
 fn bootstrap(copy:usize)->Self{
  assert!(register_bounded_job_kind(KIND,BoundedJobFactory{admit:birth,demands}));
  let stock=roomy(copy);let fuel=10_000_000;
  let input=RetainedTurnInput{operation:OPERATION,generation:1,epoch:1,work:OriginalActorTurnWork{clock_binding:OPERATION,absolute_deadline_us:1_000_000,fuel},grant:stock};
  let mut guest=Self{entry:OriginalActorGuestEntry::new(),input,stock,fuel,slot:RefCell::new(None),copied:0};
  let mut ready=false;for _ in 0..4096{let budget=guest.budget();let reply=guest.entry.admit_or_succeed(budget,None,||false,clock,|_|Ok(())).unwrap();ready=reply.ready;guest.settle(reply.spent,reply.work_units_spent);if ready{break}}assert!(ready);
  guest
 }
 fn budget(&self)->OriginalJobBudget{OriginalJobBudget{input:self.input,retained_policy:self.input.grant,fuel:self.input.work.fuel,deadline_us:self.input.work.absolute_deadline_us,cancelled:false}}
 fn settle(&mut self,spent:RetainedCloneProgress,work:u64){self.copied+=spent.copied_bytes;let returned=self.input.return_original(spent,work).unwrap();self.input.epoch+=1;self.input.grant=returned.remaining;self.input.work.fuel=returned.remaining_fuel}
 fn offer(&mut self,wire:ActorInputWire){let policy=AdmissionPolicy{maximum_items:self.input.grant.maximum_items as u64,maximum_copy_bytes:self.input.grant.maximum_copy_bytes as u64,maximum_capacity_bytes:self.input.grant.maximum_capacity_bytes as u64};let admission=admit(&self.slot,Some(wire.encode()),policy,false,false);assert!(admission.ready&&admission.refusal.is_none());self.settle(admission.spent,0)}
 fn start(&mut self,seed:u8){
  self.offer(ActorInputWire::StartJob{source:Some(OriginalJobSource{job:JOB,kind:KIND.into(),input:Some(vec![seed]),checkpoint:None})});
  let ActorInputWire::StartJob{source}=take(&self.slot).unwrap()else{panic!("the admitted wire is a start-job")};let mut incoming=source;
  for _ in 0..256{let(input,budget)=(self.input,self.budget());let mut spent=Default::default();let call=self.entry.dispatch_job_start_step(input,budget.step_budget(),&mut spent,clock,&mut incoming,|source,cx|abi::start(source,cx));let admitted=call.result.unwrap();self.settle(call.receipt_spent,call.work_units_spent);if admitted{return}}
  panic!("the registered job was never admitted")
 }
 fn step(&mut self)->Option<(OriginalJobOutputState,u64)>{
  let(input,budget)=(self.input,self.budget());let mut spent=Default::default();
  let call=self.entry.dispatch_job_step(JOB,input,budget.step_budget(),&mut spent,clock,|cx|abi::step_coarse(JOB,cx),|_,cx|{if cx.should_yield()||cx.retained_grant().maximum_items==0||cx.retained_grant().maximum_depth==0{return Ok(false)}cx.consume_retained(RetainedCloneProgress{copied_items:1,..Default::default()})?;cx.consume_fuel(1);Ok(false)});
  assert!(call.result.unwrap().is_none(),"the normal transport keeps its output in entry custody");self.settle(call.receipt_spent,call.work_units_spent);
  self.entry.original_job_outcome().filter(|held|held.job==JOB).map(|held|(held.state,held.byte_length))
 }
 fn read(&mut self)->Vec<u8>{let mut bytes=Vec::new();for _ in 0..256{let(input,budget)=(self.input,self.budget());let mut spent=Default::default();let call=self.entry.read_job_output_step(JOB,input,budget.step_budget(),&mut spent,clock,false);let chunk=call.result.unwrap();self.settle(call.receipt_spent,call.work_units_spent);bytes.extend(chunk.bytes.unwrap_or_default());if chunk.output_closed{return bytes}}panic!("the output was never fully read")}
 fn acknowledge(&mut self){for _ in 0..256{let(input,budget)=(self.input,self.budget());let mut spent=Default::default();let call=self.entry.acknowledge_job_output_step(JOB,input,budget.step_budget(),&mut spent,clock);let done=call.result.unwrap();self.settle(call.receipt_spent,call.work_units_spent);if done&&original_job_identity(JOB).is_none(){return}}panic!("the output was never acknowledged")}
 fn succeed(&mut self,held:bool)->Result<(),ValueRefusalKind>{
  let offered=OriginalActorSuccession{operation:self.input.operation,generation:self.input.generation,epoch:self.input.epoch+1,successor:self.input.operation+1,grant:self.stock,fuel:self.fuel};
  self.offer(ActorInputWire::Succeed{succession:offered});let succession=take_succession(&self.slot).unwrap();assert_eq!(succession,Some(offered));
  let budget=self.budget();let reply=self.entry.admit_or_succeed(budget,succession,||held,clock,|_|Ok(()));
  match reply{Err(error)=>Err(error.kind),Ok(reply)if reply.refusal.is_some()=>{assert_eq!((reply.spent,reply.work_units_spent),(Default::default(),0));Err(reply.refusal.unwrap())},Ok(reply)=>{assert!(reply.ready);self.input=RetainedTurnInput{epoch:self.input.epoch+1,grant:self.stock,work:OriginalActorTurnWork{fuel:self.fuel,..self.input.work},..self.input};Ok(())}}
 }
 fn finish(mut self){let mut closed=false;for _ in 0..256{let(input,budget)=(self.input,self.budget());let mut spent=Default::default();let mut provider=semio_plugin_reactor_jobs::RegisteredOriginalActorJobs::borrow_original(input.operation,input.generation);let call=self.entry.close_jobs_step(input,budget.step_budget(),&mut spent,clock,&mut provider);closed=call.result.unwrap();self.settle(call.receipt_spent,call.work_units_spent);if closed{break}}assert!(closed);for _ in 0..20000{if self.entry.terminal_is_empty(){break}let budget=OriginalJobBudget{cancelled:true,..self.budget()};let call=self.entry.close_plugin_step(budget);assert!(call.result.is_ok());self.settle(call.receipt_spent,call.work_units_spent)}assert!(self.entry.terminal_is_empty())}
}
/// 🧬️ One whole job: without renewal on a stock that holds it, or with the stock refilled the moment it runs low.
fn run(copy:usize,renew:bool)->(Vec<u8>,usize,u64){
 let mut guest=Guest::bootstrap(copy);guest.start(9);let mut renewals=0;let mut crossings=0;
 let done=loop{
  crossings+=1;assert!(crossings<512,"the job never finished");
  if let Some((state,length))=guest.step(){if state==OriginalJobOutputState::Done{assert_eq!(length,8);break guest.read()}}
  if renew&&guest.input.grant.maximum_copy_bytes<20*1024*1024&&renewals==0{
   assert!(original_job_identity(JOB).is_some()&&!guest.entry.has_original_job_output(),"the job is still running when its stock runs low");
   let identity=original_job_identity(JOB);let before=guest.input.grant.maximum_copy_bytes;
   assert!(before<guest.stock.maximum_copy_bytes);
   guest.succeed(false).expect("the guest admits a succession while a job runs");
   assert_eq!(guest.entry.tenure(),Some(OPERATION+1));assert_eq!(original_job_identity(JOB),identity);assert_eq!(guest.input.grant.maximum_copy_bytes,guest.stock.maximum_copy_bytes);renewals+=1;
  }
 };
 guest.acknowledge();let renewed=guest.copied;guest.finish();(done,renewals,renewed as u64)
}
/// 🔁️ LAW: a job that needs more copy stock than one tenure holds finishes across a succession with the bytes of an unrenewed run.
#[test]
fn a_running_job_survives_a_succession_and_finishes_bitwise_identically(){
 let _serial=semio_ui_contract_values::testkit::ui_arena_serial();
 let(control,none,_)=run(1<<28,false);let(renewed,renewals,copied)=run(1<<26,true);
 assert_eq!(none,0);assert_eq!(renewals,1);assert_eq!(control,oracle(9));assert_eq!(renewed,control);
 assert!(copied as usize>(1<<26),"the job spent {copied} copy bytes, more than the one tenure of {} it started with",(1<<26));
}
/// 🛑️ LAW: a held output refuses the succession without spending or changing the tenure, whether the guest holds it or the job entry does, and the same succession is admitted once the output is acknowledged.
#[test]
fn a_held_output_refuses_the_succession_and_its_acknowledgement_admits_it(){
 let _serial=semio_ui_contract_values::testkit::ui_arena_serial();
 let mut guest=Guest::bootstrap(1<<28);guest.start(9);
 let mut crossings=0;let outcome=loop{crossings+=1;assert!(crossings<512,"the job never finished");if let Some((state,length))=guest.step(){if state==OriginalJobOutputState::Done{break length}}};assert_eq!(outcome,8);
 assert!(guest.entry.has_original_job_output());
 assert_eq!(guest.succeed(false),Err(ValueRefusalKind::OwnershipLimit),"the job entry holds the output");
 assert_eq!(guest.entry.tenure(),Some(OPERATION));
 assert_eq!(guest.succeed(true),Err(ValueRefusalKind::OwnershipLimit),"the guest holds an output or an input");
 assert_eq!(guest.entry.tenure(),Some(OPERATION));
 assert_eq!(guest.read(),oracle(9));guest.acknowledge();
 guest.succeed(false).expect("the quiescent actor admits the succession");assert_eq!(guest.entry.tenure(),Some(OPERATION+1));
 guest.finish();
}
