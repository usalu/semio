//! 🧪️ Funded retirement turns shared by Pack fixtures.
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneGrant,RetainedCloneStep,ValueError};
use semio_framework_value::retained_clone::{OriginalSourceTurnIdentity,OriginalWork,OriginalWorkAuthority,OriginalWorkPartialCheck,OriginalWorkPartialCheckComplete,OriginalWorkQuote,OriginalWorkQuoteComplete,OriginalWorkRecipient,OriginalWorkSink,OriginalEffectAuthority,OriginalEffectProducer,OriginalEffectReply,OriginalEffectReplyComplete};

struct Recipient;
impl OriginalWorkRecipient for Recipient {
    type Context<'turn,'source>=() where 'source:'turn;
    fn validate_context<'turn,'source>(&self,_:&())->Result<(),ValueError> where 'source:'turn {Ok(())}
    fn source_turn<'turn,'source>(&self,_:&())->Option<OriginalSourceTurnIdentity> where 'source:'turn {None}
    fn admits<'reply,'turn,'source>(&mut self,_:&mut (),quote:OriginalWorkQuote<'reply>,_:u64,_:u64)->OriginalWorkQuoteComplete<'reply> where 'source:'turn {quote.complete(Ok(true))}
    fn settle_partial<'reply,'turn,'source>(&mut self,_:&mut (),check:OriginalWorkPartialCheck<'reply>)->OriginalWorkPartialCheckComplete<'reply> where 'source:'turn {check.complete(Ok(()))}
    fn recover_partial<'reply,'turn,'source>(&mut self,_:&mut (),check:OriginalWorkPartialCheck<'reply>)->OriginalWorkPartialCheckComplete<'reply> where 'source:'turn {check.pending()}
}
struct Invoked<F,R>{operation:Option<F>,output:Option<R>}
impl<F:FnOnce(&mut RetainedAllocationEffect<'_>)->R,R> OriginalEffectProducer for Invoked<F,R>{
    type Output=RetainedCloneStep;type Failure=ValueError;type Context<'a,'b>=() where 'b:'a;
    fn validate_context<'a,'b>(&self,_:&())->Result<(),ValueError> where 'b:'a {Ok(())}
    fn source_turn<'a,'b>(&self,_:&())->Option<OriginalSourceTurnIdentity> where 'b:'a {None}
    fn receive<'r,'a,'b>(&mut self,_:&mut (),effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError> where 'b:'a {
        self.output=Some((self.operation.take().ok_or_else(||ValueError::invariant("fixture turn is absent"))?)(effect));
        Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default()))))
    }
    fn recover<'r,'a,'b>(&mut self,_:&mut (),_:&mut RetainedAllocationEffect<'_>,_:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError> where 'b:'a {Err(ValueError::invariant("fixture turn has no recovery callback"))}
}

/// ♻️ Drives one quoted retirement step through an actual work receipt and producer.
pub(crate) fn step<T:semio_framework_value::retirement::RetireOwned>(owner:&mut semio_framework_value::retirement::controlled::ControlledRetirement<T>,grant:RetainedCloneGrant)->RetainedCloneStep{
    let maximum=owner.next_computational_work(grant.maximum_copy_bytes).unwrap();
    let mut authority=OriginalWorkAuthority::new(Recipient);let mut actual=None;
    let poll=authority.with_loan(&mut (),|loan|{
        let mut loan=loan.reborrow();let mut work=OriginalWork::empty();work.recipient=Some(&mut loan);
        let(mut action,mut proof,mut receipt)=(None,None,None);
        assert_eq!(work.prepare_for_action(maximum,&mut action).unwrap(),Some(true));
        work.issue_performed_for_action(action,&mut receipt).unwrap();
        let poll={
            let mut effect=RetainedAllocationEffect::new(grant,maximum,&mut actual,receipt.as_mut().unwrap());
            let mut producer=OriginalEffectAuthority::new(Invoked{operation:Some(|effect:&mut RetainedAllocationEffect<'_>|owner.step(grant.maximum_copy_bytes,effect)),output:None});
            let mut invoked=None;assert!(producer.drive(&mut (),&mut effect,&mut invoked).unwrap());
            let mut answer=None;invoked.as_mut().unwrap().transfer_reply(&mut answer).unwrap();producer.finish(&mut invoked).unwrap();
            answer.unwrap().unwrap();producer.into_producer().ok().unwrap().output.take().unwrap()
        };
        let performed=OriginalWorkSink::observed_work(receipt.as_ref().unwrap());work.claim_performed_for_action(action,&mut receipt).unwrap();
        if performed==0{work.cancel_for_action(&mut action).unwrap();}else{
            let mut partial=None;assert!(work.settle_partial_for_action_into(action,&mut partial).unwrap());
            let partial=partial.take().unwrap();assert_eq!(partial.total(),performed);assert!(partial.source_refusal().is_none());
            assert!(work.commit_for_action(performed,action,&mut proof).unwrap());work.finish_for_action(&mut proof,&mut action).unwrap();
        }
        poll
    }).unwrap();
    assert!(!authority.has_live_actions());
    let semio_framework_value::RetainedWorkPoll::Complete(turn)=poll else {panic!("fixture retirement remained pending")};
    turn.result.unwrap_or_else(|error|panic!("fixture retirement failed: {error:?}"))
}
