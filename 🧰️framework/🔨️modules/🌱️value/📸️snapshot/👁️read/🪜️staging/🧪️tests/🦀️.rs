//! 🧪️ The captured read keeps its original pointer through projection, split publication, and cancellation.
use super::*;
use crate::{ErasedSnapshotRead,SnapshotReadRegistryHandle};
use semio_framework_value::RetainedCloneGrant;
use semio_framework_value_clone_source_testing::drive::{drive,drive_reply};
use std::sync::Arc;

fn grant() -> RetainedCloneGrant {
    RetainedCloneGrant {
        maximum_items: 1,
        maximum_copy_bytes: 16384,
        maximum_capacity_bytes: 16384,
        maximum_release_bytes: 16384,
        maximum_depth: 128,
    }
}

fn turn(mut step: impl FnMut(&mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome) {
    drive_reply(grant(), 64, |result| result.as_ref().map_or_else(
        ValueError::retained_progress, |step: &RetainedCloneStep| step.progress(),
    ), |effect, reply, recover| {
        assert!(!recover);
        Ok(reply.complete(step(effect).result))
    }).result.unwrap();
}

#[test]
fn snapshot_read_staging_projects_and_releases_the_exact_store_read() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let source=fixture["source"].as_str().unwrap();
    let cuts=fixture["cancelAfterTurns"].as_array().unwrap().iter().map(|cut|cut.as_u64().unwrap());
    for cut in cuts.chain([256]) {
        let registry=SnapshotReadRegistryHandle::new();
        let authority=fixture["authorityGeneration"].as_u64().unwrap();let revision=[fixture["revisionByte"].as_u64().unwrap()as u8;32];assert!(registry.publish_authority(authority,revision));
        let original=Arc::new(source.to_owned());
        let lease=registry.try_issue(original.clone()).unwrap();
        let read=ErasedSnapshotRead::new_captured(original.clone(),lease,authority,revision).try_into_typed::<String>().ok().unwrap();
        let (_, index, generation)=read.lease_identity().unwrap();
        let mut stage=SnapshotReadSourceStaging::default();
        stage.begin(read).ok().unwrap();
        let mut published=None;
        let mut saw_reserved=false;
        for index in 0..cut {
            if stage.terminal_is_empty(){break}
            assert!(stage.next_advance_work_demand().unwrap()>0);
            turn(|effect|stage.step(&mut published,effect));
            if index==2{assert!(registry.publish_authority(authority+1,revision));}
            if !stage.terminal_is_empty(){let read=stage.original_authority().expect("every staged turn exposes its original Store issuer");assert!(std::ptr::eq(read.get(),original.as_ref()));assert_eq!(read.commit_authority_matches(authority,revision),index<2,"staged freshness follows the actual Store issuer");}
            if let Some(reserved)=published.as_ref().filter(|owner|owner.publication_pending()){
                assert!(reserved.try_borrow().is_err());
                saw_reserved=true;
            }
        }
        if cut==256 {
            assert!(saw_reserved&&stage.terminal_is_empty());
            let owner=published.as_ref().unwrap();
            assert!(std::ptr::eq(owner.borrow().get(),original.as_ref()));
            assert_eq!(owner.borrow().get(),fixture["published"].as_str().unwrap());
        }
        let mut returned=None;
        for _ in 0..256 {
            if stage.terminal_is_empty(){break}
            turn(|effect|stage.close_step(&mut returned,&mut published,effect));
        }
        assert!(stage.terminal_is_empty());
        if let Some(read)=returned{assert!(read.return_to_registry());}
        if let Some(mut owner)=published{
            for _ in 0..256 {
                if owner.terminal_is_empty(){break}
                drive(grant(),64,|effect|owner.close_step(4096,effect)).result.unwrap();
            }
            assert!(owner.terminal_is_empty());
        }
        if registry.has_returned(){
            let returned=registry.try_take(index,generation).unwrap().downcast::<String>().ok().unwrap();
            assert!(Arc::ptr_eq(&original,&returned));
        }
        assert!(registry.terminal_is_empty());
    }
}


#[test]
fn original_snapshot_read_matches_only_its_current_store_authority() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️authority-cases.json")).unwrap();
    let generation=fixture["generation"].as_u64().unwrap();
    let revision=[fixture["revisionByte"].as_u64().unwrap() as u8;32];
    for case in fixture["cases"].as_array().unwrap() {
        let name=case["case"].as_str().unwrap();
        let registry=SnapshotReadRegistryHandle::new();
        let sibling=SnapshotReadRegistryHandle::new();
        assert!(registry.publish_authority(generation,revision));
        assert!(sibling.publish_authority(generation,revision));
        let original=Arc::new(String::from("committed source"));
        let lease=registry.try_issue(original.clone()).unwrap();
        let read=ErasedSnapshotRead::new_captured(original.clone(),lease,generation,revision).try_into_typed::<String>().ok().unwrap();
        let (_,index,lease_generation)=read.lease_identity().unwrap();
        let mut requested_generation=generation;
        let mut requested_revision=revision;
        match name {
            "current" | "foreign-issuer" => (),
            "wrong-generation" => requested_generation+=1,
            "wrong-revision" => requested_revision[0]^=1,
            "replaced-generation" => assert!(registry.publish_authority(generation+1,revision)),
            "replaced-revision" => { let mut changed=revision;changed[0]^=1;assert!(registry.publish_authority(generation,changed)); },
            "revoked" => registry.revoke_authority(),
            _ => panic!("unknown case: {name}"),
        }
        let issuer=if name=="foreign-issuer" { &sibling } else { &registry };
        let matches=read.belongs_to(issuer) && read.commit_authority_matches(requested_generation,requested_revision);
        assert_eq!(matches,case["expected"].as_bool().unwrap(),"{name}");
        assert!(read.return_to_registry());
        let returned=registry.try_take(index,lease_generation).unwrap().downcast::<String>().ok().unwrap();
        assert!(Arc::ptr_eq(&original,&returned));
        assert!(registry.terminal_is_empty());
    }
}
