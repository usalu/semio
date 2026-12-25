//! 🪙️ Native Job receiving owns its physical budget algebra and original recipient.
use super::{RetainedCloneGrant,RetainedCloneProgress,RetirementDemand,ValueError,ValueRefusalKind};
/// 📊️ Computes the admitted suffix of the initiating Job receipt.
pub fn retained_delta(after:RetainedCloneProgress,before:RetainedCloneProgress)->RetainedCloneProgress{RetainedCloneProgress{copied_items:after.copied_items.saturating_sub(before.copied_items),copied_bytes:after.copied_bytes.saturating_sub(before.copied_bytes),retained_capacity_bytes:after.retained_capacity_bytes.saturating_sub(before.retained_capacity_bytes),released_bytes:after.released_bytes.saturating_sub(before.released_bytes)}}
/// 📐️ Returns only the initiating Job's remaining physical currencies.
pub fn retained_remaining(grant:RetainedCloneGrant,spent:RetainedCloneProgress)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:grant.maximum_items.saturating_sub(spent.copied_items),maximum_copy_bytes:grant.maximum_copy_bytes.saturating_sub(spent.copied_bytes),maximum_capacity_bytes:grant.maximum_capacity_bytes.saturating_sub(spent.retained_capacity_bytes),maximum_release_bytes:grant.maximum_release_bytes.saturating_sub(spent.released_bytes),..grant}}
/// 🎚️ Intersects two independently admitted physical grants.
pub fn retained_min(a:RetainedCloneGrant,b:RetainedCloneGrant)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:a.maximum_items.min(b.maximum_items),maximum_copy_bytes:a.maximum_copy_bytes.min(b.maximum_copy_bytes),maximum_capacity_bytes:a.maximum_capacity_bytes.min(b.maximum_capacity_bytes),maximum_release_bytes:a.maximum_release_bytes.min(b.maximum_release_bytes),maximum_depth:a.maximum_depth.min(b.maximum_depth)}}
/// 🔎️ Checks that a physical child grant stays within its initiating caller.
pub fn retained_is_subset(a:RetainedCloneGrant,b:RetainedCloneGrant)->bool{retained_min(a,b)==a}
/// 🧳️ Retains a native receiving refusal without manufacturing an operation result.
pub fn native_call_context<T,E>(error:ValueError)->semio_framework_value_call::NativeCallFailure<T,E>{semio_framework_value_call::NativeCallFailure{output:None,operation:None,context:Some(error),receipt_refusal:None}}

/// 🫴️ The actual Job ledger receives every original physical effect once.
pub struct OriginalJobConstructionRecipient<'a>{original:RetainedCloneGrant,start:RetainedCloneProgress,spent:&'a mut RetainedCloneProgress,receiving_spent:&'a mut RetainedCloneProgress,submitted:RetainedCloneProgress,recovery:Option<RetainedCloneGrant>,construction_open:bool,source:Option<semio_framework_value_native_owned::native_decoding::OriginalSourceTurnIdentity>}
/// 🫴️ The resident producer; each Job turn lends its exact ledger as the context.
pub struct OriginalJobConstructionDriver;
impl semio_framework_value_native_owned::native_decoding::OriginalConstructionRecipient for OriginalJobConstructionDriver{
 type Context<'turn,'source>=OriginalJobConstructionRecipient<'turn> where 'source:'turn;
 fn validate_context<'turn,'source>(&self,_:&OriginalJobConstructionRecipient<'turn>)->Result<(),ValueError> where 'source:'turn{Ok(())}
 fn source_turn<'turn,'source>(&self,c:&OriginalJobConstructionRecipient<'turn>)->Option<semio_framework_value_native_owned::native_decoding::OriginalSourceTurnIdentity> where 'source:'turn{c.source}
 fn grant<'reply,'turn,'source>(&mut self,c:&mut OriginalJobConstructionRecipient<'turn>,quote:semio_framework_value_native_owned::native_decoding::OriginalConstructionGrant<'reply>)->semio_framework_value_native_owned::native_decoding::OriginalConstructionGrantComplete<'reply> where 'source:'turn{let demand=quote.demand();quote.complete(c.grant_for(demand))}
 fn accept<'reply,'turn,'source>(&mut self,c:&mut OriginalJobConstructionRecipient<'turn>,receipt:semio_framework_value_native_owned::native_decoding::OriginalConstructionAccept<'reply>)->semio_framework_value_native_owned::native_decoding::OriginalConstructionAcceptComplete<'reply> where 'source:'turn{let(grant,progress)=(receipt.grant(),receipt.progress());receipt.complete(c.accept_receipt(grant,progress))}
 fn submitted<'turn,'source>(&self,c:&OriginalJobConstructionRecipient<'turn>)->RetainedCloneProgress where 'source:'turn{c.submitted}
}
/// 🚫️ Names the first quantity whose construction demand exceeds the grant; with none above it, the grant holds no item.
fn excess(grant:RetainedCloneGrant,demand:RetirementDemand)->ValueError{
 let(quantity,demanded,granted)=[("copy bytes",demand.copy_bytes,grant.maximum_copy_bytes),("capacity bytes",demand.capacity_bytes,grant.maximum_capacity_bytes),("release bytes",demand.release_bytes,grant.maximum_release_bytes),("depth",demand.depth,grant.maximum_depth)].into_iter().find(|(_,demanded,granted)|demanded>granted).unwrap_or(("items",1,grant.maximum_items));
 ValueError::new(ValueRefusalKind::OwnershipLimit,format!("native construction exceeds original Job grant: {quantity} demanded {demanded}, granted {granted}"))
}
impl OriginalJobConstructionRecipient<'_>{
 fn grant_for(&mut self,demand:semio_framework_value_retained_clone::RetirementDemand)->Result<RetainedCloneGrant,ValueError>{
  if !self.construction_open{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"original pending construction must return before another admission"))}
  if !semio_framework_value_retained_clone::retained_clone::retained_clone_grant_admits(self.original,demand){return Err(excess(self.original,demand))}
  Ok(retained_remaining(self.original,retained_delta(*self.spent,self.start)))
 }
 fn accept_receipt(&mut self,grant:RetainedCloneGrant,progress:RetainedCloneProgress)->Result<(),ValueError>{self.submitted=self.submitted.checked_add(progress)?;let admitted=progress.fits(grant)&&match self.recovery{Some(held)=>progress.fits(retained_remaining(held,retained_delta(*self.spent,self.start))),None=>retained_is_subset(grant,retained_remaining(self.original,retained_delta(*self.spent,self.start)))};*self.spent=self.spent.checked_add(progress)?;*self.receiving_spent=self.receiving_spent.checked_add(progress)?;if !admitted{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"native construction changed its accepted original Job receipt").with_retained_progress(progress));}Ok(())}
}
impl<'a> OriginalJobConstructionRecipient<'a>{
 /// ♻️ Returns only an actual frozen receipt against its same original pooled hold.
 pub fn new_recovery(original:RetainedCloneGrant,held:RetainedCloneGrant,construction_open:bool,start:RetainedCloneProgress,spent:&'a mut RetainedCloneProgress,receiving_spent:&'a mut RetainedCloneProgress)->Self{Self{original,start,spent,receiving_spent,submitted:Default::default(),recovery:Some(held),construction_open,source:None}}

 /// 🎫️ Borrows the initiating Job's exact physical ledger and its nested receiving receipt.
 pub fn new(original:RetainedCloneGrant,start:RetainedCloneProgress,spent:&'a mut RetainedCloneProgress,receiving_spent:&'a mut RetainedCloneProgress)->Self{Self{original,start,spent,receiving_spent,submitted:Default::default(),recovery:None,construction_open:true,source:None}}
 /// 🧭️ Binds the physical ledger to the same original Source turn as its Work.
 pub fn with_source(mut self,source:Option<semio_framework_value_native_owned::native_decoding::OriginalSourceTurnIdentity>)->Self{self.source=source;self}
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]
 fn exhausted_turn_returns_the_actual_remaining_grant_but_oversized_demand_is_refused(){
  let law:serde_json::Value=serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
  for row in law["cases"].as_array().unwrap(){
   let n=|key:&str,index:usize|row[key][index].as_u64().unwrap() as usize;
   let grant=RetainedCloneGrant{maximum_items:n("original",0),maximum_copy_bytes:n("original",1),maximum_capacity_bytes:n("original",2),maximum_release_bytes:n("original",3),maximum_depth:n("original",4)};
   let mut spent=RetainedCloneProgress{copied_items:n("spent",0),copied_bytes:n("spent",1),retained_capacity_bytes:n("spent",2),released_bytes:n("spent",3)};let mut child=Default::default();
   let mut recipient=OriginalJobConstructionRecipient::new(grant,Default::default(),&mut spent,&mut child);
   let demand=RetirementDemand{copy_bytes:n("demand",0),capacity_bytes:n("demand",1),release_bytes:n("demand",2),depth:n("demand",3)};
   match recipient.grant_for(demand){Ok(actual)=>{assert_eq!(row["outcome"],"grant");assert_eq!([actual.maximum_items,actual.maximum_copy_bytes,actual.maximum_capacity_bytes,actual.maximum_release_bytes,actual.maximum_depth],[n("remaining",0),n("remaining",1),n("remaining",2),n("remaining",3),n("remaining",4)]);},Err(error)=>{assert_eq!(row["outcome"],"ownership-limit");assert_eq!(error.kind,ValueRefusalKind::OwnershipLimit);assert_eq!(error.message,row["refusal"].as_str().unwrap());}}
  }
 }
}
