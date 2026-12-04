"""🧪 Exercise actual native XLSX preflight driver against shaped source and actions."""
from pathlib import Path
import runpy,subprocess,shutil,tempfile
root=Path.cwd();ticket=Path(__file__).parent
rust=runpy.run_path(str(ticket/"audit-xlsx-central-preflight-producer.py"))["shape"].split('use producer::{PreflightCall,PreflightProducer};',1)[0]
rust=rust.replace('mod producer;', 'mod preflight_producer;')
assert rust.count("_:usize,_:u64,_:&mut RetainedAllocationEffect")==2
rust=rust.replace("_:usize,_:u64,_:&mut RetainedAllocationEffect","_:usize,maximum:u64,_:&mut RetainedAllocationEffect")
for branch in ("false","true"):
    rust=rust.replace("o.calls.push("+branch+");","assert_eq!(maximum,10);o.calls.push("+branch+");")
rust=rust.replace('pub mod native_decoding {', 'pub mod native_decoding { pub use crate::extra::{NativeReceivingEffect,NativeReceivingEffectPoll,NativeReceivingEffectPhase};')
rust=rust.replace('pub mod retained_clone {', 'pub mod retained_clone { pub use crate::extra::OriginalEffectAuthority;')
rust+=r"""
#[derive(Clone,Copy)]pub struct RetirementDemand;
#[derive(Clone,Copy)]pub struct RetainedCloneGrant;
fn wide_grant()->RetainedCloneGrant{RetainedCloneGrant}
static NATIVE_WORK:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);
static CONTROL_SELECTED:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
impl native_decoding::NativeDecodeControl<'_>{pub fn actual_work(&self)->u128{NATIVE_WORK.load(std::sync::atomic::Ordering::SeqCst) as u128}}
pub struct RetainedWorkOutcome<T,E>{pub result:Result<T,E>,pub work:u128}
impl RetainedAllocationEffect<'_>{pub fn work_source_turn(&self)->Option<retained_clone::OriginalSourceTurnIdentity>{Some(retained_clone::OriginalSourceTurnIdentity(5))}}
impl<P,D> RetainedDiffOwner<P,D>{pub fn advance_preflight_control(&mut self,_:RetainedCloneRef<'_,D>,_:RetainedCloneRef<'_,P>,_:RetainedCloneRef<'_,P>,_:usize,maximum:u64,_:RetainedCloneGrant,_:&mut native_decoding::NativeDecodeControl<'_>)->Result<bool,ValueError>{if !CONTROL_SELECTED.load(std::sync::atomic::Ordering::SeqCst){return Ok(false)}if maximum>=3{NATIVE_WORK.fetch_add(3,std::sync::atomic::Ordering::SeqCst);CONTROL_SELECTED.store(false,std::sync::atomic::Ordering::SeqCst);}Ok(true)}pub fn preflight_demand(&self,_:RetainedCloneRef<'_,D>,_:RetainedCloneRef<'_,P>,_:RetainedCloneRef<'_,P>,_:usize,_:u64)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand)}pub fn preflight_work_demand(&self,_:RetainedCloneRef<'_,D>,_:RetainedCloneRef<'_,P>,_:RetainedCloneRef<'_,P>,_:usize,_:u64)->Result<u64,ValueError>{Ok(2)}}
use standards::v_ecma_376::subsets::base::schema::diff::protocol::RetainedDiffOwner;
pub mod extra{
 use super::*;use retained_clone::{OriginalEffectProducer,OriginalEffectReply,RetainedCloneStep};
 pub struct OriginalEffectAction<T,E>(PhantomData<(T,E)>);pub struct OriginalEffectAuthority<P>{producer:P,pending:bool}
 impl<P> OriginalEffectAuthority<P>{pub fn new(p:P)->Self{Self{producer:p,pending:false}} pub fn into_producer(self)->Result<P,Self>{if self.pending{Err(self)}else{Ok(self.producer)}}}
 impl<P:OriginalEffectProducer<Output=RetainedCloneStep>> OriginalEffectAuthority<P>{pub fn drive<'a,'b>(&mut self,c:&mut P::Context<'a,'b>,effect:&mut RetainedAllocationEffect<'_>,_:&mut Option<OriginalEffectAction<RetainedCloneStep,P::Failure>>)->Result<bool,ValueError>where 'b:'a{self.producer.validate_context(c)?;let mut result=None;let reply=OriginalEffectReply::borrow(&mut result)?;if self.pending{drop(self.producer.recover(c,effect,reply)?)}else{drop(self.producer.receive(c,effect,reply)?)}self.pending=result.is_none();Ok(!self.pending)}}
 #[derive(PartialEq,Eq)]pub enum NativeReceivingEffectPhase{Empty,Active}
 pub struct NativeReceivingEffect<E>{active:bool,delayed:bool,_e:PhantomData<E>};
 impl<E> Default for NativeReceivingEffect<E>{fn default()->Self{Self{active:false,delayed:false,_e:PhantomData}}}
 impl<E> NativeReceivingEffect<E>{pub fn phase(&self)->NativeReceivingEffectPhase{if self.active{NativeReceivingEffectPhase::Active}else{NativeReceivingEffectPhase::Empty}}pub fn has_pending_recovery(&self)->bool{self.active}pub fn pending_demand(&self)->Option<RetirementDemand>{self.active.then_some(RetirementDemand)}}
 pub enum NativeReceivingEffectPoll<E>{Pending{work:u128},Complete(RetainedWorkOutcome<RetainedCloneStep,E>)}
 impl native_decoding::NativeDecodeControl<'_>{pub fn receive_original_effect<P:OriginalEffectProducer<Output=RetainedCloneStep>>(&mut self,_:RetirementDemand,_:u64,frame:&mut NativeReceivingEffect<P::Failure>,authority:&mut OriginalEffectAuthority<P>,f:impl FnOnce(&mut Self,&mut RetainedAllocationEffect<'_>,&mut OriginalEffectAuthority<P>,&mut Option<OriginalEffectAction<RetainedCloneStep,P::Failure>>)->Result<bool,ValueError>)->Result<NativeReceivingEffectPoll<P::Failure>,ValueError>{if frame.delayed{frame.delayed=false;frame.active=false;return Ok(NativeReceivingEffectPoll::Complete(RetainedWorkOutcome{result:Ok(RetainedCloneStep::Progress(0)),work:0}))}let ready=f(self,&mut RetainedAllocationEffect(PhantomData),authority,&mut None)?;frame.active=true;if ready{frame.delayed=true}Ok(NativeReceivingEffectPoll::Pending{work:1})}}
}
mod source_bank{use super::*;pub struct Bank;impl Bank{pub fn run<T>(&mut self,n:&mut native_decoding::NativeDecodeControl<'_>,f:impl FnOnce(&mut native_decoding::NativeDecodeControl<'_>)->Result<T,ValueError>)->Result<T,ValueError>{f(n)}}}
DRIVER
use standards::v_ecma_376::subsets::base::schema::{diff::{XlsxDiff,protocol::RetainedDiffPreflightStep as S},snapshot::XlsxSnapshot};
fn main(){let (diff,original,post)=(XlsxDiff,XlsxSnapshot,XlsxSnapshot);let mut owner=RetainedDiffOwner{calls:vec![],next:None,types:PhantomData};let mut bank=source_bank::Bank;let mut native=native_decoding::NativeDecodeControl(PhantomData);let mut terminal=None;let mut driver=native_preflight::NativePreflight::default();
 CONTROL_SELECTED.store(true,std::sync::atomic::Ordering::SeqCst);
 assert!(matches!(driver.advance(&mut bank,&mut native,&mut owner,RetainedCloneRef(&diff),RetainedCloneRef(&original),RetainedCloneRef(&post),&mut terminal,4096,2).unwrap(),extra::NativeReceivingEffectPoll::Pending{work:0}));assert!(owner.calls.is_empty());
 assert!(matches!(driver.advance(&mut bank,&mut native,&mut owner,RetainedCloneRef(&diff),RetainedCloneRef(&original),RetainedCloneRef(&post),&mut terminal,4096,10).unwrap(),extra::NativeReceivingEffectPoll::Pending{work:3}));assert!(owner.calls.is_empty());
 assert!(matches!(driver.advance(&mut bank,&mut native,&mut owner,RetainedCloneRef(&diff),RetainedCloneRef(&original),RetainedCloneRef(&post),&mut terminal,4096,10).unwrap(),extra::NativeReceivingEffectPoll::Pending{..}));CONTROL_SELECTED.store(true,std::sync::atomic::Ordering::SeqCst);owner.next=Some(Ok(S::Admitted(9,vec![4])));
 assert!(matches!(driver.advance(&mut bank,&mut native,&mut owner,RetainedCloneRef(&diff),RetainedCloneRef(&original),RetainedCloneRef(&post),&mut terminal,4096,10).unwrap(),extra::NativeReceivingEffectPoll::Pending{..}));assert_eq!(terminal,Some(S::Admitted(9,vec![4])));assert!(CONTROL_SELECTED.load(std::sync::atomic::Ordering::SeqCst));
 assert!(matches!(driver.advance(&mut bank,&mut native,&mut owner,RetainedCloneRef(&diff),RetainedCloneRef(&original),RetainedCloneRef(&post),&mut terminal,4096,10).unwrap(),extra::NativeReceivingEffectPoll::Complete(_)));assert_eq!(owner.calls,[false,true]);assert!(CONTROL_SELECTED.load(std::sync::atomic::Ordering::SeqCst));driver.finish();println!("actual preflight driver: native pending, recovery and delayed Post custody passed");}
""".replace('};\n impl<E> Default','}\n impl<E> Default')
source=root/"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🔺️diff/🧪️tests/🔬️central-owner/native-preflight.rs"
rust=rust.replace('DRIVER','#[path="'+str(source)+'"] mod native_preflight;')
with tempfile.TemporaryDirectory(prefix="central-native-preflight-",dir=ticket/"🗑️generated") as folder:
 src=Path(folder)/"law.rs";exe=Path(folder)/"law";src.write_text(rust);subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(src),"-o",str(exe)],check=True,timeout=30);subprocess.run([str(exe)],check=True,timeout=10)
