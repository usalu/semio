//! 🔁 Exact handback of the captured Store read to a later preparation owner.
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,ValueError};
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
    let read=ErasedSnapshotRead::new(original.clone(),lease).try_into_typed::<String>().ok().unwrap();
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
    let value=registry.try_take(identity.1,identity.2).unwrap().downcast::<String>().ok().unwrap();
    assert!(Arc::ptr_eq(&value,&original));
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
