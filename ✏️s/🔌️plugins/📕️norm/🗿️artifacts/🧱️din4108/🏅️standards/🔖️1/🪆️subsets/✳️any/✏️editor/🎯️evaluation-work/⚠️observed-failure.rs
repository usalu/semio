//! 🧯️ Paid domain projection of the complete direct observed Source failure.
use super::ObservedSource;
use semio_framework_job::{OriginalDomainFailure,OriginalDomainProjection,OriginalDomainView as View};
use semio_framework_value::{Number,RetainedCloneProgress,RetainedCloneStep,ValueError};
use semio_framework_value::native_decoding::NativeReceivingFailure;
use semio_framework_value::retirement::{RetireOwned,RetirementSupport};

pub(super) struct ObservedFailure { pub original: ObservedSource }
impl std::fmt::Debug for ObservedFailure {
  fn fmt(&self, f:&mut std::fmt::Formatter<'_>)->std::fmt::Result { f.debug_struct("ObservedFailure").finish_non_exhaustive() }
}
impl RetireOwned for ObservedFailure {
  type RetirementCursor = <ObservedSource as RetireOwned>::RetirementCursor;
  fn retirement_ready(&self)->bool { self.original.retirement_ready() }
  fn retirement_seed(self)->Self::RetirementCursor { self.original.retirement_seed() }
  fn retirement_birth_bytes(&self)->Option<usize> { self.original.retirement_birth_bytes() }
  fn controlled_retirement_supported()->bool { <ObservedSource as RetireOwned>::controlled_retirement_supported() }
  fn controlled_retirement_supported_in(path:&RetirementSupport<'_>)->bool { path.supports::<ObservedSource>() }
}
impl OriginalDomainFailure for ObservedFailure {
  fn domain_code(&self)->&str { "din4108.observed-source" }
  fn domain_message(&self)->&str { self.original.message() }
  fn domain_retained_progress(&self)->RetainedCloneProgress { Default::default() }
}

/// 🔎️ Tests the resident original without moving its Source or child failures.
pub(super) fn failed(original:&ObservedSource)->bool {
  source_refused(original)
    || original.retained_output().is_some_and(|value| { let (_,_,_,failure,observation)=value.poll().observation();failure.is_some()||observation.is_some() })
}
fn source_refused<T>(original:&semio_framework_job::OriginalNativeReceivingOutcome<T>)->bool { original.is_refused() }
fn invalid()->ValueError { ValueError::invariant("DIN observed failure projection path changed") }
#[derive(Clone,Copy)]
enum Node<'a> {
  Source(&'a ObservedSource), Poll(&'a semio_framework_job::OriginalObservedReceivingPoll),
  Decoder(&'a NativeReceivingFailure), Error(&'a ValueError), Progress(RetainedCloneProgress),
  Bool(bool), Text(&'a str), UInt(u64),
}
impl<'a> Node<'a> {
  fn fields(self)->Result<[Option<(&'static str,Node<'a>)>;10],ValueError> {
    Ok(match self {
      Self::Source(source)=>{
        let call=source.call.as_ref().err();
        [Some(("callSucceeded",Self::Bool(source.call.is_ok()))),call.map(|value|("outputPresent",Self::Bool(value.output.is_some()))),
         call.and_then(|value|value.operation.as_ref()).map(|value|("operation",Self::Error(value))),
         call.and_then(|value|value.context.as_ref()).map(|value|("context",Self::Error(value))),
         call.and_then(|value|value.receipt_refusal.as_ref()).map(|value|("receiptRefusal",Self::Error(value))),
         source.source_refusal.as_ref().map(|value|("sourceRefusal",Self::Error(value))),
         source.scope_refusal.as_ref().map(|value|("scopeRefusal",Self::Error(value))),
         source.observation_refusal.as_ref().map(|value|("observationRefusal",Self::Error(value))),
         source.settlement_refusal.as_ref().map(|value|("settlementRefusal",Self::Error(value))),
         source.retained_output().map(|value|("poll",Self::Poll(value)))]
      },
      Self::Poll(value)=>{
        let (pending,work,step,failure,observation)=value.poll().observation();
        let status=if pending { "pending" } else if failure.is_some() { "failed" } else if matches!(step,Some(RetainedCloneStep::Complete(_))) { "complete" } else { "progress" };
        [Some(("status",Self::Text(status))),Some(("work",Self::UInt(u64::try_from(work).map_err(|_|invalid())?))),
         Some(("sourceSettled",Self::Bool(value.source_settled()))),step.map(|step|("retainedProgress",Self::Progress(step.progress()))),
         failure.map(|error|("failure",Self::Decoder(error))),observation.map(|error|("observationRefusal",Self::Error(error))),None,None,None,None]
      },
      Self::Progress(value)=>[Some(("copiedItems",Self::UInt(value.copied_items as u64))),Some(("copiedBytes",Self::UInt(value.copied_bytes as u64))),Some(("retainedCapacityBytes",Self::UInt(value.retained_capacity_bytes as u64))),Some(("releasedBytes",Self::UInt(value.released_bytes as u64))),None,None,None,None,None,None],
      _=>return Err(invalid()),
    })
  }
}
fn field<'a>(node:Node<'a>, index:usize)->Result<(&'static str,Node<'a>),ValueError> { node.fields()?.into_iter().flatten().nth(index).ok_or_else(invalid) }
fn view<'a>(node:Node<'a>, path:&[usize])->Result<View<'a>,ValueError> {
  match node {
    Node::Error(error)=>semio_framework_job::project_original_value_error(error,path),
    Node::Decoder(error)=>semio_framework_job::project_original_native_decoder_failure(error,path),
    Node::Bool(value) if path.is_empty()=>Ok(View::IntrinsicBool(value)),
    Node::Text(value) if path.is_empty()=>Ok(View::IntrinsicText(value)),
    Node::UInt(value) if path.is_empty()=>Ok(View::IntrinsicNumber(Number::UInt(value))),
    Node::Source(_) | Node::Poll(_) | Node::Progress(_) => match path.split_first() {
      None=>Ok(View::IntrinsicObject(node.fields()?.into_iter().flatten().count())),
      Some((&index,rest))=>view(field(node,index)?.1,rest),
    },
    _=>Err(invalid()),
  }
}
fn key<'a>(node:Node<'a>,path:&[usize],index:usize)->Result<&'a str,ValueError> {
  match node {
    Node::Error(error)=>semio_framework_job::key_original_value_error(error,path,index),
    Node::Decoder(error)=>semio_framework_job::key_original_native_decoder_failure(error,path,index),
    Node::Source(_) | Node::Poll(_) | Node::Progress(_) => match path.split_first() {
      None=>Ok(field(node,index)?.0),Some((&field_index,rest))=>key(field(node,field_index)?.1,rest,index),
    },
    _=>Err(invalid()),
  }
}
impl OriginalDomainProjection for ObservedFailure {
  fn projection_identity(&self)->usize { self as *const Self as usize }
  fn projection_view(&self,path:&[usize])->Result<View<'_>,ValueError> { view(Node::Source(&self.original),path) }
  fn projection_key(&self,path:&[usize],index:usize)->Result<&str,ValueError> { key(Node::Source(&self.original),path,index) }
}

#[cfg(test)]
mod tests {
  use super::*;
  use semio_framework_job::{OriginalDomainProjection,OriginalDomainReservation,OriginalDomainView,admit_original_domain_failure};
  use semio_framework_value::{ValueRefusalKind,native_decoding::NativeCallFailure};

  #[test]
  fn scope_refusal_alone_blocks_success() {
    let mut original=semio_framework_job::OriginalNativeReceivingOutcome { call:Ok(()),source_refusal:None,scope_refusal:None,observation_refusal:None,settlement_refusal:None };
    assert!(!source_refused(&original));
    original.scope_refusal=Some(ValueError::literal(ValueRefusalKind::InvariantViolated,"scope denied"));
    assert!(source_refused(&original));
    assert_eq!(original.message(),"scope denied");
  }

  #[test]
  fn paid_observed_failure_retains_all_original_causes() {
    let law:serde_json::Value=serde_json::from_str(include_str!("🧪️tests/observed-failure.json")).unwrap();
    let value=|message| ValueError::literal(ValueRefusalKind::InvariantViolated,message);
    let original:ObservedSource=semio_framework_job::OriginalNativeReceivingOutcome {
      call:Err(NativeCallFailure { output:None,operation:Some(value("original operation refusal")),context:Some(value("original context refusal")),receipt_refusal:Some(value("original receipt refusal")) }),
      source_refusal:Some(value("original source refusal")),scope_refusal:Some(value("original scope refusal")),observation_refusal:Some(value("original observation refusal")),settlement_refusal:Some(value("original settlement refusal")),
    };
    assert!(failed(&original));
    let mut source=Some(ObservedFailure{original});let mut reservation=OriginalDomainReservation::<ObservedFailure>::new();
    let mut scope=semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
    assert!(reservation.prepare(scope.cx()).unwrap());
    let callback=reservation.with_body(scope.cx(),|_,_|Err::<(),_>(value("original outer callback refusal").into())).unwrap();
    assert!(callback.is_none());assert!(reservation.pending());
    let mut short=scope.cx().retained_grant();short.maximum_copy_bytes=0;
    let denied=scope.cx().with_retained_loan(short,|cx|reservation.capture_original(cx,||source.take().unwrap())).unwrap();
    assert!(!denied);assert!(source.is_some());
    assert!(reservation.capture_original(scope.cx(),||source.take().unwrap()).unwrap());assert!(source.is_none());
    let failure=admit_original_domain_failure(&mut reservation,scope.cx()).unwrap().expect("paid publication");
    assert!(reservation.terminal_is_empty());let domain=failure.primary_domain().expect("original domain owner");let projection=domain.projection();
    assert_eq!(projection.projection_key(&[],0).unwrap(),"original");assert_eq!(projection.projection_key(&[],1).unwrap(),"callbackRefusal");
    assert!(matches!(projection.projection_view(&[1, 0, 1, 1]).unwrap(), OriginalDomainView::IntrinsicText(text) if Some(text) == law["callback"].as_str()));
    for (index,key,expected) in [(2,"operation","operation"),(3,"context","context"),(4,"receiptRefusal","receipt"),(5,"sourceRefusal","source"),(6,"scopeRefusal","scope"),(7,"observationRefusal","observation"),(8,"settlementRefusal","settlement")] {
      assert_eq!(projection.projection_key(&[0],index).unwrap(),key);
      assert!(matches!(projection.projection_view(&[0,index,1]).unwrap(),OriginalDomainView::IntrinsicText(text) if Some(text)==law[expected].as_str()));
    }
    assert_eq!(domain.message(),law["source"].as_str().unwrap());
    scope.retire_failure(failure);
  }
}
