"""🧪 Exercise actual native selection driver with shaped original-action scheduling."""
from pathlib import Path
import runpy,subprocess,tempfile
here=Path(__file__).parent
old=runpy.run_path(str(here/"audit-xlsx-shared-route-projection.py"))
support=old["support"].replace("pub struct Turn(pub u8)","#[derive(Clone,Copy)]pub struct Turn(pub u8)").replace("Option<&retained_clone::Turn>{Some(&self.turn)}","Option<retained_clone::Turn>{Some(self.turn)}")
support=support.replace(" pub fn retained_clone_grant_admits",r''' pub type OriginalSourceTurnIdentity=Turn;
 pub trait OriginalEffectProducer{type Output;type Failure;type Context<'a,'b> where 'b:'a;fn validate_context<'a,'b>(&self,c:&Self::Context<'a,'b>)->Result<(),crate::ValueError> where 'b:'a;fn source_turn<'a,'b>(&self,c:&Self::Context<'a,'b>)->Option<OriginalSourceTurnIdentity> where 'b:'a;fn receive<'r,'a,'b>(&mut self,c:&mut Self::Context<'a,'b>,effect:&mut crate::RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,crate::ValueError> where 'b:'a;fn recover<'r,'a,'b>(&mut self,c:&mut Self::Context<'a,'b>,effect:&mut crate::RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,crate::ValueError> where 'b:'a;}
 pub struct OriginalEffectAction<T,E>(std::marker::PhantomData<(T,E)>);
 pub struct OriginalEffectAuthority<P:OriginalEffectProducer>{producer:P}impl<P:OriginalEffectProducer> OriginalEffectAuthority<P>{pub fn new(producer:P)->Self{Self{producer}}pub fn has_pending_action(&self)->bool{false}pub fn into_producer(self)->Result<P,Self>{Ok(self.producer)}pub fn drive<'a,'b>(&mut self,c:&mut P::Context<'a,'b>,e:&mut crate::RetainedAllocationEffect<'_>,_:&mut Option<OriginalEffectAction<P::Output,P::Failure>>)->Result<bool,crate::ValueError> where 'b:'a{self.producer.validate_context(c)?;let mut result=None;drop(self.producer.receive(c,e,OriginalEffectReply{slot:&mut result})?);Ok(result.is_some())}}
 pub fn retained_clone_grant_admits''')
support=support.replace("pub mod snapshot{pub use crate::XlsxSnapshot;}","pub mod snapshot{pub use crate::XlsxSnapshot;} pub mod mutations{pub use crate::Mutation as XlsxMutation;}")
extra=old["extra"].replace("struct Mutation{","pub struct Mutation{")+r'''
extern crate self as semio_s_artifact_stdio_xlsx_base_mutations;
pub mod native_decoding{
 use crate::{RetainedAllocationEffect,RetirementDemand,ValueError,retained_clone::*};
 pub struct NativeSeedTemplate<T>(std::marker::PhantomData<T>);impl<T> NativeSeedTemplate<T>{pub unsafe fn new(_:unsafe fn(*mut std::mem::MaybeUninit<T>,usize,usize))->Self{Self(std::marker::PhantomData)}}
 pub struct NativeReceivingEffect<E>{request:Option<(RetirementDemand,u64)>,_e:std::marker::PhantomData<E>}
 impl<E> NativeReceivingEffect<E>{pub const fn empty()->Self{Self{request:None,_e:std::marker::PhantomData}}pub fn has_no_retained_custody(&self)->bool{self.request.is_none()}pub fn has_pending_recovery(&self)->bool{self.request.is_some()}pub fn pending_demand(&self)->Option<RetirementDemand>{self.request.map(|r|r.0)}pub fn pending_request(&self)->Option<(RetirementDemand,u64)>{self.request}pub fn pending_recovery(&mut self)->Option<&mut Self>{if self.request.is_some(){Some(self)}else{None}}}
 pub mod construction{pub enum NativeRecoveryLoan<'a>{Value(&'a mut super::NativeReceivingEffect<crate::ValueError>)}}
 pub enum NativeReceivingEffectPoll<E>{Pending{work:u128},Complete(std::marker::PhantomData<E>)}
 pub struct NativeDecodeControl<'a>{pub stall:bool,_l:std::marker::PhantomData<&'a ()>}impl<'a> NativeDecodeControl<'a>{pub fn new()->Self{Self{stall:true,_l:std::marker::PhantomData}}pub fn receive_original_effect<P:OriginalEffectProducer<Output=crate::RetainedCloneStep>>(&mut self,d:RetirementDemand,w:u64,frame:&mut NativeReceivingEffect<P::Failure>,authority:&mut OriginalEffectAuthority<P>,invoke:impl FnOnce(&mut Self,&mut RetainedAllocationEffect<'_>,&mut OriginalEffectAuthority<P>,&mut Option<OriginalEffectAction<crate::RetainedCloneStep,P::Failure>>)->Result<bool,ValueError>)->Result<NativeReceivingEffectPoll<P::Failure>,ValueError>{if self.stall{self.stall=false;frame.request=Some((d,w));return Ok(NativeReceivingEffectPoll::Pending{work:0})}let(old,old_work)=frame.request.unwrap();assert_eq!((old.copy_bytes,old_work),(d.copy_bytes,w));let mut used=0;let mut e=crate::effect(&mut used,d,w,7);let mut action=None;assert!(invoke(self,&mut e,authority,&mut action)?);frame.request=None;self.stall=true;Ok(NativeReceivingEffectPoll::Complete(std::marker::PhantomData))}}
}
'''
route=old["route"];bridge=old["bridge"]
driver=bridge.parent/"selection-native.rs"
law=r'''
fn main(){use shared_route::{SharedCellSelection as Selection,SharedCellSelectionChoice as Choice};use native_decoding::{NativeDecodeControl,NativeReceivingEffectPoll};use driver::NativeSelectionDrive;
 let snapshot=XlsxSnapshot;let s=Ref{v:&snapshot,id:1};for kind in 0..4{let mutation=Mutation{address:XlsxCellAddress{kind}};let m=Ref{v:&mutation,id:2};let mut used=0;let mut selected=None;let d=Selection::receive_demand();Selection::receive(s,m,&mut selected,&mut effect(&mut used,d,1,7)).result.unwrap().unwrap();
 let mut drive=NativeSelectionDrive::test_new();let d=NativeSelectionDrive::authority_demand();assert!(drive.begin(&mut effect(&mut used,d,0,7)).result.unwrap().is_none());drive.begin(&mut effect(&mut used,d,1,7)).result.unwrap().unwrap();
 let mut control=NativeDecodeControl::new();for _ in 0..32{if selected.as_ref().unwrap().choice().is_some(){break}let poll=drive.advance(selected.as_mut().unwrap(),s,m,10,&mut control).unwrap();if let NativeReceivingEffectPoll::Pending{..}=poll{assert!(drive.pending());assert!(drive.pending_demand().is_some());let wrong=Ref{v:&mutation,id:99};assert!(drive.advance(selected.as_mut().unwrap(),s,wrong,10,&mut control).is_err());assert!(drive.pending());drive.advance(selected.as_mut().unwrap(),s,m,3,&mut control).unwrap();}}
 assert_eq!(selected.as_ref().unwrap().choice(),Some(match kind{0=>Choice::Other,1=>Choice::Shared,2=>Choice::Stale,_=>Choice::UnsupportedDepth}));let d=drive.close_demand().unwrap();assert!(drive.close(&mut effect(&mut used,d,1,8)).result.is_err());drive.close(&mut effect(&mut used,d,1,7)).result.unwrap();assert!(drive.terminal_is_empty());while let Some(owner)=selected.as_ref(){let(d,w)=owner.close_quote();Selection::close(&mut selected,&mut effect(&mut used,d,w,7)).result.unwrap();}}
}
'''
# The private constructor only seeds vacant metadata in this shaped law.
driver_source=driver.read_text().replace("impl NativeSelectionDrive{","impl NativeSelectionDrive{ pub fn test_new()->Self{Self{frame:NativeReceivingEffect::empty(),authority:None,issuer:None}}",1)
with tempfile.TemporaryDirectory(dir=here/"🗑️generated") as d:
 p=Path(d)/"law.rs";tmp=Path(d)/"driver.rs";tmp.write_text(driver_source)
 p.write_text(support+extra+f'\n#[path="{route}"] mod route;\n#[path="{bridge}"] mod shared_route;\n#[path="{tmp}"] mod driver;\n'+law)
 subprocess.run(["repo","tools","exec","--light","rustc","--","--edition=2021","-Awarnings",str(p),"-o",str(p.with_suffix(""))],check=True,timeout=600)
 subprocess.run([p.with_suffix("")],check=True,timeout=30)
print("Actual native selector driver preserves paused receipt and exact source choice")
