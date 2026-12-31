//! 🧪️ Paid replacement scanning agrees with the neutral reference law.
use super::*;
use semio_framework_value::RetainedCloneGrant;
use semio_plugin::artifact_app_laws::OriginalWorkFixture;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::{snapshot::{GltfDocument,GltfJson,GltfSourceForm},snapshot_root::STDIO_GLTF_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_gltf_mutations::standards::v2_0::subsets::any::schema::composite::replace_image;
fn snapshot(case:&serde_json::Value)->GltfSnapshot{
 let image=case["image"].as_u64().unwrap() as usize;let document:GltfDocument=serde_json::from_value(serde_json::json!({"asset":{"version":"2.0"},"images":vec![serde_json::json!({});image+1],"textures":case["textures"]})).unwrap();
 GltfSnapshot{schema:STDIO_GLTF_DOCUMENT_SCHEMA.into(),document,buffers:Vec::new(),source_form:GltfSourceForm::Json, omitted_opaque_glb_chunks: false }
}
#[test]
fn exact_grant_source_binding_and_shipped_replacement_agree(){
 let law:serde_json::Value=serde_json::from_str(include_str!("image-compatibility.json")).unwrap();
 for case in law["cases"].as_array().unwrap(){
  let original=snapshot(case);let other=snapshot(case);let image=case["image"].as_u64().unwrap() as usize;let webp=case["webp"].as_bool().unwrap();let mut caller=OriginalWorkFixture::new();let stock=OriginalWorkFixture::stock();let mut owner=ReplacementCompatibility::default();
  let exact=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:ReplacementCompatibility::quote().copied_bytes,maximum_depth:1,..Default::default()};let short=RetainedCloneGrant{maximum_copy_bytes:exact.maximum_copy_bytes-1,..exact};
  caller.work_turn(stock,4096,|cx|cx.with_retained_loan(short,|cx|{assert_eq!(owner.advance(1,&original,image,webp,cx)?,ImageCompatibilityStep::Pending);Ok(())})).unwrap();assert!(owner.empty());
  let mut result=caller.work_turn(stock,4096,|cx|cx.with_retained_loan(exact,|cx|owner.advance(1,&original,image,webp,cx))).unwrap();assert!(!owner.empty());
  for error in [caller.work_turn(stock,4096,|cx|owner.advance(1,&other,image,webp,cx)).unwrap_err(),caller.work_turn(stock,4096,|cx|owner.advance(2,&original,image,webp,cx)).unwrap_err(),caller.work_turn(stock,4096,|cx|owner.advance(1,&original,image+1,webp,cx)).unwrap_err(),caller.work_turn(stock,4096,|cx|owner.advance(1,&original,image,!webp,cx)).unwrap_err()]{caller.retire_owned(error,stock)}
  for _ in 0..1000{if result!=ImageCompatibilityStep::Pending{break}result=caller.work_turn(stock,4096,|cx|owner.advance(1,&original,image,webp,cx)).unwrap()}let compatible=case["compatible"].as_bool().unwrap();assert_eq!(result,if compatible{ImageCompatibilityStep::Compatible}else{ImageCompatibilityStep::Incompatible});
  let bytes:&[u8]=if webp{b"RIFF0000WEBP0"}else{&[137,80,78,71,13,10,26,10]};assert_eq!(replace_image(&original,image,bytes).is_ok(),compatible);
  caller.cancel().cancel_now();caller.turn(stock,|cx|{assert_eq!(owner.advance(1,&original,image,webp,cx)?,ImageCompatibilityStep::Pending);Ok(())}).unwrap();for _ in 0..100{if owner.empty(){break}caller.turn(stock,|cx|{owner.close(cx)?;Ok(())}).unwrap()}assert!(owner.empty());caller.retire_owned(other,stock);caller.retire_owned(original,stock);caller.finish();
 }
}
#[test]
fn duplicate_extension_and_source_keys_use_the_first_member(){
 let case=serde_json::json!({"image":0,"textures":[{}]});let mut original=snapshot(&case);original.document.textures[0].extensions=Some(GltfJson::Object(vec![("EXT_texture_webp".into(),GltfJson::Object(vec![("source".into(),GltfJson::Null),("source".into(),GltfJson::Number(0.0))])),("EXT_texture_webp".into(),GltfJson::Object(vec![("source".into(),GltfJson::Number(0.0))]))]));
 let mut cursor=ImageCompatibility::default();let mut result=ImageCompatibilityStep::Pending;for _ in 0..20{if result!=ImageCompatibilityStep::Pending{break}result=cursor.step(&original.document,0,false)}assert_eq!(result,ImageCompatibilityStep::Compatible);assert!(replace_image(&original,0,&[137,80,78,71,13,10,26,10]).is_ok());
}
