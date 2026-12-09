use std::sync::Arc;
use std::sync::atomic::Ordering;
use super::*;
use semio_framework_value::retained_clone::RetainedCloneSource;

#[test]
fn captured_store_source_preserves_original_read_on_refusal_and_returns_root_to_its_original_registry(){
    let law:serde_json::Value=serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🎟️source-authority/🔣️.json")).unwrap();
    let registry=crate::SnapshotReadRegistryHandle::new();let mut value=String::with_capacity(law["ownerCapacity"].as_u64().unwrap()as usize);value.push_str(law["owner"].as_str().unwrap());let owner=Arc::new(value);let pointer=Arc::as_ptr(&owner);let lease=registry.try_issue(Arc::clone(&owner)).unwrap_or_else(|_|panic!("original Store read issue"));let(index,generation)=(lease.index,lease.generation);let read=SnapshotRead::new(owner,lease);
    let(bytes,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||RetainedCloneSource::<String,SnapshotRead<String>>::borrowed_constructor_capacity_bytes::<SnapshotRead<String>>());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));let(items,depth)=(law["birth"]["items"].as_u64().unwrap()as usize,law["birth"]["depth"].as_u64().unwrap()as usize);let quoted=RetainedCloneGrant{maximum_items:law["birth"]["items"].as_u64().unwrap()as usize,maximum_copy_bytes:RetainedCloneSource::<String,SnapshotRead<String>>::borrowed_constructor_copy_bytes::<SnapshotRead<String>>(),maximum_capacity_bytes:bytes,maximum_depth:law["birth"]["depth"].as_u64().unwrap()as usize,..Default::default()};let funded=|d:semio_framework_value::RetirementDemand|RetainedCloneGrant{maximum_items:items,maximum_copy_bytes:d.copy_bytes,maximum_capacity_bytes:d.capacity_bytes,maximum_release_bytes:d.release_bytes,maximum_depth:depth};
    let mut admission=read.source_admission().unwrap_or_else(|(error,_)|panic!("{error}"));
    for currency in law["refusals"].as_array().unwrap(){let grant=funded(admission.next_demand().unwrap());let denied=match currency.as_str().unwrap(){"items"=>RetainedCloneGrant{maximum_items:0,..grant},"capacity"=>RetainedCloneGrant{maximum_capacity_bytes:0,..grant},"depth"=>RetainedCloneGrant{maximum_depth:0,..grant},_=>unreachable!()};let turn=crate::presence_test_retirement::turn(denied,admission.advance_work_demand().unwrap(),|effect|admission.advance(effect));assert_eq!(turn.result.unwrap().progress(),RetainedCloneProgress::default());assert_eq!(turn.work,0);let read=admission.original_authority().unwrap();assert_eq!(read.get()as*const String,pointer);assert_eq!(read.lease.as_ref().unwrap().index,index);assert_eq!(read.lease.as_ref().unwrap().generation,generation);assert!(registry.contains(index,generation));}
    let mut returned=None;for _ in 0..8{if admission.terminal_is_empty(){break;}let demand=admission.next_return_demand().unwrap();let units=admission.return_work_demand().unwrap();let grant=funded(demand);assert!(crate::presence_test_retirement::turn(grant,units,|effect|admission.return_inputs(&mut returned,effect)).result.unwrap().progress().fits(grant));}
    assert!(admission.terminal_is_empty());drop(admission);let(read,())=returned.expect("a refused source admission hands its exact original read back");assert_eq!(read.get()as*const String,pointer);assert!(registry.contains(index,generation));
    let(mut born,mut released)=(0usize,0usize);let(mut source,receipt)=semio_framework_value_clone_source_testing::drive::with_bank(|bank|match semio_framework_value_clone_source_testing::admit_projected_with::<String,SnapshotRead<String>,()>(bank,read,(),|d,_|funded(d),&mut |_,g,p|{assert!(p.fits(g),"a phase receipt {p:?} exceeds its grant {g:?}");assert!(p.retained_capacity_bytes<=quoted.maximum_capacity_bytes&&p.copied_items<=quoted.maximum_items,"a phase receipt {p:?} exceeds the quoted birth grant {quoted:?}")}).result{Ok(admitted)=>admitted,Err(recovery)=>panic!("captured store source admission refused its quoted birth grant {quoted:?}: {:?}",recovery.error())});born+=receipt.retained_capacity_bytes;released+=receipt.released_bytes;assert_eq!(source.borrow().get()as*const String,pointer);
    for _ in 0..law["maximumTurns"].as_u64().unwrap(){if source.terminal_is_empty(){break;}let grant=crate::presence_test_retirement::CLOSE_GRANT;assert!(source.next_close_copy_byte_demand().unwrap()<=grant.maximum_copy_bytes);assert!(source.next_close_capacity_byte_demand(grant.maximum_copy_bytes).unwrap()<=grant.maximum_capacity_bytes);assert!(source.next_close_release_byte_demand().unwrap()<=grant.maximum_release_bytes);assert!(source.next_close_depth_demand().unwrap()<=grant.maximum_depth);let body=grant.maximum_copy_bytes;let step=semio_framework_value_clone_source_testing::drive::drive(grant,source.next_close_work_demand(body).unwrap(),|effect|source.close_step(body,effect)).result.unwrap();assert!(step.progress().fits(grant));born+=step.progress().retained_capacity_bytes;released+=step.progress().released_bytes;}
    assert!(source.terminal_is_empty());assert_eq!(released,born);assert!(registry.contains(index,generation));assert_eq!(registry.returned.load(Ordering::Acquire),law["afterSourceClose"]["returned"].as_u64().unwrap()as usize);assert_eq!(semio_framework_trace::observe_heap_allocations_on_this_thread(||drop(source)).1.released_bytes,0);
    let mut original=None;
    for _ in 0..crate::SNAPSHOT_READ_LEASE_CAPACITY {
        let (result,heap)=crate::presence_test_retirement::with_effect(crate::presence_test_retirement::CLOSE_GRANT,1<<20,&mut None,|effect|semio_framework_trace::observe_heap_allocations_on_this_thread(||registry.try_admit_one_returned::<String,_>(effect,|original,effect|{assert_eq!(original.as_ref().map(Arc::as_ptr),Some(pointer));assert_eq!(original.as_deref().map(String::as_str),Some(law["owner"].as_str().unwrap()));crate::presence_test_retirement::admit_returned_arc(original,effect)}).result));
        let (owner,receipt)=result.unwrap();assert_eq!((heap.requested_bytes,heap.released_bytes),(receipt.retained_capacity_bytes,receipt.released_bytes));original=owner;if original.is_some(){break;}
    }
    assert!(original.is_some());crate::presence_test_retirement::finish_box(&mut original);assert!(registry.terminal_is_empty());crate::presence_test_retirement::finish_registry(registry);
}


#[test]
fn store_read_terminal_registry_receipt_preserves_original_system_release() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../../../../👥️presence/🧪️tests/🧫️fixtures/🧹️retirement.json")).unwrap();
    let grant = crate::presence_test_retirement::CLOSE_GRANT;
    let registry = crate::SnapshotReadRegistryHandle::new();
    let mut cursor = SnapshotReadRetirement::<String> { read: ManuallyDrop::new(None), alias: ManuallyDrop::new(None), registry: ManuallyDrop::new(Some(crate::SnapshotReadRegistryAliasRetirement::new(registry))), active_returned: ManuallyDrop::new(None) };
    let mut final_release = 0;
    let mut receipts = std::collections::VecDeque::new();
    for _ in 0..1024 {
        let step = crate::presence_test_retirement::close_cursor(&mut cursor, grant, grant.maximum_copy_bytes);
        let receipt = match step { RetirementStep::Progress(receipt, _) => receipt, RetirementStep::Complete(_) => RetainedCloneProgress::default(), RetirementStep::Failure(error, _) => panic!("{error}"), _ => panic!("original registry cursor has no alternate physical authority") };
        assert!(receipt.fits(grant));
        if receipts.len() == 4 { receipts.pop_front(); }
        receipts.push_back(receipt);
        final_release += receipt.released_bytes;
        if cursor.terminal_is_empty() { break; }
        assert!(receipt != RetainedCloneProgress::default(), "an unfunded original registry frontier must not stall under its full close grant");
    }
    assert_eq!(cursor.terminal_is_empty(), law["terminalRegistry"]["expectedTerminal"].as_bool().unwrap(), "registry cursor did not reach terminal; last receipts {:?}", receipts);
    assert_eq!(final_release != 0, law["terminalRegistry"]["finalReleaseMustBeReported"].as_bool().unwrap());
}
