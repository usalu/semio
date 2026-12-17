use semio_framework_value::{RetainedCloneGrant,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,ValueError,paged::PagedBytes,retirement::controlled::ControlledRetirement,RetainedAllocationEffect};
use semio_framework_value::retained_clone::{OriginalEffectAuthority,OriginalEffectProducer,OriginalEffectReply,OriginalEffectReplyComplete,OriginalSourceTurnIdentity};
use crate::finite::{EffectBank,Wallet};use crate::allocator::observe_retirement_allocations as observed;
struct Invoked<F,R>{op:Option<F>,out:Option<R>}
impl<F:FnOnce(&mut RetainedAllocationEffect<'_>)->R,R> OriginalEffectProducer for Invoked<F,R>{
 type Output=RetainedCloneStep;type Failure=ValueError;type Context<'a,'b>=() where 'b:'a;
 fn validate_context<'a,'b>(&self,_:&())->Result<(),ValueError>where 'b:'a{Ok(())}
 fn source_turn<'a,'b>(&self,_:&())->Option<OriginalSourceTurnIdentity>where 'b:'a{None}
 fn receive<'r,'a,'b>(&mut self,_:&mut (),effect:&mut RetainedAllocationEffect<'_>,reply:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>where 'b:'a{self.out=Some((self.op.take().unwrap())(effect));Ok(reply.complete(Ok(RetainedCloneStep::Complete(Default::default()))))}
 fn recover<'r,'a,'b>(&mut self,_:&mut (),_:&mut RetainedAllocationEffect<'_>,_:OriginalEffectReply<'r,RetainedCloneStep,ValueError>)->Result<OriginalEffectReplyComplete<'r,RetainedCloneStep,ValueError>,ValueError>where 'b:'a{Err(ValueError::invariant("fixture recovery absent"))}
}
fn invoked<R>(effect:&mut RetainedAllocationEffect<'_>,op:impl FnOnce(&mut RetainedAllocationEffect<'_>)->R)->R{let mut a=OriginalEffectAuthority::new(Invoked{op:Some(op),out:None});let mut slot=None;assert!(a.drive(&mut (),effect,&mut slot).unwrap());let mut answer=None;slot.as_mut().unwrap().transfer_reply(&mut answer).unwrap();a.finish(&mut slot).unwrap();assert!(answer.unwrap().is_ok());a.into_producer().ok().unwrap().out.unwrap()}
fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:4096}}
fn bank()->EffectBank{EffectBank::new(Wallet::new(RetainedCloneGrant{maximum_items:50_000_000,maximum_copy_bytes:1<<34,maximum_capacity_bytes:1<<28,maximum_release_bytes:1<<28,maximum_depth:4096},200_000_000))}
fn close<const N:usize>(v:PagedBytes<N>,bank:&mut EffectBank){let mut owner=ControlledRetirement::new(v).unwrap_or_else(|_|panic!("owner"));let mut count=0;while !owner.terminal_is_empty(){count+=1;assert!(count<100000);let g=grant();let d=owner.next_demand(g.maximum_copy_bytes).unwrap();assert!(d.release_bytes<=g.maximum_release_bytes);let((p,_),heap)=observed(||bank.run(g,4096,|effect|invoked(effect,|e|owner.step(g.maximum_copy_bytes,e))));let RetainedWorkPoll::Complete(p)=p else{panic!()};let receipt=p.result.unwrap().progress();bank.post(receipt,g,heap);assert_eq!(bank.take_admitted(),Some(true));}}
fn run(input:&[u8],expected:&[u8],cut:Option<usize>,valid:bool){
 let source=PagedBytes::<{usize::MAX}>::try_from_slice(input).unwrap();let mut out=PagedBytes::<{usize::MAX}>::default();let mut wallet=bank();let mut result=true;
 {let mut job=crate::funded::FundedPngUri::new(&source,0,input.len(),expected.len()+16,&mut out).unwrap();let mut turns=0;
 {let mut zero=grant();zero.maximum_items=0;let((poll,_),heap)=observed(||wallet.run(zero,4096,|effect|invoked(effect,|e|RetainedWorkPoll::Complete(job.step(e)))));let RetainedWorkPoll::Complete(v)=poll else{panic!()};let(done,p)=v.result.unwrap();assert!(!done);assert_eq!(p.copied_items,0);wallet.post(p,zero,heap);assert_eq!(wallet.take_admitted(),None);}
 loop{if cut.is_some_and(|n|turns==n){break}turns+=1;let g=grant();let((outcome,_),heap)=observed(||wallet.run(g,4096,|effect|invoked(effect,|e|RetainedWorkPoll::Complete(job.step(e)))));let RetainedWorkPoll::Complete(outcome)=outcome else{panic!()};let (done,p)=match outcome.result{Ok(value)=>value,Err(e)=>{eprintln!("reader refused: {e:?}");result=false;(true,Default::default())}};wallet.post(p,g,heap);let verdict=wallet.take_admitted();if !done{assert_eq!(verdict,Some(true))}if done{break}assert!(turns<input.len()*4+100);}
 }
 if cut.is_none()&&valid{assert!(result);assert_eq!(out.iter().collect::<Vec<_>>(),expected)}else if cut.is_none(){assert!(!result)}
 close(out,&mut wallet);close(source,&mut wallet);
}
#[test]fn paid_uri(){let args=std::env::var("URI_FIXTURE").unwrap();let raw=std::fs::read(args).unwrap();let uri=std::fs::read(std::env::var("URI_TEXT").unwrap()).unwrap();run(&uri,&raw,None,true);for cut in [0,10,30,3000,10000]{run(&uri,&raw,Some(cut),true)}let mut invalid=uri.clone();let last=invalid.len()-4;invalid[last]=b'!';run(&invalid,&raw,None,false);}
