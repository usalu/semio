#[test]
fn cold_registry_funded_original_source_law() {
 use crate::funded_seal::RegistrySeal;
 use crate::requests::{ActivationLease,ActivationOwner};
 use std::sync::{Arc,atomic::{AtomicBool,Ordering}};
 use std::rc::Rc;
 struct Resident(AtomicBool);
 impl ActivationOwner for Resident { fn activation_is_live(&self)->bool { self.0.load(Ordering::SeqCst) } }
 let resident=Arc::new(Resident(AtomicBool::new(true)));let wrong=Arc::new(Resident(AtomicBool::new(true)));
 let live=ActivationLease::from_owner(&resident);let foreign_resident=ActivationLease::from_owner(&wrong);
 let mut caller=fixture::OriginalFixtureCaller::admit().unwrap();let mut foreign=fixture::OriginalFixtureCaller::admit().unwrap();
 let mut owner=RegistrySeal::empty();
 caller.host_turn(|cx|{let denied=semio_framework_value::RetainedCloneGrant{maximum_capacity_bytes:0,..cx.retained_grant()};cx.with_retained_loan(denied,|cx|{let (result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||owner.issue(42,&live,cx)); assert!(result?.is_none());assert_eq!(heap.requested_bytes,0);Ok(())})}).unwrap();
 let mut installed=caller.host_turn(|cx|owner.issue(42,&live,cx)).unwrap().unwrap();
 let mut independently_minted=RegistrySeal::empty();
 let mut unrelated=caller.host_turn(|cx|independently_minted.issue(42,&live,cx)).unwrap().unwrap();
 let slot=Rc::new(7_u64);let same_value=Rc::new(7_u64);
 caller.host_turn(|cx| {
   assert!(installed.admission_matches(42,&live,cx));assert!(!installed.admission_matches(43,&live,cx));
   assert!(owner.with_transfer(&slot,&same_value,&live,&live,cx,|_,_|()).is_none());
   assert!(owner.with_transfer(&slot,&slot,&foreign_resident,&live,cx,|_,_|()).is_none());
   owner.with_transfer(&slot,&slot,&live,&live,cx,|proof,cx|{assert!(installed.accepts(&proof,&live,42,cx));assert!(!installed.accepts(&proof,&live,43,cx));}).unwrap();
   independently_minted.with_transfer(&slot,&slot,&live,&live,cx,|proof,cx|assert!(!installed.accepts(&proof,&live,42,cx))).unwrap();
   Ok(())
 }).unwrap();
 foreign.host_turn(|cx|{assert!(!installed.admission_matches(42,&live,cx));assert!(owner.with_transfer(&slot,&slot,&live,&live,cx,|_,_|()).is_none());assert!(installed.close(cx).is_err());assert!(owner.close(cx).is_err());Ok(())}).unwrap();
 assert!(!caller.host_turn(|cx|cx.with_original_retirement(|cx|owner.close(cx))).unwrap());
 caller.host_turn(|cx|{let denied=semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:0,..cx.retained_grant()};cx.with_retained_loan(denied,|cx|cx.with_original_retirement(|cx|{assert!(!installed.close(cx)?);Ok(())}))}).unwrap();
 assert!(caller.host_turn(|cx|owner.revoke(cx)).unwrap());
 caller.host_turn(|cx|{assert!(owner.with_transfer(&slot,&slot,&live,&live,cx,|_,_|()).is_none());Ok(())}).unwrap();
 assert!(caller.host_turn(|cx|cx.with_original_retirement(|cx|installed.close(cx))).unwrap());
 caller.host_turn(|cx|{let denied=semio_framework_value::RetainedCloneGrant{maximum_release_bytes:0,..cx.retained_grant()};cx.with_retained_loan(denied,|cx|cx.with_original_retirement(|cx|{let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||owner.close(cx));assert!(!result?);assert_eq!(heap.released_bytes,0);Ok(())}))}).unwrap();
 assert!(caller.host_turn(|cx|cx.with_original_retirement(|cx|owner.close(cx))).unwrap());
 assert!(caller.host_turn(|cx|cx.with_original_retirement(|cx|unrelated.close(cx))).unwrap());
 assert!(caller.host_turn(|cx|cx.with_original_retirement(|cx|independently_minted.close(cx))).unwrap());
 foreign.retire_host().unwrap();caller.retire_host().unwrap();
}
