pub mod settle { pub enum BirthResult { Success, Failure } }
pub mod birth {
    use super::*;
    pub struct BirthContext<'a,A:ArtifactApp>{
        pub ingress:AdvanceContext<'a,A>,pub plan:&'a mut Option<plan::AdvancePlan<A>>,pub output:&'a mut Option<u8>,
    }
}
pub mod bootstrap_owner {
    use super::*;
    use birth::BirthContext;
    #[derive(Clone, Copy)] pub struct Settlement;
    impl Settlement { pub fn quote(self)->(RetirementDemand,u64){(Default::default(),1)} }
    pub enum BootstrapPhase { Admit, Receive, Settle(Settlement), Finish, Transfer, Handback, Retire }
    #[derive(Default)] pub struct BootstrapOwner<A:ArtifactApp>{pub phase:u8,marker:std::marker::PhantomData<A>}
    impl<A:ArtifactApp> Unpin for BootstrapOwner<A>{}
    fn move_phase<A:ArtifactApp>(mut this:Pin<&mut BootstrapOwner<A>>,next:u8,e:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{
        this.phase=next;e.performed(1).unwrap();
        RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(Default::default())),work:1}
    }
    impl<A:ArtifactApp> BootstrapOwner<A>{
        pub fn terminal_is_empty(self:Pin<&Self>)->bool{self.phase==0}
        pub fn phase(self:Pin<&Self>,_:&BirthContext<'_,A>)->Result<BootstrapPhase,ValueError>{
            Ok(match self.phase{0=>BootstrapPhase::Admit,1=>BootstrapPhase::Receive,2=>BootstrapPhase::Settle(Settlement),
                3=>BootstrapPhase::Finish,4=>BootstrapPhase::Transfer,5=>BootstrapPhase::Handback,6=>BootstrapPhase::Retire,_=>unreachable!()})
        }
        pub fn admit(mut self:Pin<&mut Self>,_:&BirthContext<'_,A>,_:&mut StepContext<'_>,_:&mut OriginalConstructionAdmission)->Result<bool,ValueError>{self.phase=1;Ok(true)}
        pub fn receiving_body(self:Pin<&Self>)->Result<usize,ValueError>{Ok(12)}
        pub fn settle(self:Pin<&mut Self>,_:Settlement,_:&BirthContext<'_,A>,e:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{move_phase(self,3,e)}
        pub fn finish_demand()->RetirementDemand{Default::default()}
        pub fn finish(self:Pin<&mut Self>,_:&BirthContext<'_,A>,e:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{move_phase(self,4,e)}
        pub fn transfer_demand()->Result<RetirementDemand,ValueError>{Ok(Default::default())}
        pub fn transfer(self:Pin<&mut Self>,_:&BirthContext<'_,A>,e:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
            let turn=move_phase(self,5,e);RetainedWorkOutcome{result:turn.result.map(|_|Some(Default::default())),work:turn.work}
        }
        pub fn outcome_demand()->RetirementDemand{Default::default()}
        pub fn take_outcome(self:Pin<&mut Self>,_:&BirthContext<'_,A>,out:&mut Option<settle::BirthResult>,_:&mut Option<native_decoding::NativeReceivingEffectOutcome<ValueError>>,e:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{
            *out=Some(settle::BirthResult::Success);move_phase(self,6,e)
        }
        pub fn retirement_demand()->RetirementDemand{Default::default()}
        pub fn retire(self:Pin<&mut Self>,_:&BirthContext<'_,A>,e:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome{move_phase(self,0,e)}
    }
}
pub mod decoder_scope {
    use super::*;
    pub struct NativePasteDecoderReceipt { pub source_refusal:Option<ValueError>,pub call:Result<Result<(),ValueError>,ValueError> }
    impl retained_clone::retirement::RetireOwned for NativePasteDecoderReceipt{}
    pub fn receive_bootstrap<A:ArtifactApp>(mut boot:Pin<&mut bootstrap_owner::BootstrapOwner<A>>,c:&mut birth::BirthContext<'_,A>,body:usize,max:u64,out:&mut Option<NativePasteDecoderReceipt>,_:&mut StepContext<'_>)->Result<bool,ValueError>{
        assert_eq!((body,max),(12,1)); *c.plan=None; *c.output=Some(1); boot.phase=2;
        *out=Some(NativePasteDecoderReceipt{source_refusal:None,call:Ok(Ok(()))}); Ok(true)
    }
    pub fn receive_packet<A:ArtifactApp>(round:&mut round::AdvanceRound<A>,c:&mut AdvanceContext<'_,A>,out:&mut Option<NativePasteDecoderReceipt>,_:&mut StepContext<'_>)->Result<bool,ValueError>{
        if matches!(c.request.mode,Mode::Decoder){
            *out=Some(NativePasteDecoderReceipt{source_refusal:Some(ValueError),call:Ok(Err(ValueError))});
        }else{
            *c.packet=Some(action_packet::ActionPacket);round.settling=true;
            *out=Some(NativePasteDecoderReceipt{source_refusal:None,call:Ok(Ok(()))});
        }
        Ok(true)
    }
}
#[path="ingress-owner.rs"] mod ingress_owner;

#[test]
fn one_owner_joins_bootstrap_packet_and_original_terminal_outcomes() {
    use ingress_owner::{NativeIngressStep as S,NativePasteIngress as Ingress};
    for (mode,desired) in [(Mode::Normal,S::NativeReady),(Mode::Typed,S::PacketFailure),(Mode::Decoder,S::DecoderFailure)] {
        let mut ingress=std::pin::pin!(Ingress::<App>::default());
        let mut request=ArtifactReservedToolJobRequest{tool_id:"paste",source_binding:Binding,mode,marker:std::marker::PhantomData};
        let mut cx=StepContext{retiring:false,cancelled:false,units:8,work:0,lifetime:std::marker::PhantomData};
        let mut seen=S::Pending;
        for _ in 0..24 {
            seen=ingress.as_mut().advance(&mut request,2,&mut cx).unwrap();
            if seen!=S::Pending{break}
        }
        assert_eq!(seen,desired);
        if matches!(mode,Mode::Normal){
            ingress.as_mut().with_ready_packet(&mut request,2,&mut cx,|_,context,_|{
                assert!(context.packet.is_some());Ok(())
            }).unwrap();
        }
        if matches!(mode,Mode::Decoder){
            let receipt=ingress.as_ref().decoder_receipt().unwrap();
            assert!(receipt.source_refusal.is_some());
            assert!(matches!(receipt.call,Ok(Err(_))));
            assert!(ingress.as_mut().close_decoder_receipt(&request,&mut cx).is_err());
            cx.retiring=true;
            ingress.as_ref().decoder_close_demand(1024).unwrap();
            ingress.as_mut().close_decoder_receipt(&request,&mut cx).unwrap();
            assert!(ingress.as_ref().decoder_receipt().is_none());

        }
    }
}
