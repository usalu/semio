//! 🧳️ Nested failure remains whole while the narrower parent borrows its primary.

use crate::failure_custody::FailureCustody;
use semio_framework_value::{OriginalReceivingPrimary,OriginalRetirementFailure,RetainedWorkOutcome,RetainedWorkPoll,RetirementDemand,ValueError,ValueRefusalKind,retirement::controlled::ControlledRetirement};
use semio_framework_value::native_decoding::{NativeReceivingEffectFailure,NativeReceivingFailure};
use semio_framework_value::retained_clone::{RetainedCloneGrant,RetainedCloneStep};
use crate::standards::v1::subsets::any::schema::testkit;

fn grant(d:RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth}}

#[test]
fn nested_failure_handback_keeps_parent_view_and_independent_cause_identity(){
    let law:serde_json::Value=serde_json::from_str(include_str!("2d-failure-parent-boundary.json")).unwrap();
    let value=|key:&str|ValueError::new(ValueRefusalKind::InvalidValue,law[key].as_str().unwrap().to_string());
    let (parent,child,producer,work)=(value("primary"),value("child"),value("producer"),value("work"));
    let addresses=[parent.message.as_ptr(),child.message.as_ptr(),producer.message.as_ptr(),work.message.as_ptr()];
    let failure=NativeReceivingFailure::from(NativeReceivingEffectFailure::<ValueError>{receiving:OriginalReceivingPrimary::from(parent),child:Some(child),producer_refusal:Some(producer),work_refusal:Some(work)});
    let mut source=Some(failure);let mut custody=FailureCustody::default();let demand=custody.claim_demand().unwrap().0;
    let short=RetainedCloneGrant{maximum_copy_bytes:demand.copy_bytes-1,..grant(demand)};
    let outcome=testkit::driven(short,|effect|{let turn=custody.claim(&mut source,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map_err(OriginalRetirementFailure::from),work:turn.work})});
    assert_eq!(outcome.work,0);assert!(source.is_some());assert!(custody.terminal_is_empty());
    let outcome=testkit::driven(grant(demand),|effect|{let turn=custody.claim(&mut source,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map_err(OriginalRetirementFailure::from),work:turn.work})});
    assert!(matches!(outcome.result.unwrap(),RetainedCloneStep::Complete(_)));assert_eq!(outcome.work,1);assert!(source.is_none());
    let borrowed:&OriginalReceivingPrimary=custody.failure().unwrap().primary();assert_eq!(borrowed.primary.as_ref().unwrap().message.as_ptr(),addresses[0]);
    let demand=custody.take_demand().unwrap().0;let short=RetainedCloneGrant{maximum_copy_bytes:demand.copy_bytes-1,..grant(demand)};
    let outcome=testkit::driven(short,|effect|{let turn=custody.take(&mut source,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map_err(OriginalRetirementFailure::from),work:turn.work})});
    assert_eq!(outcome.work,0);assert!(source.is_none());assert_eq!(custody.failure().unwrap().primary().primary.as_ref().unwrap().message.as_ptr(),addresses[0]);
    let outcome=testkit::driven(grant(demand),|effect|{let turn=custody.take(&mut source,effect);RetainedWorkPoll::Complete(RetainedWorkOutcome{result:turn.result.map_err(OriginalRetirementFailure::from),work:turn.work})});
    assert!(matches!(outcome.result.unwrap(),RetainedCloneStep::Complete(_)));assert_eq!(outcome.work,1);assert!(custody.terminal_is_empty());
    let failure=source.take().unwrap();match &failure{NativeReceivingFailure::ValueEffect(original)=>{assert_eq!(original.receiving.primary.as_ref().unwrap().message.as_ptr(),addresses[0]);assert_eq!(original.child.as_ref().unwrap().message.as_ptr(),addresses[1]);assert_eq!(original.producer_refusal.as_ref().unwrap().message.as_ptr(),addresses[2]);assert_eq!(original.work_refusal.as_ref().unwrap().message.as_ptr(),addresses[3]);},_=>panic!("failure domain changed")};
    let mut close=match ControlledRetirement::new(failure){Ok(close)=>close,Err((error,_))=>panic!("{error:?}")};
    for _ in 0..100_000{if close.terminal_is_empty(){break}let d=close.next_demand(4096).unwrap();testkit::close_turn(grant(d),|effect|close.step(4096,effect)).unwrap();}assert!(close.terminal_is_empty());
}
