//! ⛽️ A read-only work view borrows its real caller fuel and fresh readiness predicate.
use semio_framework_value_retained_clone::ValueError;
/// 🔭️ The context keeps cancellation, deadline and retirement authority; this adapter only reads them.
pub struct OriginalJobWorkRecipient<'turn>{fuel:&'turn u64,ready:&'turn mut (dyn FnMut()->bool+Send+'turn),source:Option<semio_framework_value_native_owned::native_decoding::OriginalSourceTurnIdentity>,refusal:Option<&'turn mut Option<u64>>}
impl<'turn> OriginalJobWorkRecipient<'turn>{pub fn new(fuel:&'turn u64,ready:&'turn mut (dyn FnMut()->bool+Send+'turn))->Self{Self{fuel,ready,source:None,refusal:None}}
 /// 🪪️ Makes this Work carry the resident Source's own turn.
 pub fn with_source(mut self,source:Option<semio_framework_value_native_owned::native_decoding::OriginalSourceTurnIdentity>)->Self{self.source=source;self}
 /// 🔭️ Records only a Work quote refused by the real issued fuel while readiness holds.
 pub fn with_work_refusal(mut self,refusal:&'turn mut Option<u64>)->Self{self.refusal=Some(refusal);self}}
/// 🫴️ The resident producer; each Job turn lends its read-only fuel and readiness as the context.
pub struct OriginalJobWorkDriver;
impl semio_framework_value_native_owned::native_decoding::OriginalWorkRecipient for OriginalJobWorkDriver{
 type Context<'turn,'source>=OriginalJobWorkRecipient<'turn> where 'source:'turn;
 fn validate_context<'turn,'source>(&self,_:&OriginalJobWorkRecipient<'turn>)->Result<(),ValueError> where 'source:'turn{Ok(())}
 fn source_turn<'turn,'source>(&self,c:&OriginalJobWorkRecipient<'turn>)->Option<semio_framework_value_native_owned::native_decoding::OriginalSourceTurnIdentity> where 'source:'turn{c.source}
 fn available_work<'turn,'source>(&self,c:&OriginalJobWorkRecipient<'turn>)->Option<u64> where 'source:'turn{Some(*c.fuel)}
 fn admits<'reply,'turn,'source>(&mut self,c:&mut OriginalJobWorkRecipient<'turn>,quote:semio_framework_value_native_owned::native_decoding::OriginalWorkQuote<'reply>,observed:u64,additional:u64)->semio_framework_value_native_owned::native_decoding::OriginalWorkQuoteComplete<'reply> where 'source:'turn{let ready=(c.ready)();let required=observed.checked_add(additional);let admitted=ready&&required.is_some_and(|work|work<=*c.fuel);if let Some(slot)=c.refusal.as_deref_mut(){if admitted||!ready||required.is_none(){*slot=None}else if let Some(required)=required{*slot=Some(slot.map_or(required,|prior|prior.min(required)))}}quote.complete(Ok(admitted))}
 fn settle_partial<'reply,'turn,'source>(&mut self,_:&mut OriginalJobWorkRecipient<'turn>,check:semio_framework_value_native_owned::native_decoding::OriginalWorkPartialCheck<'reply>)->semio_framework_value_native_owned::native_decoding::OriginalWorkPartialCheckComplete<'reply> where 'source:'turn{check.complete(Ok(()))}
 fn recover_partial<'reply,'turn,'source>(&mut self,_:&mut OriginalJobWorkRecipient<'turn>,check:semio_framework_value_native_owned::native_decoding::OriginalWorkPartialCheck<'reply>)->semio_framework_value_native_owned::native_decoding::OriginalWorkPartialCheckComplete<'reply> where 'source:'turn{check.pending()}
}

/// 📬️ Retains the complete recovery call and independent Source posting refusal.
#[derive(Debug)]
pub struct OriginalNativeReceivingOutcome<T=()>{
 pub call:Result<T,semio_framework_value_native_owned::native_decoding::NativeCallFailure<T,ValueError>>,
 pub source_refusal:Option<ValueError>,
 pub scope_refusal:Option<ValueError>,
 pub observation_refusal:Option<ValueError>,
 pub settlement_refusal:Option<ValueError>,
}
impl<T> OriginalNativeReceivingOutcome<T>{
 /// 🚫️ Reports any refusal without consuming the original output or its independent causes.
 pub fn is_refused(&self)->bool{self.call.is_err()||self.source_refusal.is_some()||self.scope_refusal.is_some()||self.observation_refusal.is_some()||self.settlement_refusal.is_some()}
 /// 🗨️ Borrows one actual retained cause while preserving every independent field.
 pub fn message(&self)->&str{self.source_refusal.as_ref().or(self.scope_refusal.as_ref()).or(self.observation_refusal.as_ref()).or(self.settlement_refusal.as_ref()).or_else(||self.call.as_ref().err().and_then(|failure|failure.operation.as_ref().or(failure.context.as_ref()).or(failure.receipt_refusal.as_ref()))).map_or("original native receiving scope failed",|error|error.message.as_ref())}
 /// 📊️ Returns the original retained physical progress of the first actual refusal.
 pub fn retained_progress(&self)->semio_framework_value_retained_clone::RetainedCloneProgress{self.source_refusal.as_ref().or(self.scope_refusal.as_ref()).or(self.observation_refusal.as_ref()).or(self.settlement_refusal.as_ref()).or_else(||self.call.as_ref().err().and_then(|failure|failure.operation.as_ref().or(failure.context.as_ref()).or(failure.receipt_refusal.as_ref()))).map_or(Default::default(),|error|error.retained_progress())}

 /// 📤️ Borrows the output of the call, including an output retained alongside a refusal.
 pub fn retained_output(&self)->Option<&T>{match &self.call{Ok(output)=>Some(output),Err(failure)=>failure.output.as_ref()}}
 /// 📦️ Returns the callback value or the complete original outcome on refusal.
 pub fn into_result(self)->Result<T,Self>{
  if self.is_refused(){return Err(self)}
  match self.call{Ok(output)=>Ok(output),Err(_)=>unreachable!("checked original receiving result")}
 }

 /// 🧮️ Quotes both moves of a typed Source output and its separate refusal slot.
 pub fn typed_placement()->Result<semio_framework_value_retained_clone::RetainedCloneProgress,ValueError>{
  let bytes=std::mem::size_of::<Option<Self>>().checked_mul(2).and_then(|n|n.checked_add(std::mem::size_of::<Option<ValueError>>())).ok_or_else(||ValueError::invariant("typed native Source placement overflow"))?;
  Ok(semio_framework_value_retained_clone::RetainedCloneProgress{copied_items:2,copied_bytes:bytes,..Default::default()})
 }
 /// ⛽️ Quotes the typed output movement and fixed Source scope transitions.
 pub fn typed_placement_work()->Result<u64,ValueError>{let p=Self::typed_placement()?;u64::try_from(p.copied_bytes).ok().and_then(|n|n.checked_add(2)).ok_or_else(||ValueError::invariant("typed native Source work overflow"))}
 /// 📏️ Quotes both actual destination placements before recovery enters.
 pub fn placement()->semio_framework_value_retained_clone::RetainedCloneProgress{semio_framework_value_retained_clone::RetainedCloneProgress{copied_items:2,copied_bytes:std::mem::size_of::<Option<Self>>()+std::mem::size_of::<Option<ValueError>>(),..Default::default()}}
}

/// 📨️ Projects the existing caller error policy without changing complete recovery outcomes.
pub fn native_call_result<T,E:From<ValueError>>(result:Result<T,semio_framework_value_native_owned::native_decoding::NativeCallFailure<T,E>>)->Result<T,E>{result.map_err(|failure|failure.operation.unwrap_or_else(||E::from(failure.context.or(failure.receipt_refusal).unwrap_or_else(||ValueError::invariant("original native call failed without an error")))))}

impl<T:semio_framework_value_retained_clone::retirement::RetireOwned> semio_framework_value_retained_clone::retirement::RetireOwned for OriginalNativeReceivingOutcome<T>{
 type RetirementCursor=<(Result<T,semio_framework_value_native_owned::native_decoding::NativeCallFailure<T,ValueError>>,Option<ValueError>,Option<ValueError>,Option<ValueError>,Option<ValueError>)as semio_framework_value_retained_clone::retirement::RetireOwned>::RetirementCursor;
 fn retirement_ready(&self)->bool{use semio_framework_value_retained_clone::retirement::RetireOwned;self.call.retirement_ready()&&self.source_refusal.retirement_ready()&&self.scope_refusal.retirement_ready()&&self.observation_refusal.retirement_ready()&&self.settlement_refusal.retirement_ready()}
 fn retirement_seed(self)->Self::RetirementCursor{semio_framework_value_retained_clone::retirement::RetireOwned::retirement_seed((self.call,self.source_refusal,self.scope_refusal,self.observation_refusal,self.settlement_refusal))}
 fn controlled_retirement_supported()->bool{semio_framework_value_retained_clone::retirement::support::controlled_retirement_supported::<Self>()}
 fn controlled_retirement_supported_in(path:&semio_framework_value_retained_clone::retirement::RetirementSupport<'_>)->bool{path.supports::<Result<T,semio_framework_value_native_owned::native_decoding::NativeCallFailure<T,ValueError>>>()&&path.supports::<Option<ValueError>>()&&path.supports::<Option<ValueError>>()&&path.supports::<Option<ValueError>>()&&path.supports::<Option<ValueError>>()}
}

/// 🚪️ The Source selects one authority purpose before lending its actual decoder.
pub enum OriginalReceivingOperation<'operation,T=()>{
 Receive(&'operation mut dyn FnMut(&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,semio_framework_value_retained_clone::RetainedCloneGrant)->Result<T,ValueError>),
 ReceiveWithWork(&'operation mut dyn FnMut(&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>,semio_framework_value_retained_clone::RetainedCloneGrant,u64)->Result<T,ValueError>),
 ReceiveScoped {
  scope_funded:bool,
  run: &'operation mut dyn FnMut(&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>, semio_framework_value_retained_clone::RetainedCloneGrant, u64) -> Result<T, ValueError>,
  observe: Option<&'operation mut dyn FnMut(&mut T, semio_framework_value_retained_clone::RetainedCloneProgress, u64) -> Result<(), ValueError>>,
 },
 Recover(&'operation mut dyn FnMut(&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>,semio_framework_value_retained_clone::RetainedCloneGrant,u64)->Result<T,ValueError>),
 RecoverValue(&'operation mut dyn FnMut(&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>,semio_framework_value_retained_clone::RetainedCloneGrant,u64)->Result<T,ValueError>),
}
impl<T> OriginalReceivingOperation<'_,T>{pub fn is_typed(&self)->bool{matches!(self,Self::ReceiveScoped{..}|Self::RecoverValue(_))}pub fn is_retirement(&self)->bool{matches!(self,Self::Recover(_)|Self::RecoverValue(_))}}

#[cfg(test)]
mod tests {
 use super::*;
 #[test]
 fn scoped_receiving_has_typed_non_retirement_ownership() {
  let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️scoped-receiving.json")).unwrap();
  let mut run = |_: &mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>, _: semio_framework_value_retained_clone::RetainedCloneGrant, _: u64| Ok::<u8, ValueError>(7);
  let operation = OriginalReceivingOperation::ReceiveScoped { scope_funded:false, run: &mut run, observe: None };
  assert_eq!(operation.is_typed(), fixture["typed"].as_bool().unwrap());
  assert_eq!(operation.is_retirement(), fixture["retirement"].as_bool().unwrap());
 }
 #[test]
 fn retained_output_borrows_call_and_refused_output() {
  let cases: serde_json::Value=serde_json::from_str(include_str!("🔣️retained-output.json")).unwrap();
  for row in cases.as_array().unwrap(){
   let retained=row["retained"].as_bool().unwrap();
   let call=if row["call"]=="ok"{Ok(7u32)}else{Err(semio_framework_value_native_owned::native_decoding::NativeCallFailure{output:retained.then_some(7u32),operation:None,context:None,receipt_refusal:None})};
   let outcome=OriginalNativeReceivingOutcome{call,source_refusal:None,scope_refusal:row["scopeRefusal"].as_bool().unwrap().then(||ValueError::invariant("scope")),observation_refusal:None,settlement_refusal:None};
   assert_eq!(outcome.retained_output().copied(),retained.then_some(7));
   assert_eq!(outcome.is_refused(),row["refused"].as_bool().unwrap());
   if let Some(value)=outcome.retained_output(){let original=match &outcome.call{Ok(value)=>value,Err(failure)=>failure.output.as_ref().unwrap()};assert!(std::ptr::eq(value,original));}
  }
 }

}
