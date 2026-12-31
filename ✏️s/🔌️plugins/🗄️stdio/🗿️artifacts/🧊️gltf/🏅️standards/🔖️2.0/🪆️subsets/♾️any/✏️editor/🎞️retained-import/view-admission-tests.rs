//! 🧪️ Paid source-view admission and live stored-view parity.
use super::OwnedViewAdmission;
use semio_framework_value::RetainedCloneGrant;
use semio_plugin::artifact_app_laws::OriginalWorkFixture;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::{io::{view_bytes,view_admission::ViewAdmissionStep},schema::{snapshot::{GltfDocument,GltfJson,GltfSourceForm},snapshot_root::{GltfSnapshot,STDIO_GLTF_DOCUMENT_SCHEMA}}};
fn snapshot(case:&serde_json::Value)->GltfSnapshot{
 let mut document:GltfDocument=serde_json::from_value(serde_json::json!({"asset":{"version":"2.0"},"bufferViews":case["views"]})).unwrap();
 if let Some(pairs)=case["pairs"].as_array(){document.buffer_views[0].extensions=Some(GltfJson::Object(pairs.iter().map(|p|(p[0].as_str().unwrap().to_owned(),GltfJson::Null)).collect()))}
 GltfSnapshot{schema:STDIO_GLTF_DOCUMENT_SCHEMA.into(),document,buffers:case["rows"].as_array().unwrap().iter().map(|row|row.as_array().unwrap().iter().map(|v|v.as_u64().unwrap() as u8).collect()).collect(),source_form:GltfSourceForm::Json,omitted_opaque_glb_chunks:false}
}
#[test]
fn exact_grant_source_binding_and_stored_view_parity(){
 let law:serde_json::Value=serde_json::from_str(include_str!("view-admission.json")).unwrap();
 for case in law["cases"].as_array().unwrap(){for cancel in [false,true]{
  let original=snapshot(case);let other=snapshot(case);let index=case["index"].as_u64().unwrap() as usize;let maximum=case["maximum"].as_u64().unwrap() as usize;let mut caller=OriginalWorkFixture::new();let stock=OriginalWorkFixture::stock();let mut owner=OwnedViewAdmission::default();
  let exact=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:OwnedViewAdmission::quote().copied_bytes,maximum_depth:1,..Default::default()};let short=RetainedCloneGrant{maximum_copy_bytes:exact.maximum_copy_bytes-1,..exact};
  caller.work_turn(stock,4096,|cx|cx.with_retained_loan(short,|cx|{assert_eq!(cx.retained_grant().maximum_copy_bytes,short.maximum_copy_bytes);assert_eq!(owner.advance(&original,index,maximum,cx)?,ViewAdmissionStep::Pending);Ok(())})).unwrap();assert!(owner.empty());
  let mut result=caller.work_turn(stock,4096,|cx|cx.with_retained_loan(exact,|cx|{assert_eq!(cx.retained_grant().maximum_copy_bytes,exact.maximum_copy_bytes);owner.advance(&original,index,maximum,cx)})).unwrap();assert!(!owner.empty());
  let error=caller.work_turn(stock,4096,|cx|owner.advance(&other,index,maximum,cx)).unwrap_err();caller.retire_owned(error,stock);
  let error=caller.work_turn(stock,4096,|cx|owner.advance(&original,index,maximum+1,cx)).unwrap_err();caller.retire_owned(error,stock);
  if cancel{caller.cancel().cancel_now();caller.turn(stock,|cx|{assert_eq!(owner.advance(&original,index,maximum,cx)?,ViewAdmissionStep::Pending);Ok(())}).unwrap()}else{
   for _ in 0..10000{if result!=ViewAdmissionStep::Pending{break}result=caller.work_turn(stock,4096,|cx|owner.advance(&original,index,maximum,cx)).unwrap()}
   match case["result"].as_str().unwrap(){"stored"=>{let ViewAdmissionStep::Stored{buffer,start,end}=result else{panic!("missing stored view")};let expected:Vec<u8>=case["slice"].as_array().unwrap().iter().map(|v|v.as_u64().unwrap() as u8).collect();assert_eq!(&original.buffers[buffer][start..end],expected);assert_eq!(&*view_bytes(&original.document,&original.buffers,index).unwrap(),expected)},"empty"=>assert_eq!(result,ViewAdmissionStep::Empty),"missing"=>assert_eq!(result,ViewAdmissionStep::Missing),"bounds"=>assert_eq!(result,ViewAdmissionStep::Bounds),"invalid-view"=>assert_eq!(result,ViewAdmissionStep::InvalidView),"over-limit"=>assert_eq!(result,ViewAdmissionStep::OverLimit),"meshopt"=>assert_eq!(result,ViewAdmissionStep::Meshopt),_=>panic!("bad fixture")}
   if matches!(result,ViewAdmissionStep::Empty|ViewAdmissionStep::Missing|ViewAdmissionStep::Bounds|ViewAdmissionStep::InvalidView){assert!(view_bytes(&original.document,&original.buffers,index).is_err())}
  }
  for _ in 0..100{if owner.empty(){break}caller.turn(stock,|cx|{owner.close(cx)?;Ok(())}).unwrap()}assert!(owner.empty());caller.retire_owned(other,stock);caller.retire_owned(original,stock);caller.finish();
 }}
}
