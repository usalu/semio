//! 🧪️ Candidate receiving preserves independently owned native refusal causes.

use super::*;
use semio_framework_value::native_decoding::NativeReceivingEffectFailure;

#[test]
fn candidate_receiving_keeps_independent_native_failure_causes(){
    let receiving=OriginalReceivingPrimary::from_fields(Some(ValueError::invariant("receiving")),None,None,Some(ValueError::invariant("receiving-work")),None,Some(OriginalRetirementFailure::from(ValueError::invariant("receiving-child"))),None,None,None,Default::default());
    let failure=NativeReceivingEffectFailure{child:Some(OriginalRetirementFailure::from(ValueError::invariant("child"))),producer_refusal:Some(ValueError::invariant("producer")),work_refusal:Some(ValueError::invariant("work")),receiving};
    let NativeReceivingFailure::RetirementEffect(failure)=NativeReceivingFailure::from(failure) else{panic!("candidate changed its native failure domain")};
    assert_eq!(failure.child.as_ref().unwrap().primary().unwrap().message,"child");
    assert_eq!(failure.producer_refusal.as_ref().unwrap().message,"producer");
    assert_eq!(failure.work_refusal.as_ref().unwrap().message,"work");
    assert_eq!(failure.receiving.primary.as_ref().unwrap().message,"receiving");
    assert_eq!(failure.receiving.work_refusal.as_ref().unwrap().message,"receiving-work");
    assert_eq!(failure.receiving.retirement_failure.as_ref().unwrap().primary().unwrap().message,"receiving-child");
}

#[test]
fn cancelled_scalar_candidate_moves_and_clears_only_with_its_paid_grants(){
    use crate::standards::v1::subsets::any::schema::preparation::create_node_preparation::{Puzzle2dCreateNodeDisposition,Puzzle2dCreateNodePlan};
    use semio_s_artifact_puzzle_2d_records::standards::v1::subsets::any::schema::testkit as custody;
    fn grant(d:RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth}}
    let mut input=Some(Puzzle2dCreateNodeCandidate{plan:Puzzle2dCreateNodePlan{disposition:Puzzle2dCreateNodeDisposition::DuplicateId,position:None},snapshot:None});let mut owner=CandidateOutputCancel::default();
    let(d,w)=owner.admit_demand().unwrap();let mut short=grant(d);short.maximum_copy_bytes-=1;
    let denied=custody::run(short,|effect|owner.admit(&mut input,effect));assert_eq!(denied.work,0);assert_eq!(denied.result.unwrap().progress(),RetainedCloneProgress::default());assert!(input.is_some());assert!(owner.terminal_is_empty());
    let admitted=custody::run(grant(d),|effect|owner.admit(&mut input,effect));assert_eq!(admitted.work,u128::from(w));assert!(matches!(admitted.result.unwrap(),RetainedCloneStep::Complete(_)));assert!(input.is_none());assert!(!owner.terminal_is_empty());
    let(d,w)=owner.demand(4096).unwrap();semio_framework_value_clone_source_testing::drive::warm();let done=semio_framework_value_clone_source_testing::drive::drive_reply::<RetainedCloneStep,OriginalRetirementFailure>(grant(d),w,|r|match r{Ok(step)=>step.progress(),Err(error)=>error.retained_progress()},|effect,reply,recover|owner.step_into(4096,None,effect,reply,recover));
    assert_eq!(done.work,u128::from(w));assert!(matches!(done.result.unwrap(),RetainedCloneStep::Complete(_)));assert!(owner.terminal_is_empty());
}
