//! 🧪️ Exact native failure ownership survives a funded handback.
use super::*;
use semio_framework_value::{OriginalRetirementFailure,RetainedWorkPoll,retirement::controlled::ControlledRetirement};
use crate::standards::v1::subsets::any::schema::testkit;

fn grant(d:RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth}}

#[test]
fn paid_claim_and_handback_keep_the_original_failure_owner(){
    let error=ValueError::new(ValueRefusalKind::InvalidValue,String::from("original receiving failure"));
    let address=error.message.as_ptr();
    let mut source=Some(NativeReceivingFailure::from(error));
    let mut custody=FailureCustody::default();
    let demand=custody.claim_demand().unwrap().0;
    let mut denied=grant(demand);denied.maximum_copy_bytes=0;
    let turn=testkit::driven(denied,|effect|{let turn=custody.claim(&mut source,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map_err(OriginalRetirementFailure::from),work:turn.work})});
    assert_eq!(turn.work,0);assert!(source.is_some());assert!(custody.terminal_is_empty());
    let turn=testkit::driven(grant(demand),|effect|{let turn=custody.claim(&mut source,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map_err(OriginalRetirementFailure::from),work:turn.work})});
    assert!(matches!(turn.result.unwrap(),RetainedCloneStep::Complete(_)));assert!(source.is_none());assert_eq!(custody.kind(),Some(ValueRefusalKind::InvalidValue));
    let demand=custody.take_demand().unwrap().0;
    let mut denied=grant(demand);denied.maximum_copy_bytes=0;
    let turn=testkit::driven(denied,|effect|{let turn=custody.take(&mut source,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map_err(OriginalRetirementFailure::from),work:turn.work})});
    assert_eq!(turn.work,0);assert!(source.is_none());assert_eq!(custody.kind(),Some(ValueRefusalKind::InvalidValue));
    let turn=testkit::driven(grant(demand),|effect|{let turn=custody.take(&mut source,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map_err(OriginalRetirementFailure::from),work:turn.work})});
    assert!(matches!(turn.result.unwrap(),RetainedCloneStep::Complete(_)));assert!(custody.terminal_is_empty());
    let failure=source.take().unwrap();assert_eq!(failure.cause().unwrap().message.as_ptr(),address);
    let mut close=match ControlledRetirement::new(failure){Ok(close)=>close,Err((error,_))=>panic!("{error:?}")};
    for _ in 0..100_000{if close.terminal_is_empty(){break;}let d=close.next_demand(4096).unwrap();testkit::close_turn(grant(d),|effect|close.step(4096,effect)).unwrap();}
    assert!(close.terminal_is_empty());
}
