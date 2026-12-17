//! 🔁 Exact handback of the captured Store read to a later preparation owner.
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneGrant,RetainedCloneStep,RetainedWorkOutcome,ValueError};
use semio_framework_value_clone_source_testing::drive::drive_reply;
use semio_framework_value_snapshot_read::{ErasedSnapshotRead,SnapshotReadRegistryHandle,SnapshotReadSourceStaging};
use std::sync::Arc;
fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:16384,maximum_capacity_bytes:16384,maximum_release_bytes:16384,maximum_depth:128}}
fn turn(mut step:impl FnMut(&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome){
 drive_reply(grant(),64,|result|result.as_ref().map_or_else(ValueError::retained_progress,|step:&RetainedCloneStep|step.progress()),|effect,reply,recover|{assert!(!recover);Ok(reply.complete(step(effect).result))}).result.unwrap();
}

#[test]
fn published_source_hands_back_the_exact_snapshot_read_for_another_owner() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let registry=SnapshotReadRegistryHandle::new();
    let generation=fixture["authorityGeneration"].as_u64().unwrap();
    let revision=[fixture["revisionByte"].as_u64().unwrap() as u8;32];
    assert!(registry.publish_authority(generation,revision));
    let original=Arc::new(fixture["source"].as_str().unwrap().to_owned());
    let lease=registry.try_issue(original.clone()).unwrap();
    let read=ErasedSnapshotRead::new_captured(original.clone(),lease,generation,revision).try_into_typed::<String>().ok().unwrap();
    let identity=read.lease_identity().unwrap();
    let mut stage=SnapshotReadSourceStaging::default();stage.begin(read).ok().unwrap();
    let mut source=None;
    for _ in 0..256 {if stage.terminal_is_empty(){break}turn(|effect|stage.step(&mut source,effect));}
    assert!(stage.terminal_is_empty());
    let source=source.as_mut().expect("original Source is published");
    assert!(std::ptr::eq(source.borrow().get(),original.as_ref()));
    let mut returned=None;
    let denied=RetainedCloneGrant{maximum_items:0,..grant()};
    let denied=drive_reply(denied,64,|result|result.as_ref().map_or_else(|error: &semio_framework_value::OriginalRetirementFailure|error.retained_progress(),|step: &RetainedCloneStep|step.progress()),|effect,reply,recover| {
        if recover{source.recover_take_authority_into(&mut returned,4096,effect,reply)}else{source.take_authority_into(&mut returned,4096,effect,reply)}
    });
    assert!(matches!(denied.result.unwrap(),RetainedCloneStep::Progress(progress) if progress==Default::default()));
    assert!(!source.terminal_is_empty());assert!(returned.is_none());
    for _ in 0..256 {
        if source.terminal_is_empty(){break}
        let copy=source.next_take_copy_byte_demand().unwrap();
        let capacity=source.next_take_capacity_byte_demand(grant().maximum_copy_bytes).unwrap();
        let release=source.next_take_release_byte_demand().unwrap();
        let depth=source.next_take_depth_demand().unwrap();
        let work=source.next_take_work_demand(4096).unwrap();
        let loan=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:capacity,maximum_release_bytes:release,maximum_depth:depth};
        let outcome=drive_reply(loan,work,|result|result.as_ref().map_or_else(|error: &semio_framework_value::OriginalRetirementFailure|error.retained_progress(),|step: &RetainedCloneStep|step.progress()),|effect,reply,recover| {
            if recover{source.recover_take_authority_into(&mut returned,4096,effect,reply)}else{source.take_authority_into(&mut returned,4096,effect,reply)}
        });
        outcome.result.unwrap();
    }
    assert!(source.terminal_is_empty());
    let read=returned.expect("the exact original read was returned");
    assert_eq!(read.lease_identity(),Some(identity));
    assert!(std::ptr::eq(read.get(),original.as_ref()));
    assert!(read.commit_authority_matches(generation,revision));
    assert!(read.return_to_registry());
    if registry.has_returned(){
        let value=registry.try_take(identity.1,identity.2).unwrap().downcast::<String>().ok().unwrap();
        assert!(Arc::ptr_eq(&value,&original));
    }
    assert!(registry.terminal_is_empty());
}

#[test]
fn factory_authority_uses_the_same_paid_source_staging() {
    use semio_framework_value::{ArtifactOwnedValueRetirementFactory,retirement::controlled::ControlledRetirement};
    use semio_framework_value_factory::owned::FactoryOwnedSourceAuthority;
    use semio_framework_value_snapshot_read::OriginalSourceStaging;
    let original=String::from("original mutation");let pointer=original.as_ptr();
    let factory:Arc<dyn ArtifactOwnedValueRetirementFactory<String>>=Arc::new(semio_framework_value::factory::OwnedValueRetirementFactory::<String>::default());
    let issuer=Arc::as_ptr(&factory);
    let authority=FactoryOwnedSourceAuthority::new(original,factory);
    let admission=semio_framework_value::retained_clone::RetainedCloneSource::<String,FactoryOwnedSourceAuthority<String>>::admission_borrowed(authority);
    let mut stage=OriginalSourceStaging::default();stage.begin_admission(admission).ok().unwrap();
    let mut source=None;
    for _ in 0..256{if stage.terminal_is_empty(){break}turn(|effect|stage.step(&mut source,effect));}
    assert!(stage.terminal_is_empty());let source=source.as_mut().expect("factory Source published");
    assert_eq!(source.borrow().get().as_ptr(),pointer);
    let mut returned=None;
    for _ in 0..256{if source.terminal_is_empty(){break}
        let copy=source.next_take_copy_byte_demand().unwrap();let capacity=source.next_take_capacity_byte_demand(copy).unwrap();
        let loan=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:capacity,maximum_release_bytes:source.next_take_release_byte_demand().unwrap(),maximum_depth:source.next_take_depth_demand().unwrap()};
        let work=source.next_take_work_demand(4096).unwrap();
        drive_reply(loan,work,|result|result.as_ref().map_or_else(|error:&semio_framework_value::OriginalRetirementFailure|error.retained_progress(),|step:&RetainedCloneStep|step.progress()),|effect,reply,recover|if recover{source.recover_take_authority_into(&mut returned,4096,effect,reply)}else{source.take_authority_into(&mut returned,4096,effect,reply)}).result.unwrap();
    }
    assert!(source.terminal_is_empty());let authority=returned.expect("exact factory authority returned");
    assert_eq!(authority.get().as_ptr(),pointer);assert!(std::ptr::addr_eq(Arc::as_ptr(authority.factory()),issuer));
    let mut owner=ControlledRetirement::new(authority).map_err(|(error,_)|error).unwrap();
    for _ in 0..100_000{if owner.terminal_is_empty(){break}
        let copy=owner.next_copy_byte_demand().unwrap();let loan=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:owner.next_capacity_byte_demand(copy).unwrap(),maximum_release_bytes:owner.next_release_byte_demand().unwrap(),maximum_depth:owner.next_depth_demand().unwrap()};
        drive_reply(loan,64,|result|result.as_ref().map_or_else(|error:&semio_framework_value::OriginalRetirementFailure|error.retained_progress(),|step:&RetainedCloneStep|step.progress()),|effect,reply,recover|if recover{owner.recover_step_into(4096,effect,reply)}else{owner.step_into(4096,effect,reply)}).result.unwrap();
    }
    assert!(owner.terminal_is_empty());
}

#[test]
fn pair_retains_both_original_authorities_through_publication_and_cancellation(){
    use semio_framework_value::{ArtifactOwnedValueRetirementFactory,retirement::controlled::ControlledRetirement,retained_clone::RetainedCloneSource};
    use semio_framework_value_factory::owned::FactoryOwnedSourceAuthority;
    use semio_framework_value_snapshot_read::{OriginalSourcePair,SnapshotRead};
    type FactoryAuthority=FactoryOwnedSourceAuthority<String>;
    type Pair=OriginalSourcePair<String,SnapshotRead<String>,String,FactoryAuthority>;
    println!("pair source admission copy bytes: {}",Pair::receive_demand().copy_bytes);
    for cut in [0,1,3,7,16,256]{
        let registry=SnapshotReadRegistryHandle::new();let revision=[19;32];assert!(registry.publish_authority(7,revision));
        let snapshot=Arc::new(String::from("original snapshot"));let lease=registry.try_issue(snapshot.clone()).unwrap();
        let read=ErasedSnapshotRead::new(snapshot.clone(),lease).try_into_typed::<String>().ok().unwrap();let lease_id=read.lease_identity().unwrap();
        let mutation=String::from("original mutation");let mutation_ptr=mutation.as_ptr();
        let factory:Arc<dyn ArtifactOwnedValueRetirementFactory<String>>=Arc::new(semio_framework_value::factory::OwnedValueRetirementFactory::<String>::default());let factory_ptr=Arc::as_ptr(&factory);
        let mut first=Some(read.source_admission().ok().unwrap());
        let mut second=Some(RetainedCloneSource::<String,FactoryAuthority>::admission_borrowed(FactoryOwnedSourceAuthority::new(mutation,factory)));
        let mut pair=None;let mut admitted=false;
        turn(|effect|{let result=Pair::receive(&mut first,&mut second,&mut pair,effect);RetainedWorkOutcome{result:result.result.map(|p|{admitted=p.is_some();RetainedCloneStep::Complete(p.unwrap_or_default())}),work:result.work}});
        assert!(admitted&&first.is_none()&&second.is_none());
        for _ in 0..cut{if pair.as_ref().unwrap().staging_terminal(){break}turn(|effect|pair.as_mut().unwrap().stage_step(effect));}
        if cut==256{
            assert!(pair.as_ref().unwrap().staging_terminal());
            turn(|effect|{let(left,right)=pair.as_ref().unwrap().sources(effect).unwrap();assert!(std::ptr::eq(left.get(),snapshot.as_ref()));assert_eq!(right.get().as_ptr(),mutation_ptr);RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(Default::default())),work:0}});
        }else{
            turn(|effect|{let result=pair.as_mut().unwrap().begin_cancel(effect);RetainedWorkOutcome{result:result.result.map(RetainedCloneStep::Complete),work:result.work}});
        }
        let mut returned_read=None;let mut returned_mutation=None;
        if cut!=256{for _ in 0..256{if pair.as_ref().unwrap().staging_terminal(){break}turn(|effect|pair.as_mut().unwrap().cancel_step(&mut returned_read,&mut returned_mutation,effect));}assert!(pair.as_ref().unwrap().staging_terminal());}
        for _ in 0..256{if pair.as_ref().unwrap().first_source_terminal()!=Some(false){break}
            let(d,w)=pair.as_ref().unwrap().first_handback_quote(4096).unwrap();let loan=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};
            drive_reply(loan,w,|r|r.as_ref().map_or_else(|e:&semio_framework_value::OriginalRetirementFailure|e.retained_progress(),|s:&RetainedCloneStep|s.progress()),|effect,reply,recover|pair.as_mut().unwrap().first_handback_into(&mut returned_read,4096,effect,reply,recover)).result.unwrap();
        }
        for _ in 0..256{if pair.as_ref().unwrap().second_source_terminal()!=Some(false){break}
            let(d,w)=pair.as_ref().unwrap().second_handback_quote(4096).unwrap();let loan=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:d.depth};
            drive_reply(loan,w,|r|r.as_ref().map_or_else(|e:&semio_framework_value::OriginalRetirementFailure|e.retained_progress(),|s:&RetainedCloneStep|s.progress()),|effect,reply,recover|pair.as_mut().unwrap().second_handback_into(&mut returned_mutation,4096,effect,reply,recover)).result.unwrap();
        }
        for _ in 0..4{if pair.is_none(){break}turn(|effect|Pair::clear(&mut pair,effect));}assert!(pair.is_none());
        let read=returned_read.expect("original snapshot read returned");assert_eq!(read.lease_identity(),Some(lease_id));assert!(std::ptr::eq(read.get(),snapshot.as_ref()));assert!(read.return_to_registry());
        if registry.has_returned(){let value=registry.try_take(lease_id.1,lease_id.2).unwrap().downcast::<String>().ok().unwrap();assert!(Arc::ptr_eq(&value,&snapshot));}assert!(registry.terminal_is_empty());
        let authority=returned_mutation.expect("original mutation authority returned");assert_eq!(authority.get().as_ptr(),mutation_ptr);assert!(std::ptr::addr_eq(Arc::as_ptr(authority.factory()),factory_ptr));
        let mut close=ControlledRetirement::new(authority).map_err(|(e,_)|e).unwrap();
        for _ in 0..100_000{if close.terminal_is_empty(){break}let copy=close.next_copy_byte_demand().unwrap();let loan=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:close.next_capacity_byte_demand(copy).unwrap(),maximum_release_bytes:close.next_release_byte_demand().unwrap(),maximum_depth:close.next_depth_demand().unwrap()};drive_reply(loan,64,|r|r.as_ref().map_or_else(|e:&semio_framework_value::OriginalRetirementFailure|e.retained_progress(),|s:&RetainedCloneStep|s.progress()),|effect,reply,recover|if recover{close.recover_step_into(4096,effect,reply)}else{close.step_into(4096,effect,reply)}).result.unwrap();}assert!(close.terminal_is_empty());
    }
}

#[test]
fn bounded_snapshot_admission_birth_returns_original_at_each_cut() {
    for cut in [0, 1, 3] {
        let registry=SnapshotReadRegistryHandle::new();
        assert!(registry.publish_authority(7,[19;32]));
        let snapshot=Arc::new(String::from("bounded snapshot"));
        let lease=registry.try_issue(snapshot.clone()).unwrap();
        let read=ErasedSnapshotRead::new(snapshot.clone(),lease).try_into_typed::<String>().ok().unwrap();
        let identity=read.lease_identity().unwrap();
        let mut birth=read.source_admission_birth().ok().unwrap();
        let mut admission=None;
        for _ in 0..cut {
            let demand=birth.next_demand().unwrap();
            assert!(demand.copy_bytes<=4096);
            bounded_turn(|effect|birth.advance(&mut admission,effect));
            assert!(admission.is_none());
        }
        let mut returned=None;
        for _ in 0..16 {
            if birth.terminal_is_empty(){break}
            let demand=birth.return_demand().unwrap();
            assert!(demand.copy_bytes<=4096);
            bounded_turn(|effect|birth.return_into(&mut returned,effect));
        }
        assert!(birth.terminal_is_empty());
        let read=returned.unwrap();
        assert_eq!(read.lease_identity(),Some(identity));
        assert!(std::ptr::eq(read.get(),snapshot.as_ref()));
        assert!(read.return_to_registry());
        if registry.has_returned(){let value=registry.try_take(identity.1,identity.2).unwrap().downcast::<String>().ok().unwrap();assert!(Arc::ptr_eq(&value,&snapshot));}
        assert!(registry.terminal_is_empty());
    }
}

fn bounded_turn(mut step:impl FnMut(&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome){
    let bounded=RetainedCloneGrant{maximum_copy_bytes:4096,..grant()};
    drive_reply(bounded,64,|result|result.as_ref().map_or_else(ValueError::retained_progress,|step:&RetainedCloneStep|step.progress()),|effect,reply,recover|{assert!(!recover);Ok(reply.complete(step(effect).result))}).result.unwrap();
}

#[test]
fn bounded_boxed_admission_returns_original_and_releases_storage() {
    use semio_framework_value_snapshot_read::{SnapshotRead,boxed_source_admission_release_demand,release_boxed_source_admission_into};
    let registry=SnapshotReadRegistryHandle::new();
    assert!(registry.publish_authority(7,[19;32]));
    let snapshot=Arc::new(String::from("boxed snapshot"));
    let lease=registry.try_issue(snapshot.clone()).unwrap();
    let read=ErasedSnapshotRead::new(snapshot.clone(),lease).try_into_typed::<String>().ok().unwrap();
    let identity=read.lease_identity().unwrap();
    let mut birth=read.source_admission_birth().ok().unwrap();
    let mut admission=None;
    for _ in 0..256 {
        if birth.terminal_is_empty(){break}
        assert!(birth.next_demand().unwrap().copy_bytes<=4096);
        bounded_turn(|effect|birth.advance(&mut admission,effect));
    }
    assert!(birth.terminal_is_empty());
    assert!(admission.is_some());
    let loan=RetainedCloneGrant{maximum_copy_bytes:4096,..grant()};
    let denied=drive_reply(loan,64,|result|result.as_ref().map_or_else(ValueError::retained_progress,|step:&RetainedCloneStep|step.progress()),|effect,reply,recover|{assert!(!recover);release_boxed_source_admission_into(&mut admission,effect,reply)});
    assert!(denied.result.is_err());
    assert!(admission.is_some());
    let mut returned=None;
    for _ in 0..256 {
        let owner=admission.as_ref().unwrap();
        if owner.terminal_is_empty(){break}
        assert!(owner.next_return_demand().unwrap().copy_bytes<=4096);
        bounded_turn(|effect|admission.as_mut().unwrap().return_inputs(&mut returned,effect));
    }
    assert!(admission.as_ref().unwrap().terminal_is_empty());
    let demand=boxed_source_admission_release_demand::<String,SnapshotRead<String>>();
    assert!(demand.copy_bytes<=4096);
    let loan=RetainedCloneGrant{maximum_copy_bytes:4096,..grant()};
    let out=drive_reply(loan,64,|result|result.as_ref().map_or_else(ValueError::retained_progress,|step:&RetainedCloneStep|step.progress()),|effect,reply,recover|{assert!(!recover);release_boxed_source_admission_into(&mut admission,effect,reply)});
    assert!(matches!(out.result.unwrap(),RetainedCloneStep::Complete(_)));
    assert!(admission.is_none());
    let (read,())=returned.unwrap();
    assert_eq!(read.lease_identity(),Some(identity));
    assert!(std::ptr::eq(read.get(),snapshot.as_ref()));
    assert!(read.return_to_registry());
    if registry.has_returned(){let value=registry.try_take(identity.1,identity.2).unwrap().downcast::<String>().ok().unwrap();assert!(Arc::ptr_eq(&value,&snapshot));}
    assert!(registry.terminal_is_empty());
}

#[test]
fn bounded_boxed_staging_cancels_and_releases_original() {
    use semio_framework_value_snapshot_read::BoxedOriginalSourceStaging;
    let registry=SnapshotReadRegistryHandle::new();
    assert!(registry.publish_authority(7,[19;32]));
    let snapshot=Arc::new(String::from("staged snapshot"));
    let lease=registry.try_issue(snapshot.clone()).unwrap();
    let read=ErasedSnapshotRead::new(snapshot.clone(),lease).try_into_typed::<String>().ok().unwrap();
    let identity=read.lease_identity().unwrap();
    let mut birth=read.source_admission_birth().ok().unwrap();
    let mut admission=None;
    for _ in 0..256 {if birth.terminal_is_empty(){break}bounded_turn(|effect|birth.advance(&mut admission,effect));}
    assert!(birth.terminal_is_empty());
    type Stage=BoxedOriginalSourceStaging<String,semio_framework_value_snapshot_read::SnapshotRead<String>>;
    let mut storage=semio_framework_value_native_owned::native_decoding::NativeOwnedStorage::<Stage>::empty();
    bounded_turn(|effect|match storage.reserve_empty(effect){semio_framework_value::RetainedWorkPoll::Complete(turn)=>turn,_=>panic!("native reserve suspended")});
    let address=storage.address();let template=Stage::seed_template();
    for _ in 0..256 {
        if storage.initialized(){break}
        assert!(storage.template_seed_demand(template).unwrap().copy_bytes<=4096);
        bounded_turn(|effect|storage.initialize_template_between_source_actions(template,effect));
    }
    assert!(storage.initialized());assert_eq!(storage.address(),address);
    assert!(Stage::begin_demand().copy_bytes<=4096);
    bounded_turn(|effect|{let turn=storage.get_mut().unwrap().begin_admission(&mut admission,effect);RetainedWorkOutcome{result:turn.result.map(|p|RetainedCloneStep::Complete(p.unwrap_or_default())),work:turn.work}});
    assert!(admission.is_none());
    let mut returned=None;let mut source=None;
    for _ in 0..256 {
        let stage=storage.get().unwrap();if stage.terminal_is_empty(){break}
        assert!(stage.close_demand().unwrap().copy_bytes<=4096);
        bounded_turn(|effect|storage.get_mut().unwrap().close_step(&mut returned,&mut source,effect));
    }
    assert!(storage.get().unwrap().terminal_is_empty());assert!(source.is_none());
    let mut stage_box=None;
    bounded_turn(|effect|match storage.take_box_into(&mut stage_box,effect){semio_framework_value::RetainedWorkPoll::Complete(turn)=>turn,_=>panic!("native box handback suspended")});
    assert!(storage.terminal_is_empty());assert_eq!(stage_box.as_deref().map(|stage|stage as *const Stage as usize),address);
    let loan=RetainedCloneGrant{maximum_copy_bytes:4096,..grant()};
    let released=drive_reply(loan,64,|result|result.as_ref().map_or_else(ValueError::retained_progress,|step:&RetainedCloneStep|step.progress()),|effect,reply,recover|{assert!(!recover);Stage::release_boxed_into(&mut stage_box,effect,reply)});
    assert!(matches!(released.result.unwrap(),RetainedCloneStep::Complete(_)));assert!(stage_box.is_none());
    let read=returned.unwrap();
    assert_eq!(read.lease_identity(),Some(identity));
    assert!(std::ptr::eq(read.get(),snapshot.as_ref()));
    assert!(read.return_to_registry());
    if registry.has_returned(){let value=registry.try_take(identity.1,identity.2).unwrap().downcast::<String>().ok().unwrap();assert!(Arc::ptr_eq(&value,&snapshot));}
    assert!(registry.terminal_is_empty());
}

#[test]
fn bounded_resident_source_publishes_and_hands_back_original() {
    use semio_framework_value_snapshot_read::ResidentOriginalSource;
    let registry=SnapshotReadRegistryHandle::new();
    assert!(registry.publish_authority(7,[19;32]));
    let snapshot=Arc::new(String::from("staged snapshot"));
    let lease=registry.try_issue(snapshot.clone()).unwrap();
    let read=ErasedSnapshotRead::new(snapshot.clone(),lease).try_into_typed::<String>().ok().unwrap();
    let identity=read.lease_identity().unwrap();
    let mut birth=read.source_admission_birth().ok().unwrap();
    let mut admission=None;
    for _ in 0..256 {if birth.terminal_is_empty(){break}bounded_turn(|effect|birth.advance(&mut admission,effect));}
    assert!(birth.terminal_is_empty());
    type Stage=ResidentOriginalSource<String,semio_framework_value_snapshot_read::SnapshotRead<String>>;
    let mut storage=semio_framework_value_native_owned::native_decoding::NativeOwnedStorage::<Stage>::empty();
    bounded_turn(|effect|match storage.reserve_empty(effect){semio_framework_value::RetainedWorkPoll::Complete(turn)=>turn,_=>panic!("native reserve suspended")});
    let address=storage.address();let template=Stage::seed_template();
    for _ in 0..256 {
        if storage.initialized(){break}
        assert!(storage.template_seed_demand(template).unwrap().copy_bytes<=4096);
        bounded_turn(|effect|storage.initialize_template_between_source_actions(template,effect));
    }
    assert!(storage.initialized());assert_eq!(storage.address(),address);
    assert!(Stage::begin_demand().copy_bytes<=4096);
    bounded_turn(|effect|{let turn=storage.get_mut().unwrap().begin_admission(&mut admission,effect);RetainedWorkOutcome{result:turn.result.map(|p|RetainedCloneStep::Complete(p.unwrap_or_default())),work:turn.work}});
    assert!(admission.is_none());
    for _ in 0..256 {
        let owner=storage.get().unwrap();if owner.staging_terminal(){break}
        assert!(owner.stage_quote().unwrap().0.copy_bytes<=4096);
        bounded_turn(|effect|storage.get_mut().unwrap().stage_step(effect));
    }
    assert!(storage.get().unwrap().staging_terminal());
    assert!(std::ptr::eq(storage.get().unwrap().source().unwrap().get(),snapshot.as_ref()));
    let mut returned=None;
    for _ in 0..256 {
        if storage.get().unwrap().source_terminal()!=Some(false){break}
        let(d,w)=storage.get().unwrap().handback_quote(4096).unwrap();assert!(d.copy_bytes<=4096);
        let loan=RetainedCloneGrant{maximum_copy_bytes:4096,..grant()};
        drive_reply(loan,w,|result|result.as_ref().map_or_else(|error:&semio_framework_value::OriginalRetirementFailure|error.retained_progress(),|step:&RetainedCloneStep|step.progress()),|effect,reply,recover|storage.get_mut().unwrap().handback_into(&mut returned,4096,effect,reply,recover)).result.unwrap();
    }
    assert!(returned.is_some());
    assert!(Stage::clear_source_demand().copy_bytes<=4096);
    bounded_turn(|effect|storage.get_mut().unwrap().clear_source(effect));
    assert!(storage.get().unwrap().terminal_is_empty());
    let mut stage_box=None;
    bounded_turn(|effect|match storage.take_box_into(&mut stage_box,effect){semio_framework_value::RetainedWorkPoll::Complete(turn)=>turn,_=>panic!("native box handback suspended")});
    assert!(storage.terminal_is_empty());assert_eq!(stage_box.as_deref().map(|stage|stage as *const Stage as usize),address);
    let loan=RetainedCloneGrant{maximum_copy_bytes:4096,..grant()};
    let released=drive_reply(loan,64,|result|result.as_ref().map_or_else(ValueError::retained_progress,|step:&RetainedCloneStep|step.progress()),|effect,reply,recover|{assert!(!recover);Stage::release_boxed_into(&mut stage_box,effect,reply)});
    assert!(matches!(released.result.unwrap(),RetainedCloneStep::Complete(_)));assert!(stage_box.is_none());
    let read=returned.unwrap();
    assert_eq!(read.lease_identity(),Some(identity));
    assert!(std::ptr::eq(read.get(),snapshot.as_ref()));
    assert!(read.return_to_registry());
    if registry.has_returned(){let value=registry.try_take(identity.1,identity.2).unwrap().downcast::<String>().ok().unwrap();assert!(Arc::ptr_eq(&value,&snapshot));}
    assert!(registry.terminal_is_empty());
}

fn published_resident<T:semio_framework_value::retirement::RetireOwned+Sync,A:semio_framework_value::retirement::RetireOwned+Sync+semio_framework_value::retained_clone::OriginalSourceProjection<T>>(mut birth:semio_framework_value::retained_clone::RetainedCloneSourceAdmissionBirth<T,A>)->semio_framework_value_native_owned::native_decoding::NativeOwnedStorage<semio_framework_value_snapshot_read::ResidentOriginalSource<T,A>>{
    use semio_framework_value_snapshot_read::ResidentOriginalSource;
    use semio_framework_value_native_owned::native_decoding::NativeOwnedStorage;
    let mut admission=None;
    for _ in 0..256{if birth.terminal_is_empty(){break}assert!(birth.next_demand().unwrap().copy_bytes<=4096);bounded_turn(|effect|birth.advance(&mut admission,effect));}
    assert!(birth.terminal_is_empty());
    let mut storage=NativeOwnedStorage::<ResidentOriginalSource<T,A>>::empty();
    bounded_turn(|effect|match storage.reserve_empty(effect){semio_framework_value::RetainedWorkPoll::Complete(turn)=>turn,_=>panic!("native reserve suspended")});
    let template=ResidentOriginalSource::<T,A>::seed_template();
    for _ in 0..256{if storage.initialized(){break}assert!(storage.template_seed_demand(template).unwrap().copy_bytes<=4096);bounded_turn(|effect|storage.initialize_template_between_source_actions(template,effect));}
    assert!(storage.initialized());
    bounded_turn(|effect|{let turn=storage.get_mut().unwrap().begin_admission(&mut admission,effect);RetainedWorkOutcome{result:turn.result.map(|p|RetainedCloneStep::Complete(p.unwrap_or_default())),work:turn.work}});
    assert!(admission.is_none());
    for _ in 0..256{let resident=storage.get().unwrap();if resident.staging_terminal(){break}assert!(resident.stage_quote().unwrap().0.copy_bytes<=4096);bounded_turn(|effect|storage.get_mut().unwrap().stage_step(effect));}
    assert!(storage.get().unwrap().staging_terminal());
    storage
}

#[test]
fn bounded_resident_pair_retains_both_exact_originals_through_handback(){
    use semio_framework_value::{ArtifactOwnedValueRetirementFactory,retirement::controlled::ControlledRetirement,retained_clone::RetainedCloneSourceAdmissionBirth};
    use semio_framework_value_factory::owned::FactoryOwnedSourceAuthority;
    use semio_framework_value_snapshot_read::{ResidentOriginalSource,ResidentOriginalSourcePair,SnapshotRead};
    let registry=SnapshotReadRegistryHandle::new();assert!(registry.publish_authority(7,[19;32]));
    let snapshot=Arc::new(String::from("pair snapshot"));let lease=registry.try_issue(snapshot.clone()).unwrap();
    let read=ErasedSnapshotRead::new(snapshot.clone(),lease).try_into_typed::<String>().ok().unwrap();let identity=read.lease_identity().unwrap();
    let mutation=String::from("pair mutation");let pointer=mutation.as_ptr();
    let factory:Arc<dyn ArtifactOwnedValueRetirementFactory<String>>=Arc::new(semio_framework_value::factory::OwnedValueRetirementFactory::<String>::default());let issuer=Arc::as_ptr(&factory);
    let mut first=published_resident(read.source_admission_birth().ok().unwrap());
    let mut second=published_resident(RetainedCloneSourceAdmissionBirth::<String,FactoryOwnedSourceAuthority<String>>::new(FactoryOwnedSourceAuthority::new(mutation,factory)));
    let mut pair=None;assert!(ResidentOriginalSourcePair::receive_demand().copy_bytes<=4096);
    bounded_turn(|effect|{let turn=ResidentOriginalSourcePair::receive(first.get().unwrap(),second.get().unwrap(),&mut pair,effect);RetainedWorkOutcome{result:turn.result.map(|p|RetainedCloneStep::Complete(p.unwrap_or_default())),work:turn.work}});
    assert!(pair.is_some());
    bounded_turn(|effect|{let(a,b)=pair.as_ref().unwrap().sources(first.get().unwrap(),second.get().unwrap(),effect).unwrap();assert!(std::ptr::eq(a.get(),snapshot.as_ref()));assert_eq!(b.get().as_ptr(),pointer);RetainedWorkOutcome{result:Ok(RetainedCloneStep::Complete(Default::default())),work:0}});
    let mut returned_read=None;let mut returned_mutation=None;
    for _ in 0..256{if first.get().unwrap().source_terminal()!=Some(false){break}let(d,w)=first.get().unwrap().handback_quote(4096).unwrap();assert!(d.copy_bytes<=4096);let loan=RetainedCloneGrant{maximum_copy_bytes:4096,..grant()};drive_reply(loan,w,|r|r.as_ref().map_or_else(|e:&semio_framework_value::OriginalRetirementFailure|e.retained_progress(),|s:&RetainedCloneStep|s.progress()),|effect,reply,recover|pair.as_mut().unwrap().first_handback_into(first.get_mut().unwrap(),second.get().unwrap(),&mut returned_read,4096,effect,reply,recover)).result.unwrap();}
    for _ in 0..256{if second.get().unwrap().source_terminal()!=Some(false){break}let(d,w)=second.get().unwrap().handback_quote(4096).unwrap();assert!(d.copy_bytes<=4096);let loan=RetainedCloneGrant{maximum_copy_bytes:4096,..grant()};drive_reply(loan,w,|r|r.as_ref().map_or_else(|e:&semio_framework_value::OriginalRetirementFailure|e.retained_progress(),|s:&RetainedCloneStep|s.progress()),|effect,reply,recover|pair.as_mut().unwrap().second_handback_into(first.get().unwrap(),second.get_mut().unwrap(),&mut returned_mutation,4096,effect,reply,recover)).result.unwrap();}
    assert!(returned_read.is_some()&&returned_mutation.is_some());
    assert!(ResidentOriginalSource::<String,SnapshotRead<String>>::clear_source_demand().copy_bytes<=4096);
    assert!(ResidentOriginalSource::<String,FactoryOwnedSourceAuthority<String>>::clear_source_demand().copy_bytes<=4096);
    bounded_turn(|effect|first.get_mut().unwrap().clear_source(effect));bounded_turn(|effect|second.get_mut().unwrap().clear_source(effect));
    bounded_turn(|effect|ResidentOriginalSourcePair::close(&mut pair,first.get().unwrap(),second.get().unwrap(),effect));assert!(pair.is_none());
    let mut first_box=None;let mut second_box=None;
    bounded_turn(|effect|match first.take_box_into(&mut first_box,effect){semio_framework_value::RetainedWorkPoll::Complete(turn)=>turn,_=>panic!("box handback suspended")});
    bounded_turn(|effect|match second.take_box_into(&mut second_box,effect){semio_framework_value::RetainedWorkPoll::Complete(turn)=>turn,_=>panic!("box handback suspended")});
    let loan=RetainedCloneGrant{maximum_copy_bytes:4096,..grant()};
    drive_reply(loan,64,|r|r.as_ref().map_or_else(ValueError::retained_progress,|s:&RetainedCloneStep|s.progress()),|effect,reply,recover|{assert!(!recover);ResidentOriginalSource::release_boxed_into(&mut first_box,effect,reply)}).result.unwrap();
    drive_reply(loan,64,|r|r.as_ref().map_or_else(ValueError::retained_progress,|s:&RetainedCloneStep|s.progress()),|effect,reply,recover|{assert!(!recover);ResidentOriginalSource::release_boxed_into(&mut second_box,effect,reply)}).result.unwrap();
    assert!(first.terminal_is_empty()&&second.terminal_is_empty()&&first_box.is_none()&&second_box.is_none());
    let read=returned_read.unwrap();assert_eq!(read.lease_identity(),Some(identity));assert!(std::ptr::eq(read.get(),snapshot.as_ref()));assert!(read.return_to_registry());
    if registry.has_returned(){let value=registry.try_take(identity.1,identity.2).unwrap().downcast::<String>().ok().unwrap();assert!(Arc::ptr_eq(&value,&snapshot));}assert!(registry.terminal_is_empty());
    let authority=returned_mutation.unwrap();assert_eq!(authority.get().as_ptr(),pointer);assert!(std::ptr::addr_eq(Arc::as_ptr(authority.factory()),issuer));
    let mut close=ControlledRetirement::new(authority).map_err(|(e,_)|e).unwrap();
    for _ in 0..100_000{if close.terminal_is_empty(){break}let copy=close.next_copy_byte_demand().unwrap();let loan=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:close.next_capacity_byte_demand(copy).unwrap(),maximum_release_bytes:close.next_release_byte_demand().unwrap(),maximum_depth:close.next_depth_demand().unwrap()};drive_reply(loan,64,|r|r.as_ref().map_or_else(|e:&semio_framework_value::OriginalRetirementFailure|e.retained_progress(),|s:&RetainedCloneStep|s.progress()),|effect,reply,recover|if recover{close.recover_step_into(4096,effect,reply)}else{close.step_into(4096,effect,reply)}).result.unwrap();}assert!(close.terminal_is_empty());
}
