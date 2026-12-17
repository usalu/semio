//! 🧪️ Exact staged plain-page cursor under the original retained wallet.
use retirement_candidate::{RetireOwned,RetainedCloneGrant,RetainedWorkPoll};
use retirement_candidate::retirement::{PagedListRetirement,controlled::ControlledRetirement};
use semio_framework_value_paged_list::list::PagedList;
use semio_framework_value_testing_effect_bank::{EffectBank,Wallet};
use semio_framework_value_testing_allocator::observe_retirement_allocations as observed;

use retirement_candidate::{OriginalEffectAuthority,OriginalEffectProducer,OriginalEffectReply,OriginalEffectReplyComplete,OriginalSourceTurnIdentity,RetainedAllocationEffect,RetainedCloneStep,ValueError};
struct Invoked<F,R>{op:Option<F>,out:Option<R>}
impl<F:FnOnce(&mut RetainedAllocationEffect<'_>)->R,R> OriginalEffectProducer for Invoked<F,R>{
 type Output=RetainedCloneStep;type Failure=ValueError;type Context<'a,'b>=() where 'b:'a;
 fn validate_context<'a,'b>(&self,_:&())->Result<(),ValueError>where 'b:'a{Ok(())}
 fn source_turn<'a,'b>(&self,_:&())->Option<OriginalSourceTurnIdentity>where 'b:'a{None}
 fn receive<'r,'a,'b>(&mut self,_:&mut (),effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>where 'b:'a{self.out=Some((self.op.take().unwrap())(effect));Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default()))))}
 fn recover<'r,'a,'b>(&mut self,_:&mut (),_:&mut RetainedAllocationEffect<'_>,_:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>where 'b:'a{Err(ValueError::invariant("fixture recovery absent"))}
}
fn invoked<R>(effect:&mut RetainedAllocationEffect<'_>,op:impl FnOnce(&mut RetainedAllocationEffect<'_>)->R)->R{
 let mut authority=OriginalEffectAuthority::new(Invoked{op:Some(op),out:None});let mut action=None;assert!(authority.drive(&mut (),effect,&mut action).unwrap());let mut answer=None;action.as_mut().unwrap().transfer_reply(&mut answer).unwrap();authority.finish(&mut action).unwrap();assert!(answer.unwrap().is_ok());authority.into_producer().ok().unwrap().out.unwrap()
}

struct Samples(PagedList<[u8;4],{usize::MAX}>);
impl RetireOwned for Samples {
 type RetirementCursor=PagedListRetirement<[u8;4],{usize::MAX}>;
 fn retirement_seed(self)->Self::RetirementCursor{PagedListRetirement::from_plain_pages(self.0).ok().unwrap()}
 fn retirement_birth_bytes(&self)->Option<usize>{Some(std::mem::size_of::<Self::RetirementCursor>())}
 fn controlled_retirement_supported()->bool{true}
}
#[test] fn exact_plain_page_cursor_one_item_wallet(){
 let refused=PagedList::<String,4>::try_from_iter([String::from("preserved")]).unwrap();
 let refused=PagedListRetirement::from_plain_pages(refused).err().unwrap();assert_eq!(refused.get(0).unwrap(),"preserved");drop(refused);
 let values=PagedList::<[u8;4],{usize::MAX}>::try_from_iter((0..921_600).map(|i|[i as u8,2,3,4])).unwrap();
 let mut owner=ControlledRetirement::new(Samples(values)).ok().unwrap();
 let stock=RetainedCloneGrant{maximum_items:10_000_000,maximum_copy_bytes:1<<34,maximum_capacity_bytes:1<<28,maximum_release_bytes:1<<28,maximum_depth:4096};
 let mut bank=EffectBank::new(Wallet::new(stock,100_000_000));
 let loan=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:16<<20,maximum_release_bytes:1<<20,maximum_depth:4096};
 let mut turns=0;let mut max_release=0;
 while !owner.terminal_is_empty()&&turns<30000{
  turns+=1;let demand=owner.next_demand(loan.maximum_copy_bytes).unwrap();assert!(demand.release_bytes<=loan.maximum_release_bytes);
  let ((poll,_),heap)=observed(||bank.run(loan,4096,|effect|invoked(effect,|effect|owner.step(loan.maximum_copy_bytes,effect))));
  let RetainedWorkPoll::Complete(turn)=poll else{panic!("unexpected pending")};let step=turn.result.unwrap();let progress=step.progress();assert!(progress.fits(loan));max_release=max_release.max(progress.released_bytes);bank.post(progress,loan,heap);assert_eq!(bank.take_admitted(),Some(true));
 }
 assert!(owner.terminal_is_empty(),"one-item close stalled after {turns} turns");eprintln!("exact 921600 samples closed in {turns} turns, max release {max_release}");
}
