//! 🧪️ Original image publication preserves mutation/selection identity through all funding refusals.
use semio_framework_test_fixtures::fixture_text;

#[allow(unused_imports)] use semio_s_artifact_draw_drawing_model::{DrawingImageAsset, DrawingImageBody, DrawingLayerNode};
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
#[allow(unused_imports)] use semio_plugin::{AppOperationContext,InteractionWrite};
#[allow(unused_imports)] use semio_framework_value::{paged::{PagedUtf8,PagedUtf8AppendCursor},retained_clone::{RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep},RetirementDemand,ValueError,ValueRefusalKind};
#[allow(unused_imports)] use semio_framework_value::ErasedSnapshotRetirement as _;
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_editor_commands::import_image::publication::*;
fn observe<T>(action:impl FnOnce()->T)->(T,(usize,usize)){let(value,allocation)=semio_framework_trace::observe_heap_allocations_on_this_thread(action);assert!(!allocation.overflowed);(value,(allocation.requested_bytes,allocation.released_bytes))}
fn drain<T: semio_framework_value::retirement::RetireOwned>(value: T) -> (usize, usize) {
 let mut owner=semio_framework_value::retirement::controlled::ControlledRetirement::retain(value);
 let stock=RetainedCloneGrant{maximum_items:2_000_000, maximum_copy_bytes:1<<28, maximum_capacity_bytes:1<<27, maximum_release_bytes:1<<27, maximum_depth:256};
 let mut wallet=semio_framework_value::AuthoringWallet::new(stock,8_000_000);
 let (mut born,mut released)=(0,0);
 for _ in 0..2_000_000 {
  if owner.terminal_is_empty() {return (born,released);}
  let body=wallet.remaining().maximum_copy_bytes.min(262144);
  let demand=owner.next_demand(body).unwrap();
  let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
  let mut measured=None;
  let (turn,_)=wallet.run_settled(grant,1<<20,|effect|{
   let (turn,physical)=observe(||owner.step(body,effect));
   measured=Some(physical);
   turn
  }).unwrap().unwrap();
  let physical=measured.expect("retirement invoked its original producer");
  let progress=turn.result.unwrap().progress();
  assert!(progress.fits(grant));
  assert_eq!(physical,(progress.retained_capacity_bytes,progress.released_bytes));
  wallet.post(progress).unwrap();
  born+=physical.0;
  released+=physical.1;
 }
 panic!("image publication original close stalled")
}
fn admitted(payload:&str)->DrawingImageAsset{
 let file=base64_codec::base64_standard_decode(payload.split_once(',').unwrap().1.as_bytes()).unwrap();
 let mut job=semio_s_artifact_draw_drawing_model::picture_pixels::AdmissionJob::new(file).unwrap();
 loop{if let Some(asset)=job.advance().unwrap(){return asset;}}
}
#[test]
fn drawing_image_publication_original_funding_and_atomic_selection(){
 let law:serde_json::Value=serde_json::from_str(fixture_text!("../../../../📥️import-image/🧵️publication/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let image:serde_json::Value=serde_json::from_str(fixture_text!("../../../../📥️import-image/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();let operation=AppOperationContext{app_instance_id:1,parent_document_id:"images".into(),operation_id:1,generation:1,canonical_base_revision:[0;32],retained:semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation,authoring_seed:"images".into()};let snapshot=DrawingSnapshot::default();let input=semio_s_artifact_draw_drawing_editor_commands::import_image::ImportImage{payload:image["cases"][0]["input"]["payload"].as_str().unwrap().into(),name:Some(law["name"].as_str().unwrap().into()),parent_id:None,insert_index:None,x:None,y:None,replace_id:None};let mut journeys=0;
 for stop in law["cancelAfter"].as_array().unwrap().iter().map(|value|value.as_u64().unwrap()as usize).chain([usize::MAX]){let asset=admitted(image["cases"][0]["input"]["payload"].as_str().unwrap());let original_bytes=asset.bytes().len()+asset.hash().allocated_bytes()+asset.media_type.allocated_bytes();let original_pointer=asset.bytes().as_ptr();let(mut job,physical)=observe(||DrawingImagePublicationJob::new(asset,&operation));assert_eq!(physical,(0,0));let mut born=original_bytes;let mut output=None;
  for turn in 0..20000{if turn==stop{break;}let quote=job.work_demands(&input,&operation,262144).unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:quote.copy_bytes,maximum_capacity_bytes:quote.capacity_bytes,maximum_release_bytes:quote.release_bytes,maximum_depth:quote.depth};if job.ready(){let(value,physical)=observe(||job.take_result(&input,&operation,grant).unwrap().unwrap());assert_eq!(physical,(0,0));assert!(value.1.fits(grant));output=Some(value.0);break;}for axis in law["deniedAxes"].as_array().unwrap(){if axis.as_str()==Some("capacityBytes")&&quote.capacity_bytes==0{continue;}let mut denied=grant;match axis.as_str().unwrap(){"items"=>denied.maximum_items=0,"copyBytes"=>denied.maximum_copy_bytes-=1,"capacityBytes"=>denied.maximum_capacity_bytes-=1,_=>denied.maximum_depth=0};let before=job.fixture_checkpoint();let(receipt,physical)=observe(||job.advance(&snapshot,&input,&operation,denied).unwrap());assert_eq!(receipt,Default::default());assert_eq!(physical,(0,0));assert_eq!(job.fixture_checkpoint(),before);}
   let(receipt,physical)=observe(||job.advance(&snapshot,&input,&operation,grant).unwrap());assert!(receipt.fits(grant));assert_eq!(physical,(quote.capacity_bytes,0));assert_eq!(physical.0,receipt.retained_capacity_bytes);born+=physical.0;
  }
  let(mut close_born,mut released)=drain(job);if let Some(output)=output{assert_eq!(output.mutations.len(),2);assert_eq!(output.selection.len(),1);let DrawingMutation::ImportImageAsset(asset)=&output.mutations[0]else{unreachable!()};assert_eq!(asset.asset.bytes().as_ptr(),original_pointer);assert_eq!(asset.asset_id.to_string_owner(),format!("image-asset-{}",law["identity"]["expectedDigest"].as_str().unwrap()));let DrawingMutation::CreateLayer(layer)=&output.mutations[1]else{unreachable!()};assert_eq!(semio_s_artifact_draw_drawing_model::layer_id(&layer.layer).to_string_owner(),format!("layer-{}",law["identity"]["expectedDigest"].as_str().unwrap()));assert_eq!(output.selection[0].domain,law["selection"]["domain"].as_str().unwrap());assert_eq!(output.selection[0].targets[0].id,semio_s_artifact_draw_drawing_model::layer_id(&layer.layer).to_string_owner());let(additional,bytes)=drain(output);close_born+=additional;released+=bytes;}else{assert_ne!(stop,usize::MAX);}assert_eq!(born+close_born,released);journeys+=1;
 }
}
