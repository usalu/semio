//! 🧪️ The original candidate and inverse reach the publication slots without cloning.

use super::*;
use crate::standards::v1::subsets::any::schema::mutations::delete_node::DeleteNode;
use crate::standards::v1::subsets::any::schema::preparation::create_node_preparation::Puzzle2dCreateNodePlan;
use semio_framework_value::retained_clone::RetainedCloneGrant;
use semio_s_artifact_puzzle_2d_records::standards::v1::subsets::any::schema::testkit as custody;

fn grant(d:RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth}}

#[test]
fn original_candidate_and_inverse_reach_the_exact_publication_slots(){
    let law:serde_json::Value=serde_json::from_str(include_str!("cases.json")).unwrap();
    let mut candidate=Some(Puzzle2dCreateNodeCandidate{plan:Puzzle2dCreateNodePlan{disposition:Puzzle2dCreateNodeDisposition::Changed,position:Some(0)},snapshot:Some(Puzzle2dSnapshot::default())});
    let expected=serde_json::to_value(candidate.as_ref().unwrap().snapshot.as_ref().unwrap()).unwrap();
    let mutation=Puzzle2dMutation::DeleteNode(DeleteNode{id:"original-row".into()});let mut paged=Some(Inverse::from(vec![mutation.clone()]));let mut row=None;let mut inverse=None;let mut typed=None;let mut post=None;let mut owner=CreateOutputPreparation::default();
    let mut turns=0;
    for _ in 0..256{
        let slots=CreateOutputSlots{candidate:&mut candidate,paged:&mut paged,row:&mut row,inverse:&mut inverse,typed:&mut typed,post:&mut post};
        let Some((demand,work))=owner.advance_demand(&slots).unwrap() else{break};let permit=grant(demand);
        if demand.copy_bytes>0{let mut short=permit;short.maximum_copy_bytes-=1;let denied=custody::run(short,|effect|owner.advance(slots,effect));assert_eq!(denied.work,0);assert_eq!(denied.result.unwrap().progress(),RetainedCloneProgress::default());}
        let slots=CreateOutputSlots{candidate:&mut candidate,paged:&mut paged,row:&mut row,inverse:&mut inverse,typed:&mut typed,post:&mut post};
        let turn=custody::run(permit,|effect|owner.advance(slots,effect));assert!(turn.work<=u128::from(work));assert!(turn.result.unwrap().progress().fits(permit));turns+=1;
    }
    let slots=CreateOutputSlots{candidate:&mut candidate,paged:&mut paged,row:&mut row,inverse:&mut inverse,typed:&mut typed,post:&mut post};assert!(owner.advance_demand(&slots).unwrap().is_none());
    let slots=CreateOutputSlots{candidate:&mut candidate,paged:&mut paged,row:&mut row,inverse:&mut inverse,typed:&mut typed,post:&mut post};let(mut forward,mut authority,mut factories,mut snapshots)=(None,None,None,None);assert!(owner.publication_inputs(slots,&mut forward,&mut authority,&mut factories,&mut snapshots).is_err());
    let(d,w)=owner.cancel_demand();let released=custody::run(grant(d),|effect|owner.cancel(effect));assert_eq!(released.work,u128::from(w));assert!(matches!(released.result.unwrap(),RetainedCloneStep::Complete(_)));
    assert!(turns>=law["minimumTurns"].as_u64().unwrap() as usize);assert!(candidate.is_none()&&paged.is_none()&&row.is_none()&&typed.is_none());assert_eq!(inverse,Some(vec![mutation]));let post=post.unwrap();assert!(post.value.get().is_none());assert_eq!(serde_json::to_value(post.typed()).unwrap(),expected);assert!(owner.terminal_is_empty());
}

#[test]
fn cancelled_arc_birth_releases_only_the_empty_backing(){
    let mut candidate=Some(Puzzle2dCreateNodeCandidate{plan:Puzzle2dCreateNodePlan{disposition:Puzzle2dCreateNodeDisposition::Changed,position:Some(0)},snapshot:Some(Puzzle2dSnapshot::default())});
    let original=serde_json::to_value(candidate.as_ref().unwrap().snapshot.as_ref().unwrap()).unwrap();let mutation=Puzzle2dMutation::DeleteNode(DeleteNode{id:"original-row".into()});
    let mut paged=Some(Inverse::from(vec![mutation.clone()]));let mut row=None;let mut inverse=None;let mut typed=None;let mut post=None;let mut owner=CreateOutputPreparation::default();
    let slots=CreateOutputSlots{candidate:&mut candidate,paged:&mut paged,row:&mut row,inverse:&mut inverse,typed:&mut typed,post:&mut post};let(d,w)=owner.advance_demand(&slots).unwrap().unwrap();
    let bound=custody::run(grant(d),|effect|owner.advance(slots,effect));assert_eq!(bound.work,u128::from(w));assert!(bound.result.unwrap().progress().copied_bytes>0);
    let mut foreign=Some(Puzzle2dCreateNodeCandidate{plan:Puzzle2dCreateNodePlan{disposition:Puzzle2dCreateNodeDisposition::Changed,position:Some(0)},snapshot:Some(Puzzle2dSnapshot::default())});let swapped=CreateOutputSlots{candidate:&mut foreign,paged:&mut paged,row:&mut row,inverse:&mut inverse,typed:&mut typed,post:&mut post};assert!(owner.advance_demand(&swapped).is_err());
    let slots=CreateOutputSlots{candidate:&mut candidate,paged:&mut paged,row:&mut row,inverse:&mut inverse,typed:&mut typed,post:&mut post};let(d,w)=owner.advance_demand(&slots).unwrap().unwrap();
    let born=custody::run(grant(d),|effect|owner.advance(slots,effect));assert_eq!(born.work,u128::from(w));assert!(born.result.unwrap().progress().retained_capacity_bytes>0);assert!(!owner.terminal_is_empty());
    let(d,w)=owner.cancel_demand();let mut short=grant(d);short.maximum_release_bytes-=1;let denied=custody::run(short,|effect|owner.cancel(effect));assert_eq!(denied.work,0);assert_eq!(denied.result.unwrap().progress(),RetainedCloneProgress::default());
    let returned=custody::run(grant(d),|effect|owner.cancel(effect));assert_eq!(returned.work,u128::from(w));assert!(returned.result.unwrap().progress().released_bytes>0);assert!(!owner.terminal_is_empty());
    let(d,w)=owner.cancel_demand();let unbound=custody::run(grant(d),|effect|owner.cancel(effect));assert_eq!(unbound.work,u128::from(w));assert!(matches!(unbound.result.unwrap(),RetainedCloneStep::Complete(_)));assert!(owner.terminal_is_empty());
    assert_eq!(serde_json::to_value(candidate.unwrap().snapshot.unwrap()).unwrap(),original);assert_eq!(paged.unwrap().len(),1);assert!(row.is_none()&&inverse.is_none()&&typed.is_none()&&post.is_none());
}

#[test]
fn unchanged_candidate_keeps_its_original_post_and_inverse_unclaimed(){
    let mut candidate=Some(Puzzle2dCreateNodeCandidate{plan:Puzzle2dCreateNodePlan{disposition:Puzzle2dCreateNodeDisposition::DuplicateId,position:None},snapshot:None});
    let mut paged=Some(Inverse::from(vec![Puzzle2dMutation::DeleteNode(DeleteNode{id:"original-row".into()})]));let mut row=None;let mut inverse=None;let mut typed=None;let mut post=None;let owner=CreateOutputPreparation::default();
    let slots=CreateOutputSlots{candidate:&mut candidate,paged:&mut paged,row:&mut row,inverse:&mut inverse,typed:&mut typed,post:&mut post};assert!(owner.advance_demand(&slots).is_err());
    assert!(candidate.is_some()&&paged.is_some()&&row.is_none()&&inverse.is_none()&&typed.is_none()&&post.is_none());assert!(owner.terminal_is_empty());
}
