"""🧪 Exercise actual tracked Post driver with a shaped persistent native Source."""
from pathlib import Path
import subprocess,shutil,tempfile
root=Path.cwd();ticket=Path(__file__).parent
first=(ticket/"audit-xlsx-central-commit-producer.py").read_text()
rust=first.split('rust=r"""',1)[1].split('SOURCE\nuse producer::',1)[0]
rust=rust.replace("pub struct Loan;", "pub struct Loan;")
rust=rust.replace("pub struct NativeDecodeControl<'a>(pub PhantomData<&'a ()>);", "pub struct NativeDecodeControl<'a>(pub PhantomData<&'a ()>);")
rust += r"""
pub type OriginalRetirementPoll=();
#[derive(Clone,Copy,Default)]pub struct RetirementDemand{pub copy_bytes:usize}
pub struct RetainedWorkOutcome<T,E>{pub result:Result<T,E>,pub work:u128}
impl RetainedAllocationEffect<'_>{pub fn work_source_turn(&self)->Option<retained_clone::OriginalSourceTurnIdentity>{Some(retained_clone::OriginalSourceTurnIdentity(3))}pub fn performed_work(&self)->u128{0}}
impl<A,B> RetainedDiffOwner<A,B>{pub fn commit_original_birth_step(&mut self,_:&mut native_decoding::Loan,_:()){} pub fn commit_demand(&self,_:RetainedCloneRef<'_,B>,_:RetainedCloneRef<'_,A>,_:&A,_:usize)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{copy_bytes:10})}pub fn commit_work_demand(&self,_:RetainedCloneRef<'_,B>,_:RetainedCloneRef<'_,A>,_:&A,_:usize)->Result<u64,ValueError>{Ok(8)}pub fn commit_post_demand(&self)->Option<(RetirementDemand,u64)>{Some((RetirementDemand{copy_bytes:8},1))}}
pub mod extra{
 use super::*;use retained_clone::{OriginalEffectProducer,OriginalEffectReply,RetainedCloneStep};
 #[derive(Clone,Copy)]pub struct Binding;
 pub struct OriginalEffectAction<T,E>(PhantomData<(T,E)>);
 pub struct OriginalEffectAuthority<P>{producer:P,pending:bool}
 impl<P> OriginalEffectAuthority<P>{pub fn new(producer:P)->Self{Self{producer,pending:false}}pub fn into_producer(self)->Result<P,Self>{if self.pending{Err(self)}else{Ok(self.producer)}}}
 impl<P:OriginalEffectProducer<Output=RetainedCloneStep>> OriginalEffectAuthority<P>{pub fn drive<'a,'b>(&mut self,c:&mut P::Context<'a,'b>,e:&mut RetainedAllocationEffect<'_>,_:&mut Option<OriginalEffectAction<RetainedCloneStep,P::Failure>>)->Result<bool,ValueError>where 'b:'a{let mut out=None;let r=OriginalEffectReply::borrow(&mut out)?;if self.pending{drop(self.producer.recover(c,e,r)?)}else{drop(self.producer.receive(c,e,r)?)};self.pending=out.is_none();Ok(!self.pending)}}
 pub struct NativeReceivingEffect<E>{settled:bool,transfer:bool,_e:PhantomData<E>}
 impl<E> Default for NativeReceivingEffect<E>{fn default()->Self{Self{settled:false,transfer:false,_e:PhantomData}}}
 pub type NativeReceivingEffectOutcome<E>=RetainedWorkOutcome<RetainedCloneStep,E>;
 pub enum NativeReceivingEffectPoll<E>{Pending{work:u128},Complete(NativeReceivingEffectOutcome<E>)}
 pub enum NativeReceivingEffectState{Pending{work:u128},Ready{work:u128}}
 impl<E> NativeReceivingEffect<E>{pub fn has_pending_recovery(&self)->bool{false}pub fn pending_demand(&self)->Option<RetirementDemand>{None}pub fn settled_receipt_binding(&self)->Option<Binding>{self.settled.then_some(Binding)}pub fn prepare_settled_receipt_transfer(&mut self,_:&mut native_decoding::NativeDecodeControl<'_>,_:Binding)->Result<(),ValueError>{self.settled=false;self.transfer=true;Ok(())}pub fn transfer_ready(&self)->bool{self.transfer}pub fn transfer_demand(&self)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{copy_bytes:8})}pub fn transfer_into<'r>(&mut self,out:&mut Option<NativeReceivingEffectOutcome<E>>,_:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<retained_clone::OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{*out=Some(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(Default::default())),work:1});Ok(r.complete(Ok(RetainedCloneStep::Complete(Default::default()))))}}
 impl native_decoding::NativeDecodeControl<'_>{
  pub fn receive_original_effect_preserving_receipt_with<P:OriginalEffectProducer<Output=RetainedCloneStep>>(&mut self,_:RetirementDemand,_:u64,frame:&mut NativeReceivingEffect<P::Failure>,authority:&mut OriginalEffectAuthority<P>,f:impl FnOnce(&mut Self,&mut RetainedAllocationEffect<'_>,&mut OriginalEffectAuthority<P>,&mut Option<OriginalEffectAction<RetainedCloneStep,P::Failure>>,&Binding)->Result<bool,ValueError>)->Result<NativeReceivingEffectState,ValueError>{let mut e=RetainedAllocationEffect(PhantomData);let ready=f(self,&mut e,authority,&mut None,&Binding)?;if ready{frame.settled=true;Ok(NativeReceivingEffectState::Ready{work:1})}else{Ok(NativeReceivingEffectState::Pending{work:1})}}
  pub fn receive_settled_receipt_effect<E,P:OriginalEffectProducer<Output=RetainedCloneStep>>(&mut self,_:&NativeReceivingEffect<E>,_:Binding,_:RetirementDemand,_:u64,_:&mut NativeReceivingEffect<P::Failure>,authority:&mut OriginalEffectAuthority<P>,f:impl FnOnce(&mut Self,&mut RetainedAllocationEffect<'_>,&mut OriginalEffectAuthority<P>,&mut Option<OriginalEffectAction<RetainedCloneStep,P::Failure>>,&native_decoding::OriginalConstructionPostProof<'_>)->Result<bool,ValueError>)->Result<NativeReceivingEffectPoll<P::Failure>,ValueError>{let mut e=RetainedAllocationEffect(PhantomData);let ready=f(self,&mut e,authority,&mut None,&native_decoding::OriginalConstructionPostProof(3,PhantomData))?;Ok(if ready{NativeReceivingEffectPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(Default::default())),work:1})}else{NativeReceivingEffectPoll::Pending{work:1}})}
  pub fn receive_effect<E>(&mut self,_:RetirementDemand,_:u64,_:&mut NativeReceivingEffect<E>,f:impl FnOnce(&mut Self,&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<RetainedCloneStep,E>)->Result<NativeReceivingEffectPoll<E>,ValueError>{let mut e=RetainedAllocationEffect(PhantomData);Ok(NativeReceivingEffectPoll::Complete(f(self,&mut e)))}
 }
}
use extra::OriginalEffectAuthority;
impl RetainedAllocationEffect<'_>{}
mod source_bank{use super::*;pub struct Bank;impl Bank{pub fn run<T>(&mut self,n:&mut native_decoding::NativeDecodeControl<'_>,f:impl FnOnce(&mut native_decoding::NativeDecodeControl<'_>)->Result<T,ValueError>)->Result<T,ValueError>{f(n)}}}
SOURCE
use producer::{NativeCommitPost};use standards::v_ecma_376::subsets::base::schema::{diff::XlsxDiff,snapshot::XlsxSnapshot};
fn main(){let (diff,original,mut post)=(XlsxDiff,XlsxSnapshot,post_fixture::PostFixture(XlsxSnapshot));let mut owner=RetainedDiffOwner{calls:vec![],loan:false,pending:true,ack_calls:0,types:PhantomData};let mut bank=source_bank::Bank;let mut native=native_decoding::NativeDecodeControl(PhantomData);NativeCommitPost::advance_birth(&mut bank,&mut native,&mut owner,()).unwrap();let mut driver=NativeCommitPost::new(&owner,RetainedCloneRef(&diff),RetainedCloneRef(&original),&post,4096).unwrap();for _ in 0..8{if driver.advance(&mut bank,&mut native,&mut owner,RetainedCloneRef(&diff),RetainedCloneRef(&original),&mut post).unwrap(){break}}assert!(driver.ready&&driver.outcome.is_some());assert_eq!(owner.calls,[(false,false),(true,false)]);assert_eq!(owner.ack_calls,1);println!("actual native tracked Post driver: pending commit, shaped proof acknowledgement and held transfer passed");}
"""
source=root/"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🔺️diff/🧪️tests/🔬️central-owner"
rust=rust.replace('pub mod native_decoding{','pub mod native_decoding{pub use crate::extra::{NativeReceivingEffect,NativeReceivingEffectOutcome,NativeReceivingEffectPoll,NativeReceivingEffectState};')
rust=rust.replace('pub mod retained_clone{','pub mod retained_clone{pub use crate::extra::OriginalEffectAuthority;pub type RetainedCloneGrant=();')
rust=rust.replace('SOURCE','#[path="'+str(source/'commit-producer.rs')+'"] mod commit_producer;\n#[path="'+str(source/'native-post.rs')+'"] mod producer;')
with tempfile.TemporaryDirectory(prefix="central-native-",dir=ticket/"🗑️generated") as folder:
 src=Path(folder)/"law.rs";exe=Path(folder)/"law";src.write_text(rust);subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(src),"-o",str(exe)],check=True,timeout=30);subprocess.run([str(exe)],check=True,timeout=10)
