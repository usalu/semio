//! 🧪️ Paid destination election agrees with the neutral first-resident law.
use super::*;
use semio_framework_value::RetainedCloneGrant;
use semio_plugin::artifact_app_laws::OriginalWorkFixture;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::{snapshot::{GltfBuffer,GltfDocument,GltfSourceForm},snapshot_root::STDIO_GLTF_DOCUMENT_SCHEMA};
fn snapshot(case:&serde_json::Value)->GltfSnapshot{
 let mut document=GltfDocument::default();document.buffers=case["declared"].as_array().unwrap().iter().map(|n|GltfBuffer{byte_length:n.as_u64().unwrap() as usize,uri:None,name:None,extensions:None,extras:None}).collect();
 GltfSnapshot{schema:STDIO_GLTF_DOCUMENT_SCHEMA.into(),document,buffers:case["rows"].as_array().unwrap().iter().map(|n|vec![0;n.as_u64().unwrap() as usize]).collect(),source_form:GltfSourceForm::Json,omitted_opaque_glb_chunks:false}
}
#[test]
fn exact_election_denial_close_and_cancel(){
 let law:serde_json::Value=serde_json::from_str(include_str!("append-destination.json")).unwrap();
 for case in law["cases"].as_array().unwrap(){for cancel in [false,true]{
  let original=snapshot(case);let other=snapshot(case);let mut caller=OriginalWorkFixture::new();let grant=OriginalWorkFixture::stock();let mut owner=AppendDestination::default();
  caller.work_turn(RetainedCloneGrant::default(),4096,|cx|{assert_eq!(owner.advance(&original,cx)?,BinaryDestinationStep::Pending);Ok(())}).unwrap();assert!(owner.empty());
  let mut result=caller.work_turn(grant,4096,|cx|owner.advance(&original,cx)).unwrap();
  let error=caller.work_turn(grant,4096,|cx|owner.advance(&other,cx)).unwrap_err();caller.retire_owned(error,grant);
  if cancel{caller.cancel().cancel_now();caller.turn(grant,|cx|{assert_eq!(owner.advance(&original,cx)?,BinaryDestinationStep::Pending);Ok(())}).unwrap()}else{
   while result==BinaryDestinationStep::Pending{result=caller.work_turn(grant,4096,|cx|owner.advance(&original,cx)).unwrap()}
   let expected=match case["result"].as_str().unwrap(){"create"=>BinaryDestinationStep::Create,"unavailable"=>BinaryDestinationStep::Unavailable,"existing"=>BinaryDestinationStep::Existing{index:case["index"].as_u64().unwrap() as usize,length:case["length"].as_u64().unwrap() as usize},_=>panic!("invalid fixture")};assert_eq!(result,expected);
  }
  for _ in 0..100{if owner.empty(){break}caller.turn(grant,|cx|{owner.close(cx)?;Ok(())}).unwrap()}assert!(owner.empty());caller.retire_owned(other,grant);caller.retire_owned(original,grant);caller.finish();
 }}
}
