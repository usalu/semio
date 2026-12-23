use crate::editor::flow::presence::{FlowPresence, FlowPresenceMutation};
use semio_framework_test_fixtures::fixture_text;
#[allow(unused_imports)]
use std::sync::Arc;
#[allow(unused_imports)]
use semio_framework_value::{ValueError, RetainedCloneProgress};
use crate::editor::flow::presence::retirement::*;
use semio_plugin::{ArtifactApp,EditorApp,PluginLifecycleStep};
use semio_framework_value::retained_clone::RetainedCloneGrant;

fn presence(value:&serde_json::Value)->FlowPresence{let text=value["unit"].as_str().unwrap().repeat(value["repeat"].as_u64().unwrap() as usize);FlowPresence{preview_off_node_ids:if text.is_empty(){vec![]}else{vec![text]},camera:semio_framework_artifact_flow_flow::CameraJson{x:2.0,y:3.0,zoom:4.0},held_rows:vec![]}}
fn original_grant(copy:usize)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:256}}
fn decode<T>(grant:RetainedCloneGrant,operation:impl FnOnce(&mut store::NativeSnapshotDecodeOwner<'_,'_>)->T)->T{
 let mut recipient=semio_framework_value_native_owned::native_decoding::NativeDecodeRetirementRecipient::new();let mut accepted=|_|true;let mut native=semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(1<<20,&mut accepted);native.install_retirement_recipient(&mut recipient).unwrap();let mut original=store::NativeSnapshotDecodeOwner::new(&mut native,grant);let output=operation(&mut original);assert!(original.progress().fits(grant));drop(original);assert!(!native.has_retirement_owner());drop(native);assert!(!recipient.has_owner());output
}
#[test]
fn flow_presence_store_owners_preserve_readers_and_retire_neutral_byte_grants(){
 type App=EditorApp<crate::editor::flow::FlowPlayApp>;let fixture:serde_json::Value=serde_json::from_str(fixture_text!("../../../../../🧪️tests/🧫️fixtures/👥️presence-owners/🔣️.json")).unwrap();
 for row in fixture["cases"].as_array().unwrap(){for copy in [1,3,64]{let grant=original_grant(copy);let mut owner=store::PresenceStore::<FlowPresence,FlowPresenceMutation>::new(presence(&row["local"]));owner.install_local_retirement_factory(App::build_presence_local_root_retirement_factory().unwrap()).unwrap();owner.install_peer_retirement_factory(App::build_presence_peer_retirement_factory().unwrap()).unwrap();
 let(mut publication,receipt)=owner.begin_peer_publication(grant).unwrap();assert!(receipt.fits(grant));assert!(!publication.prune_one(|_|true,grant).unwrap().0);
 for peer in row["peers"].as_array().unwrap(){let mut actor=Some(peer["actor"].as_str().unwrap().to_owned());let mut source=Some(presence(peer));let step=decode(grant,|original|publication.adopt(&mut actor,&mut source,0,original)).unwrap();assert!(step.progress().fits(grant));assert!(actor.is_none()&&source.is_none());}
 while publication.release_created_one(grant).unwrap().0{}let(commit,receipt)=decode(grant,|original|publication.take_commit(original)).unwrap();assert!(receipt.fits(grant));assert!(publication.terminal_is_empty());
 if let Some(mut retired)=owner.publish_peer_commit(commit).ok().unwrap(){let mut idle=0;for _ in 0..100000{if retired.terminal_is_empty(){break}let step=semio_framework_value_clone_source_testing::drive::drive(grant,1<<16,|effect|{match retired.close_step(effect){Ok(step)=>semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome{result:Ok(step),work:effect.performed_work()}),Err(semio_framework_value::RetirementPollExit::Pending(work))=>semio_framework_value::RetainedWorkPoll::Pending{work},Err(semio_framework_value::RetirementPollExit::Failed(error))=>semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome{result:Err(error),work:effect.performed_work()})}}).result.unwrap();let receipt=step.progress();assert!(receipt.fits(grant));if receipt==Default::default(){idle+=1}else{idle=0}assert!(idle<64,"original peer publication close stalled");}assert!(retired.terminal_is_empty());}
 let shared=row["sharedRoot"].as_bool().unwrap();let mut reader=shared.then(||owner.peers_root());let mut disposer=App::build_presence_store_disposer().unwrap();assert_eq!(disposer.close_step_cold(&mut owner,RetainedCloneGrant{maximum_items:0,..grant}).unwrap(),PluginLifecycleStep::Progress(Default::default()));assert!(!owner.retirement_started());let mut observed=false;let mut idle=0;
 for _ in 0..100000{if disposer.terminal_is_empty(&owner){break}let(step,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||disposer.close_step_cold(&mut owner,grant).unwrap());if let Some(receipt)=step.progress(){assert!(receipt.fits(grant));assert_eq!((heap.requested_bytes,heap.released_bytes),(receipt.retained_capacity_bytes,receipt.released_bytes));if receipt==Default::default(){idle+=1}else{idle=0}}else{assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));idle+=1;}
 if idle>0&&reader.is_some(){let captured=reader.take().unwrap();let actual=captured.peers().map(|(actor,value)|(actor.to_owned(),value.clone())).collect::<Vec<_>>();let expected=row["peers"].as_array().unwrap().iter().map(|peer|(peer["actor"].as_str().unwrap().to_owned(),presence(peer))).collect::<Vec<_>>();assert_eq!(actual,expected);drop(captured);observed=true;idle=0;}
 assert!(idle<64,"original presence full-grant close stalled copy={copy}");}
 assert!(disposer.terminal_is_empty(&owner));assert_eq!(observed,shared);assert!(owner.begin_peer_publication(grant).is_err());assert_eq!(disposer.close_step_cold(&mut owner,RetainedCloneGrant{maximum_items:0,..grant}).unwrap(),PluginLifecycleStep::Complete(Default::default()));
 }}
}
