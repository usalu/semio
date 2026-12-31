//! 🧪️ Image batch authority rejects replaced source identities.
use super::*;
use semio_framework_value::RetainedCloneGrant;
use semio_plugin::{AppOperationContext,artifact_app_laws::OriginalWorkFixture};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::{snapshot::{GltfDocument,GltfSourceForm},snapshot_root::STDIO_GLTF_DOCUMENT_SCHEMA};

#[test]
fn normalized_authority_identity_requires_every_owner(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("image-revision.json")).unwrap();let value=&fixture["base"];let pair=|name:&str|(value[name][0].as_u64().unwrap() as usize,value[name][1].as_u64().unwrap() as usize);let base=RevisionIdentity{snapshot:value["snapshot"].as_u64().unwrap() as usize,owner:value["owner"].as_u64().unwrap() as usize,generation:value["generation"].as_u64().unwrap(),operation:value["operation"].as_u64().unwrap(),app:value["app"].as_u64().unwrap() as u32,parent:pair("parent"),seed:pair("seed"),revision:[value["revision"].as_u64().unwrap() as u8;32],images:pair("images"),views:pair("views"),descriptors:pair("descriptors"),buffers:pair("buffers")};
 for case in fixture["cases"].as_array().unwrap(){let mut changed=base;match case["change"].as_str().unwrap(){"none"=>{},"owner"=>changed.owner+=1,"snapshot"=>changed.snapshot+=1,"revision"=>changed.revision[0]+=1,"generation"=>changed.generation+=1,"operation"=>changed.operation+=1,"app"=>changed.app+=1,"parent"=>changed.parent.0+=1,"seed"=>changed.seed.0+=1,"images"=>changed.images.0+=1,"views"=>changed.views.0+=1,"descriptors"=>changed.descriptors.0+=1,"buffers"=>changed.buffers.0+=1,_=>panic!("fixture")};assert_eq!(base==changed,case["accepted"].as_bool().unwrap(),"{}",case["change"])}
}

#[test]
fn unavailable_issuer_cannot_bind(){
 let document:GltfDocument=serde_json::from_value(serde_json::json!({"asset":{"version":"2.0"}})).unwrap();let snapshot=GltfSnapshot{schema:STDIO_GLTF_DOCUMENT_SCHEMA.into(),document,buffers:Vec::new(),source_form:GltfSourceForm::Json,omitted_opaque_glb_chunks:false};let mut caller=OriginalWorkFixture::new();let stock=OriginalWorkFixture::stock();let operation=AppOperationContext{app_instance_id:1,parent_document_id:"document".into(),operation_id:2,generation:3,canonical_base_revision:[4;32],retained:RetainedCloneGrant::default(),authoring_seed:"seed".into()};let read=ArtifactCommandSnapshotRead::unavailable(&operation);let mut guard=ImageRevision::default();let error=caller.work_turn(stock,4096,|cx|guard.bind(&snapshot,&read,cx)).unwrap_err();caller.retire_owned(error,stock);assert!(guard.empty());caller.retire_owned(snapshot,stock);caller.retire_owned(operation,stock);caller.finish();
}
