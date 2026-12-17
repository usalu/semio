extern crate self as semio_framework_job;
extern crate self as semio_framework_value;
extern crate self as semio_framework_value_native_owned;
extern crate self as semio_s_artifact_stdio_xlsx_base_native_packet;
extern crate self as semio_plugin;
use std::pin::Pin;

#[derive(Debug)]
pub struct ValueError;
impl ValueError { fn invariant(_: &str) -> Self { Self } }
pub type OriginalTurnFailure=ValueError;
#[derive(Clone,Copy,Default)]
pub struct RetirementDemand { copy_bytes:usize, depth:usize }
#[derive(Clone,Copy,Default)]
pub struct RetainedCloneProgress { copied_items:usize, copied_bytes:usize }
pub enum RetainedCloneStep { Progress(RetainedCloneProgress), Complete(RetainedCloneProgress) }
pub struct RetainedWorkOutcome<T=RetainedCloneStep,E=ValueError> { result:Result<T,E>, work:u128 }
pub enum RetainedWorkPoll<T,E> { Complete(RetainedWorkOutcome<T,E>) }
pub enum InteractiveJobCloseStep { Complete }
#[derive(Default)] pub struct OriginalConstructionAdmission;
pub struct RetainedAllocationEffect<'a> { work:u128, lifetime:std::marker::PhantomData<&'a ()> }
impl RetainedAllocationEffect<'_> {
    fn performed_boundary(&self)->u128 { self.work }
    fn performed_since(&self,start:u128)->Result<u128,ValueError>{Ok(self.work-start)}
    fn performed(&mut self, work:u64)->Result<bool,ValueError>{self.work+=u128::from(work);Ok(true)}
}
pub fn receive_original_retained_work(_: &mut StepContext<'_>,turn:RetainedWorkOutcome)->Result<(),ValueError>{turn.result.map(|_|())}
pub fn close_original_effect_step(cx:&mut StepContext<'_>,_:RetirementDemand,run:impl FnOnce(&mut RetainedAllocationEffect<'_>)->RetainedWorkPoll<RetainedCloneStep,ValueError>)->Result<InteractiveJobCloseStep,ValueError>{
    assert!(cx.retiring);
    let mut effect=RetainedAllocationEffect{work:0,lifetime:std::marker::PhantomData};
    let RetainedWorkPoll::Complete(turn)=run(&mut effect);
    turn.result.map(|_|InteractiveJobCloseStep::Complete)
}
struct Parent;
impl Parent { fn validate_borrowed_context(self,_:&StepContext<'_>)->Result<(),ValueError>{Ok(())} }
pub struct StepContext<'a>{retiring:bool,cancelled:bool,units:u64,work:u128,lifetime:std::marker::PhantomData<&'a ()>}
struct Grant { maximum_copy_bytes:usize }
impl StepContext<'_> {
    fn original_source_parent(&self)->Result<Parent,ValueError>{Ok(Parent)}
    fn native_receiving_identity(&self)->Option<(u8,u64)>{Some((3,7))}
    fn original_source_turn_identity(&self)->Option<u64>{Some(11)}
    fn is_cancelled(&self)->bool{self.cancelled}
    fn original_retirement_active(&self)->bool{self.retiring}
    fn retirement_should_yield(&self)->bool{false}
    fn should_yield(&self)->bool{false}
    fn fuel_remaining(&self)->u64{self.units}
    fn admit_work_step(&self,_:RetirementDemand)->Result<bool,ValueError>{Ok(true)}
    fn retained_grant(&self)->Grant{Grant{maximum_copy_bytes:1024}}
    fn native_receiving_preview(&self)->(Grant,u64){(self.retained_grant(),self.units)}
    fn with_original_source_effect<R>(&mut self,_:Grant,f:impl FnOnce(&mut Self,&mut RetainedAllocationEffect<'_>)->R)->Result<Option<(R,u128)>,ValueError>{
        let mut effect=RetainedAllocationEffect{work:0,lifetime:std::marker::PhantomData};
        let result=f(self,&mut effect);self.work+=effect.work;Ok(Some((result,effect.work)))
    }
    fn with_original_retirement<R>(&mut self,f:impl FnOnce(&mut Self)->Result<R,ValueError>)->Result<R,ValueError>{
        let old=std::mem::replace(&mut self.retiring,true);let r=f(self);self.retiring=old;r
    }
}
pub mod retained_clone {
    use super::*;
    pub mod retirement { pub trait RetireOwned {} }
    #[derive(Default)]pub struct RetainedCloneClose;
    impl RetainedCloneClose {
        pub fn is_empty(&self)->bool{true}
        pub fn next_owner_demands<T>(&self,_:bool,_:&Option<T>,_:usize)->Result<RetirementDemand,ValueError>{Ok(Default::default())}
        pub fn begin_granted<T:retirement::RetireOwned>(&mut self,out:&mut Option<T>,_:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneStep>>{
            *out=None;RetainedWorkOutcome{result:Ok(Some(RetainedCloneStep::Complete(Default::default()))),work:0}
        }
        pub fn step_granted(&mut self,_:usize,_:&mut RetainedAllocationEffect<'_>)->RetainedWorkPoll<RetainedCloneStep,ValueError>{unreachable!()}
    }
}
pub mod native_decoding { pub struct NativeReceivingEffectOutcome<E>(pub E); }
pub trait ArtifactApp {}
pub struct App;
impl ArtifactApp for App {}
pub struct Binding;
impl Binding { fn matches(&self,_:&StepContext<'_>)->bool{true} }
pub struct ArtifactReservedToolJobRequest<A:ArtifactApp>{tool_id:&'static str,source_binding:Binding,mode:Mode,marker:std::marker::PhantomData<A>}
#[derive(Clone,Copy)]pub enum Mode{Normal,Typed,Decoder}
pub mod action_source { pub struct OwnedArgumentSource; }
pub mod action_packet {
    #[derive(Clone,Copy,PartialEq,Eq)]pub enum ActionPacketStatus { Pending, Text, NativeReady }
    pub struct ActionPacket;
    pub struct ActionPacketFailure;
}
pub mod advance_producer {
    use super::*;
    pub struct AdvanceContext<'a,A:ArtifactApp>{
        pub request:&'a mut ArtifactReservedToolJobRequest<A>,pub source:&'a mut Option<action_source::OwnedArgumentSource>,
        pub packet:&'a mut Option<action_packet::ActionPacket>,pub status:&'a mut Option<action_packet::ActionPacketStatus>,
        pub failure:&'a mut Option<action_packet::ActionPacketFailure>,pub depth:usize,pub turn:u64,pub decoder:(u8,u64),
    }
}
use advance_producer::AdvanceContext;
pub mod plan {
    use super::*;
    pub struct AdvancePlan<A>(pub std::marker::PhantomData<A>);
    impl<A:ArtifactApp> AdvancePlan<A>{
        pub fn prepare(_:&AdvanceContext<'_,A>,_:&StepContext<'_>,_:usize,_:u64)->Result<Option<Self>,ValueError>{Ok(Some(Self(std::marker::PhantomData)))}
    }
}
pub mod success {
    use super::*;
    pub struct AdvanceHandoff(pub action_packet::ActionPacketStatus);
    impl AdvanceHandoff {
        pub fn status(&self)->Option<action_packet::ActionPacketStatus>{Some(self.0)}
        pub fn matches_context<A:ArtifactApp>(&self,_:&StepContext<'_>,_:&AdvanceContext<'_,A>)->bool{true}
    }
}
pub mod round {
    use super::*;
    pub struct AdvanceRound<A:ArtifactApp>{pub authority:Option<u8>,pub accepted:Option<success::AdvanceHandoff>,pub refused:bool,pub settling:bool,marker:std::marker::PhantomData<A>}
    impl<A:ArtifactApp> Default for AdvanceRound<A>{fn default()->Self{Self{authority:None,accepted:None,refused:false,settling:false,marker:std::marker::PhantomData}}}
    impl<A:ArtifactApp> AdvanceRound<A>{
        pub fn bootstrap_output(&mut self)->Result<&mut Option<u8>,ValueError>{Ok(&mut self.authority)}
        pub fn authority_is_resident(&self)->bool{self.authority.is_some()}
        pub fn refused(&self)->Option<&()>{self.refused.then_some(&())}
        pub fn accepted(&self)->Option<&success::AdvanceHandoff>{self.accepted.as_ref()}
        pub fn accepted_slot(&mut self)->Result<&mut Option<success::AdvanceHandoff>,ValueError>{Ok(&mut self.accepted)}
        pub fn release_authority(&mut self,_:&AdvanceContext<'_,A>,_:&mut StepContext<'_>)->Result<bool,ValueError>{self.authority=None;Ok(true)}
        pub fn settlement_demand(&self,_:&AdvanceContext<'_,A>)->Result<Option<(RetirementDemand,u64)>,ValueError>{Ok(self.settling.then_some((Default::default(),1)))}
        pub fn settle(&mut self,c:&mut AdvanceContext<'_,A>,_:&mut StepContext<'_>)->Result<bool,ValueError>{
            self.settling=false;
            if matches!(c.request.mode,Mode::Typed){self.refused=true;}else{
                self.accepted=Some(success::AdvanceHandoff(action_packet::ActionPacketStatus::NativeReady));
            }
            Ok(true)
        }
    }
}
