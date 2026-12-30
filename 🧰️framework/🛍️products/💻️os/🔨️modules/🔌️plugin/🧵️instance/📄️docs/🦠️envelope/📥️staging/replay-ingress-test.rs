//! 🧪️ The mounted replay ingress owns only the bytes it has actually accepted.
use super::*;
use semio_framework_value::{AuthoringWallet,RetainedCloneGrant,RetainedWorkPoll};
fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<26,maximum_release_bytes:1<<26,maximum_depth:128}}
fn funded<R>(f:impl FnOnce(&mut RetainedAllocationEffect<'_>)->R)->R{AuthoringWallet::new(grant(),1<<20).run_invoked(grant(),1<<20,f).unwrap().unwrap().output}
#[test]
fn exact_offsets_seal_and_paid_cancellation(){
 let cases:serde_json::Value=serde_json::from_str(include_str!("replay-ingress.json")).unwrap();
 let bytes=cases["bytes"].as_str().unwrap().as_bytes();let mut owner=funded(|effect|ReplayIngress::admit(7,8,9,10,"document",bytes.len(),effect)).unwrap().unwrap().0;
 assert!(funded(|effect|owner.append(7,8,1,bytes.len(),bytes,effect)).is_err());
 assert!(funded(|effect|owner.cancel(7,9,effect)).is_err());
 let mut offset=0;for _ in 0..10000{if offset==bytes.len(){break}let(accepted,_)=funded(|effect|owner.append(7,8,offset,bytes.len(),&bytes[offset..],effect)).unwrap();offset+=accepted;}
 assert_eq!(offset,bytes.len());assert!(funded(|effect|owner.seal(7,8,effect)).unwrap().is_some());assert!(owner.sealed());assert!(funded(|effect|owner.append(7,8,offset,bytes.len(),b"x",effect)).is_err());
 assert!(funded(|effect|owner.cancel(7,8,effect)).unwrap().is_some());
 for _ in 0..100000{if owner.terminal_is_empty(){break}match funded(|effect|owner.close_step(4096,effect)){RetainedWorkPoll::Pending{..}=>{},RetainedWorkPoll::Complete(turn)=>{turn.result.unwrap();}}}
 assert!(owner.terminal_is_empty());
}

