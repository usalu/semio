//! 🧪️ Old-view reference decisions agree with the shipped replacement.
use super::*;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::{snapshot::{GltfDocument,GltfSourceForm},snapshot_root::STDIO_GLTF_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_gltf_mutations::standards::v2_0::subsets::any::schema::composite::replace_image;
use serde_json::json;

#[test]
fn old_view_reference_steps_match_shipped_event_order(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("image-old-view.json")).unwrap();
 for case in fixture["cases"].as_array().unwrap(){
  let kind=case["kind"].as_str().unwrap();let mut doc=json!({"asset":{"version":"2.0"},"buffers":[{"byteLength":4}],"bufferViews":[{"buffer":0,"byteOffset":0,"byteLength":4}],"images":[{"bufferView":0,"mimeType":"image/png"}]});
  match kind{
   "image"=>doc["images"].as_array_mut().unwrap().push(json!({"bufferView":0,"mimeType":"image/png"})),
   "accessor"=>doc["accessors"]=json!([{"bufferView":0,"componentType":5126,"count":1,"type":"SCALAR"}]),
   "sparse-index"|"sparse-value"=>{let (index,value)=if kind=="sparse-index"{(0,1)}else{(1,0)};doc["accessors"]=json!([{"componentType":5126,"count":1,"type":"SCALAR","sparse":{"count":1,"indices":{"bufferView":index,"componentType":5121},"values":{"bufferView":value}}}])},
   "draco"|"draco-fraction"|"duplicate-outer"|"duplicate-inner"=>{let reference=if kind=="draco"{json!(0)}else{json!(0.5)};doc["meshes"]=json!([{"primitives":[{"attributes":{},"extensions":{"KHR_draco_mesh_compression":{"bufferView":reference,"attributes":{}}}}]}])},
   "missing"=>doc["images"][0]["bufferView"]=json!(1),
   _=>{}
  }
  let mut document:GltfDocument=serde_json::from_value(doc).unwrap();if kind=="duplicate-outer"{document.meshes[0].primitives[0].extensions=Some(GltfJson::Object(vec![("KHR_draco_mesh_compression".into(),GltfJson::Null),("KHR_draco_mesh_compression".into(),GltfJson::Object(vec![("bufferView".into(),GltfJson::Number(0.0))]))]))}if kind=="duplicate-inner"{document.meshes[0].primitives[0].extensions=Some(GltfJson::Object(vec![("KHR_draco_mesh_compression".into(),GltfJson::Object(vec![("bufferView".into(),GltfJson::Number(0.5)),("bufferView".into(),GltfJson::Number(0.0))]))]))}let snapshot=GltfSnapshot{schema:STDIO_GLTF_DOCUMENT_SCHEMA.into(),document,buffers:vec![vec![0;4]],source_form:GltfSourceForm::Json, omitted_opaque_glb_chunks: false };let view=if kind=="missing"{1}else{0};let mut cursor=ViewReferences::default();let mut result=None;for _ in 0..100{if result.is_some(){break}result=cursor.step(&snapshot.document,0,view)}let free=result.expect("bounded scan settled");assert_eq!(free,case["deleted"].as_bool().unwrap(),"{kind}");let mutations=replace_image(&snapshot,0,&[137,80,78,71,13,10,26,10]).unwrap();let expected=kinds::delete_buffer_view::mutation::<GltfMutation>(GltfDeleteBufferViewPayload{index:view});assert_eq!(mutations.last()==Some(&expected),free,"{kind}");
 }
}
