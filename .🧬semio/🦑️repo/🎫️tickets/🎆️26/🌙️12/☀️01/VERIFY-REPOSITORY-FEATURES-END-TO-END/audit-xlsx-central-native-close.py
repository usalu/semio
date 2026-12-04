"""🧪 Exercise actual fixture retirement drivers with shaped native custodians."""
from pathlib import Path
import runpy,subprocess,shutil,tempfile
root=Path.cwd();ticket=Path(__file__).parent
scope={"__file__":str(ticket/"audit-xlsx-central-native-post.py")}
exec((ticket/"audit-xlsx-central-native-post.py").read_text().split("with tempfile.TemporaryDirectory",1)[0],scope)
rust=scope["rust"].split('use producer::{NativeCommitPost};',1)[0]
rust=rust.replace('pub struct NativeReceivingEffect<E>{settled:bool,transfer:bool,_e:PhantomData<E>}','pub struct NativeReceivingEffect<E>{settled:bool,transfer:bool,pub active:bool,pub delayed:bool,_e:PhantomData<E>}')
rust=rust.replace('Self{settled:false,transfer:false,_e:PhantomData}', 'Self{settled:false,transfer:false,active:false,delayed:false,_e:PhantomData}')
rust=rust.replace('pub fn has_pending_recovery(&self)->bool{false}pub fn pending_demand(&self)->Option<RetirementDemand>{None}', 'pub fn has_pending_recovery(&self)->bool{self.active}pub fn pending_demand(&self)->Option<RetirementDemand>{self.active.then_some(RetirementDemand{copy_bytes:8})}')
rust=rust.replace('pub mod retained_clone{pub use crate::extra::OriginalEffectAuthority;pub type RetainedCloneGrant=();', 'pub mod retained_clone{pub use crate::extra::OriginalEffectAuthority;pub use crate::extra2::RetainedCloneClose;pub type RetainedCloneGrant=();')
rust=rust.replace('pub mod native_decoding{pub use crate::extra::{', 'pub mod native_decoding{pub use crate::extra2::NativeReceivingEffectError;pub use crate::extra::{')
rust+=r"""
pub type RetainedCloneProgress=retained_clone::RetainedCloneProgress;
pub type OriginalReceivingPrimary=ValueError;
static DENY:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
pub mod retirement{pub trait RetireOwned{} impl<T> RetireOwned for T{}}
pub mod extra2{
 use super::*;use retained_clone::{OriginalEffectProducer,OriginalEffectReply,RetainedCloneStep};use extra::*;
 pub trait NativeReceivingEffectError{} impl NativeReceivingEffectError for ValueError{} impl NativeReceivingEffectError for OriginalRetirementFailure{}
 pub struct RetainedCloneClose{state:u8,loan:bool}
 impl RetainedCloneClose{
  pub fn vacant()->Self{Self{state:0,loan:true}}pub fn is_empty(&self)->bool{self.state==0}pub fn requires_original_birth(&self)->bool{false}pub fn requires_original_control(&self)->bool{self.loan}
  pub fn next_owner_demands<T>(&self,_:bool,_:&Option<()>,_:usize)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{copy_bytes:8})}
  pub fn next_owner_work<T>(&self,_:bool,_:&Option<()>,_:usize)->Result<u64,ValueError>{Ok(1)}
  pub fn begin_granted<T>(&mut self,value:&mut Option<T>,_:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneStep>,ValueError>{assert!(value.take().is_some());self.state=1;RetainedWorkOutcome{result:Ok(Some(RetainedCloneStep::Progress(Default::default()))),work:1}}
  pub fn step_original_birth(&mut self,_:&mut native_decoding::Loan,_:())->OriginalRetirementPoll{}
  fn step<'r>(&mut self,recover:bool,r:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{if recover{self.state=0;Ok(r.complete(Ok(RetainedCloneStep::Complete(Default::default()))))}else{self.state=2;Ok(r.pending())}}
  pub fn step_into<'r>(&mut self,_:usize,_:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{self.step(false,r)}
  pub fn recover_step_into<'r>(&mut self,_:usize,_:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{self.step(true,r)}
  pub fn step_original_into<'r>(&mut self,_:&mut native_decoding::Loan,b:usize,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{self.step_into(b,e,r)}
  pub fn recover_step_original_into<'r>(&mut self,_:&mut native_decoding::Loan,b:usize,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{self.recover_step_into(b,e,r)}
 }
 impl native_decoding::NativeDecodeControl<'_>{pub fn receive_original_effect<P:OriginalEffectProducer<Output=RetainedCloneStep>>(&mut self,_:RetirementDemand,_:u64,frame:&mut NativeReceivingEffect<P::Failure>,authority:&mut OriginalEffectAuthority<P>,f:impl FnOnce(&mut Self,&mut RetainedAllocationEffect<'_>,&mut OriginalEffectAuthority<P>,&mut Option<OriginalEffectAction<RetainedCloneStep,P::Failure>>)->Result<bool,ValueError>)->Result<NativeReceivingEffectPoll<P::Failure>,ValueError>{
  if frame.delayed{frame.delayed=false;frame.active=false;return Ok(NativeReceivingEffectPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(Default::default())),work:0}))}
  let mut e=RetainedAllocationEffect(PhantomData);let ready=f(self,&mut e,authority,&mut None)?;frame.active=true;if ready{frame.delayed=true}Ok(NativeReceivingEffectPoll::Pending{work:1})
 }}
}
impl<A,B> RetainedDiffOwner<A,B>{
 pub fn pending_preflight_close_demand(&self)->Option<RetirementDemand>{(self.ack_calls>0).then_some(RetirementDemand{copy_bytes:8})}
 pub fn recover_preflight_close(&mut self,_:&mut native_decoding::Retirement)->RetainedWorkOutcome<RetainedCloneProgress,OriginalReceivingPrimary>{if DENY.load(std::sync::atomic::Ordering::SeqCst){return RetainedWorkOutcome{result:Ok(Default::default()),work:0}} self.ack_calls-=1;RetainedWorkOutcome{result:Ok(Default::default()),work:3}}
 pub fn begin_close(&mut self){}pub fn terminal_is_empty(&self)->bool{!self.pending}pub fn requires_original_birth(&self)->bool{false}pub fn requires_original_control(&self)->bool{self.loan}
 pub fn close_original_birth_step(&mut self,_:&mut native_decoding::Loan,_:())->OriginalRetirementPoll{}
 pub fn close_demand(&self,_:usize)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{copy_bytes:8})}pub fn close_work_demand(&self,_:usize)->Result<u64,ValueError>{Ok(1)}
 fn close<'r>(&mut self,recover:bool,loan:bool,r:R<'r,S,OriginalRetirementFailure>)->Result<C<'r,S,OriginalRetirementFailure>,ValueError>{self.calls.push((recover,loan));Ok(if recover{self.pending=false;r.complete(Ok(S::Complete(P::default())))}else{r.pending()})}
 pub fn close_original_into<'r>(&mut self,_:&mut native_decoding::Loan,_:usize,_:&mut RetainedAllocationEffect<'_>,r:R<'r,S,OriginalRetirementFailure>)->Result<C<'r,S,OriginalRetirementFailure>,ValueError>{self.close(false,true,r)}
 pub fn recover_close_original_into<'r>(&mut self,_:&mut native_decoding::Loan,_:usize,_:&mut RetainedAllocationEffect<'_>,r:R<'r,S,OriginalRetirementFailure>)->Result<C<'r,S,OriginalRetirementFailure>,ValueError>{self.close(true,true,r)}
 pub fn close_into<'r>(&mut self,_:usize,_:&mut RetainedAllocationEffect<'_>,r:R<'r,S,OriginalRetirementFailure>)->Result<C<'r,S,OriginalRetirementFailure>,ValueError>{self.close(false,false,r)}
 pub fn recover_close_into<'r>(&mut self,_:usize,_:&mut RetainedAllocationEffect<'_>,r:R<'r,S,OriginalRetirementFailure>)->Result<C<'r,S,OriginalRetirementFailure>,ValueError>{self.close(true,false,r)}
}
CLOSE
OUTCOME
use standards::v_ecma_376::subsets::base::schema::{diff::XlsxDiff,snapshot::XlsxSnapshot};
fn main(){
 let mut bank=source_bank::Bank;let mut native=native_decoding::NativeDecodeControl(PhantomData);
 for loan in [false,true]{let mut owner=RetainedDiffOwner::<XlsxSnapshot,XlsxDiff>{calls:vec![],loan,pending:true,ack_calls:0,types:PhantomData};let mut close=close::NativeClose::default();
  assert!(matches!(close.advance(&mut bank,&mut native,&mut owner,4096,()).unwrap(),close::CloseAdvance::Action(extra::NativeReceivingEffectPoll::Pending{..})));
  assert!(matches!(close.advance(&mut bank,&mut native,&mut owner,4096,()).unwrap(),close::CloseAdvance::Action(extra::NativeReceivingEffectPoll::Pending{..})));
  assert!(!owner.pending);assert!(matches!(close.advance(&mut bank,&mut native,&mut owner,4096,()).unwrap(),close::CloseAdvance::Action(extra::NativeReceivingEffectPoll::Complete(_))));
  assert!(matches!(close.advance(&mut bank,&mut native,&mut owner,4096,()).unwrap(),close::CloseAdvance::Complete));assert_eq!(owner.calls,[(false,loan),(true,loan)]);
 }
 let mut pending_owner=RetainedDiffOwner::<XlsxSnapshot,XlsxDiff>{calls:vec![],loan:false,pending:true,ack_calls:1,types:PhantomData};let mut recovery=close::NativeClose::default();
 DENY.store(true,std::sync::atomic::Ordering::SeqCst);assert!(matches!(recovery.advance(&mut bank,&mut native,&mut pending_owner,4096,()).unwrap(),close::CloseAdvance::Recovery(RetainedWorkOutcome{work:0,..})));assert_eq!(pending_owner.ack_calls,1);assert!(pending_owner.calls.is_empty());
 DENY.store(false,std::sync::atomic::Ordering::SeqCst);assert!(matches!(recovery.advance(&mut bank,&mut native,&mut pending_owner,4096,()).unwrap(),close::CloseAdvance::Recovery(RetainedWorkOutcome{work:3,..})));assert_eq!(pending_owner.ack_calls,0);assert!(matches!(recovery.advance(&mut bank,&mut native,&mut pending_owner,4096,()).unwrap(),close::CloseAdvance::Action(_)));
 assert!(matches!(recovery.advance(&mut bank,&mut native,&mut pending_owner,4096,()).unwrap(),close::CloseAdvance::Action(_)));
 assert!(matches!(recovery.advance(&mut bank,&mut native,&mut pending_owner,4096,()).unwrap(),close::CloseAdvance::Action(_)));
 assert!(matches!(recovery.advance(&mut bank,&mut native,&mut pending_owner,4096,()).unwrap(),close::CloseAdvance::Complete));recovery.finish();
 let mut value:Option<extra::NativeReceivingEffectOutcome<ValueError>>=Some(RetainedWorkOutcome{result:Ok(S::Complete(P::default())),work:1});let mut closer=outcome::NativeOutcomeClose::default();
 assert!(matches!(closer.advance(&mut bank,&mut native,&mut value,4096,()).unwrap(),outcome::OutcomeAdvance::Begin(_)));assert!(value.is_none());
 for _ in 0..5{if matches!(closer.advance(&mut bank,&mut native,&mut value,4096,()).unwrap(),outcome::OutcomeAdvance::Complete){println!("actual closure drivers: paid admission, original loan recovery and pending Post custody passed");return}}panic!("closure did not settle")
}
"""
source=root/"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🔺️diff/🧪️tests/🔬️central-owner"
rust=rust.replace('CLOSE','#[path="'+str(source/'native-close.rs')+'"] mod close;').replace('OUTCOME','#[path="'+str(source/'native-outcome-close.rs')+'"] mod outcome;')
with tempfile.TemporaryDirectory(prefix="central-close-",dir=ticket/"🗑️generated") as folder:
 src=Path(folder)/"law.rs";exe=Path(folder)/"law";src.write_text(rust);subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(src),"-o",str(exe)],check=True,timeout=30);subprocess.run([str(exe)],check=True,timeout=10)
