//! 📥️ Public chunk staging and typed admission publish one complete import as one undoable edit.
use super::context;
use semio_plugin::{PluginApp,artifact_app_laws};
use semio_framework::kernel::{import_payload_chunks,import_chunk_arguments};
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;
use serde_json::Value;


#[semio_framework_async_macros::async_test]
async fn chunked_large_mesh_import_publishes_exactly_one_undoable_edit(){
 let fixture:Value=serde_json::from_str(include_str!("import.json")).unwrap();
 let raw=format!("{}{}",fixture["source"].as_str().unwrap(),fixture["paddingLine"].as_str().unwrap().repeat(fixture["paddingLines"].as_u64().unwrap()as usize));
 for form in fixture["forms"].as_array().unwrap(){
  let payload=if form=="dataUrl"{format!("data:model/obj;base64,{}",base64_codec::base64_standard_encode(raw.as_bytes()))}else{raw.clone()};
  assert!(payload.len()>16_384&&payload.len()<semio_s_artifact_lowpoly_lowpoly_commands::media::LOWPOLY_MESH_FILE_BYTES);
  let chunks=import_payload_chunks(&payload);assert!(chunks.len()>1);let mut app=context::app_with_registry().await;let before:LowpolySnapshot=app.snapshot().unwrap();let edits=context::committed_edits(&mut app).await;
  for chunk in &chunks{
   artifact_app_laws::dispatch_fixture_action(&mut app.0,fixture["action"].as_str().unwrap(),Some(import_chunk_arguments(fixture["name"].as_str().unwrap(),chunk,None)),&context::action_meta(),&mut artifact_app_laws::fixture_identity(),app.1.cx(),semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.unwrap();
   context::settle(&mut app,"importMeshFile").await;
   if chunk.chunk+1<chunk.chunk_count{assert_eq!(app.snapshot().unwrap(),before,"partial input must not publish");}
  }
  assert_eq!(context::committed_edits(&mut app).await,edits+fixture["expected"]["edits"].as_u64().unwrap()as usize);
  let after=app.snapshot().unwrap();assert_eq!(after.objects.len(),before.objects.len()+fixture["expected"]["objects"].as_u64().unwrap()as usize);
  let mesh=after.objects.last().unwrap().mesh_state.as_ref().unwrap().clone().into_mesh().unwrap();assert_eq!(mesh.face_count(),fixture["expected"]["faces"].as_u64().unwrap()as usize);
  let mut positions:Vec<_>=(0..mesh.vertex_count()).map(|vertex|{let p=mesh.vertex_position(semio_framework_3d::mesh::VertexId(vertex as u32)).unwrap();[p.x() as f64,p.y() as f64,p.z() as f64]}).collect();positions.sort_by(|a,b|a.partial_cmp(b).unwrap());let mut expected:Vec<[f64;3]>=serde_json::from_value(fixture["expected"]["positions"].clone()).unwrap();expected.sort_by(|a,b|a.partial_cmp(b).unwrap());assert_eq!(positions,expected);
  context::act(&mut app,"undo",serde_json::json!({})).await;
  assert_eq!(app.snapshot().unwrap().objects,before.objects,"one undo removes the whole import");
 }
}
