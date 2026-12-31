//! 🧪️ Exact paid reference tail agrees with neutral glTF cases.
use super::*;
use semio_framework_value::RetainedCloneGrant;
use semio_plugin::artifact_app_laws::OriginalWorkFixture;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::{snapshot::{GltfDocument,GltfSourceForm},snapshot_root::STDIO_GLTF_DOCUMENT_SCHEMA};
fn snapshot(case:&serde_json::Value)->GltfSnapshot{let document:GltfDocument=serde_json::from_value(case["document"].clone()).unwrap();GltfSnapshot{schema:STDIO_GLTF_DOCUMENT_SCHEMA.into(),document,buffers:Vec::new(),source_form:GltfSourceForm::Json,omitted_opaque_glb_chunks:false}}
#[test]
fn exact_grant_and_first_invalid_reference(){
 let law:serde_json::Value=serde_json::from_str(include_str!("append-reference.json")).unwrap();
 for case in law["cases"].as_array().unwrap(){for cancel in [false,true]{
  let original=snapshot(case);let other=snapshot(case);let mut caller=OriginalWorkFixture::new();let stock=OriginalWorkFixture::stock();let mut owner=AppendReferences::default();
  let exact=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:AppendReferences::quote().copied_bytes,maximum_depth:1,..Default::default()};let short=RetainedCloneGrant{maximum_copy_bytes:exact.maximum_copy_bytes-1,..exact};
  caller.work_turn(stock,4096,|cx|cx.with_retained_loan(short,|cx|{assert_eq!(cx.retained_grant().maximum_copy_bytes,short.maximum_copy_bytes);assert_eq!(owner.advance(&original,cx)?,ReferenceStep::Pending);Ok(())})).unwrap();assert!(owner.empty());
  caller.work_turn(stock,4096,|cx|cx.with_retained_loan(exact,|cx|{assert_eq!(cx.retained_grant().maximum_copy_bytes,exact.maximum_copy_bytes);let _=owner.advance(&original,cx)?;Ok(())})).unwrap();assert!(!owner.empty());
  let error=caller.work_turn(stock,4096,|cx|owner.advance(&other,cx)).unwrap_err();caller.retire_owned(error,stock);
  if cancel{caller.cancel().cancel_now();caller.turn(stock,|cx|{assert_eq!(owner.advance(&original,cx)?,ReferenceStep::Pending);Ok(())}).unwrap()}else{
   let mut result=ReferenceStep::Pending;for _ in 0..10000{if result!=ReferenceStep::Pending{break}result=caller.work_turn(stock,4096,|cx|owner.advance(&original,cx)).unwrap()}
   match case["expected"].as_str(){None=>assert_eq!(result,ReferenceStep::Done),Some(pointer)=>match result{ReferenceStep::Invalid(actual)=>assert_eq!(actual,pointer),_=>panic!("expected invalid reference")}}
  }
  for _ in 0..100{if owner.empty(){break}caller.turn(stock,|cx|{owner.close(cx)?;Ok(())}).unwrap()}assert!(owner.empty());caller.retire_owned(other,stock);caller.retire_owned(original,stock);caller.finish();
 }}
}
