//! 🧪 Native original Work reservation and scope regression.
use semio_framework_value_control_contract::*;
struct Producer{issuer:OriginalSourceTurnIssuer}
impl OriginalWorkRecipient for Producer{
 type Context<'turn,'source>=&'turn OriginalSourceTurn where 'source:'turn;
 fn validate_context<'turn,'source>(&self,c:&Self::Context<'turn,'source>)->Result<(),ValueError>where 'source:'turn{self.issuer.validate(c).map_err(Into::into)}
 fn source_turn<'turn,'source>(&self,c:&Self::Context<'turn,'source>)->Option<OriginalSourceTurnIdentity>where 'source:'turn{Some(c.identity())}
 fn admits<'a,'turn,'source>(&mut self,_:&mut Self::Context<'turn,'source>,q:OriginalWorkQuote<'a>,observed:u64,additional:u64)->OriginalWorkQuoteComplete<'a>where 'source:'turn{q.complete(Ok(observed.checked_add(additional).is_some_and(|n|n<=4)))}
 fn settle_partial<'a,'turn,'source>(&mut self,_:&mut Self::Context<'turn,'source>,q:OriginalWorkPartialCheck<'a>)->OriginalWorkPartialCheckComplete<'a>where 'source:'turn{q.complete(Ok(()))}
 fn recover_partial<'a,'turn,'source>(&mut self,_:&mut Self::Context<'turn,'source>,q:OriginalWorkPartialCheck<'a>)->OriginalWorkPartialCheckComplete<'a>where 'source:'turn{q.pending()}
}
fn main(){
 let issuer=OriginalSourceTurnIssuer::new();let dispatch=issuer.issue().unwrap();let mut authority=OriginalWorkAuthority::new(Producer{issuer});let mut state=OriginalWorkState::fresh();let mut binding=None;
 authority.with_loan(&mut &dispatch,|loan|{let mut loan=loan.reborrow();let mut work=OriginalWork{state:state.take(),recipient:Some(&mut loan)};
  let original=OriginalWorkBorrow::new(&mut work).binding_identity().unwrap();binding=Some(original);
  let(mut parent,mut child)=(None,None);assert_eq!(work.prepare_for_action(2,&mut parent).unwrap(),Some(true));
  let error=work.prepare_for_action(1,&mut child).unwrap_err();assert!(format!("{error:?}").contains("original work requires its original issuer and resolved quote"));assert!(child.is_none());assert_eq!(work.action_identity(),parent);
  work.cancel_for_action(&mut parent).unwrap();assert_eq!(work.prepare_for_action(5,&mut child).unwrap(),Some(false));assert!(child.is_none());
  assert_eq!(work.prepare_for_action(1,&mut child).unwrap(),Some(true));let identity=child;assert_eq!(work.prepare_for_action(1,&mut child).unwrap(),Some(true));assert_eq!(child,identity);
  let(mut receipt,mut proof,mut actual)=(None,None,None);work.issue_performed_for_action(child,&mut receipt).unwrap();{let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:64,maximum_depth:1,..Default::default()};let mut effect=RetainedAllocationEffect::new(grant,1,&mut actual,receipt.as_mut().unwrap());assert_eq!(OriginalWorkBindingIdentity::from_effect(&effect),original);assert!(effect.performed(1).unwrap());}
  work.claim_performed_for_action(child,&mut receipt).unwrap();let mut partial=None;assert!(work.settle_partial_for_action_into(child,&mut partial).unwrap());assert_eq!(partial.take().unwrap().total(),1);assert!(work.commit_for_action(1,child,&mut proof).unwrap());work.finish_for_action(&mut proof,&mut child).unwrap();assert_eq!(work.actual(),1);assert_eq!(OriginalWorkBorrow::new(&mut work).binding_identity().unwrap(),original);state=work.state.take();
 }).unwrap();
 let mut other=OriginalWorkState::fresh();authority.with_loan(&mut &dispatch,|loan|{let mut loan=loan.reborrow();let mut work=OriginalWork{state:other.take(),recipient:Some(&mut loan)};assert_ne!(OriginalWorkBorrow::new(&mut work).binding_identity().unwrap(),binding.unwrap());other=work.state.take();}).unwrap();assert!(!authority.has_live_actions());println!("real OriginalWork rejects nested reservation and accepts sequential same-binding actions");
}
