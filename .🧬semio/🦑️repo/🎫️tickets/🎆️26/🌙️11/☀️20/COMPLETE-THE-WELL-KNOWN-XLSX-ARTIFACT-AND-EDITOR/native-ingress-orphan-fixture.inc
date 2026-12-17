extern crate self as semio_framework_job;
extern crate self as semio_framework_value;
extern crate self as semio_framework_value_native_owned;
extern crate self as semio_framework_value_native_receiver_protocol;
extern crate self as semio_plugin;
#[derive(Clone,Copy,Debug)]pub struct ValueError;
impl ValueError{fn invariant(_:&str)->Self{Self}}
pub type OriginalTurnFailure=ValueError;
#[derive(Clone,Copy,Default)]pub struct RetirementDemand{copy_bytes:usize,depth:usize}
#[derive(Clone,Copy,Default)]pub struct RetainedCloneProgress{copied_items:usize,copied_bytes:usize}
pub enum RetainedCloneStep{Progress(RetainedCloneProgress),Complete(RetainedCloneProgress)}
pub struct RetainedWorkOutcome{result:Result<RetainedCloneStep,ValueError>,work:u128}
pub struct RetainedAllocationEffect<'a>{work:u128,turn:u64,binding:u64,lifetime:std::marker::PhantomData<&'a ()>}
impl RetainedAllocationEffect<'_>{
    fn work_source_turn(&self)->Option<u64>{Some(self.turn)}
    fn performed_boundary(&self)->u128{self.work}
    fn performed_since(&self,start:u128)->Result<u128,ValueError>{Ok(self.work-start)}
    fn performed(&mut self,work:u64)->Result<bool,ValueError>{self.work+=u128::from(work);Ok(true)}
}
struct Parent;
impl Parent{fn validate_borrowed_context(self,_:&StepContext<'_>)->Result<(),ValueError>{Ok(())}}
pub struct StepContext<'a>{retiring:bool,copy:usize,turn:u64,binding:u64,work:u128,lifetime:std::marker::PhantomData<&'a ()>}
impl StepContext<'_>{
    fn original_source_parent(&self)->Result<Parent,ValueError>{Ok(Parent)}
    fn original_retirement_active(&self)->bool{self.retiring}
    fn original_source_turn_identity(&self)->Option<u64>{Some(self.turn)}
    fn native_receiving_identity(&self)->Option<u8>{Some(7)}
    fn retirement_should_yield(&self)->bool{false}
    fn fuel_remaining(&self)->u64{1}
    fn admit_work_step(&self,d:RetirementDemand)->Result<bool,ValueError>{Ok(self.copy>=d.copy_bytes)}
    fn retained_grant(&self){}
    fn with_original_source_effect<R>(&mut self,_:(),run:impl FnOnce((),&mut RetainedAllocationEffect<'_>)->R)->Result<Option<(R,u128)>,ValueError>{
        let mut effect=RetainedAllocationEffect{work:0,turn:self.turn,binding:self.binding,lifetime:std::marker::PhantomData};
        let result=run((),&mut effect);self.work+=effect.work;Ok(Some((result,effect.work)))
    }
}
pub fn receive_original_retained_work(_: &mut StepContext<'_>,turn:RetainedWorkOutcome)->Result<(),ValueError>{turn.result.map(|_| ())}
pub mod retained_clone{
    use super::*;
    pub struct OriginalEffectAuthority<T>(pub T);
    impl<T> OriginalEffectAuthority<T>{pub fn producer(&self)->&T{&self.0}pub fn has_pending_action(&self)->bool{false}}
    pub struct OriginalWorkBindingIdentity(u64);
    impl OriginalWorkBindingIdentity{
        pub fn from_effect(e:&RetainedAllocationEffect<'_>)->Self{Self(e.binding)}
        pub fn matches_effect(&self,e:&RetainedAllocationEffect<'_>)->bool{self.0==e.binding}
    }
    pub struct OriginalEffectReply<'a>(&'a mut Option<Result<RetainedCloneStep,ValueError>>);
    impl<'a> OriginalEffectReply<'a>{pub fn borrow(r:&'a mut Option<Result<RetainedCloneStep,ValueError>>)->Result<Self,ValueError>{Ok(Self(r))}}
    pub struct Complete;
    impl Drop for Complete{fn drop(&mut self){}}
    impl OriginalEffectReply<'_>{pub fn complete(self,v:Result<RetainedCloneStep,ValueError>)->Complete{*self.0=Some(v);Complete}}
}
pub mod native_decoding{
    pub struct NativeReceivingEffectOutcome<E>{pub payload:Box<u64>,pub independent:Box<u64>,pub result:Result<(),E>}
}
use native_decoding::NativeReceivingEffectOutcome as Outcome;
pub struct NativeReceivingChild<E>{
    pub effect: Effect<E>,pub demand:Option<RetirementDemand>,pub grant:Option<usize>,pub work:Option<u64>,
    pub ceiling:Option<u64>,pub request:Option<(usize,u64)>,pub tag:u8,
}
impl<E> NativeReceivingChild<E>{fn pending(&self)->bool{self.demand.is_some()||self.effect.0.is_some()}}
pub struct Effect<E>(Option<Outcome<E>>,bool);
impl<E> Effect<E>{
    fn transfer_ready(&self)->bool{self.0.is_some()}
    fn resident_success_identity(&self)->Result<(),ValueError>{if self.1{Ok(())}else{Err(ValueError)}}
    fn has_no_retained_custody(&self)->bool{self.0.is_none()}
    fn transfer_demand(&self)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{copy_bytes:16,depth:1})}
    fn transfer_into(&mut self,out:&mut Option<Outcome<E>>,e:&mut RetainedAllocationEffect<'_>,reply:retained_clone::OriginalEffectReply<'_>)->Result<retained_clone::Complete,ValueError>{
        if self.1||out.is_some(){return Err(ValueError)}
        e.performed(1)?;*out=self.0.take();
        Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default()))))
    }
}
pub trait ArtifactApp {}
pub struct App;
impl ArtifactApp for App {}
pub struct Binding;
impl Binding{fn matches(&self,_:&StepContext<'_>)->bool{true}}
pub struct Request{source_binding:Binding}
pub mod advance_producer{
    use super::*;
    pub struct AdvanceContext<'a,A>{pub request:&'a Request,pub decoder:u8,pub turn:u64,pub marker:std::marker::PhantomData<A>}
    pub struct AdvanceProducer<A>(pub std::marker::PhantomData<A>);
    impl<A> AdvanceProducer<A>{pub fn check(&self,_:&AdvanceContext<'_,A>)->Result<(),ValueError>{Ok(())}}
}
#[path="orphan-failure.rs"] mod orphan_failure;

#[test]
fn original_native_fault_moves_only_after_paid_frozen_metadata_clear() {
    let request=Request{source_binding:Binding};
    let context=advance_producer::AdvanceContext::<App>{request:&request,decoder:7,turn:3,marker:std::marker::PhantomData};
    let mut cx=StepContext{retiring:false,copy:usize::MAX,turn:3,binding:11,work:0,lifetime:std::marker::PhantomData};
    let authority=retained_clone::OriginalEffectAuthority(advance_producer::AdvanceProducer::<App>(std::marker::PhantomData));
    let payload=Box::new(8);
    let allocation=std::ptr::from_ref(payload.as_ref());
    let mut child=NativeReceivingChild{
        effect:Effect(Some(Outcome{payload,independent:Box::new(21),result:Err(ValueError)}),false),
        demand:Some(Default::default()),grant:Some(12),work:Some(1),ceiling:Some(8),request:Some((12,8)),tag:2,
    };
    let mut fault=orphan_failure::NativeFailureReturn::default();
    let mut out=None;
    assert!(fault.advance(&context,&mut child,&authority,&mut out,&mut cx).is_err());
    cx.retiring=true;
    assert!(fault.advance(&context,&mut child,&authority,&mut out,&mut cx).unwrap());
    cx.binding=12;
    assert!(fault.advance(&context,&mut child,&authority,&mut out,&mut cx).is_err());
    cx.binding=11;
    assert!(fault.advance(&context,&mut child,&authority,&mut out,&mut cx).unwrap());
    assert!(child.pending()&&out.is_none());
    cx.copy=fault.demand(&child).unwrap().unwrap().copy_bytes-1;
    assert!(!fault.advance(&context,&mut child,&authority,&mut out,&mut cx).unwrap());
    assert!(child.pending()&&out.is_none());
    cx.copy=usize::MAX;
    assert!(fault.advance(&context,&mut child,&authority,&mut out,&mut cx).unwrap());
    assert!(!child.pending()&&out.is_none());
    assert!(fault.advance(&context,&mut child,&authority,&mut out,&mut cx).unwrap());
    let out=out.unwrap();
    assert_eq!(std::ptr::from_ref(out.payload.as_ref()),allocation);
    assert_eq!(*out.independent,21);
    assert!(out.result.is_err()&&fault.terminal_is_empty());
    assert_eq!(cx.work,4);
}
