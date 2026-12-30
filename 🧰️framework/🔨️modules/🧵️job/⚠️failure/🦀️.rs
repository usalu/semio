//! 🧯️ Original turn failures retain semantic and receipt causes as separate complete owners.
use semio_framework_value_retained_clone::{ValueError,RetainedCloneProgress,OriginalRetirementFailure};
#[path="🎟️context/🦀️.rs"]
mod context;
pub use context::OriginalFailureContext;
use semio_framework_diagnostic::Fault;
use semio_framework_value_native_owned::native_decoding::{NativeReceivingEffectError, NativeReceivingFailure};
#[path="🛬️receiving/🦀️.rs"]
mod receiving;
pub use receiving::OriginalReceivingPrimary;
#[path="🛬️receiving/native-decoder.rs"]
mod native_decoder;
pub use native_decoder::{OriginalNativeDecodePoll,OriginalNativeDecodeSource};
#[path="🛬️receiving/native-frame.rs"]
mod native_frame;
pub use native_frame::{OriginalNativeFrameOutcome,OriginalNativeFrameSource,OriginalNativeFrameStatus};
#[path="📦️domain/🦀️.rs"]
mod domain;
pub use domain::{OriginalClosureFailure,OriginalDomainFailure,OriginalDomainPrimary,OriginalDomainReservation,OriginalDomainProjection,OriginalDomainView,admit_original_domain_failure,original_domain_failure_demand};
#[path="🫴️projection/🦀️.rs"]
mod projection;
pub use projection::{project_original_source_close_failure,key_original_source_close_failure,project_original_turn_failure,key_original_turn_failure,project_original_native_decoder_failure,key_original_native_decoder_failure,project_original_value_error,key_original_value_error,project_original_fault,key_original_fault,project_original_retirement_failure,key_original_retirement_failure,project_original_retirement_receiving,key_original_retirement_receiving,project_original_receiving_primary,key_original_receiving_primary};
#[path="🎟️work/🦀️.rs"]
mod work;
pub use work::OriginalWorkFailure;

/// 🪢️ Keeps an original retirement failure and a simultaneous original receiving refusal.
#[derive(Debug,semio_framework_value_derive::RetireOwned)]
#[value(crate="::semio_framework_value_retained_clone")]
pub struct OriginalRetirementReceivingPrimary{
 pub retirement:OriginalRetirementFailure,
 pub receiving_primary:ValueError,
 pub receiving_effects:RetainedCloneProgress,
 pub receiving_receipt_refusal:Option<ValueError>,
 pub receiving_context_refusal:Option<ValueError>,
 pub receiving_work_refusal:Option<ValueError>,
}
/// 🪢️ Retains both complete original owners when a native receiving scope and retirement fail together.
#[derive(Debug,semio_framework_value_derive::RetireOwned)]
#[value(crate="::semio_framework_value_retained_clone")]
pub struct OriginalRetirementNativeReceivingPrimary{
 pub retirement:OriginalRetirementFailure,
 pub receiving:semio_framework_job_receiving::OriginalNativeReceivingOutcome,
}
/// ⚠️ Owns the original Source, cancellation or paid retirement close cause.
#[derive(Debug,semio_framework_value_derive::RetireOwned)]
#[value(crate="::semio_framework_value_retained_clone")]
#[value(send_only)]
pub enum OriginalSourceCloseFailure{Value(ValueError),Cancellation(semio_framework_async::CancelTokenRetirementError),Retirement(OriginalRetirementFailure)}
impl OriginalSourceCloseFailure{
 /// 📊️ Borrows the original retained physical progress.
 pub fn retained_progress(&self)->RetainedCloneProgress{match self{Self::Value(error)=>error.retained_progress(),Self::Cancellation(semio_framework_async::CancelTokenRetirementError::Refused(error))=>error.retained_progress(),Self::Cancellation(semio_framework_async::CancelTokenRetirementError::Blocked(_))=>Default::default(),Self::Retirement(failure)=>failure.retained_progress()}}
 /// 🗨️ Borrows original semantic text without consuming its typed cause.
 pub fn message(&self)->&str{match self{Self::Value(error)=>&error.message,Self::Cancellation(semio_framework_async::CancelTokenRetirementError::Refused(error))=>&error.message,Self::Cancellation(semio_framework_async::CancelTokenRetirementError::Blocked(_))=>"Original cancellation close is blocked",Self::Retirement(failure)=>failure.primary().or(failure.work_refusal()).or(failure.receipt_refusal()).map_or("Original retirement refused",|cause|cause.message.as_ref())}}
}
impl semio_framework_value_native_owned::native_decoding::NativeReceivingEffectError for OriginalSourceCloseFailure{fn receiving_progress(&self)->RetainedCloneProgress{self.retained_progress()}}
/// 🧳️ The complete native refusal or application diagnostic keeps its original ownership.
#[derive(Debug,semio_framework_value_derive::RetireOwned)]
#[value(crate="::semio_framework_value_retained_clone")]
pub enum OriginalTurnPrimary{SourceClose(OriginalSourceCloseFailure),Value(ValueError),Fault(Fault),Domain(OriginalDomainPrimary),Receiving(OriginalReceivingPrimary),NativeDecoder(NativeReceivingFailure),NativeDecoderSource(OriginalNativeDecodeSource),NativeFrameSource(OriginalNativeFrameSource),NativeSource(semio_framework_job_receiving::OriginalNativeReceivingOutcome),NativeRetirementSource(semio_framework_job_receiving::OriginalNativeReceivingOutcome<Result<(),OriginalReceivingPrimary>>),Retirement(OriginalRetirementFailure),RetirementReceiving(OriginalRetirementReceivingPrimary),RetirementNativeReceiving(OriginalRetirementNativeReceivingPrimary)}
fn native_scope_refusal<T>(original:&semio_framework_job_receiving::OriginalNativeReceivingOutcome<T>)->Option<&ValueError>{original.source_refusal.as_ref().or(original.scope_refusal.as_ref()).or(original.observation_refusal.as_ref()).or(original.settlement_refusal.as_ref()).or_else(||original.call.as_ref().err().and_then(|failure|failure.operation.as_ref().or(failure.context.as_ref()).or(failure.receipt_refusal.as_ref())))}
fn native_retirement_child(original:&semio_framework_job_receiving::OriginalNativeReceivingOutcome<Result<(),OriginalReceivingPrimary>>)->Option<&OriginalReceivingPrimary>{
 original.call.as_ref().ok().or_else(||original.call.as_ref().err().and_then(|failure|failure.output.as_ref())).and_then(|result|result.as_ref().err())
}
impl OriginalTurnPrimary{
 /// 📊️ Borrows the actual producer receipt independently of its diagnostic representation.
 pub fn retained_progress(&self)->RetainedCloneProgress{match self{Self::SourceClose(original)=>original.retained_progress(),Self::Value(error)=>error.retained_progress(),Self::Fault(fault)=>fault.retained_progress(),Self::Domain(original)=>original.retained_progress(),Self::Receiving(original)=>original.retained_progress(),Self::NativeDecoder(original)=>original.retained_progress(),Self::NativeDecoderSource(original)=>original.call.as_ref().ok().or_else(||original.call.as_ref().err().and_then(|failure|failure.output.as_ref())).map_or_else(||original.retained_progress(),OriginalNativeDecodePoll::retained_progress),Self::NativeFrameSource(original)=>original.call.as_ref().ok().or_else(||original.call.as_ref().err().and_then(|failure|failure.output.as_ref())).map_or_else(||original.retained_progress(),OriginalNativeFrameOutcome::retained_progress),Self::NativeSource(original)=>original.retained_progress(),Self::NativeRetirementSource(original)=>native_retirement_child(original).map_or_else(||original.retained_progress(),|child|child.retained_progress()),Self::Retirement(original)=>original.retained_progress(),Self::RetirementReceiving(original)=>original.retirement.retained_progress(),Self::RetirementNativeReceiving(original)=>original.retirement.retained_progress()}}
 /// 🗨️ Borrows the original semantic text without cloning or formatting.
 pub fn message(&self)->&str{match self{Self::SourceClose(original)=>original.message(),Self::Value(error)=>&error.message,Self::Fault(fault)=>&fault.message,Self::Domain(original)=>original.message(),Self::Receiving(original)=>original.message(),Self::NativeDecoder(original)=>original.cause().map_or_else(||original.primary().message(),|error|error.message.as_ref()),Self::NativeDecoderSource(original)=>original.call.as_ref().ok().or_else(||original.call.as_ref().err().and_then(|failure|failure.output.as_ref())).and_then(OriginalNativeDecodePoll::failure).map_or_else(||original.message(),|failure|failure.cause().map_or_else(||failure.primary().message(),|error|error.message.as_ref())),Self::NativeFrameSource(original)=>original.call.as_ref().ok().or_else(||original.call.as_ref().err().and_then(|failure|failure.output.as_ref())).and_then(OriginalNativeFrameOutcome::failure).map_or_else(||original.message(),OriginalReceivingPrimary::message),Self::NativeSource(original)=>original.message(),Self::NativeRetirementSource(original)=>native_retirement_child(original).map_or_else(||original.message(),|child|child.message()),Self::Retirement(original)=>original.primary().or(original.work_refusal()).or(original.receipt_refusal()).map_or("Original retirement refused",|cause|cause.message.as_ref()),Self::RetirementReceiving(original)=>original.retirement.primary().or(original.retirement.work_refusal()).or(original.retirement.receipt_refusal()).map_or("Original retirement refused",|cause|cause.message.as_ref()),Self::RetirementNativeReceiving(original)=>original.retirement.primary().or(original.retirement.work_refusal()).or(original.retirement.receipt_refusal()).map_or("Original retirement refused",|cause|cause.message.as_ref())}}
}
impl From<OriginalSourceCloseFailure> for OriginalTurnPrimary{fn from(primary:OriginalSourceCloseFailure)->Self{Self::SourceClose(primary)}}
impl From<NativeReceivingFailure> for OriginalTurnPrimary{fn from(primary:NativeReceivingFailure)->Self{Self::NativeDecoder(primary)}}
impl From<ValueError> for OriginalTurnPrimary{fn from(primary:ValueError)->Self{Self::Value(primary)}}
impl From<Fault> for OriginalTurnPrimary{fn from(primary:Fault)->Self{Self::Fault(primary)}}
impl From<OriginalRetirementFailure> for OriginalTurnPrimary{fn from(primary:OriginalRetirementFailure)->Self{Self::Retirement(primary)}}

/// 🪢️ Original semantic, receipt and context refusals move together without cloning or prose conversion.
#[derive(Debug,semio_framework_value_derive::RetireOwned)]
#[value(crate="::semio_framework_value_retained_clone")]
#[value(send_only)]
pub struct OriginalTurnFailure{pub effects:RetainedCloneProgress,pub primary:OriginalTurnPrimary,pub receipt_refusal:Option<ValueError>,pub context_refusal:Option<ValueError>,pub work_refusal:Option<ValueError>}
impl OriginalTurnFailure{
 /// ⛽️ Borrows the independent original work settlement refusal.
 pub fn work_refusal(&self)->Option<&ValueError>{self.work_refusal.as_ref()}
 /// 🧳️ Adopts one original work refusal or returns both owners unchanged.
 pub fn with_work_refusal(mut self,refusal:ValueError)->Result<Self,(Self,ValueError)>{if self.work_refusal.is_some(){return Err((self,refusal))}self.work_refusal=Some(refusal);Ok(self)}
 /// ⏳️ Borrows the complete enclosing effect span independently of its last semantic cause.
 pub fn retained_progress(&self)->RetainedCloneProgress{self.effects}
 /// 🧾️ Records the actual failed child effects while keeping its primary and any receipt refusal.
 pub fn debit_original(primary:impl Into<OriginalTurnPrimary>,cx:&mut impl OriginalFailureContext)->Self{let primary=primary.into();Self{effects:primary.retained_progress(),receipt_refusal:cx.consume_retained(primary.retained_progress()).err(),context_refusal:None,work_refusal:None,primary}}
 /// 🧳️ Borrows the unchanged typed Source close cause.
 pub fn primary_source_close(&self)->Option<&OriginalSourceCloseFailure>{match &self.primary{OriginalTurnPrimary::SourceClose(source)=>Some(source),_=>None}}
 /// 🧭️ The plain semantic fault of a refusal that spent and retained nothing and carries no receipt, context or work refusal, so a boundary can answer it as a typed refusal of one command instead of failing the whole turn.
 pub fn plain_refusal(&self)->Option<&Fault>{let spent=&self.effects;match &self.primary{OriginalTurnPrimary::Fault(fault) if self.receipt_refusal.is_none()&&self.context_refusal.is_none()&&self.work_refusal.is_none()&&spent.copied_items==0&&spent.copied_bytes==0&&spent.retained_capacity_bytes==0&&spent.released_bytes==0=>Some(fault),_=>None}}
 /// 🧳️ Moves a wholly unpaid semantic fault out, or returns the complete original failure unchanged.
 pub fn into_plain_refusal(self)->Result<Fault,Self>{if !self.plain_refusal().is_some_and(|fault|fault.retained_progress()==RetainedCloneProgress::default()){return Err(self)}match self.primary{OriginalTurnPrimary::Fault(fault)=>Ok(fault),_=>unreachable!()}}
 /// 🫴️ Lends only the original native refusal when that is the retained primary.
 pub fn primary_value(&self)->Option<&ValueError>{match &self.primary{OriginalTurnPrimary::Value(error)=>Some(error),_=>None}}
 /// 🫱️ Lends the complete original diagnostic without weakening its owned fields.
 pub fn primary_fault(&self)->Option<&Fault>{match &self.primary{OriginalTurnPrimary::Fault(fault)=>Some(fault),_=>None}}
 /// 🧬️ Lends the full admitted domain source without a diagnostic mirror.
 pub fn primary_domain(&self)->Option<&OriginalDomainPrimary>{match &self.primary{OriginalTurnPrimary::Domain(original)=>Some(original),_=>None}}
 /// 🛬️ Borrows each original construction cause independently of the enclosing receipt failures.
 pub fn primary_receiving(&self)->Option<&OriginalReceivingPrimary>{match &self.primary{OriginalTurnPrimary::Receiving(original)=>Some(original),OriginalTurnPrimary::NativeDecoder(original)=>Some(original.primary()),OriginalTurnPrimary::NativeDecoderSource(original)=>original.call.as_ref().ok().or_else(||original.call.as_ref().err().and_then(|failure|failure.output.as_ref())).and_then(OriginalNativeDecodePoll::failure).map(NativeReceivingFailure::primary),OriginalTurnPrimary::NativeFrameSource(original)=>original.call.as_ref().ok().or_else(||original.call.as_ref().err().and_then(|failure|failure.output.as_ref())).and_then(OriginalNativeFrameOutcome::failure),_=>None}}
 /// ♻️ Borrows every original retirement cause, including its retained nested child.
 pub fn primary_retirement(&self)->Option<&OriginalRetirementFailure>{match &self.primary{OriginalTurnPrimary::Retirement(original)=>Some(original),_=>None}}
 /// 🔎️ Names the semantic cause as `code: message` (Fault params appended) for a boundary that can only carry the tag.
 pub fn diagnostic(&self)->String{
  let code=match &self.primary{OriginalTurnPrimary::Fault(fault)=>fault.code.0.clone(),OriginalTurnPrimary::Value(error)=>format!("{:?}",error.kind),OriginalTurnPrimary::Domain(original)=>original.code().to_owned(),_=>"original-turn".to_owned()};
  let mut text=format!("{code}: {}",self.primary.message());
  let cause=match &self.primary{
   OriginalTurnPrimary::Value(error)=>Some(error),
   OriginalTurnPrimary::Receiving(original)=>original.refusal(),
   OriginalTurnPrimary::NativeDecoder(original)=>original.cause().or_else(||original.primary().refusal()),
   OriginalTurnPrimary::Retirement(original)=>original.primary().or(original.work_refusal()).or(original.receipt_refusal()),
   OriginalTurnPrimary::RetirementReceiving(original)=>original.retirement.primary().or(original.retirement.work_refusal()).or(original.retirement.receipt_refusal()),
   OriginalTurnPrimary::RetirementNativeReceiving(original)=>original.retirement.primary().or(original.retirement.work_refusal()).or(original.retirement.receipt_refusal()),
   OriginalTurnPrimary::SourceClose(OriginalSourceCloseFailure::Value(error))=>Some(error),
   OriginalTurnPrimary::SourceClose(OriginalSourceCloseFailure::Cancellation(semio_framework_async::CancelTokenRetirementError::Refused(error)))=>Some(error),
   OriginalTurnPrimary::SourceClose(OriginalSourceCloseFailure::Retirement(original))=>original.primary().or(original.work_refusal()).or(original.receipt_refusal()),
   OriginalTurnPrimary::NativeDecoderSource(original)=>original.call.as_ref().ok().or_else(||original.call.as_ref().err().and_then(|failure|failure.output.as_ref())).and_then(OriginalNativeDecodePoll::failure).and_then(|failure|failure.cause().or_else(||failure.primary().refusal())).or(original.source_refusal.as_ref()).or(original.scope_refusal.as_ref()).or(original.observation_refusal.as_ref()).or(original.settlement_refusal.as_ref()).or_else(||original.call.as_ref().err().and_then(|failure|failure.operation.as_ref().or(failure.context.as_ref()).or(failure.receipt_refusal.as_ref()))),
   OriginalTurnPrimary::NativeFrameSource(original)=>original.call.as_ref().ok().or_else(||original.call.as_ref().err().and_then(|failure|failure.output.as_ref())).and_then(OriginalNativeFrameOutcome::failure).and_then(OriginalReceivingPrimary::refusal).or_else(||native_scope_refusal(original)),
   OriginalTurnPrimary::NativeSource(original)=>native_scope_refusal(original),
   OriginalTurnPrimary::NativeRetirementSource(original)=>native_retirement_child(original).and_then(|child|child.refusal()).or_else(||native_scope_refusal(original)),
   _=>None,
  };
  if let Some(scope)=cause.and_then(ValueError::scope){text.push_str(" [");text.push_str(scope);text.push(']');}
  if let OriginalTurnPrimary::Fault(fault)=&self.primary{if let Some(params)=fault.params.as_deref(){for(name,value)in &params.0{text.push_str(&format!(" {name}={value}"))}}}
  text
 }
}
impl From<semio_framework_job_receiving::OriginalNativeReceivingOutcome> for OriginalTurnFailure{fn from(original:semio_framework_job_receiving::OriginalNativeReceivingOutcome)->Self{Self::from(OriginalTurnPrimary::NativeSource(original))}}
impl From<ValueError> for OriginalTurnFailure{
 fn from(primary:ValueError)->Self{Self{effects:primary.retained_progress(),primary:primary.into(),receipt_refusal:None,context_refusal:None,work_refusal:None}}
}
impl From<Fault> for OriginalTurnFailure{fn from(primary:Fault)->Self{Self{effects:primary.retained_progress(),primary:primary.into(),receipt_refusal:None,context_refusal:None,work_refusal:None}}}
impl From<OriginalSourceCloseFailure> for OriginalTurnFailure{fn from(primary:OriginalSourceCloseFailure)->Self{Self::from(OriginalTurnPrimary::SourceClose(primary))}}
impl From<OriginalRetirementFailure> for OriginalTurnFailure{fn from(primary:OriginalRetirementFailure)->Self{Self::from(OriginalTurnPrimary::Retirement(primary))}}
impl From<semio_framework_value_native_owned::native_decoding::NativeConstructionStepFailure<ValueError>> for OriginalTurnFailure {
 fn from(failure:semio_framework_value_native_owned::native_decoding::NativeConstructionStepFailure<ValueError>)->Self {
  let primary=OriginalReceivingPrimary::from_fields(failure.primary,None,None,None,None,None,None,None,None,failure.progress);
  Self { effects:failure.progress,primary:OriginalTurnPrimary::Receiving(primary),receipt_refusal:failure.receipt_refusal,context_refusal:None,work_refusal:None }
 }
}
impl From<semio_framework_value_native_owned::native_decoding::NativeConstructionStepFailure<OriginalReceivingPrimary>> for OriginalTurnFailure {
 fn from(failure:semio_framework_value_native_owned::native_decoding::NativeConstructionStepFailure<OriginalReceivingPrimary>)->Self {
  let mut primary=failure.primary.unwrap_or(OriginalReceivingPrimary::from_fields(None,None,None,None,None,None,None,None,None,failure.progress));primary.progress=failure.progress;
  Self { effects:failure.progress,primary:OriginalTurnPrimary::Receiving(primary),receipt_refusal:failure.receipt_refusal,context_refusal:None,work_refusal:None }
 }
}


impl From<OriginalTurnPrimary> for OriginalTurnFailure{fn from(primary:OriginalTurnPrimary)->Self{Self{effects:primary.retained_progress(),primary,receipt_refusal:None,context_refusal:None,work_refusal:None}}}

#[path="📦️frame/🦀️.rs"]
mod return_frame;
pub use return_frame::{OriginalReturnFrame,OriginalReturnPayload};

#[path="🫴️projection/📸️snapshot/🦀️.rs"]
mod native_snapshot_projection;
pub use native_snapshot_projection::{OriginalNativeSnapshotFailure,project_original_native_snapshot_failure,key_original_native_snapshot_failure};

#[path="🫴️projection/🔤️json/🦀️.rs"]
mod json_failure_projection;
pub use json_failure_projection::{OriginalJsonFailure,project_original_json_failure,key_original_json_failure};

#[cfg(test)]
#[path="🧪️tests/🔎️scope.rs"]
mod scoped_close_diagnostic_tests;
