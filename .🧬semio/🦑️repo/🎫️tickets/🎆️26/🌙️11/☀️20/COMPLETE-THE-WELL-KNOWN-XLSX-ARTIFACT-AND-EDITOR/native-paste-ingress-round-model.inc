extern crate self as semio_framework_job;
extern crate self as semio_framework_value_native_owned;
extern crate self as semio_framework_value_native_receiver_protocol;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RetainedCloneGrant {
    maximum_items: usize, maximum_copy_bytes: usize, maximum_capacity_bytes: usize,
    maximum_release_bytes: usize, maximum_depth: usize,
}
pub enum RetainedWorkPoll<T, E> { Pending { work: u128 }, Complete(RetainedWorkOutcome<T, E>) }
pub mod native_decoding {
    use super::*;
    pub struct NativeDecodeControl<'a>(pub std::marker::PhantomData<&'a ()>);
    #[derive(Debug)]
    pub struct NativeReceivingFailure(pub ValueError);
    impl From<ValueError> for NativeReceivingFailure { fn from(value: ValueError) -> Self { Self(value) } }
}
pub mod action_packet { pub struct ActionPacketFailure(pub &'static str); }
extern crate self as semio_s_artifact_stdio_xlsx_base_native_packet;
pub struct NativeReceivingChild<E> {
    pending_live: bool, resident: bool, pub effect: Held,
    pub grant: Option<RetainedCloneGrant>, pub demand: Option<RetirementDemand>, pub work: Option<u64>,
    pub ceiling: Option<u64>, pub request: Option<(usize,u64)>, marker: std::marker::PhantomData<E>,
}
impl<E> Default for NativeReceivingChild<E> {
    fn default() -> Self {
        Self { pending_live: false,resident:false,effect:Held(false),grant:None,demand:None,work:None,
            ceiling:None,request:None,marker:std::marker::PhantomData }
    }
}
impl<E> NativeReceivingChild<E> {
    fn pending(&self) -> bool { self.pending_live }
    fn terminal_is_empty(&self) -> bool { !self.pending_live && !self.resident }
}
pub struct Held(bool);
impl Held { fn has_no_retained_custody(&self) -> bool { !self.0 } }
pub trait ArtifactApp {}
pub struct App;
impl ArtifactApp for App {}
pub mod retained_clone {
    pub struct OriginalEffectAuthority<T>(pub T);
    impl<T> OriginalEffectAuthority<T> {
        pub fn producer(&self) -> &T { &self.0 }
        pub fn has_pending_action(&self) -> bool { false }
    }
}
pub struct Request { pub source_binding: OriginalSourceBinding }
pub mod advance_producer {
    use super::*;
    pub struct AdvanceContext<'a,A:ArtifactApp> {
        pub request: &'a mut Request, pub decoder: (u8,u64), pub turn: u64,
        pub status: Option<()>, pub failure: Option<action_packet::ActionPacketFailure>,
        pub marker: std::marker::PhantomData<A>,
    }
    pub struct AdvanceProducer<A:ArtifactApp>(pub usize,pub std::marker::PhantomData<A>);
    impl<A:ArtifactApp> AdvanceProducer<A> {
        pub fn quote(&self) -> (RetirementDemand,u64,usize,usize,u64) {
            (RetirementDemand { copy_bytes:16,depth:1,..Default::default() },2,1,16,8)
        }
        pub fn check(&self,c:&AdvanceContext<'_,A>)->Result<(),ValueError> {
            if std::ptr::from_ref(&*c.request) as usize==self.0 { Ok(()) } else { Err(ValueError) }
        }
        pub fn admits(&self,grant:RetainedCloneGrant)->bool { grant.maximum_copy_bytes>=16 }
    }
}
use advance_producer::{AdvanceContext, AdvanceProducer};
use retained_clone::OriginalEffectAuthority;
type Authority<A> = OriginalEffectAuthority<AdvanceProducer<A>>;
type Child = NativeReceivingChild<ValueError>;
pub mod submit {
    use super::*;
    use native_decoding::{NativeDecodeControl,NativeReceivingFailure};
    pub fn receive<A:ArtifactApp>(
        _: &mut AdvanceContext<'_,A>, child:&mut Child, _: &mut Authority<A>, _: &mut NativeDecodeControl<'_>,
        grant:RetainedCloneGrant,body:usize, maximum:u64,
    )->RetainedWorkPoll<RetainedCloneStep,NativeReceivingFailure> {
        child.pending_live=true;
        child.effect.0=true;
        child.grant=Some(grant);
        child.demand=Some(RetirementDemand{copy_bytes:16,depth:1,..Default::default()});
        child.work=Some(2);child.request=Some((body,maximum));child.ceiling=Some(maximum);
        RetainedWorkPoll::Pending{work:2}
    }
}
pub mod recover {
    use super::*;
    pub enum AdvanceRecovery { SuccessResident(RetainedCloneProgress), FailureResident(RetainedCloneProgress) }
    pub fn recover<A:ArtifactApp>(_:&mut StepContext<'_>,c:&mut AdvanceContext<'_,A>,child:&mut Child,_:&mut Authority<A>)->Result<AdvanceRecovery,ValueError>{
        child.pending_live=false;child.resident=true;
        Ok(if c.failure.is_some(){AdvanceRecovery::FailureResident(Default::default())}else{AdvanceRecovery::SuccessResident(Default::default())})
    }
    pub fn can_resume<A:ArtifactApp>(cx:&StepContext<'_>,c:&AdvanceContext<'_,A>,child:&Child,_:&Authority<A>,proof:&success::AdvanceHandoff)->bool{
        child.terminal_is_empty()&&proof.matches_context(cx,c)
    }
}
#[derive(Clone,Copy)]
pub struct Plan;
impl Plan { fn quote(self)->(RetirementDemand,u64){(RetirementDemand{copy_bytes:16,depth:1,..Default::default()},1)} }
fn completed(child:&mut Child,e:&mut Effect)->RetainedWorkOutcome {
    let run=e.performed(1).unwrap();
    if run { *child=Default::default(); }
    let step=if run { RetainedCloneStep::Complete(Default::default()) } else { RetainedCloneStep::Progress(Default::default()) };
    RetainedWorkOutcome { result:Ok(step),work:u128::from(run) }
}
pub mod success {
    use super::*;
    pub type AdvanceSuccessPlan=Plan;
    #[derive(Default)] pub struct AdvanceSuccess;
    pub struct AdvanceHandoff;
    impl AdvanceHandoff { pub fn matches_context<A:ArtifactApp>(&self,cx:&StepContext<'_>,c:&AdvanceContext<'_,A>)->bool{c.request.source_binding.matches(cx)} }
    impl AdvanceSuccess {
        pub fn terminal_is_empty(&self)->bool{true}
        pub fn plan<A:ArtifactApp>(&self,c:&AdvanceContext<'_,A>,child:&Child,_:&Authority<A>,out:&Option<AdvanceHandoff>)->Result<Option<Plan>,ValueError>{
            Ok((c.failure.is_none()&&child.resident&&out.is_none()).then_some(Plan))
        }
        pub fn advance<A:ArtifactApp>(&mut self,_:Plan,_:&mut AdvanceContext<'_,A>,child:&mut Child,_:&Authority<A>,out:&mut Option<AdvanceHandoff>,e:&mut Effect)->RetainedWorkOutcome{
            let turn=completed(child,e);if turn.work==1{*out=Some(AdvanceHandoff);}turn
        }
    }
}
pub mod failure {
    use super::*;
    pub type AdvanceFailurePlan=Plan;
    #[derive(Default)] pub struct AdvanceFailure;
    pub struct AdvanceFailureHandoff(pub Option<action_packet::ActionPacketFailure>);
    impl AdvanceFailureHandoff {
        pub fn matches_context<A:ArtifactApp>(&self,cx:&StepContext<'_>,c:&AdvanceContext<'_,A>)->bool{c.request.source_binding.matches(cx)}
        pub fn take_demand()->RetirementDemand{Plan.quote().0}
        pub fn close_demand()->RetirementDemand{Plan.quote().0}
        pub fn take<A:ArtifactApp>(&mut self,_:&StepContext<'_>,_:&AdvanceContext<'_,A>,out:&mut Option<action_packet::ActionPacketFailure>,e:&mut Effect)->RetainedWorkOutcome{
            let turn=completed(&mut Child::default(),e);if turn.work==1{*out=self.0.take();}turn
        }
        pub fn close<A:ArtifactApp>(_:&StepContext<'_>,_:&AdvanceContext<'_,A>,out:&mut Option<Self>,e:&mut Effect)->RetainedWorkOutcome{
            if out.as_ref().is_some_and(|x|x.0.is_some()){return RetainedWorkOutcome{result:Err(ValueError),work:0};}
            let turn=completed(&mut Child::default(),e);if turn.work==1{*out=None;}turn
        }
    }
    impl AdvanceFailure {
        pub fn terminal_is_empty(&self)->bool{true}
        pub fn plan<A:ArtifactApp>(&self,c:&AdvanceContext<'_,A>,child:&Child,_:&Authority<A>,out:&Option<AdvanceFailureHandoff>)->Result<Option<Plan>,ValueError>{
            Ok((c.failure.is_some()&&child.resident&&out.is_none()).then_some(Plan))
        }
        pub fn advance<A:ArtifactApp>(&mut self,_:Plan,c:&mut AdvanceContext<'_,A>,child:&mut Child,_:&Authority<A>,out:&mut Option<AdvanceFailureHandoff>,e:&mut Effect)->RetainedWorkOutcome{
            let turn=completed(child,e);if turn.work==1{*out=Some(AdvanceFailureHandoff(c.failure.take()));}turn
        }
    }
}
#[path="round.rs"] mod round;
