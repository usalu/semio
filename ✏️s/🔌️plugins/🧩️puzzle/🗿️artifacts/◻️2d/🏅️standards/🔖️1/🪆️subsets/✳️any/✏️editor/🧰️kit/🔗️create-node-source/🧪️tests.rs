//! 🧪️ The original mutation enters and leaves the Store source pair only under its exact grant.

use super::Puzzle2dCreateNodeSources;
use crate::standards::v1::subsets::any::schema::mutations::{CreateNode,Puzzle2dMutation};
use crate::standards::v1::subsets::any::schema::records::Puzzle2dNode;
use semio_framework_value::retained_clone::{RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep};
use semio_s_artifact_puzzle_2d_records::standards::v1::subsets::any::schema::testkit as custody;

#[test]
fn create_node_source_pair_retains_the_original_until_paid_return() {
    let fixture:serde_json::Value=serde_json::from_str(include_str!("source-cases.json")).unwrap();
    let original=Puzzle2dMutation::CreateNode(CreateNode{node:Puzzle2dNode::default(),index:Some(2)});
    let mut input=Some(original.clone());let mut owner=Puzzle2dCreateNodeSources::default();
    let (demand,work)=Puzzle2dCreateNodeSources::mutation_transfer_demand();let permit=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
    let mut short=permit;short.maximum_copy_bytes-=1;
    let denied=custody::run(short,|effect|owner.install_mutation(&mut input,effect));assert_eq!(denied.work,0);assert!(matches!(denied.result.unwrap(),RetainedCloneStep::Progress(progress) if progress==RetainedCloneProgress::default()));
    assert_eq!(input.is_some(),fixture["cases"][0]["input"].as_bool().unwrap());assert_eq!(!owner.mutation().is_empty(),fixture["cases"][0]["held"].as_bool().unwrap());
    let installed=custody::run(permit,|effect|owner.install_mutation(&mut input,effect));assert_eq!(installed.work,u128::from(work));assert!(matches!(installed.result.unwrap(),RetainedCloneStep::Complete(_)));
    assert_eq!(input.is_some(),fixture["cases"][1]["input"].as_bool().unwrap());assert_eq!(!owner.mutation().is_empty(),fixture["cases"][1]["held"].as_bool().unwrap());
    let returned=custody::run(permit,|effect|owner.return_mutation(&mut input,effect));assert_eq!(returned.work,u128::from(work));assert!(matches!(returned.result.unwrap(),RetainedCloneStep::Complete(_)));
    assert_eq!(input.is_some(),fixture["cases"][2]["input"].as_bool().unwrap());assert_eq!(!owner.mutation().is_empty(),fixture["cases"][2]["held"].as_bool().unwrap());assert_eq!(input,Some(original));assert!(owner.terminal_is_empty());
}

#[test]
fn cancelled_snapshot_capture_returns_the_same_registry_lease(){
    use crate::editor::puzzle2d::snapshot::Puzzle2dPlaySnapshot;
    use semio_framework_value::{RetirementDemand,retained_clone::OriginalSourceMode};
    use store::os_store::snapshot_read::{SnapshotRead,SnapshotReadRegistryHandle};
    use std::sync::Arc;
    fn grant(d:RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth}}
    let registry=SnapshotReadRegistryHandle::new();let root=Arc::new(Puzzle2dPlaySnapshot::from_typed(crate::Puzzle2dSnapshot::default()));let pointer=Arc::as_ptr(&root);
    let lease=registry.try_issue(Arc::clone(&root)).unwrap_or_else(|_|panic!("snapshot registry refused its original read"));let mut input=Some(SnapshotRead::new(root,lease));let identity=input.as_ref().unwrap().lease_identity();let mut owner=Puzzle2dCreateNodeSources::default();
    let(d,w)=Puzzle2dCreateNodeSources::snapshot_capture_demand();semio_framework_value_clone_source_testing::drive::warm();
    let captured=semio_framework_value_clone_source_testing::drive::drive_reply::<RetainedCloneStep,semio_framework_value::ValueError>(grant(d),w,|r|match r{Ok(step)=>step.progress(),Err(error)=>error.retained_progress()},|effect,reply,_|owner.snapshot_capture_into(&mut input,effect,reply));
    assert!(matches!(captured.result.unwrap(),RetainedCloneStep::Complete(_)));assert!(input.is_none());assert!(owner.snapshot_source_demand(OriginalSourceMode::Unique,4096).unwrap().is_none());
    let(d,w)=owner.snapshot_return_demand().unwrap();let returned=semio_framework_value_clone_source_testing::drive::drive_reply::<RetainedCloneStep,semio_framework_value::ValueError>(grant(d),w,|r|match r{Ok(step)=>step.progress(),Err(error)=>error.retained_progress()},|effect,reply,_|owner.snapshot_return_into(&mut input,effect,reply));
    assert!(matches!(returned.result.unwrap(),RetainedCloneStep::Complete(_)));let read=input.take().unwrap();assert_eq!(read.lease_identity(),identity);assert_eq!(read.get() as *const _,pointer);assert!(owner.terminal_is_empty());
    let(_,index,generation)=identity.unwrap();assert!(read.return_to_registry());drop(registry.try_take(index,generation).unwrap());
}

#[test]
fn cancelled_mutation_read_returns_the_same_factory_and_original(){
    use super::MutationFactory;
    use semio_framework_value::{OriginalRetirementFailure,RetirementDemand};
    use std::sync::Arc;
    fn grant(d:RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth}}
    let law:serde_json::Value=serde_json::from_str(include_str!("mutation-read-cases.json")).unwrap();
    let factory:MutationFactory=Arc::new(semio_framework_value::OwnedValueRetirementFactory::<Puzzle2dMutation>::default());
    let foreign:MutationFactory=Arc::new(semio_framework_value::OwnedValueRetirementFactory::<Puzzle2dMutation>::default());
    let original=Puzzle2dMutation::CreateNode(CreateNode{node:Puzzle2dNode::default(),index:Some(2)});let mut input=Some(original.clone());let mut owner=Puzzle2dCreateNodeSources::default();
    let(d,_)=Puzzle2dCreateNodeSources::mutation_transfer_demand();custody::run(grant(d),|effect|owner.install_mutation(&mut input,effect)).result.unwrap();
    let(d,w)=owner.mutation_read_demand(4096).unwrap().unwrap();let mut short=grant(d);short.maximum_capacity_bytes-=1;
    semio_framework_value_clone_source_testing::drive::warm();
    let denied=semio_framework_value_clone_source_testing::drive::drive_reply::<RetainedCloneStep,OriginalRetirementFailure>(short,w,|r|match r{Ok(step)=>step.progress(),Err(error)=>error.retained_progress()},|effect,reply,recover|owner.mutation_read_into(&factory,effect,reply,recover));
    assert_eq!(denied.result.unwrap().progress(),RetainedCloneProgress::default());assert!(!owner.mutation().has_read());
    let born=semio_framework_value_clone_source_testing::drive::drive_reply::<RetainedCloneStep,OriginalRetirementFailure>(grant(d),w,|r|match r{Ok(step)=>step.progress(),Err(error)=>error.retained_progress()},|effect,reply,recover|owner.mutation_read_into(&factory,effect,reply,recover));
    assert!(born.result.unwrap().progress().retained_capacity_bytes>0);assert!(owner.mutation().has_read());
    let(d,w)=owner.mutation_read_demand(4096).unwrap().unwrap();
    let wrong=semio_framework_value_clone_source_testing::drive::drive_reply::<RetainedCloneStep,OriginalRetirementFailure>(grant(d),w,|r|match r{Ok(step)=>step.progress(),Err(error)=>error.retained_progress()},|effect,reply,recover|owner.mutation_read_into(&foreign,effect,reply,recover));assert!(wrong.result.is_err());
    for _ in 0..64{let Some((d,w))=owner.mutation_read_return_demand(4096).unwrap() else{break};let result=semio_framework_value_clone_source_testing::drive::drive_reply::<RetainedCloneStep,OriginalRetirementFailure>(grant(d),w,|r|match r{Ok(step)=>step.progress(),Err(error)=>error.retained_progress()},|effect,reply,recover|owner.mutation_read_return_into(d.copy_bytes,None,effect,reply,recover));result.result.unwrap();}
    assert!(!owner.mutation().has_read());let(d,w)=owner.mutation_factory_return_demand().unwrap();let mut returned=None;
    let outcome=custody::run(grant(d),|effect|owner.return_mutation_factory(&mut returned,effect));assert_eq!(outcome.work,u128::from(w));assert!(matches!(outcome.result.unwrap(),RetainedCloneStep::Complete(_)));
    assert_eq!(Arc::ptr_eq(returned.as_ref().unwrap(),&factory),law["sameFactory"].as_bool().unwrap());
    let(d,_)=Puzzle2dCreateNodeSources::mutation_transfer_demand();custody::run(grant(d),|effect|owner.return_mutation(&mut input,effect)).result.unwrap();assert_eq!(input,Some(original));assert!(owner.terminal_is_empty());
}

#[test]
fn dual_projections_preserve_the_exact_original_loans() {
    use super::{project_mutation_from,project_snapshot_from,projection_demand};
    use crate::editor::puzzle2d::snapshot::Puzzle2dPlaySnapshot;
    use crate::standards::v1::subsets::any::schema::mutations::delete_node::DeleteNode;
    use semio_framework_value::{RetirementDemand,retained_clone::{OriginalEffectReply,RetainedOwnedProjectionAdmission}};
    fn grant(d:RetirementDemand)->RetainedCloneGrant {RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth}}
    fn close<T:?Sized+Sync>(projection:&mut RetainedOwnedProjectionAdmission<T>) {
        for _ in 0..1024 {if projection.terminal_is_empty(){return;}let demand=projection.close_demand(4096).unwrap();let permit=grant(demand);custody::close_turn(permit,|effect|projection.close_step(4096,effect)).unwrap();}
        panic!("projection alias did not close");
    }
    let fixture:serde_json::Value=serde_json::from_str(include_str!("projection-cases.json")).unwrap();
    let snapshot=Puzzle2dPlaySnapshot::from_typed(crate::Puzzle2dSnapshot::default());let cached=snapshot.value() as *const _;
    let mutation=Puzzle2dMutation::CreateNode(CreateNode{node:Puzzle2dNode::default(),index:Some(1)});
    let mut snapshot_source=custody::admit();let mut mutation_source=custody::admit();
    let mut projected_snapshot=RetainedOwnedProjectionAdmission::vacant();let mut projected_mutation=RetainedOwnedProjectionAdmission::vacant();
    let root=snapshot_source.borrow(&snapshot);let input=mutation_source.borrow(&mutation);
    let (sd,sw)=projection_demand(root,&projected_snapshot).unwrap();let (md,mw)=projection_demand(input,&projected_mutation).unwrap();assert!(sw>0&&mw>0);
    let mut answer=None;let mut short=grant(sd);short.maximum_items=0;
    custody::run(short,|effect|drop(project_snapshot_from(root,&mut projected_snapshot,effect,OriginalEffectReply::borrow(&mut answer).unwrap()).unwrap()));
    assert!(matches!(answer.take().unwrap().unwrap(),RetainedCloneStep::Progress(progress) if progress==RetainedCloneProgress::default()));
    assert_eq!(!projected_snapshot.terminal_is_empty(),fixture["cases"][0]["snapshot"].as_bool().unwrap());
    let used=custody::run(grant(sd),|effect|{let before=effect.performed_boundary();drop(project_snapshot_from(root,&mut projected_snapshot,effect,OriginalEffectReply::borrow(&mut answer).unwrap()).unwrap());effect.performed_since(before).unwrap()});assert_eq!(used,u128::from(sw));assert!(matches!(answer.take().unwrap().unwrap(),RetainedCloneStep::Complete(progress) if progress.copied_bytes==sd.copy_bytes));
    let used=custody::run(grant(md),|effect|{let before=effect.performed_boundary();drop(project_mutation_from(input,&mut projected_mutation,effect,OriginalEffectReply::borrow(&mut answer).unwrap()).unwrap());effect.performed_since(before).unwrap()});assert_eq!(used,u128::from(mw));assert!(matches!(answer.take().unwrap().unwrap(),RetainedCloneStep::Complete(progress) if progress.copied_bytes==md.copy_bytes));
    assert_eq!(!projected_snapshot.terminal_is_empty(),fixture["cases"][1]["snapshot"].as_bool().unwrap());assert_eq!(!projected_mutation.terminal_is_empty(),fixture["cases"][1]["mutation"].as_bool().unwrap());
    assert!(std::ptr::eq(projected_snapshot.borrow().unwrap().get(),snapshot.typed()));let Puzzle2dMutation::CreateNode(payload)=&mutation else{unreachable!()};assert!(std::ptr::eq(projected_mutation.borrow().unwrap().get(),payload));assert_eq!(snapshot.value() as *const _,cached);
    close(&mut projected_mutation);close(&mut projected_snapshot);custody::close(&mut mutation_source);custody::close(&mut snapshot_source);
    let other=Puzzle2dMutation::DeleteNode(DeleteNode{id:"other".into()});let mut source=custody::admit();let mut wrong=RetainedOwnedProjectionAdmission::<CreateNode>::vacant();let root=source.borrow(&other);let (d,_)=projection_demand(root,&wrong).unwrap();
    custody::run(grant(d),|effect|drop(project_mutation_from(root,&mut wrong,effect,OriginalEffectReply::borrow(&mut answer).unwrap()).unwrap()));assert!(answer.take().unwrap().is_err());assert_eq!(!wrong.terminal_is_empty(),fixture["cases"][2]["mutation"].as_bool().unwrap());custody::close(&mut source);
}
