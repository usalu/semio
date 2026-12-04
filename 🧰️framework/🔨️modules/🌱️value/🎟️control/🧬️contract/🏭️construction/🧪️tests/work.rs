//! ⛽️ Supplies original Work to the native construction laws.
use crate::ValueError;

pub(super) struct ConstructionTestWork;
impl crate::OriginalWorkRecipient for ConstructionTestWork{
 type Context<'a,'b>=Option<(&'a crate::OriginalSourceTurnIssuer,&'a crate::OriginalSourceTurn)> where 'b:'a;
 fn validate_context<'a,'b>(&self,context:&Self::Context<'a,'b>)->Result<(),ValueError> where 'b:'a{if let Some((issuer,turn))=context{issuer.validate(turn).map_err(ValueError::from)?}Ok(())}
 fn source_turn<'a,'b>(&self,context:&Self::Context<'a,'b>)->Option<crate::OriginalSourceTurnIdentity> where 'b:'a{context.map(|(_,turn)|turn.identity())}
 fn admits<'r,'a,'b>(&mut self,_:&mut Self::Context<'a,'b>,quote:crate::OriginalWorkQuote<'r>,_:u64,_:u64)->crate::OriginalWorkQuoteComplete<'r> where 'b:'a{quote.complete(Ok(true))}
 fn settle_partial<'r,'a,'b>(&mut self,_:&mut Self::Context<'a,'b>,check:crate::OriginalWorkPartialCheck<'r>)->crate::OriginalWorkPartialCheckComplete<'r> where 'b:'a{check.complete(Ok(()))}
 fn recover_partial<'r,'a,'b>(&mut self,_:&mut Self::Context<'a,'b>,check:crate::OriginalWorkPartialCheck<'r>)->crate::OriginalWorkPartialCheckComplete<'r> where 'b:'a{check.pending()}
}
