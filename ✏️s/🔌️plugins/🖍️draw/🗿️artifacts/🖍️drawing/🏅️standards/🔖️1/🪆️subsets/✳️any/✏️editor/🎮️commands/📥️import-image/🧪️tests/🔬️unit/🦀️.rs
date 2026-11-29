//! 🧪️ Shared image imports publish atomic reversible asset and layer edits.
use semio_framework_test_fixtures::fixture_text;

#[allow(unused_imports)] use semio_plugin::{ArtifactView,ConfigView,Emit,Fault,NoConfig,NoConfigMutation,Effect,RequestId};
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
#[allow(unused_imports)] use semio_s_artifact_draw_drawing_editor_commands::import_image::*;
use semio_s_artifact_draw_drawing_model::DrawingImageAsset;
#[test]
fn imported_image_semantics_are_reversible() {
 use protocol::ColdMutation as _;
 let fixture:serde_json::Value=serde_json::from_str(fixture_text!("../../../../📥️import-image/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
 let operation=semio_plugin::AppOperationContext {app_instance_id:1,parent_document_id:"images".into(),operation_id:2,generation:1,canonical_base_revision:[0;32],retained:semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation,authoring_seed:"images".into()};
 for row in fixture["cases"].as_array().unwrap() {
  let snapshot=DrawingSnapshot::default();let original=snapshot.clone();let asset:DrawingImageAsset=serde_json::from_value(row["expected"].clone()).unwrap();
  let emit=publish(&snapshot,&operation,&ImportImage {payload:row["input"]["payload"].as_str().unwrap().into(),name:Some("Artwork.png".into()),parent_id:None,insert_index:None},asset.clone()).unwrap();assert_eq!(emit.artifact_mutations.len(),2);assert_eq!(emit.interaction_writes.len(),1);
  let mut after=snapshot.clone();let mut inverses=Vec::new();for mutation in emit.artifact_mutations {inverses.push(mutation.inverse(&after).unwrap());semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(&mut after,&mutation).unwrap();}
  let semio_s_artifact_draw_drawing_model::DrawingLayerNode::Image(image)=after.layers.get(0).unwrap() else{unreachable!()};assert_eq!(image.width,asset.width as f64);assert_eq!(image.height,asset.height as f64);assert_eq!(after.assets.get(&image.image_key.to_string_owner()),Some(&asset));
  for inverse in inverses.into_iter().rev().flatten(){semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(&mut after,&inverse).unwrap();}assert_eq!(after,original);assert_eq!(snapshot,original);
 }
}
#[test]
fn image_creation_requests_supported_encoded_input() {
 let effect=request().effects.pop().unwrap();let Effect::RequestFileOpen {accept,read_as,import_action,multiple,..}=effect else{unreachable!()};
 let fixture:serde_json::Value=serde_json::from_str(fixture_text!("../../../../📥️import-image/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();assert_eq!(accept,fixture["accept"].as_str().unwrap());assert_eq!(import_action,fixture["action"].as_str().unwrap());assert_eq!(read_as.as_deref(),Some("dataUrl"));assert!(!multiple);
}

/// 📥️ The file request's own arguments never use a key the framework's chunk envelope reserves (`payload`, `name`, `chunk`, `chunkCount`, `index`, `total`): a clash made the host refuse every Add Image import as `file-import.envelope` (the insertion position was spelled `index`, the multi-file fan-out position).
#[test]
fn the_file_request_arguments_stay_clear_of_the_chunk_envelope() {
    for (parent, position) in [(None, None), (Some("group".to_string()), Some(3usize))] {
        let emit = request_at(parent, position);
        let Effect::RequestFileOpen { args: Some(semio_framework_value::DslValue::Object(entries)), import_action, .. } = &emit.effects[0] else { panic!("a file request is the one effect: {:?}", emit.effects) };
        assert_eq!(import_action, "importImage");
        for (key, _) in entries {
            assert!(!["payload", "name", "chunk", "chunkCount", "index", "total"].contains(&key.as_str()), "the request argument {key:?} collides with the chunk envelope");
        }
        assert!(entries.iter().any(|(key, _)| key == "insertIndex") && entries.iter().any(|(key, _)| key == "parentId"));
    }
}
