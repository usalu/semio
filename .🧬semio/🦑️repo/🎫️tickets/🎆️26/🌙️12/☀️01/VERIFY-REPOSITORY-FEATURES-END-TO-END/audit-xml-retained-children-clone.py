"""🧪 Compile and check the live XML child-vector clone owner's source admission."""
import ast
from pathlib import Path
import shutil
import subprocess
import tempfile

ticket=Path(__file__).parent
source=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🧬️schema/🔺️diff/retained-children-clone.rs').resolve()
tree=ast.parse((ticket/'audit-xml-retained-added.py').read_text())
header=next(ast.literal_eval(n.value) for n in tree.body if isinstance(n,ast.Assign) and any(isinstance(t,ast.Name) and t.id=='header' for t in n.targets))
header=header.replace('#[derive(Clone,Debug,PartialEq)]pub struct XmlNode{value:u32}','#[derive(Clone,Debug,PartialEq)]pub enum XmlNode{Element{children:Vec<XmlNode>},Text}')
header=header.replace('#[derive(Clone,Copy,Default)]pub struct RetainedCloneStep;', '#[derive(Clone,Copy)]pub enum RetainedCloneStep{Progress(RetainedCloneProgress),Complete(RetainedCloneProgress)}impl Default for RetainedCloneStep{fn default()->Self{Self::Progress(Default::default())}}')
header=header.replace('fn grant(&self)->RetainedCloneGrant{self.grant}','fn work_source_turn(&self)->Option<retained_clone::Turn>{Some(retained_clone::Turn)}fn grant(&self)->RetainedCloneGrant{self.grant}')
header=header.replace(' pub use super::{RetainedCloneGrant,RetainedCloneStep};','''
 pub use super::{RetainedCloneGrant,RetainedCloneStep};
 #[derive(Clone,Copy,PartialEq,Eq)]pub struct OriginalSourceTurnIssuerIdentity;pub struct Turn;impl Turn{pub fn issuer(self)->OriginalSourceTurnIssuerIdentity{OriginalSourceTurnIssuerIdentity}}
 #[derive(Clone,Copy)]pub struct OriginalSourceTurnIdentity;impl OriginalSourceTurnIdentity{pub fn issuer(self)->OriginalSourceTurnIssuerIdentity{OriginalSourceTurnIssuerIdentity}}
 pub trait OriginalEffectProducer{type Output;type Failure;type Context<'a,'b> where 'b:'a;fn validate_context<'a,'b>(&self,c:&Self::Context<'a,'b>)->Result<(),ValueError> where 'b:'a;fn source_turn<'a,'b>(&self,c:&Self::Context<'a,'b>)->Option<OriginalSourceTurnIdentity> where 'b:'a;fn receive<'r,'a,'b>(&mut self,c:&mut Self::Context<'a,'b>,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError> where 'b:'a;fn recover<'r,'a,'b>(&mut self,c:&mut Self::Context<'a,'b>,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'r,Self::Output,Self::Failure>)->Result<OriginalEffectReplyComplete<'r,Self::Output,Self::Failure>,ValueError> where 'b:'a;}
 pub struct OriginalConstructionCompletion{pub accepted:bool}pub struct OriginalConstructionLoan<'a>{pub p:PhantomData<&'a()>}pub struct OriginalWorkBorrow<'a>{pub p:PhantomData<&'a()>}pub struct OriginalWorkActionProof{pub finished:bool}
 pub struct OriginalEffectAction<T,E>{pub p:PhantomData<(T,E)>}pub struct SuccessProof;
 pub struct OriginalEffectAuthority<P>{pub p:PhantomData<P>}
 impl<P:OriginalEffectProducer> OriginalEffectAuthority<P>{
  pub fn finish_success_demand<F>()->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{copy_bytes:1,depth:1})}
  pub fn success_proof<'a,'b>(&self,_:&P::Context<'a,'b>,_:&OriginalEffectAction<P::Output,P::Failure>,_:&OriginalConstructionLoan<'_>,c:&OriginalConstructionCompletion,_:&OriginalWorkBorrow<'_>,w:&OriginalWorkActionProof)->Result<SuccessProof,ValueError> where 'b:'a{if c.accepted&&w.finished{Ok(SuccessProof)}else{Err(ValueError)}}
  pub fn finish_success_into<'r,'a,'b,F>(&mut self,_:&P::Context<'a,'b>,a:&mut Option<OriginalEffectAction<P::Output,P::Failure>>,_:&SuccessProof,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'r,RetainedCloneStep,F>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,F>,ValueError> where 'b:'a{assert!(e.performed(1)?);*a=None;Ok(r.complete(Ok(RetainedCloneStep::Complete(Default::default()))))}
 }
 pub struct RetainedOwnedProjectionAdmission<T>{pub value:Option<*const T>,pub id:(u64,usize,usize,usize)}
 impl<T> RetainedOwnedProjectionAdmission<T>{pub fn borrow(&self)->Result<RetainedCloneRef<'_,T>,ValueError>{Ok(RetainedCloneRef{value:unsafe{&*self.value.ok_or(ValueError)?},identity:self.id})}pub fn terminal_is_empty(&self)->bool{self.value.is_none()}}
 pub struct RetainedCloneClose;impl RetainedCloneClose{pub fn begin_granted<T>(&mut self,_:&mut Option<T>,_:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneStep>>{RetainedWorkOutcome{result:Ok(None),work:0}}}
''')
header=header.replace(' pub struct RetainedCloneClose;',''' pub trait RetainedCloneCursor<T>{}
 pub struct RetainedFieldCursor<T>{_p:PhantomData<T>}
 impl<T> Default for RetainedFieldCursor<T>{fn default()->Self{Self{_p:PhantomData}}}
 impl<T> RetainedFieldCursor<T>{
  pub fn embedded_birth_work()->Result<u64,ValueError>{Ok(7)}
  pub fn advance_selection(&self,_:RetainedCloneRef<'_,T>,_:usize,_:u64)->Result<RetainedCloneSelection,ValueError>{Err(ValueError)}
  pub fn advance_into<'r>(&mut self,_:RetainedCloneRef<'_,T>,_:usize,_:u64,_:&mut RetainedAllocationEffect<'_>,_:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{Err(ValueError)}
  pub fn recover_advance_into<'r>(&mut self,s:RetainedCloneRef<'_,T>,b:usize,w:u64,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{self.advance_into(s,b,w,e,r)}
  pub fn output_ready(&self)->bool{false}
  pub fn take_demand(&self)->Result<RetirementDemand,ValueError>{Err(ValueError)}
  pub fn take_work_demand(&self)->Result<u64,ValueError>{Err(ValueError)}
  pub fn take<'r>(&mut self,_:&mut Option<T>,_:&mut RetainedAllocationEffect<'_>,_:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{Err(ValueError)}
  pub fn recover_take<'r>(&mut self,o:&mut Option<T>,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>{self.take(o,e,r)}
  pub fn begin_close_demand(&self)->Result<RetirementDemand,ValueError>{Err(ValueError)}
  pub fn begin_close_work_demand(&self)->Result<u64,ValueError>{Err(ValueError)}
  pub fn begin_close_into<'r>(&mut self,_:&mut RetainedAllocationEffect<'_>,_:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{Err(ValueError)}
  pub fn recover_begin_close_into<'r>(&mut self,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{self.begin_close_into(e,r)}
  pub fn close_bound_demands(&self,_:RetainedCloneRef<'_,T>,_:usize)->Result<RetirementDemand,ValueError>{Err(ValueError)}
  pub fn close_bound_work_demand(&self,_:RetainedCloneRef<'_,T>,_:usize)->Result<u64,ValueError>{Err(ValueError)}
  pub fn close_bound_into<'r>(&mut self,_:RetainedCloneRef<'_,T>,_:usize,_:&mut RetainedAllocationEffect<'_>,_:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{Err(ValueError)}
  pub fn recover_close_bound_into<'r>(&mut self,s:RetainedCloneRef<'_,T>,b:usize,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{self.close_bound_into(s,b,e,r)}
  pub fn requires_original_birth(&self)->bool{false}
  pub fn close_original_birth_step(&mut self,_:&mut OriginalRetirementCloseLoan<'_>,_:RetainedCloneGrant)->OriginalRetirementPoll{OriginalRetirementPoll}
  pub fn requires_original_control(&self)->bool{false}
  pub fn close_demands(&self,_:usize)->Result<RetirementDemand,ValueError>{Err(ValueError)}
  pub fn close_work_demand(&self,_:usize)->Result<u64,ValueError>{Err(ValueError)}
  pub fn close_original_into<'r>(&mut self,_:&mut OriginalRetirementCloseLoan<'_>,_:usize,_:&mut RetainedAllocationEffect<'_>,_:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{Err(ValueError)}
  pub fn recover_close_original_into<'r>(&mut self,o:&mut OriginalRetirementCloseLoan<'_>,b:usize,e:&mut RetainedAllocationEffect<'_>,r:OriginalEffectReply<'r,RetainedCloneStep,OriginalRetirementFailure>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,OriginalRetirementFailure>,ValueError>{self.close_original_into(o,b,e,r)}
  pub fn terminal_is_empty(&self)->bool{true}
 }
 pub struct RetainedCloneClose;''',1)
header=header.replace('pub struct OriginalEffectReplyComplete', '''impl<'a,T,E> OriginalEffectReply<'a,T,E>{pub fn new()->Self{Self{_p:PhantomData}}pub fn complete(self,_:Result<T,E>)->OriginalEffectReplyComplete<'a,T,E>{OriginalEffectReplyComplete{_p:PhantomData}}}
 pub struct OriginalEffectReplyComplete''')
law=r'''
#[path = "PROJECTION"] mod live;
fn main(){use retained_clone::*;use live::RetainedXmlChildrenClone as Owner;
 let parent=XmlNode::Element{children:vec![XmlNode::Text]};let source=RetainedCloneRef{value:&parent,identity:(7,0,&parent as *const _ as usize,0)};
 let XmlNode::Element{children}=source.get() else{panic!()};let id=(7,source.identity.2,children as *const _ as usize,0);let mut alias=Some(RetainedOwnedProjectionAdmission{value:Some(children as *const _),id});let mut owner=None;
 let mut denied=effect(Owner::birth_demand().copy_bytes,Owner::birth_work().unwrap()-1);assert!(Owner::receive(source,&mut alias,&mut owner,&mut denied).result.unwrap().is_none());assert!(alias.is_some());
 let wrong=RetainedCloneRef{value:&parent,identity:(8,0,&parent as *const _ as usize,0)};let mut paid=effect(Owner::birth_demand().copy_bytes,Owner::birth_work().unwrap());assert!(Owner::receive(wrong,&mut alias,&mut owner,&mut paid).result.is_err());assert!(alias.is_some());assert_eq!(paid.work,1);
 let mut paid=effect(Owner::birth_demand().copy_bytes,Owner::birth_work().unwrap());assert!(Owner::receive(source,&mut alias,&mut owner,&mut paid).result.unwrap().is_some());assert!(alias.is_none());assert_eq!(paid.work,Owner::birth_work().unwrap() as u128);
 let mut producer=Some(live::RetainedXmlCaptureProducer::new(owner.take().unwrap()));let context=live::RetainedXmlCaptureContext{parent:source,turn:OriginalSourceTurnIdentity};assert!(producer.as_ref().unwrap().validate_context(&context).is_ok());let foreign=live::RetainedXmlCaptureContext{parent:wrong,turn:OriginalSourceTurnIdentity};assert!(producer.as_ref().unwrap().validate_context(&foreign).is_err());
 let mut authority=OriginalEffectAuthority::<live::RetainedXmlCaptureProducer>{p:PhantomData};let mut action=Some(OriginalEffectAction{p:PhantomData});let copied=Some(RetainedCloneStep::Complete(Default::default()));let loan=OriginalConstructionLoan{p:PhantomData};let work=OriginalWorkBorrow{p:PhantomData};let proof=OriginalWorkActionProof{finished:true};let denied=OriginalConstructionCompletion{accepted:false};let accepted=OriginalConstructionCompletion{accepted:true};let d=live::RetainedXmlCaptureProducer::finish_accepted_demand().unwrap();
 let mut paid=effect(d.copy_bytes,2);assert!(live::RetainedXmlCaptureProducer::finish_accepted_into(&mut authority,&context,&mut action,&copied,&loan,&denied,&work,&proof,&mut paid,OriginalEffectReply::new()).is_err());assert!(action.is_some());
 let mut paid=effect(d.copy_bytes,2);drop(live::RetainedXmlCaptureProducer::finish_accepted_into(&mut authority,&context,&mut action,&copied,&loan,&accepted,&work,&proof,&mut paid,OriginalEffectReply::new()).unwrap());assert!(action.is_none());
 let mut paid=effect(live::RetainedXmlCaptureProducer::handback_demand().copy_bytes,2);assert!(live::RetainedXmlCaptureProducer::handback(&mut producer,source,&mut owner,&mut paid).result.unwrap().is_some());
 let owner_ref=owner.as_mut().unwrap();assert!(owner_ref.source_retirement().is_some());owner_ref.source_retirement().unwrap().value=None;assert!(owner_ref.terminal_is_empty());let mut denied=effect(Owner::release_demand().copy_bytes,0);assert!(Owner::release(&mut owner,&mut denied).result.unwrap().is_none());let mut paid=effect(Owner::release_demand().copy_bytes,1);assert!(Owner::release(&mut owner,&mut paid).result.unwrap().is_some());assert!(owner.is_none());
 println!("live XML vector clone owner admitted only the original projected field under shaped contracts");
}
'''.replace('PROJECTION',str(source))
with tempfile.TemporaryDirectory(dir=ticket/'🗑️generated') as d:
    d=Path(d);src=d/'law.rs';src.write_text(header+law)
    subprocess.run([shutil.which('rustc'),'--edition=2021','-A','warnings',str(src),'-o',str(d/'law')],check=True,timeout=30)
    subprocess.run([str(d/'law')],check=True,timeout=10)
